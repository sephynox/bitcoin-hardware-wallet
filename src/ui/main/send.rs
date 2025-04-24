use alloc::sync::Arc;
use alloc::time::Duration;
use core::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, Timer};

use crate::drivers::camera::Camera;
use crate::drivers::flash::FlashLED;
use crate::drivers::lcd::TFT;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::thread;

/// Send screen manager for handling send screen functionality
#[derive(Clone)]
pub struct SendManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
	/// Camera instance
	camera: Arc<Mutex<Camera>>,
	/// Flash LED instance
	flash: Arc<Mutex<FlashLED>>,
	/// LCD display instance
	lcd: Arc<Mutex<TFT>>,
	/// Flag to track if camera is streaming
	is_streaming: Arc<AtomicBool>,
	/// Flag to control the camera thread
	camera_thread_running: Arc<AtomicBool>,
}

impl SendManager {
	/// Create a new send screen manager
	pub fn new(
		wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
		camera: Arc<Mutex<Camera>>,
		flash: Arc<Mutex<FlashLED>>,
		lcd: Arc<Mutex<TFT>>,
	) -> Self {
		Self {
			wallet,
			camera,
			flash,
			lcd,
			is_streaming: Arc::new(AtomicBool::new(false)),
			camera_thread_running: Arc::new(AtomicBool::new(false)),
		}
	}

	/// Set up send screen handlers
	pub fn setup(&self, ui: &SlintMainApp) {
		self.setup_send_clicked(ui);
		self.setup_send_back_clicked(ui);
		self.setup_toggle_flash(ui);
	}

	/// Set up the send button handler
	fn setup_send_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let lcd = Arc::clone(&self.lcd);
		let camera = Arc::clone(&self.camera);
		let is_streaming = Arc::clone(&self.is_streaming);
		let camera_thread_running = Arc::clone(&self.camera_thread_running);

