use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::utils::colors::{BLACK, WHITE};

// Constants for the PIN pad
const BUTTON_RADIUS: u16 = 45; // Increased from 30
const BUTTON_SPACING_X: u16 = 120; // Increased from 100
const BUTTON_SPACING_Y: u16 = 120; // Increased from 100
const BUTTON_START_X: u16 = 120; // Adjusted from 140
const BUTTON_START_Y: u16 = 200;
const PIN_DISPLAY_Y: u16 = 100;
const PIN_DOT_RADIUS: u16 = 10;
const PIN_DOT_SPACING: u16 = 30;

// Colors
const COLOR_BACKGROUND: u16 = BLACK;
const COLOR_TEXT: u16 = WHITE;
const COLOR_BUTTON: u16 = 0x4A49; // Dark gray
const COLOR_BUTTON_PRESSED: u16 = 0x7BEF; // Light gray
const COLOR_PIN_DOT: u16 = WHITE;
const COLOR_PIN_DOT_EMPTY: u16 = 0x4A49; // Dark gray

// Button labels
const BUTTON_LABELS: [&str; 12] = [
	"1", "2", "3", "4", "5", "6", "7", "8", "9", "Del", "0", "Ok",
];

// Button functions
// 0-8: digits 1-9
// 9: Del button
// 10: digit 0
// 11: Ok button

// Maximum PIN length
const MAX_PIN_LENGTH: usize = 8;

/// PIN Pad Component
pub struct PinPad<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
	pin: String,
	title: String,
	button_pressed: Option<u8>,
}

