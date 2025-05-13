#![allow(unused)]

use alloc::sync::Arc;
use alloc::time::Duration;
use core::str::FromStr;
use rust_decimal::Decimal;

use slint::{ComponentHandle, SharedString, Timer};

use crate::core::address::Address;
use crate::core::payment::PaymentFields;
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
	/// Payment data
	/// Note: This is needed to ensure threads can access the payment data
	/// It should be set None when leaving the sign screen
	payment: Arc<Mutex<Option<PaymentFields<'static>>>>,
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
			payment: Arc::new(Mutex::new(None)),
		}
	}

	/// Set up the sign screen handlers
	pub fn setup(&self, ui: &SlintMainApp) {
		self.setup_sign_back_clicked(ui);
		self.setup_toggle_flash(ui);
		self.setup_sign_clicked(ui);
		self.setup_confirm_sign_clicked(ui);
		self.setup_restart_camera(ui);
		self.setup_backspace_handler(ui);
		self.setup_amount_validation(ui);
		self.setup_fee_validation(ui);
	}

	/// Set up the sign button handler
	fn setup_sign_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let payment = Arc::clone(&self.payment);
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
			let payment_clone = Arc::clone(&payment);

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

				// Create weak references for use in the closure
				let ui_weak = ui.as_weak();
				let camera_controller_weak = camera_controller_clone.clone();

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

								// Try to parse the QR code content as payment fields
								match PaymentFields::from_str(content) {
									Ok(payment_fields) => {
										log::info!("Payment fields: {:?}", payment_fields);

										// Store the payment fields in the Arc<Mutex<Option<PaymentFields>>>
										if let Ok(mut payment_guard) = payment_clone.lock() {
											// Update the payment data with the parsed fields
											*payment_guard = Some(payment_fields.clone());
										} else {
											log::error!("Failed to acquire lock on payment data");
										}

										// Get UI reference
										if let Some(ui) = ui_weak.upgrade() {
											// Stop the camera
											camera_controller_weak.stop_camera();

											// Update the UI with the detected address
											ui.set_send_address(SharedString::from(
												payment_fields
													.address
													.as_ref(),
											));

											// Set amount if present
											if let Some(amount) = payment_fields.amount {
												ui.set_send_amount(SharedString::from(amount.to_string()));
											}

											// Set label if present
											if let Some(label) = payment_fields.label {
												ui.set_send_label(SharedString::from(label.as_ref()));
											}

											// Set message if present
											if let Some(message) = payment_fields.message {
												ui.set_send_message(SharedString::from(message.as_ref()));
											}

											// Switch to form view
											ui.set_show_scan_view(false);
										}
									}
									Err(e) => {
										log::error!("Failed to parse payment fields: {}", e);
									}
								}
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
		let payment = Arc::clone(&self.payment);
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

			// Unset payment data
			if let Ok(mut payment_guard) = payment.lock() {
				*payment_guard = None;
			} else {
				log::error!("Failed to acquire lock on payment data");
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

	/// Set up the backspace handler for text inputs
	fn setup_backspace_handler(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_sign_backspace_pressed(move |field| {
			log::debug!("Backspace pressed for field: {}", field);
			let ui = ui_weak.unwrap();

			// Get the current value of the field
			let value = match field.as_str() {
				"address" => {
					ui.get_send_address()
						.to_string()
				}
				"amount" => {
					ui.get_send_amount()
						.to_string()
				}
				"label" => {
					ui.get_send_label()
						.to_string()
				}
				"message" => {
					ui.get_send_message()
						.to_string()
				}
				"fee-rate" => {
					ui.get_send_fee_rate()
						.to_string()
				}
				_ => return,
			};

			// Remove the last character
			let new_value = if !value.is_empty() {
				let mut chars = value
					.chars()
					.collect::<Vec<_>>();
				chars.pop();
				chars
					.into_iter()
					.collect::<String>()
			} else {
				String::new()
			};

			// Update the field with the new value
			match field.as_str() {
				"address" => ui.set_send_address(SharedString::from(new_value)),
				"amount" => ui.set_send_amount(SharedString::from(new_value)),
				"label" => ui.set_send_label(SharedString::from(new_value)),
				"message" => ui.set_send_message(SharedString::from(new_value)),
				"fee-rate" => ui.set_send_fee_rate(SharedString::from(new_value)),
				_ => {}
			}
		});
	}

	/// Set up the restart camera handler
	fn setup_restart_camera(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();

		ui.on_sign_restart_camera(move || {
			log::debug!("Restarting camera");
			let ui = ui_weak.unwrap();

			ui.invoke_sign_clicked();
		});
	}

	/// Set up the send button handler
	fn setup_confirm_sign_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);

		ui.on_sign_confirm_clicked(move || {
			log::debug!("Sign confirmation button clicked");
			let ui = ui_weak.unwrap();

			// Get the values from the UI
			let address = ui
				.get_send_address()
				.to_string();
			let amount = ui
				.get_send_amount()
				.to_string();
			let fee_rate = ui
				.get_send_fee_rate()
				.to_string();

			// Validate required fields
			if address.is_empty() {
				ui.invoke_show_error("Address is required".into());
				return;
			}

			if amount.is_empty() {
				ui.invoke_show_error("Amount is required".into());
				return;
			}

			// Validate address
			if let Err(e) = Address::from_str(&address) {
				ui.invoke_show_error(format!("Invalid address: {}", e).into());
				return;
			}

			// Validate amount
			if !Self::validate_amount(&amount) {
				ui.invoke_show_error("Invalid amount format".into());
				return;
			}

			// Validate fee rate
			if !Self::validate_fee_rate(&fee_rate) {
				ui.invoke_show_error("Invalid fee rate format".into());
				return;
			}

			// Show loading screen
			ui.invoke_show_loading("Sending Bitcoin".into(), "Creating and signing transaction...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let wallet_ref = Arc::clone(&wallet_ref);
			let address_clone = address.clone();
			let amount_clone = amount.clone();
			let fee_rate_clone = fee_rate.clone();

			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// TODO: Implement actual transaction creation and signing
				// For now, just show a success message

				// Hide the loading screen
				ui.invoke_hide_loading();

				// Show success message
				ui.invoke_sign_show_success(
					"Transaction Sent".into(),
					format!("Sent {} BTC to {}", amount_clone, address_clone).into(),
				);

				// Reset the form
				ui.set_send_address(SharedString::from(""));
				ui.set_send_amount(SharedString::from(""));
				ui.set_send_label(SharedString::from(""));
				ui.set_send_message(SharedString::from(""));
				ui.set_send_fee_rate(SharedString::from("1.0"));

				// Return to home screen
				ui.set_current_state(AppState::Home);
			});
		});
	}

	/// Set up the amount validation handler
	fn setup_amount_validation(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_validate_and_update_sign_amount(move |current, new_char| {
			log::debug!("Validating sign amount: {} + {}", current, new_char);
			let ui = ui_weak.unwrap();

			// Combine current value with new character
			let new_value = format!("{}{}", current, new_char);

			// Validate as a decimal number
			if Self::validate_amount(&new_value) {
				ui.set_send_amount(SharedString::from(new_value));
			}
		});
	}

	/// Set up the fee validation handler
	fn setup_fee_validation(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_validate_and_update_fee(move |current, new_char| {
			log::debug!("Validating fee: {} + {}", current, new_char);
			let ui = ui_weak.unwrap();

			// Combine current value with new character
			let new_value = format!("{}{}", current, new_char);

			// Validate as a decimal number
			if Self::validate_fee_rate(&new_value) {
				ui.set_send_fee_rate(SharedString::from(new_value));
			}
		});
	}

	/// Validate amount format
	fn validate_amount(amount: &str) -> bool {
		// Allow empty string
		if amount.is_empty() {
			return true;
		}

		// Try to parse as decimal
		match Decimal::from_str(amount) {
			Ok(decimal) => {
				// Ensure it's a positive number
				decimal >= Decimal::ZERO
			}
			Err(_) => false,
		}
	}

	/// Validate fee rate format
	fn validate_fee_rate(fee_rate: &str) -> bool {
		// Allow empty string
		if fee_rate.is_empty() {
			return true;
		}

		// Try to parse as decimal
		match Decimal::from_str(fee_rate) {
			Ok(decimal) => {
				// Ensure it's a positive number
				decimal >= Decimal::ZERO
			}
			Err(_) => false,
		}
	}
}
