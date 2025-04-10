//! PIN Login Screen
//!
//! This module provides a PIN login screen for the Bitcoin Hardware Wallet.

use std::sync::MutexGuard;

use sha2::{Digest, Sha256};

use crate::core::btc::wallet::BitcoinWallet;
use crate::core::Wallet;
use crate::drivers::lcd::TFT;
use crate::drivers::sd_card::SDCard;
use crate::drivers::touch::TouchScreen;
use crate::ui::components::loading_screen::LoadingScreen;
use crate::ui::components::pin_pad::PinPad;
use crate::ui::home::HomeScreen;

/// PIN Login Screen
pub struct PinLoginScreen<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
	sdcard: &'a MutexGuard<'a, SDCard>,
}

impl<'a> PinLoginScreen<'a> {
	/// Create a new PIN login screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
		sdcard: &'a MutexGuard<'a, SDCard>,
	) -> Self {
		Self { lcd, touch, sdcard }
	}

	/// Get the decrypted mnemonic from the encrypted file using the PIN
	fn get_decrypted_mnemonic(&self, pin: &str) -> Option<String> {
		// Check if the mnemonic file exists
		if !SDCard::file_exists("/.mnemonic") {
			log::error!("Mnemonic file does not exist");
			return None;
		}

		// Open the file
		if !SDCard::open_file("/.mnemonic") {
			log::error!("Failed to open mnemonic file");
			return None;
		}

		// Get the file size
		let file_size = SDCard::get_file_size() as usize;
		const MAX_MNEMONIC_FILE_SIZE: usize = 1024; // 1KB should be more than enough

		if file_size == 0 {
			log::error!("Mnemonic file is empty");
			SDCard::close_file();
			return None;
		} else if file_size > MAX_MNEMONIC_FILE_SIZE {
			log::error!("Mnemonic file is too large: {} bytes", file_size);
			SDCard::close_file();
			return None;
		}

		// Read the encrypted mnemonic
		let mut buffer = vec![0u8; file_size];
		if !SDCard::read_bytes(&mut buffer) {
			log::error!("Failed to read mnemonic file");
			SDCard::close_file();
			return None;
		}

		SDCard::close_file();

		// Convert the buffer to a string
		let encrypted_mnemonic = match String::from_utf8(buffer) {
			Ok(s) => s,
			Err(e) => {
				log::error!("Failed to convert buffer to string: {}", e);
				return None;
			}
		};

		// Try to decrypt the mnemonic with the PIN
		log::debug!("Attempting to decrypt mnemonic with PIN");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(&encrypted_mnemonic) {
			Ok(data) => data,
			Err(e) => {
				log::error!("Failed to decode encrypted seed: {}", e);
				return None;
			}
		};

		// Derive a key from the PIN using SHA-256
		let mut hasher = Sha256::new();
		hasher.update(pin.as_bytes());
		let key = hasher.finalize();

		// XOR the data with the key to decrypt it
		let mut decrypted_data = Vec::with_capacity(encrypted_data.len());
		for (i, &byte) in encrypted_data.iter().enumerate() {
			decrypted_data.push(byte ^ key[i % key.len()]);
		}

		// Try to convert the decrypted data to a string
		match String::from_utf8(decrypted_data) {
			Ok(mnemonic) => {
				// Validate that it's a proper mnemonic
				if mnemonic.split_whitespace().count() >= 12 {
					Some(mnemonic)
				} else {
					log::error!("Decrypted string is not a valid mnemonic");
					None
				}
			}
			Err(e) => {
				log::error!(
					"Failed to convert decrypted data to string: {}",
					e
				);
				None
			}
		}
	}

	/// Run the PIN login screen
	pub fn run(&mut self) -> Option<String> {
		log::info!("Starting PIN login screen");

		// Create a new PIN pad component and draw the UI
		let mut pin_pad = PinPad::new(&self.lcd, &self.touch, "Enter PIN");

		// Draw the PIN pad UI first
		pin_pad.draw_ui();

		// Track if we're showing an error message
		let mut showing_error = false;

		// Main loop
		loop {
			// Check for touch events
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// If we were showing an error, clear it when the user touches the screen
					if showing_error {
						log::debug!("Clearing error message");
						self.clear_error_message();
						showing_error = false;
					}

					// Check if a PIN pad button was pressed
					let result = pin_pad.handle_touch(touch_x, touch_y);

					// Process the result
					if let Some(entered_pin) = result {
						log::debug!("PIN entered, validating");

						// Try to validate the PIN
						if self.validate_pin(&entered_pin) {
							log::info!("PIN validation successful");
							log::info!("Transitioning to home screen");

							// PIN is valid, show the home screen
							self.show_home_screen(&entered_pin);

							// Don't return, just enter an infinite loop to keep the home screen active
							loop {
								// Sleep to avoid consuming CPU
								std::thread::sleep(
									std::time::Duration::from_millis(100),
								);
							}
						} else {
							log::info!("PIN validation failed");

							pin_pad = PinPad::new(
								&self.lcd,
								&self.touch,
								"Enter PIN",
							);

							// Draw the PIN pad UI without clearing the screen
							pin_pad.draw_ui_without_clear();

							// PIN is invalid, show an error message
							self.show_error_message();
							showing_error = true;
						}
					}
				}
			}
		}
	}

	/// Validate the PIN by trying to decrypt the mnemonic
	fn validate_pin(&self, pin: &str) -> bool {
		// Read the encrypted mnemonic from the SD card
		if !SDCard::file_exists("/.mnemonic") {
			log::error!("Mnemonic file not found");
			return false;
		}

		// Open the file
		if !SDCard::open_file("/.mnemonic") {
			log::error!("Failed to open mnemonic file");
			return false;
		}

		// Get the file size
		let file_size = SDCard::get_file_size() as usize;

		// Check if file size is reasonable
		// A mnemonic file should be very small, typically less than 1KB
		const MAX_MNEMONIC_FILE_SIZE: usize = 1024; // 1KB should be more than enough

		if file_size == 0 {
			log::error!("nemonic file is empty");
			SDCard::close_file();
			return false;
		} else if file_size > MAX_MNEMONIC_FILE_SIZE {
			log::error!(
				"Mnemonic file is too large: {} bytes (max: {} bytes)",
				file_size,
				MAX_MNEMONIC_FILE_SIZE
			);
			SDCard::close_file();
			return false;
		}

		// Read the encrypted mnemonic
		let mut buffer = vec![0u8; file_size];
		if !SDCard::read_bytes(&mut buffer) {
			log::error!("Failed to read mnemonic file");
			SDCard::close_file();

			return false;
		}

		SDCard::close_file();

		// Convert the buffer to a string
		let encrypted_mnemonic = match String::from_utf8(buffer) {
			Ok(s) => s,
			Err(e) => {
				log::error!("Failed to convert buffer to string: {}", e);

				return false;
			}
		};

		// Try to decrypt the mnemonic with the PIN
		log::debug!("Attempting to decrypt mnemonic with PIN");

		// Decode the hex-encoded encrypted seed
		let encrypted_data = match hex::decode(&encrypted_mnemonic) {
			Ok(data) => {
				log::info!(
					"Successfully decoded encrypted hex data, length: {}",
					data.len()
				);
				data
			}
			Err(e) => {
				log::error!("Failed to decode encrypted seed: {}", e);
				return false;
			}
		};

		// Derive a key from the PIN using SHA-256
		log::debug!("Deriving key from PIN");

		let mut hasher = Sha256::new();
		hasher.update(pin.as_bytes());
		let key = hasher.finalize();

		// XOR the data with the key to decrypt it
		let mut decrypted_data = Vec::with_capacity(encrypted_data.len());
		for (i, &byte) in encrypted_data.iter().enumerate() {
			decrypted_data.push(byte ^ key[i % key.len()]);
		}

		// Try to convert the decrypted data to a string
		log::debug!("Converting decrypted data to string");
		let decryption_result = String::from_utf8(decrypted_data);

		// Check if decryption was successful
		match decryption_result {
			Ok(mnemonic) => {
				log::debug!("Successfully decrypted to a valid UTF-8 string");

				// Validate that it's a proper mnemonic
				if mnemonic.split_whitespace().count() >= 12 {
					log::debug!("PIN validation successful");
					true
				} else {
					log::error!("Decrypted string is not a valid mnemonic");
					false
				}
			}
			Err(e) => {
				log::error!("PIN validation failed: {}", e);
				false
			}
		}
	}

	/// Show an error message at the bottom of the screen
	fn show_error_message(&self) {
		TFT::draw_transaction(|| {
			// Draw a red rectangle at the bottom of the screen
			self.lcd.fill_rect(0, 600, 480, 80, 0xF800); // Red background, taller for visibility

			// Draw the error message
			self.lcd.set_text_color(0xFFFF); // White text
			self.lcd.set_text_size(3); // Larger text size
			self.lcd.set_cursor(80, 630); // Centered better
			self.lcd.print_text("Invalid PIN. Try again.");
		});
	}

	/// Clear the error message
	fn clear_error_message(&self) {
		TFT::draw_transaction(|| {
			// Clear the error message area
			self.lcd.fill_rect(0, 600, 480, 80, 0x0000); // Black background, matching the new height
		});
	}

	/// Show the home screen with the actual Bitcoin address
	fn show_home_screen(&self, pin: &str) {
		log::info!("Initializing Bitcoin wallet and generating address");

		// Show a loading screen while we generate the Bitcoin address
		let loading_screen =
			LoadingScreen::new(self.lcd, "Deriving Bitcoin Address...");
		loading_screen.display();

		// Get the decrypted mnemonic
		let mnemonic = match self.get_decrypted_mnemonic(pin) {
			Some(m) => m,
			None => {
				log::error!("Failed to get decrypted mnemonic");
				return;
			}
		};

		// Create a wallet from the mnemonic
		log::debug!("Creating wallet from mnemonic");
		log::debug!("Deriving Bitcoin address");

		let mut wallet = BitcoinWallet::from_mnemonic(&mnemonic);
		// Get the first receiving address
		let bitcoin_address = match wallet.get_new_address() {
			Ok(address) => address.to_string(),
			Err(e) => {
				log::error!("Failed to get Bitcoin address: {}", e);
				return;
			}
		};

		log::info!("Successfully derived Bitcoin address: {}", bitcoin_address);

		let mut home_screen =
			HomeScreen::new(self.lcd, self.touch, bitcoin_address);

		home_screen.display();
	}
}
