//! Setup Wizard Screen
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;

/// Button dimensions and positions
const BUTTON_WIDTH: i16 = 240;
const BUTTON_HEIGHT: i16 = 60;
const BUTTON_SPACING: i16 = 30;
const BUTTON_START_X: i16 = 120; // Centered for 480px width display
const BUTTON_START_Y: i16 = 300;

/// Title position
const TITLE_X: i16 = 80;
const TITLE_Y: i16 = 150;

/// Colors
const COLOR_BACKGROUND: u16 = 0x0000; // Black
const COLOR_BUTTON: u16 = 0x18E3; // Dark blue
const COLOR_BUTTON_PRESSED: u16 = 0x3186; // Light blue
const COLOR_BUTTON_TEXT: u16 = 0xFFFF; // White
const COLOR_TITLE: u16 = 0xFFFF; // White

/// Result of the setup wizard
#[derive(Debug, Clone, Copy)]
pub enum SetupResult {
	Words24,
	Words12,
	Cancelled,
}

/// Setup Wizard Screen
pub struct SetupWizardScreen {
	lcd: TFT,
	touch: TouchScreen,
}

impl SetupWizardScreen {
	/// Creates a new setup wizard screen
	pub fn new() -> Self {
		Self {
			lcd: TFT::new(),
			touch: TouchScreen::new(),
		}
	}

	/// Runs the setup wizard and returns the result
	pub fn run(&mut self) -> SetupResult {
		// Initialize the screen
		self.init_screen();

		// Main loop
		loop {
			// Check for touch events
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Check if 24-word button was pressed
					if self.is_button_pressed(0, touch_x, touch_y) {
						// Highlight the button
						self.draw_button(0, true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_button(0, false);

						return SetupResult::Words24;
					}

					// Check if 12-word button was pressed
					if self.is_button_pressed(1, touch_x, touch_y) {
						// Highlight the button
						self.draw_button(1, true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_button(1, false);

						return SetupResult::Words12;
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(20) };
		}
	}

	/// Initialize the screen
	fn init_screen(&mut self) {
		// Clear the screen
		TFT::draw_transaction(|| {
			self.lcd.fill_screen(COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(COLOR_TITLE);
			self.lcd.set_text_size(3);
			self.lcd.set_cursor(TITLE_X as u16, TITLE_Y as u16);
			self.lcd.print_text("Create New Wallet");

			// Draw the buttons
			self.draw_button(0, false); // 24-word button
			self.draw_button(1, false); // 12-word button
		});
	}

	/// Draw a button
	fn draw_button(&mut self, button_index: u8, pressed: bool) {
		let button_y = BUTTON_START_Y
			+ (button_index as i16) * (BUTTON_HEIGHT + BUTTON_SPACING);
		let button_color = if pressed {
			COLOR_BUTTON_PRESSED
		} else {
			COLOR_BUTTON
		};

		// Draw the button background (using fill_rect since fill_rounded_rect is not available)
		self.lcd.fill_rect(
			BUTTON_START_X,
			button_y,
			BUTTON_WIDTH,
			BUTTON_HEIGHT,
			button_color,
		);

		// Draw a border around the button
		self.lcd.draw_rect(
			BUTTON_START_X,
			button_y,
			BUTTON_WIDTH,
			BUTTON_HEIGHT,
			COLOR_BUTTON_TEXT,
		);

		// Draw the button text
		self.lcd.set_text_color(COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);

		let text = match button_index {
			0 => "24-Words",
			1 => "12-Words",
			_ => "",
		};

		// Center the text in the button
		let text_width = text.len() as i16 * 12; // Approximate width of text
		let text_x = BUTTON_START_X + (BUTTON_WIDTH - text_width) / 2;
		let text_y = button_y + (BUTTON_HEIGHT - 16) / 2; // 16 is approximate height of text

		self.lcd.set_cursor(text_x as u16, text_y as u16);
		self.lcd.print_text(text);
	}

	/// Check if a button is pressed
	fn is_button_pressed(
		&self,
		button_index: u8,
		touch_x: i32,
		touch_y: i32,
	) -> bool {
		let button_y = BUTTON_START_Y
			+ (button_index as i16) * (BUTTON_HEIGHT + BUTTON_SPACING);

		self.touch.is_button_pressed(
			BUTTON_START_X as i32,
			button_y as i32,
			BUTTON_WIDTH as i32,
			BUTTON_HEIGHT as i32,
			touch_x,
			touch_y,
		)
	}
}
