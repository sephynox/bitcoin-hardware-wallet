#![allow(unused)]

use alloc::sync::Arc;
use alloc::time::Duration;

use slint::{ComponentHandle, Timer};

use crate::core::Wallet;
use crate::drivers::camera::{Camera, CameraResolution};
use crate::drivers::flash::FlashLED;
use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::services::camera::CameraController;
use crate::services::qr;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;

/// Sign screen manager for handling sign screen functionality
#[derive(Clone)]
pub struct SignManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn Wallet>>>>,
	/// Camera controller for handling camera operations
	camera_controller: CameraController,
	/// Flash LED instance
	flash: Arc<Mutex<FlashLED>>,
}

impl SignManager {
	/// Create a new sign screen manager
	pub fn new(
		wallet: Arc<Mutex<Option<Box<dyn Wallet>>>>,
		camera: Arc<Mutex<Camera>>,
		flash: Arc<Mutex<FlashLED>>,
		lcd: Arc<Mutex<TFT>>,
		touch: Arc<Mutex<TouchScreen>>,
	) -> Self {
		let resolution = CameraResolution::QVGA;
		Self {
			wallet,
			// Create a CameraController instance to manage camera operations
			camera_controller: CameraController::new(camera, lcd, touch, resolution),
			flash: Arc::clone(&flash),
		}
	}

	/// Set up sign screen handlers
	pub fn setup(&self, ui: &SlintMainApp) {
		self.setup_sign_clicked(ui);
		self.setup_sign_back_clicked(ui);
		self.setup_toggle_flash(ui);
	}

	/// Set up the sign button handler
	fn setup_sign_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let camera_controller = self
			.camera_controller
			.clone();
		let resolution = self
			.camera_controller
			.get_resolution();

		ui.on_sign_clicked(move || {
			log::debug!("Sign button clicked");
			let ui = ui_weak.unwrap();

			// Show loading screen
			ui.invoke_show_loading("Please Wait".into(), "Initializing camera...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let camera_controller_clone = camera_controller.clone();

			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// Start the camera using the CameraController
				if !camera_controller_clone.start_camera() {
					log::error!("Failed to initialize camera");
					ui.invoke_show_error("Camera Error".into());
					ui.invoke_hide_loading();
					return;
				}

				// Calculate display position for camera feed
				let screen_width = 480;
				let header_height = 60;
				let (camera_width, _) = resolution.into();

				// Center the camera feed horizontally
				let display_x = ((screen_width - camera_width as i32) / 2) as i16;
				let display_y = header_height as i16;

				// Create QR detection state if needed
				let mut qr_state = qr::QrDetectionState::new();

				// Start the camera processing thread with a frame processor closure
				camera_controller_clone.start_camera_thread(display_x, display_y, move |buffer_ptr, size| {
					// Use the screen dimensions for QR code display
					let camera_height = 120; // QVGA height

					// Process frame for QR detection
					// We'll use the QrDetectionState to handle frame skipping internally
					unsafe {
						// Process the frame with the QR detection state
						if let Some(result) =
							qr_state.process_frame(buffer_ptr, size, screen_width, header_height, camera_height)
						{
							if let Some(content) = &result.content {
								log::info!("QR Code detected: {}", content);

								// Here you would handle the detected QR code content
								// For example, send it to the UI thread for processing

								// For now, just log it
								log::info!("Successfully decoded QR code: {}", content);
							}
						}
					}
				});

				// Switch to sign screen
				ui.set_current_state(AppState::Sign);
				// Hide the loading screen
				ui.invoke_hide_loading();
			});
		});
	}

	/// Set up the sign back button handler
	fn setup_sign_back_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let camera_controller = self
			.camera_controller
			.clone();
		let flash = Arc::clone(&self.flash);

		ui.on_sign_back_clicked(move || {
			log::debug!("Sign back button clicked");
			let ui = ui_weak.unwrap();

			// Stop the camera using the CameraController
			camera_controller.stop_camera();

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
}
