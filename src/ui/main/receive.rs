use alloc::format;
use alloc::sync::Arc;
use alloc::time::Duration;

use rust_decimal::Decimal;
use slint::{ComponentHandle, Image, SharedString, Timer};

use crate::core::btc::bip::bip21::BitcoinURI;
use crate::core::payment::PaymentURI;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::qr::{generate_bitcoin_logo, watermark_qr_code};

/// Receive screen manager for handling receive screen functionality
#[derive(Clone)]
pub struct ReceiveManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl ReceiveManager {
	/// Create a new receive screen manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Set up receive screen handlers
	pub fn setup(&self, ui: &SlintMainApp) {
		self.setup_receive_clicked(ui);
		self.setup_receive_back_clicked(ui);
		self.setup_generate_bip21_qr_code(ui);
		self.setup_backspace_handler(ui);
		self.setup_amount_validation(ui);
	}

	/// Set up the backspace handler for text fields
	fn setup_backspace_handler(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_backspace_pressed(move |field| {
			log::debug!("Backspace pressed for field: {}", field);
			let ui = ui_weak.unwrap();

			// Get the current value of the field
			let value = match field.as_str() {
				"amount" => {
					let amount = ui
						.get_receive_amount()
						.to_string();
					log::debug!("Current amount value: '{}'", amount);
					amount
				}
				"label" => {
					let label = ui
						.get_receive_label()
						.to_string();
					log::debug!("Current label value: '{}'", label);
					label
				}
				"message" => {
					let message = ui
						.get_receive_message()
						.to_string();
					log::debug!("Current message value: '{}'", message);
					message
				}
				_ => return,
			};

			// Handle backspace directly
			let new_value = Self::handle_backspace(&field, &value);

			// Update the field with the new value
			match field.as_str() {
				"amount" => {
					log::debug!("Setting amount to: '{}'", new_value);
					ui.set_receive_amount(SharedString::from(new_value));
				}
				"label" => {
					log::debug!("Setting label to: '{}'", new_value);
					ui.set_receive_label(SharedString::from(new_value));
				}
				"message" => {
					log::debug!("Setting message to: '{}'", new_value);
					ui.set_receive_message(SharedString::from(new_value));
				}
				_ => {}
			}
		});
	}

	/// Set up the receive button handler
	fn setup_receive_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);
		ui.on_receive_clicked(move || {
			log::debug!("Receive button clicked");
			let ui = ui_weak.unwrap();

			// Show loading screen
			ui.invoke_show_loading("Generating Address".into(), "Creating new Bitcoin address...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let wallet_ref = Arc::clone(&wallet_ref);
			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// Get the current Bitcoin address
				let address = Self::get_address(&wallet_ref);
				ui.set_bitcoin_address(SharedString::from(address));

				// Reset receive form fields
				ui.set_receive_amount(SharedString::from(""));
				ui.set_receive_label(SharedString::from(""));
				ui.set_receive_message(SharedString::from(""));
				ui.set_show_receive_qr_modal(false);

				// Ensure no text input is active and keyboard is hidden
				ui.set_active_input(SharedString::from("none"));
				ui.set_keyboard_visible(false);

				// Switch to receive screen
				ui.set_current_state(AppState::Receive);

				// Hide the loading screen
				ui.invoke_hide_loading();
			});
		});
	}

	/// Set up the receive back button handler
	fn setup_receive_back_clicked(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_receive_back_clicked(move || {
			log::debug!("Receive back button clicked");
			let ui = ui_weak.unwrap();

			// Hide keyboard and reset active input
			ui.set_keyboard_visible(false);
			ui.set_active_input(SharedString::from("none"));

			// Switch back to home screen
			ui.set_current_state(AppState::Home);
		});
	}

	/// Set up the generate BIP21 QR code handler
	fn setup_generate_bip21_qr_code(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_generate_bip21_qr_code(move |address, amount, label, message| {
			log::debug!("Generating BIP21 QR code");
			let ui = ui_weak.unwrap();

			// Validate the amount before generating the QR code
			if !amount.is_empty() && !Self::validate_amount(amount.as_ref()) {
				// Show error message for invalid amount
				ui.invoke_show_error(
					"Invalid amount. Please enter a valid decimal number with up to 8 decimal places.".into(),
				);
				return;
			}

			// Show loading screen
			ui.invoke_show_loading("Generating QR Code".into(), "Creating BIP21 payment QR code...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			let address_str = address.to_string();
			let amount_str = amount.to_string();
			let label_str = label.to_string();
			let message_str = message.to_string();

			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();

				// Generate BIP21 QR code
				match Self::generate_bip21_qr_code(&address_str, &amount_str, &label_str, &message_str) {
					Ok(image) => {
						// Set the QR code image
						ui.set_receive_qr_code(image);
						// Show the QR code modal
						ui.set_show_receive_qr_modal(true);
						// Hide keyboard and reset active input
						ui.set_keyboard_visible(false);
						ui.set_active_input(SharedString::from("none"));
					}
					Err(e) => {
						// Show error message
						ui.invoke_show_error(format!("Failed to generate QR code: {}", e).into());
					}
				}

				// Hide the loading screen
				ui.invoke_hide_loading();
			});
		});
	}

	/// Get the current Bitcoin address
	fn get_address(wallet_ref: &Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> String {
		// Get a mutable reference to the wallet
		let mut wallet_guard = wallet_ref
			.lock()
			.expect("Failed to lock wallet mutex");

		let wallet = wallet_guard
			.as_mut()
			.expect("Wallet not initialized");

		// Get the current address
		wallet
			.get_current_address()
			.expect("Failed to get Bitcoin address")
	}

	/// Generate a BIP21 QR code with the Bitcoin address and optional
	/// parameters
	fn generate_bip21_qr_code(
		address: &str,
		amount: &str,
		label: &str,
		message: &str,
	) -> Result<Image, crate::core::errors::WalletError> {
		// Create a new BIP21 URI
		let mut uri = BitcoinURI::new(address)?;

		// Add amount if provided
		if !amount.is_empty() {
			// Parse amount as f64
			match amount.parse::<f64>() {
				Ok(amount_f64) => {
					uri.with_amount(amount_f64)?;
				}
				Err(e) => {
					return Err(crate::core::errors::WalletError::InvalidAmount {
						message: format!("Invalid amount: {}", e),
					});
				}
			}
		}

		// Add label if provided
		if !label.is_empty() {
			uri.with_label(label)?;
		}

		// Add message if provided
		if !message.is_empty() {
			uri.with_message(message)?;
		}

		// Generate QR code
		let size: usize = 350;
		// Generate the Bitcoin logo
		let (logo_buffer, logo_width, logo_height) = generate_bitcoin_logo(size / 5, None)?;
		// Generate the QR code buffer
		let buffer = uri.generate_qr_code(size)?;
		// Add the logo to the QR code
		let buffer = watermark_qr_code(&buffer, size, &logo_buffer, logo_width, logo_height)?;

		// Convert to Slint image
		Ok(slint_buffer_to_image(&buffer, size))
	}
}

