//! PIN Login Screen
//!
//! This module provides a PIN login screen for the Bitcoin Hardware Wallet.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::ui::components::pin_pad::PinPad;

/// PIN Login Screen
pub struct PinLoginScreen {}

impl PinLoginScreen {
	/// Create a new PIN login screen
	pub fn new() -> Self {
		Self {}
	}

	/// Run the PIN login screen
	pub fn run(&mut self) -> Option<String> {
		// Get locks for LCD and touch screen
		let lcd_guard = crate::LCD.lock().unwrap();
		let touch_guard = crate::TOUCH.lock().unwrap();

		// Create a new PIN pad component
		let mut pin_pad = PinPad::new(&lcd_guard, &touch_guard, "Enter PIN");

		// Draw the PIN pad UI
		pin_pad.draw_ui();

		// No need for state variables as we're using the PinPad component's state

		// Main loop
		loop {
			// Check for touch events
			if touch_guard.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if touch_guard.touched(&mut touch_x, &mut touch_y) {
					// Check if the cancel button was pressed
					if self.is_cancel_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.highlight_cancel_button(&lcd_guard);

						// Wait a bit for visual feedback
						unsafe { crate::delay_ms(200) };

						// Return cancelled
						return None;
					}

					// Check if a PIN pad button was pressed
					let result = pin_pad.handle_touch(touch_x, touch_y);

					// Process the result
					match result {
						Some(entered_pin) => return Some(entered_pin), // PIN was entered
						None => {} // No action or PIN not complete yet
					}
				}
			}
		}
	}

	/// Draws a rectangular cancel button at the bottom of the screen
	fn draw_cancel_button(&self, lcd: &MutexGuard<TFT>) {
		TFT::draw_transaction(|| {
			// Draw a rectangular cancel button at the bottom of the screen
			let button_width = 200;
			let button_height = 60;
			let button_x = (480 - button_width) / 2;
			let button_y = 700; // At the bottom of the screen

			lcd.fill_rect(
				button_x as i16,
				button_y as i16,
				button_width as i16,
				button_height as i16,
				0x18E3, // Dark blue
			);

			// Draw the button text
			lcd.set_text_color(0xFFFF); // White
			lcd.set_text_size(2);
			lcd.set_cursor((button_x + 60) as u16, (button_y + 20) as u16);
			lcd.print_text("Cancel");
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
	fn highlight_cancel_button(&self, lcd: &MutexGuard<TFT>) {
		TFT::draw_transaction(|| {
			// Draw a highlighted cancel button
			let button_width = 200;
			let button_height = 60;
			let button_x = (480 - button_width) / 2;
			let button_y = 700; // At the bottom of the screen

			lcd.fill_rect(
				button_x as i16,
				button_y as i16,
				button_width as i16,
				button_height as i16,
				0x3186, // Light blue
			);

			// Draw the button text
			lcd.set_text_color(0xFFFF); // White
			lcd.set_text_size(2);
			lcd.set_cursor((button_x + 60) as u16, (button_y + 20) as u16);
			lcd.print_text("Cancel");
		});
	}
}
