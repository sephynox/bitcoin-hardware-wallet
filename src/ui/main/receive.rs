use alloc::format;
use alloc::sync::Arc;
use alloc::time::Duration;

use slint::{ComponentHandle, Image, SharedString, Timer};

use crate::core::btc::bip::bip21::BitcoinURI;
use crate::core::payment::PaymentURI;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;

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
					ui.get_receive_amount()
						.to_string()
				}
				"label" => {
					ui.get_receive_label()
						.to_string()
				}
				"message" => {
					ui.get_receive_message()
						.to_string()
				}
				_ => return,
			};

			// Handle backspace directly
			let new_value = Self::handle_backspace(&field, &value);

			// Update the field with the new value
			match field.as_str() {
				"amount" => ui.set_receive_amount(SharedString::from(new_value)),
				"label" => ui.set_receive_label(SharedString::from(new_value)),
				"message" => ui.set_receive_message(SharedString::from(new_value)),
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
		let buffer = uri.generate_qr_code(size)?;

		// Convert to Slint image
		Ok(slint_buffer_to_image(&buffer, size))
	}
}

impl ReceiveManager {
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
			return result;
		} else {
			// For other fields, just remove the last character
			let mut chars = value.chars();
			chars.next_back(); // Remove last character
			let result = chars.collect::<String>();

			// Log the result for debugging
			log::debug!("Backspace on {} field: '{}' -> '{}'", field_name, value, result);
			return result;
		}
	}
}