impl<'a> PinPad<'a> {
	/// Create a new PIN pad
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
		title: &str,
	) -> Self {
		Self {
			lcd,
			touch,
			pin: String::new(),
			button_pressed: None,
			title: title.to_string(),
		}
	}

	/// Check if a button was pressed
	pub fn check_button_press(&self, touch_x: i32, touch_y: i32) -> Option<u8> {
		// Check if any button is pressed
		let num_buttons = 12; // Only 12 buttons (0-9, delete, enter)
		for digit in 0..num_buttons {
			let (button_x, button_y) = self.get_button_position(digit);
			if self.touch.is_button_pressed(
				button_x as i32,
				button_y as i32,
				(BUTTON_RADIUS * 2) as i32,
				(BUTTON_RADIUS * 2) as i32,
				touch_x,
				touch_y,
			) {
				return Some(digit);
			}
		}

		None
	}

	/// Handle a touch event
	pub fn handle_touch(
		&mut self,
		touch_x: i32,
		touch_y: i32,
	) -> Option<String> {
		// Check if a button was pressed
		let button_index = self.check_button_press(touch_x, touch_y);

		if let Some(index) = button_index {
			// Highlight the button
			self.draw_button(index, true);

			// Wait a bit for visual feedback
			unsafe { crate::delay_ms(100) };

			// Restore the button
			self.draw_button(index, false);

			// Process the button press
			match index {
				0..=8 => {
					// Number buttons 1-9 - add to PIN if not at max length
					if self.pin.len() < MAX_PIN_LENGTH {
						// Add the digit (1-9) to the PIN
						self.pin.push_str(&(index + 1).to_string());
						self.draw_pin();
					}
				}
				9 => {
					// Delete button - remove the last character from the PIN
					if !self.pin.is_empty() {
						self.pin.pop();
						self.draw_pin();
					}
				}
				10 => {
					// Number button 0 - add to PIN if not at max length
					if self.pin.len() < MAX_PIN_LENGTH {
						self.pin.push_str("0");
						self.draw_pin();
					}
				}
				11 => {
					// Enter button - return the PIN if not empty
					if !self.pin.is_empty() {
						return Some(self.pin.clone());
					}
				}
				_ => {}
			}
		}

		None
	}

	/// Run the PIN pad component
	///
	/// Returns the entered PIN when the user presses the Enter button
	/// Returns None if the operation should be cancelled
	pub fn run(&mut self) -> Option<String> {
		// Draw the initial UI
		self.draw_ui();

		// Variables to track UI update state
		let mut button_to_update: Option<u8> = None;
		let mut button_pressed_state = false;
		let mut need_to_update_button = false;

		// Main loop
		loop {
			// Check if we need to update a button
			if need_to_update_button {
				if let Some(digit) = button_to_update {
					self.draw_button(digit, button_pressed_state);
				}
				need_to_update_button = false;
			}

			// Check for touch events
			if self.touch.has_signal() {
				// Check if touch is pressed or released
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;
				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Touch pressed, check if a button is pressed
					if self.button_pressed.is_none() {
						if let Some((touch_x, touch_y)) = self.touch.get_touch()
						{
							// Check if any button is pressed
							let num_buttons = 12; // Only 12 buttons (0-9, delete, enter)
							for digit in 0..num_buttons {
								let (button_x, button_y) =
									self.get_button_position(digit);
								if self.touch.is_button_pressed(
									button_x as i32,
									button_y as i32,
									(BUTTON_RADIUS * 2) as i32,
									(BUTTON_RADIUS * 2) as i32,
									touch_x,
									touch_y,
								) {
									// Button pressed, update the UI
									button_to_update = Some(digit);
									button_pressed_state = true;
									need_to_update_button = true;
									self.button_pressed = Some(digit);
									break;
								}
							}
						}
					}
				} else {
					// Touch released, check if a button was pressed
					if let Some(digit) = self.button_pressed {
						// Button released, update the UI
						button_to_update = Some(digit);
						button_pressed_state = false;
						need_to_update_button = true;

						// Process the button press
						match digit {
							0..=9 => {
								// Number button - add to PIN if not at max length
								if self.pin.len() < MAX_PIN_LENGTH {
									self.pin.push_str(&digit.to_string());
									self.draw_pin();
								}
							}
							10 => {
								// Clear button - clear the PIN
								self.pin.clear();
								self.draw_pin();
							}
							11 => {
								// Enter button - return the PIN if not empty
								if !self.pin.is_empty() {
									return Some(self.pin.clone());
								}
							}
							_ => {}
						}

						// Reset the button pressed state
						self.button_pressed = None;
					}
				}
			}
		}
	}

	/// Draw the UI (clears the screen first)
	pub fn draw_ui(&mut self) {
		// Use LCD transaction to ensure proper synchronization
		TFT::draw_transaction(|| {
			// Clear the screen
			self.lcd.fill_screen(COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(COLOR_TEXT);
			self.lcd.set_text_size(2);
			self.lcd.set_cursor((480 - self.title.len() as u16 * 12) / 2, 50);
			self.lcd.print_text(&self.title);

			// Draw the PIN display
			self.draw_pin();

			// Draw the buttons
			for digit in 0..12 {
				self.draw_button(digit, false);
			}
		});
	}

	/// Draw the UI without clearing the screen
	pub fn draw_ui_without_clear(&mut self) {
		// Use LCD transaction to ensure proper synchronization
		TFT::draw_transaction(|| {
			// Clear only the PIN pad area (not the entire screen)
			self.lcd.fill_rect(0, 0, 480, 600, COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(COLOR_TEXT);
			self.lcd.set_text_size(2);
			self.lcd.set_cursor((480 - self.title.len() as u16 * 12) / 2, 50);
			self.lcd.print_text(&self.title);

			// Draw the PIN display
			self.draw_pin();

			// Draw the buttons
			for digit in 0..12 {
				self.draw_button(digit, false);
			}
		});
	}

	/// Draw the PIN display
	pub fn draw_pin(&mut self) {
		// Draw without a transaction (the caller should handle transactions)
		// Clear the PIN display area
		self.lcd.fill_rect(
			0,
			(PIN_DISPLAY_Y - PIN_DOT_RADIUS) as i16,
			480,
			(PIN_DOT_RADIUS * 2) as i16,
			COLOR_BACKGROUND,
		);

		// Calculate the starting position for the PIN dots
		let total_width = MAX_PIN_LENGTH as u16 * PIN_DOT_SPACING;
		let start_x = (480 - total_width) / 2 + PIN_DOT_SPACING / 2;

		// Draw the PIN dots
		for i in 0..MAX_PIN_LENGTH {
			let x = start_x + i as u16 * PIN_DOT_SPACING;
			let y = PIN_DISPLAY_Y;
			let color = if i < self.pin.len() {
				COLOR_PIN_DOT
			} else {
				COLOR_PIN_DOT_EMPTY
			};
			self.lcd.fill_circle(
				x as i16,
				y as i16,
				PIN_DOT_RADIUS as i16,
				color,
			);
		}
	}

	/// Draw a button
	pub fn draw_button(&mut self, digit: u8, pressed: bool) {
		let (x, y) = self.get_button_position(digit);
		let color = if pressed {
			COLOR_BUTTON_PRESSED
		} else {
			COLOR_BUTTON
		};

		// Draw the button without a transaction (the caller should handle transactions)
		// Draw the button
		self.lcd.fill_circle(x as i16, y as i16, BUTTON_RADIUS as i16, color);

		// Draw the button label
		self.lcd.set_text_color(COLOR_TEXT);
		self.lcd.set_text_size(3); // Increased from 2

		// Adjust text position based on label length
		let label = BUTTON_LABELS[digit as usize];
		let text_width = label.len() as u16 * 9; // Approximate width per character (increased for larger text)
		let text_x = x.saturating_sub(text_width / 2);
		let text_y = y - 12; // Adjusted for larger text

		self.lcd.set_cursor(text_x, text_y);
		self.lcd.print_text(label);
	}

	/// Get the position of a button
	fn get_button_position(&self, digit: u8) -> (u16, u16) {
		match digit {
			0 => (BUTTON_START_X, BUTTON_START_Y),
			1 => (BUTTON_START_X + BUTTON_SPACING_X, BUTTON_START_Y),
			2 => (BUTTON_START_X + BUTTON_SPACING_X * 2, BUTTON_START_Y),
			3 => (BUTTON_START_X, BUTTON_START_Y + BUTTON_SPACING_Y),
			4 => (
				BUTTON_START_X + BUTTON_SPACING_X,
				BUTTON_START_Y + BUTTON_SPACING_Y,
			),
			5 => (
				BUTTON_START_X + BUTTON_SPACING_X * 2,
				BUTTON_START_Y + BUTTON_SPACING_Y,
			),
			6 => (BUTTON_START_X, BUTTON_START_Y + BUTTON_SPACING_Y * 2),
			7 => (
				BUTTON_START_X + BUTTON_SPACING_X,
				BUTTON_START_Y + BUTTON_SPACING_Y * 2,
			),
			8 => (
				BUTTON_START_X + BUTTON_SPACING_X * 2,
				BUTTON_START_Y + BUTTON_SPACING_Y * 2,
			),
			9 => (BUTTON_START_X, BUTTON_START_Y + BUTTON_SPACING_Y * 3),
			10 => (
				BUTTON_START_X + BUTTON_SPACING_X,
				BUTTON_START_Y + BUTTON_SPACING_Y * 3,
			),
			11 => (
				BUTTON_START_X + BUTTON_SPACING_X * 2,
				BUTTON_START_Y + BUTTON_SPACING_Y * 3,
			),
			_ => (0, 0),
		}
	}
}