		ui.on_send_clicked(move || {
			log::debug!("Send button clicked");
			let ui = ui_weak.unwrap();

			// Show loading screen
			ui.invoke_show_loading("Starting Camera".into(), "Initializing camera...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let camera_clone = Arc::clone(&camera);
			let lcd_clone = Arc::clone(&lcd);
			let is_streaming_clone = Arc::clone(&is_streaming);
			let thread_running_clone = Arc::clone(&camera_thread_running);

			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// Start camera streaming
				let camera_guard = camera_clone
					.lock()
					.unwrap();

				// First make sure camera is initialized
				if !camera_guard.start_camera() {
					log::error!("Failed to initialize camera");
					ui.invoke_show_error("Camera Error".into());
					ui.invoke_hide_loading();
					return;
				}

				// Try to start streaming
				if !camera_guard.start_streaming(1) {
					log::error!("Failed to start camera streaming");
					ui.invoke_show_error("Camera Error".into());
					ui.invoke_hide_loading();
					return;
				}

				drop(camera_guard);

				// Set streaming flag
				is_streaming_clone.store(true, Ordering::SeqCst);
				// Set thread running flag
				thread_running_clone.store(true, Ordering::SeqCst);

				// Start the camera processing thread
				Self::start_camera_thread(camera_clone, lcd_clone, thread_running_clone);

				// Switch to send screen
				ui.set_current_state(AppState::Send);
				// Hide the loading screen
				ui.invoke_hide_loading();
			});
		});
	}

	/// Set up the send back button handler
	fn setup_send_back_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let camera = Arc::clone(&self.camera);
		let is_streaming = Arc::clone(&self.is_streaming);
		let camera_thread_running = Arc::clone(&self.camera_thread_running);
		let flash = Arc::clone(&self.flash);

		ui.on_send_back_clicked(move || {
			log::debug!("Send back button clicked");
			let ui = ui_weak.unwrap();

			// Stop the camera thread first
			camera_thread_running.store(false, Ordering::SeqCst);

			// Give the thread a moment to exit
			crate::utils::delay::sleep(Duration::from_millis(100));

			// Stop camera streaming if active
			if is_streaming.load(Ordering::SeqCst) {
				// Try to get the camera mutex with a timeout
				let camera_result = camera.try_lock();

				match camera_result {
					Ok(camera_guard) => {
						// First try to stop streaming normally
						if !camera_guard.stop_streaming() {
							log::error!("Failed to stop camera streaming, attempting reset");
						}

						if !camera_guard.stop_camera() {
							log::error!("Failed to close camera, attempting reset");
						}

						// Guard is dropped here
					}
					Err(_) => {
						log::error!("Could not acquire camera mutex to stop streaming");
						// Try again with a longer timeout
						for _ in 0..5 {
							crate::utils::delay::sleep(Duration::from_millis(100));
							if let Ok(camera_guard) = camera.try_lock() {
								if !camera_guard.stop_streaming() {
									log::error!("Failed to stop camera streaming on retry");
								}
								if !camera_guard.stop_camera() {
									log::error!("Failed to close camera on retry");
								}
								break;
							}
						}
					}
				}

				is_streaming.store(false, Ordering::SeqCst);
			}

			// Ensure flash is off when leaving
			if let Ok(flash_guard) = flash.try_lock() {
				flash_guard.turn_off();
				// Guard is dropped here
			} else {
				log::warn!("Could not acquire flash mutex to turn off flash");
			}

			// Reset flashlight state in UI
			ui.set_flashlight_on(false);

			// Switch back to home screen
			ui.set_current_state(AppState::Home);
		});
	}

	/// Set up the toggle flash handler
	fn setup_toggle_flash(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let flash = Arc::clone(&self.flash);

		ui.on_toggle_flash(move || {
			log::debug!("Toggle flash button clicked");
			let ui = ui_weak.unwrap();

			// Get current state
			let current_state = ui.get_flashlight_on();

			// Toggle flash state
			if let Ok(flash_guard) = flash.try_lock() {
				if current_state {
					flash_guard.turn_off();
					ui.set_flashlight_on(false);
				} else {
					flash_guard.turn_on();
					ui.set_flashlight_on(true);
				}
			} else {
				log::warn!("Could not acquire flash mutex to toggle flash");
			}
		});
	}

	/// Start camera processing thread
	fn start_camera_thread(camera: Arc<Mutex<Camera>>, lcd: Arc<Mutex<TFT>>, running: Arc<AtomicBool>) {
		// Camera feed dimensions (higher resolution)
		let camera_width = 640;
		let camera_height = 480;

		// Use the full camera resolution for better QR code scanning
		let display_width = camera_width;
		let display_height = camera_height;

		// Screen and UI dimensions
		let screen_width = 480;
		let header_height = 60;

		// Horizontal position: center the 640px wide image on the 480px wide screen
		// This will be -80, shifting the image left by 80px
		let display_x = (screen_width - display_width) / 2;
		// Vertical position: position the camera feed to align with the camera area
		// The camera area starts at header_height (60px) and is now 480px tall
		// Since the camera feed is exactly 480px tall, we position it at the top of the
		// camera area
		let display_y = header_height;

		// Spawn a new thread for camera processing with larger stack
		thread::Builder::new()
			.name("camera_thread".to_string())
			.stack_size(32 * 1024) // 32KB stack size
			.spawn(move || {
				log::debug!("Camera thread started");

				let camera_guard = camera
					.lock()
					.expect("Failed to acquire camera mutex");

				// Loop until the running flag is set to false
				while running.load(Ordering::SeqCst) {
					// Use a block to ensure mutex guards are dropped
					{
						// Get LCD guard with timeout
						let lcd_guard = match lcd.try_lock() {
							Ok(guard) => guard,
							Err(_) => {
								log::warn!("LCD mutex is locked, skipping frame");

								// Sleep a bit and continue to next iteration
								crate::utils::delay::sleep(Duration::from_millis(100));
								continue;
							}
						};

						// Try to get a frame from the camera and display it directly
						if let Some((buffer_ptr, size)) = camera_guard.get_frame() {
							unsafe {
								lcd_guard.display_jpeg(buffer_ptr, size, display_x as i16, display_y as i16);
							}
						}
					}

					// This helps maintain touch responsiveness
					crate::utils::delay::sleep(Duration::from_millis(50));
				}
			})
			.expect("Failed to spawn camera thread");
	}

	/// Process QR code from camera frame
	fn process_qr_code(_buffer: *mut u8, _size: u32) -> Option<String> {
		// TODO: Implement QR code processing
		// This would require a QR code scanning library
		None
	}
}
