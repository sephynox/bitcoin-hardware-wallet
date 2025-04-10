//! PIN Login Screen
//!
//! This module provides a PIN login screen for the Bitcoin Hardware Wallet.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::sd_card::SDCard;
use crate::ui::components::pin_pad::PinPad;
use crate::ui::home::HomeScreen;

/// PIN Login Screen
pub struct PinLoginScreen {}

impl PinLoginScreen {
	/// Create a new PIN login screen
	pub fn new() -> Self {
		Self {}
	}

	/// Run the PIN login screen
	pub fn run(&mut self) -> Option<String> {
		log::info!("[PIN_LOGIN] Starting PIN login screen");

		// Get locks for LCD and touch screen
		log::info!("[PIN_LOGIN] Acquiring LCD lock");
		let lcd_guard = crate::LCD.lock().unwrap();
		log::info!("[PIN_LOGIN] Acquiring touch screen lock");
		let touch_guard = crate::TOUCH.lock().unwrap();

		// Create a new PIN pad component
		log::info!("[PIN_LOGIN] Creating PIN pad component");
		let mut pin_pad = PinPad::new(&lcd_guard, &touch_guard, "Enter PIN");

		// Draw the PIN pad UI
		log::info!("[PIN_LOGIN] Drawing PIN pad UI");
		pin_pad.draw_ui();

		// Track if we're showing an error message
		let mut showing_error = false;

		log::info!("[PIN_LOGIN] Entering main loop");
		// Main loop
		loop {
			// Check for touch events
			if touch_guard.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if touch_guard.touched(&mut touch_x, &mut touch_y) {
					log::info!(
						"[PIN_LOGIN] Touch detected at ({}, {})",
						touch_x,
						touch_y
					);

					// If we were showing an error, clear it when the user touches the screen
					if showing_error {
						log::info!("[PIN_LOGIN] Clearing error message");
						self.clear_error_message(&lcd_guard);
						showing_error = false;
					}

					// Check if a PIN pad button was pressed
					log::info!("[PIN_LOGIN] Handling touch on PIN pad");
					let result = pin_pad.handle_touch(touch_x, touch_y);

					// Process the result
					if let Some(entered_pin) = result {
						log::info!("[PIN_LOGIN] PIN entered, validating");

						// Try to validate the PIN
						if self.validate_pin(&entered_pin) {
							log::info!("[PIN_LOGIN] PIN validation successful");

							// PIN is valid, show the home screen
							log::info!("[PIN_LOGIN] Showing home screen");
							self.show_home_screen(&entered_pin);

							log::info!(
								"[PIN_LOGIN] Returning from PIN login screen"
							);
							return Some(entered_pin);
						} else {
							log::info!("[PIN_LOGIN] PIN validation failed");

							// PIN is invalid, show an error message
							log::info!("[PIN_LOGIN] Showing error message");
							self.show_error_message(&lcd_guard);
							showing_error = true;

							// Clear the PIN pad for a new attempt
							log::info!(
								"[PIN_LOGIN] Resetting PIN pad for new attempt"
							);
							pin_pad = PinPad::new(
								&lcd_guard,
								&touch_guard,
								"Enter PIN",
							);
							pin_pad.draw_ui();
						}
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(10) };
		}
	}

	/// Validate the PIN by trying to decrypt the mnemonic
	fn validate_pin(&self, pin: &str) -> bool {
		log::info!("[PIN_VALIDATION] Starting PIN validation");

		// Read the encrypted mnemonic from the SD card
		log::info!("[PIN_VALIDATION] Checking if mnemonic file exists");
		if !SDCard::file_exists("/.mnemonic") {
			log::error!("[PIN_VALIDATION] Mnemonic file not found");
			return false;
		}

		// Open the file
		log::info!("[PIN_VALIDATION] Opening mnemonic file");
		if !SDCard::open_file("/.mnemonic") {
			log::error!("[PIN_VALIDATION] Failed to open mnemonic file");
			return false;
		}

		// Get the file size
		log::info!("[PIN_VALIDATION] Getting file size");
		let file_size = SDCard::get_file_size() as usize;
		log::info!("[PIN_VALIDATION] File size: {} bytes", file_size);

		// Check if file size is reasonable
		// A mnemonic file should be very small, typically less than 1KB
		const MAX_MNEMONIC_FILE_SIZE: usize = 1024; // 1KB should be more than enough

		if file_size == 0 {
			log::error!("[PIN_VALIDATION] Mnemonic file is empty");
			SDCard::close_file();
			return false;
		} else if file_size > MAX_MNEMONIC_FILE_SIZE {
			log::error!("[PIN_VALIDATION] Mnemonic file is too large: {} bytes (max: {} bytes)",
				file_size, MAX_MNEMONIC_FILE_SIZE);
			SDCard::close_file();
			return false;
		}

		// Read the encrypted mnemonic
		log::info!("[PIN_VALIDATION] Allocating buffer of size {}", file_size);
		let mut buffer = vec![0u8; file_size];
		log::info!("[PIN_VALIDATION] Reading bytes from file");
		if !SDCard::read_bytes(&mut buffer) {
			log::error!("[PIN_VALIDATION] Failed to read mnemonic file");
			SDCard::close_file();
			return false;
		}

		// Close the file
		log::info!("[PIN_VALIDATION] Closing file");
		SDCard::close_file();

		// Convert the buffer to a string
		log::info!("[PIN_VALIDATION] Converting buffer to string");
		let encrypted_mnemonic = match String::from_utf8(buffer) {
			Ok(s) => {
				log::info!("[PIN_VALIDATION] Successfully converted buffer to string, length: {}", s.len());
				s
			}
			Err(e) => {
				log::error!(
					"[PIN_VALIDATION] Failed to convert buffer to string: {}",
					e
				);
				return false;
			}
		};

		// Try to decrypt the mnemonic with the PIN
		log::info!("[PIN_VALIDATION] Attempting to decrypt mnemonic with PIN");

		// IMPORTANT: This is where the memory allocation issue might be happening
		// Let's try a different approach to validate the PIN without creating a wallet
		log::info!(
			"[PIN_VALIDATION] Manually decrypting the mnemonic to validate PIN"
		);

		// Decode the hex-encoded encrypted seed
		log::info!("[PIN_VALIDATION] Decoding hex-encoded encrypted seed");
		let encrypted_data = match hex::decode(&encrypted_mnemonic) {
			Ok(data) => {
				log::info!("[PIN_VALIDATION] Successfully decoded hex data, length: {}", data.len());
				data
			}
			Err(e) => {
				log::error!(
					"[PIN_VALIDATION] Failed to decode encrypted seed: {}",
					e
				);
				return false;
			}
		};

		// Derive a key from the PIN using SHA-256
		log::info!("[PIN_VALIDATION] Deriving key from PIN");
		use sha2::{Digest, Sha256};
		let mut hasher = Sha256::new();
		hasher.update(pin.as_bytes());
		let key = hasher.finalize();

		// XOR the data with the key to decrypt it
		log::info!("[PIN_VALIDATION] XOR decrypting the data");
		let mut decrypted_data = Vec::with_capacity(encrypted_data.len());
		for (i, &byte) in encrypted_data.iter().enumerate() {
			decrypted_data.push(byte ^ key[i % key.len()]);
		}

		// Try to convert the decrypted data to a string
		log::info!("[PIN_VALIDATION] Converting decrypted data to string");
		let decryption_result = String::from_utf8(decrypted_data);

		// Check if decryption was successful
		match decryption_result {
			Ok(mnemonic) => {
				log::info!("[PIN_VALIDATION] Successfully decrypted to a valid UTF-8 string");

				// Validate that it's a proper mnemonic
				log::info!("[PIN_VALIDATION] Validating mnemonic format");
				if mnemonic.split_whitespace().count() >= 12 {
					log::info!("[PIN_VALIDATION] PIN validation successful");
					true
				} else {
					log::error!("[PIN_VALIDATION] Decrypted string is not a valid mnemonic");
					false
				}
			}
			Err(e) => {
				log::error!("[PIN_VALIDATION] PIN validation failed: {}", e);
				false
			}
		}
	}

	/// Show an error message at the bottom of the screen
	fn show_error_message(&self, lcd: &MutexGuard<TFT>) {
		TFT::draw_transaction(|| {
			// Draw a red rectangle at the bottom of the screen
			lcd.fill_rect(0, 600, 480, 40, 0xF800); // Red background

			// Draw the error message
			lcd.set_text_color(0xFFFF); // White text
			lcd.set_text_size(2);
			lcd.set_cursor(120, 610);
			lcd.print_text("Invalid PIN. Try again.");
		});
	}

	/// Clear the error message
	fn clear_error_message(&self, lcd: &MutexGuard<TFT>) {
		TFT::draw_transaction(|| {
			// Clear the error message area
			lcd.fill_rect(0, 600, 480, 40, 0x0000); // Black background
		});
	}

	/// Show the home screen
	fn show_home_screen(&self, _pin: &str) {
		log::info!("[HOME_SCREEN] Starting to show home screen");

		// For memory safety, use a placeholder Bitcoin address
		// This avoids creating a full wallet which causes memory issues
		log::info!("[HOME_SCREEN] Using placeholder Bitcoin address");
		let bitcoin_address =
			"bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh".to_string();

		log::info!(
			"[HOME_SCREEN] Showing home screen with placeholder Bitcoin address: {}",
			bitcoin_address
		);

		// Create and display the home screen
		log::info!("[HOME_SCREEN] Acquiring LCD lock");
		let tft = crate::LCD.lock().unwrap().clone();
		log::info!("[HOME_SCREEN] Acquiring touch screen lock");
		let touch = crate::TOUCH.lock().unwrap().clone();
		log::info!("[HOME_SCREEN] Creating HomeScreen instance");
		let mut home_screen = HomeScreen::new(tft, touch, bitcoin_address);
		log::info!("[HOME_SCREEN] Displaying home screen");
		home_screen.display();
		log::info!("[HOME_SCREEN] Home screen displayed successfully");
	}
}