impl ReceiveManager {
	/// Set up the amount validation handler
	fn setup_amount_validation(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_validate_and_update_amount(move |current_amount, new_char| {
			log::debug!("Validating amount: '{}' + '{}'", current_amount, new_char);
			let ui = ui_weak.unwrap();

			// Combine current amount and new character
			let new_amount = format!("{}{}", current_amount, new_char);

			// Validate the amount
			let is_valid = Self::validate_amount(&new_amount);
			log::debug!(
				"Amount validation result: '{}' is {}",
				new_amount,
				if is_valid {
					"valid"
				} else {
					"invalid"
				}
			);

			if is_valid {
				// If valid, update the amount
				ui.set_receive_amount(SharedString::from(new_amount));
			} else {
				// If invalid, show error message
				ui.invoke_show_error(
					"Invalid amount. Please enter a valid decimal number with up to 8 decimal places.".into(),
				);
			}
		});
	}

	/// Validate that the amount is a valid decimal number with up to 8 decimal
	/// places
	fn validate_amount(amount: &str) -> bool {
		// Empty amount is valid (optional)
		if amount.is_empty() {
			return true;
		}

		// Special cases for valid intermediate states when entering a decimal
		if amount == "." || amount == "0" || amount == "0." {
			log::debug!("Amount validation passed: '{}' is a valid intermediate state", amount);
			return true;
		}

		// Parse the amount as a Decimal
		let decimal_result = amount.parse::<Decimal>();
		match decimal_result {
			Ok(decimal) => {
				// Check if the amount is non-negative (allow zero)
				if decimal < Decimal::ZERO {
					log::debug!("Amount validation failed: '{}' is negative", amount);
					return false;
				}

				// Check if the amount has at most 8 decimal places
				let scale = decimal.scale();
				log::debug!("Amount '{}' has {} decimal places", amount, scale);
				if scale > 8 {
					log::debug!("Amount validation failed: '{}' has more than 8 decimal places", amount);
					return false;
				}

				// Check if the amount starts with a zero and has more than one digit
				if amount.starts_with('0') && amount.len() > 1 && !amount.starts_with("0.") {
					log::debug!("Amount validation failed: '{}' starts with 0 but is not a decimal", amount);
					return false;
				}

				// If we get here, the amount is valid
				log::debug!("Amount validation passed: '{}' is valid", amount);
				true
			}
			Err(e) => {
				log::debug!("Amount validation failed: '{}' could not be parsed as a decimal: {}", amount, e);
				false
			}
		}
	}

	/// Handle backspace for a text field
	fn handle_backspace(field_name: &str, value: &str) -> String {
		if value.is_empty() {
			return String::new();
		}

		// Special handling for amount field - ensure it remains a valid number
		if field_name == "amount" {
			// For amount, we need to ensure it remains a valid number
			let mut chars = value.chars();
			chars.next_back(); // Remove last character
			let result = chars.collect::<String>();

			// Log the result for debugging
			log::debug!("Backspace on amount field: '{}' -> '{}'", value, result);
			result
		} else {
			// For other fields, just remove the last character
			let mut chars = value.chars();
			chars.next_back(); // Remove last character
			let result = chars.collect::<String>();

			// Log the result for debugging
			log::debug!("Backspace on {} field: '{}' -> '{}'", field_name, value, result);
			result
		}
	}
}
