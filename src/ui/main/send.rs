use alloc::sync::Arc;
use alloc::time::Duration;

use slint::{ComponentHandle, Timer};

use crate::drivers::camera::Camera;
use crate::drivers::flash::FlashLED;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;

/// Send screen manager for handling send screen functionality
#[derive(Clone)]
pub struct SendManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
	/// Camera instance
	camera: Arc<Mutex<Camera>>,
	/// Flash LED instance
	flash: Arc<Mutex<FlashLED>>,
	/// Flag to track if camera is streaming
	is_streaming: Arc<Mutex<bool>>,
}

impl SendManager {
	/// Create a new send screen manager
	pub fn new(
		wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
		camera: Arc<Mutex<Camera>>,
		flash: Arc<Mutex<FlashLED>>,
	) -> Self {
		Self { wallet, camera, flash, is_streaming: Arc::new(Mutex::new(false)) }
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
		let camera = Arc::clone(&self.camera);
		let is_streaming = Arc::clone(&self.is_streaming);

		ui.on_send_clicked(move || {
			log::debug!("Send button clicked");
			let ui = ui_weak.unwrap();

			// Show loading screen
			ui.invoke_show_loading("Starting Camera".into(), "Initializing camera...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let camera_clone = Arc::clone(&camera);
			let is_streaming_clone = Arc::clone(&is_streaming);

			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// Start camera streaming with low resolution (QQVGA - 0)
				let camera_guard = camera_clone
					.lock()
					.unwrap();

				// Try to start streaming
				if !camera_guard.start_streaming(1) {
					log::error!("Failed to start camera streaming, attempting reset");
				}

				drop(camera_guard);

				// Set streaming flag
				*is_streaming_clone
					.lock()
					.unwrap() = true;

				// Start the camera frame update timer
				Self::start_camera_updates(&ui, Arc::clone(&camera_clone));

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
		let flash = Arc::clone(&self.flash);

		ui.on_send_back_clicked(move || {
			log::debug!("Send back button clicked");
			let ui = ui_weak.unwrap();

			// Stop camera streaming if active
			if *is_streaming
				.lock()
				.unwrap()
			{
				let camera_guard = camera
					.lock()
					.unwrap();

				// First try to stop streaming normally
				if !camera_guard.stop_streaming() {
					log::error!("Failed to stop camera streaming, attempting reset");
				}

				if !camera_guard.stop_camera() {
					log::error!("Failed to close camera, attempting reset");
				}

				drop(camera_guard);
				*is_streaming
					.lock()
					.unwrap() = false;
			}

			// Ensure flash is off when leaving
			let flash_guard = flash
				.lock()
				.unwrap();
			flash_guard.turn_off();
			drop(flash_guard);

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
			let flash_guard = flash
				.lock()
				.unwrap();
			if current_state {
				flash_guard.turn_off();
				ui.set_flashlight_on(false);
			} else {
				flash_guard.turn_on();
				ui.set_flashlight_on(true);
			}
		});
	}

	/// Start camera frame updates
	fn start_camera_updates(ui: &SlintMainApp, camera: Arc<Mutex<Camera>>) {
		let ui_weak = ui.as_weak();
		let camera_clone = Arc::clone(&camera);

		// Create a timer to update camera frames
		let _timer = Timer::default();
		_timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
			let ui = match ui_weak.upgrade() {
				Some(ui) => ui,
				None => return, // UI no longer exists, stop timer
			};

			// Check if we're still on the send screen
			if ui.get_current_state() != AppState::Send {
				return; // Not on send screen, stop timer
			}

			// Get a frame from the camera
			let camera_guard = camera_clone
				.lock()
				.unwrap();
			if let Some((buffer_ptr, size)) = camera_guard.get_frame() {
				// Convert the raw buffer to a slice
				let buffer = unsafe { core::slice::from_raw_parts(buffer_ptr, size as usize) };
				// Convert the JPEG buffer to a Slint image
				let image = slint_buffer_to_image(buffer, size as usize);

				// Update the UI with the new camera feed
				ui.set_camera_feed(image);
			}

			drop(camera_guard);
		});
	}

	/// Process QR code from camera frame
	fn process_qr_code(_buffer: *mut u8, _size: u32) -> Option<String> {
		// TODO: Implement QR code processing
		// This would require a QR code scanning library
		None
	}
}
