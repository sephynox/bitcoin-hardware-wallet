use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::ui::colors::*;
use font_awesome::chars as fa;
use std::fs;

/// Reset screen for the wallet application
pub struct ResetScreen {
	tft: TFT,
	touch: TouchScreen,
}

impl ResetScreen {
	/// Create a new reset screen
	pub fn new(tft: TFT, touch: TouchScreen) -> Self {
		Self { tft, touch }
	}

	/// Display the reset screen and handle user interactions
	/// Returns true if the device was reset, false otherwise
	pub fn display(&mut self) -> bool {
		// Clear the screen
		self.tft.fill_screen(COLOR_BACKGROUND);

		// Draw the title
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Reset Device", 80, 50);

		// Draw the warning message
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(2);
		self.draw_text("Warning: This will erase all data", 40, 120);
		self.draw_text("and reset the device to factory", 40, 150);
		self.draw_text("settings. This action cannot be", 40, 180);
		self.draw_text("undone.", 40, 210);

		// Draw the confirmation question
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(2);
		self.draw_text("Are you sure you want to reset?", 40, 260);

		// Draw the buttons
		self.draw_button_with_icon(
			"Yes, Reset",
			&fa::TRASH.to_string(),
			40,
			320,
			180,
			60,
			0xF800,
		); // Red color for warning
		self.draw_button_with_icon(
			"Cancel",
			&fa::TIMES.to_string(),
			260,
			320,
			180,
			60,
			COLOR_BUTTON,
		);

		// Handle touch events
		loop {
			let mut x = 0;
			let mut y = 0;
			if self.touch.touched(&mut x, &mut y) {
				if self.is_button_pressed(x, y, 40, 320, 180, 60) {
					// Yes, Reset button pressed
					self.reset_device();
					return true;
				} else if self.is_button_pressed(x, y, 260, 320, 180, 60) {
					// Cancel button pressed
					return false;
				}
			}

			// Small delay to prevent CPU hogging
			std::thread::sleep(std::time::Duration::from_millis(50));
		}
	}

	/// Reset the device by deleting setup files
	fn reset_device(&mut self) {
		// Display a "Resetting..." message
		self.tft.fill_screen(COLOR_BACKGROUND);
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Resetting...", 80, 200);

		// Delete the setup_completed file
		if let Err(e) = fs::remove_file("/.setup_completed") {
			log::warn!("Failed to delete .setup_completed file: {}", e);
		} else {
			log::info!("Deleted .setup_completed file");
		}

		// Delete the .mnemonic file
		if let Err(e) = fs::remove_file("/.mnemonic") {
			log::warn!("Failed to delete .mnemonic file: {}", e);
		} else {
			log::info!("Deleted .mnemonic file");
		}

		// Delete any encrypted wallet files
		if let Err(e) = fs::remove_file("encrypted_wallet.dat") {
			log::warn!("Failed to delete encrypted_wallet.dat file: {}", e);
		} else {
			log::info!("Deleted encrypted_wallet.dat file");
		}

		// Display a "Reset Complete" message
		self.tft.fill_screen(COLOR_BACKGROUND);
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Reset Complete", 80, 180);
		self.tft.set_text_size(2);
		self.draw_text("Device will restart...", 80, 240);

		// Wait for a moment to show the message
		std::thread::sleep(std::time::Duration::from_secs(2));
	}

	/// Helper method to draw text on the screen
	fn draw_text(&mut self, text: &str, x: i32, y: i32) {
		self.tft.set_cursor(x as u16, y as u16);
		// Convert the text to a C-compatible string
		let c_text = format!("{}\0", text);
		unsafe {
			crate::drivers::lcd::lcd_print_text(c_text.as_ptr());
		}
	}

	/// Draw a button on the screen
	fn draw_button(
		&mut self,
		text: &str,
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		color: u16,
	) {
		// Draw the button background
		self.tft.fill_rect(x as i16, y as i16, w as i16, h as i16, color);

		// Draw the button border
		self.tft.draw_rect(
			x as i16,
			y as i16,
			w as i16,
			h as i16,
			COLOR_BORDER,
		);

		// Draw the button text
		self.tft.set_text_color(COLOR_BUTTON_TEXT);
		self.tft.set_text_size(2);

		// Calculate text position to center it in the button
		let text_width = text.len() as i32 * 12; // Approximate width based on font size
		let text_x = x + (w - text_width) / 2;
		let text_y = y + (h - 16) / 2; // 16 is approximate height of text with size 2

		self.draw_text(text, text_x, text_y);
	}

	/// Check if a button was pressed based on touch coordinates
	fn is_button_pressed(
		&self,
		touch_x: i32,
		touch_y: i32,
		button_x: i32,
		button_y: i32,
		button_w: i32,
		button_h: i32,
	) -> bool {
		touch_x >= button_x
			&& touch_x <= button_x + button_w
			&& touch_y >= button_y
			&& touch_y <= button_y + button_h
	}

	/// Draw a button with an icon on the screen
	fn draw_button_with_icon(
		&mut self,
		text: &str,
		icon: &str,
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		color: u16,
	) {
		// Draw the button background
		self.tft.fill_rect(x as i16, y as i16, w as i16, h as i16, color);

		// Draw the button border
		self.tft.draw_rect(
			x as i16,
			y as i16,
			w as i16,
			h as i16,
			COLOR_BORDER,
		);

		// Draw the icon
		self.tft.set_text_color(COLOR_BUTTON_TEXT);
		self.tft.set_text_size(3);
		self.draw_text(icon, x + w / 2 - 15, y + h / 4);

		// Draw the button text
		self.tft.set_text_color(COLOR_BUTTON_TEXT);
		self.tft.set_text_size(2);

		// Calculate text position to center it in the button
		let text_width = text.len() as i32 * 12; // Approximate width based on font size
		let text_x = x + (w - text_width) / 2;
		let text_y = y + (h - 16) / 2 + 20; // 16 is approximate height of text with size 2, +20 to position below icon

		self.draw_text(text, text_x, text_y);
	}
}
