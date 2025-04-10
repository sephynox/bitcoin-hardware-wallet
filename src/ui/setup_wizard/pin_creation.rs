//! PIN Creation Screen
//!
//! This screen allows the user to create a PIN for their wallet.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::ui::components::pin_pad::PinPad;

use super::constants;
use super::seed_phrase_display::SetupResult;

/// PIN Creation Screen
pub struct PinCreationScreen<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
	mnemonic: String,
}

impl<'a> PinCreationScreen<'a> {
	/// Creates a new PIN creation screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
		mnemonic: String,
	) -> Self {
		Self {
			lcd,
			touch,
			mnemonic,
		}
	}

	/// Runs the PIN creation screen
	pub fn run(&self) -> SetupResult {
		// First, prompt the user to create a PIN
		let pin_result = self.create_pin();

		// If the user cancelled, return cancelled
		if pin_result.is_none() {
			return SetupResult::Cancelled;
		}

		// Get the PIN from the result
		let pin = pin_result.unwrap();

		// Now, prompt the user to confirm the PIN
		let confirm_result = self.confirm_pin(&pin);

		// If the user cancelled, return cancelled
		if confirm_result.is_none() {
			return SetupResult::Cancelled;
		}

		// Get the confirmation PIN
		let confirm_pin = confirm_result.unwrap();

		// Check if the confirmation matches
		if pin == confirm_pin {
			// PINs match, return success with the mnemonic
			// In a real implementation, we would encrypt the mnemonic with the PIN here
			// For now, we'll just return the mnemonic as is
			SetupResult::PinCreated(self.mnemonic.clone(), pin)
		} else {
			// PINs don't match, show an error message and try again
			self.show_error_message("PINs don't match. Please try again.");
			self.run() // Recursively call run() to try again
		}
	}

	/// Prompts the user to create a PIN
	fn create_pin(&self) -> Option<String> {
		// Create a new PIN pad component
		let mut pin_pad = PinPad::new(self.lcd, self.touch, "Create a PIN");

		// Draw the PIN pad UI first
		pin_pad.draw_ui();

		// Draw a rectangular cancel button at the bottom of the screen
		self.draw_cancel_button();

		// Main loop
		loop {
			// Check for touch events first
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Check if the cancel button was pressed
					if self.is_cancel_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.highlight_cancel_button();

						// Wait a bit for visual feedback
						unsafe { crate::delay_ms(200) };

						// Return cancelled
						return None;
					}

					// Check if a PIN pad button was pressed
					if let Some(pin) = pin_pad.handle_touch(touch_x, touch_y) {
						return Some(pin);
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(10) };
		}
	}

	/// Prompts the user to confirm their PIN
	fn confirm_pin(&self, _original_pin: &str) -> Option<String> {
		// Create a new PIN pad component
		let mut pin_pad = PinPad::new(self.lcd, self.touch, "Confirm your PIN");

		// Draw the PIN pad UI first
		pin_pad.draw_ui();

		// Draw a rectangular cancel button at the bottom of the screen
		self.draw_cancel_button();

		// Main loop
		loop {
			// Check for touch events first
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Check if the cancel button was pressed
					if self.is_cancel_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.highlight_cancel_button();

						// Wait a bit for visual feedback
						unsafe { crate::delay_ms(200) };

						// Return cancelled
						return None;
					}

					// Check if a PIN pad button was pressed
					if let Some(pin) = pin_pad.handle_touch(touch_x, touch_y) {
						return Some(pin);
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(10) };
		}
	}

	/// Draws a rectangular cancel button at the bottom of the screen
	fn draw_cancel_button(&self) {
		TFT::draw_transaction(|| {
			// Draw a rectangular cancel button at the bottom of the screen
			let button_width = 200;
			let button_height = 60;
			let button_x = (480 - button_width) / 2;
			let button_y = 700; // At the bottom of the screen

			self.lcd.fill_rect(
				button_x as i16,
				button_y as i16,
				button_width as i16,
				button_height as i16,
				constants::COLOR_BUTTON,
			);

			// Draw the button text
			self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
			self.lcd.set_text_size(2);
			self.lcd.set_cursor((button_x + 60) as u16, (button_y + 20) as u16);
			self.lcd.print_text("Cancel");
		});
	}

	/// Checks if the cancel button was pressed
	fn is_cancel_button_pressed(&self, touch_x: i32, touch_y: i32) -> bool {
		let button_width = 200;
		let button_height = 60;
		let button_x = (480 - button_width) / 2;
		let button_y = 700; // At the bottom of the screen

		// Check if the touch coordinates are within the button area
		touch_x >= button_x as i32
			&& touch_x <= (button_x + button_width) as i32
			&& touch_y >= button_y as i32
			&& touch_y <= (button_y + button_height) as i32
	}

	/// Highlights the cancel button
	fn highlight_cancel_button(&self) {
		TFT::draw_transaction(|| {
			// Draw a highlighted cancel button
			let button_width = 200;
			let button_height = 60;
			let button_x = (480 - button_width) / 2;
			let button_y = 700; // At the bottom of the screen

			self.lcd.fill_rect(
				button_x as i16,
				button_y as i16,
				button_width as i16,
				button_height as i16,
				constants::COLOR_BUTTON_PRESSED,
			);

			// Draw the button text
			self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
			self.lcd.set_text_size(2);
			self.lcd.set_cursor((button_x + 60) as u16, (button_y + 20) as u16);
			self.lcd.print_text("Cancel");
		});
	}

	/// Shows an error message
	fn show_error_message(&self, message: &str) {
		TFT::draw_transaction(|| {
			// Clear the screen
			self.lcd.fill_screen(constants::COLOR_BACKGROUND);

			// Draw the error message
			self.lcd.set_text_color(constants::COLOR_TITLE);
			self.lcd.set_text_size(2);

			// Calculate text position to center it
			let message_width = message.len() as i16 * 12; // Approximate width of text
			let message_x = (480 - message_width) / 2;

			self.lcd.set_cursor(message_x as u16, 400);
			self.lcd.print_text(message);

			// Draw a "Continue" button
			let button_width = 200;
			let button_height = 60;
			let button_x = (480 - button_width) / 2;
			let button_y = 500;

			self.lcd.fill_rect(
				button_x as i16,
				button_y as i16,
				button_width as i16,
				button_height as i16,
				constants::COLOR_BUTTON,
			);

			// Draw the button text
			self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
			self.lcd.set_text_size(2);
			self.lcd.set_cursor((button_x + 50) as u16, (button_y + 20) as u16);
			self.lcd.print_text("Continue");
		});

		// Wait for the user to press the Continue button
		loop {
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					let button_width = 200;
					let button_height = 60;
					let button_x = (480 - button_width) / 2;
					let button_y = 500;

					// Check if the Continue button was pressed
					if touch_x >= button_x as i32
						&& touch_x <= (button_x + button_width) as i32
						&& touch_y >= button_y as i32
						&& touch_y <= (button_y + button_height) as i32
					{
						// Highlight the button
						self.lcd.fill_rect(
							button_x as i16,
							button_y as i16,
							button_width as i16,
							button_height as i16,
							constants::COLOR_BUTTON_PRESSED,
						);

						// Draw the button text
						self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
						self.lcd.set_text_size(2);
						self.lcd.set_cursor(
							(button_x + 50) as u16,
							(button_y + 20) as u16,
						);
						self.lcd.print_text("Continue");

						// Wait a bit for visual feedback
						unsafe { crate::delay_ms(200) };

						// Return to break the loop
						return;
					}
				}
			}
		}
	}
}
