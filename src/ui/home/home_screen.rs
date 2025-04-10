use font_awesome::chars as fa;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::ui::colors::*;
use crate::ui::settings::SettingsScreen;

/// Home screen for the wallet application
pub struct HomeScreen {
	tft: TFT,
	touch: TouchScreen,
	bitcoin_address: String,
}

impl HomeScreen {
	/// Create a new home screen
	pub fn new(tft: TFT, touch: TouchScreen, bitcoin_address: String) -> Self {
		Self {
			tft,
			touch,
			bitcoin_address,
		}
	}

	/// Display the home screen and handle user interactions
	pub fn display(&mut self) {
		// Clear the screen
		self.tft.fill_screen(COLOR_BACKGROUND);

		// Draw the title
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Bitcoin Wallet", 80, 50);

		// Draw the Bitcoin address
		self.tft.set_text_size(2);
		self.draw_text("Your Bitcoin Address:", 40, 100);

		// Split the address into two lines if it's too long
		let address = self.bitcoin_address.clone();
		if address.len() > 20 {
			let (first_half, second_half) = address.split_at(address.len() / 2);
			self.draw_text(first_half, 40, 130);
			self.draw_text(second_half, 40, 160);
		} else {
			self.draw_text(&address, 40, 130);
		}

		// Draw a grid of buttons (2 x 2 for now)
		self.draw_button_with_icon("Settings", 40, 220, 200, 100, COLOR_BUTTON);
		self.draw_button_with_fa_icon(
			"Send",
			&fa::PAPER_PLANE.to_string(),
			260,
			220,
			200,
			100,
			COLOR_BUTTON,
		);
		self.draw_button_with_fa_icon(
			"Receive",
			&fa::DOWNLOAD.to_string(),
			40,
			340,
			200,
			100,
			COLOR_BUTTON,
		);
		self.draw_button_with_fa_icon(
			"History",
			&fa::HISTORY.to_string(),
			260,
			340,
			200,
			100,
			COLOR_BUTTON,
		);

		// Handle touch events
		self.handle_touch_events();
	}

	/// Handle touch events for the home screen
	fn handle_touch_events(&mut self) {
		loop {
			let mut x = 0;
			let mut y = 0;
			if self.touch.touched(&mut x, &mut y) {
				// Check which button was pressed
				if self.is_button_pressed(x, y, 40, 220, 200, 100) {
					// Settings button pressed
					self.show_settings();
					break;
				} else if self.is_button_pressed(x, y, 260, 220, 200, 100) {
					// Send button pressed
					self.show_send();
					break;
				} else if self.is_button_pressed(x, y, 40, 340, 200, 100) {
					// Receive button pressed
					self.show_receive();
					break;
				} else if self.is_button_pressed(x, y, 260, 340, 200, 100) {
					// History button pressed
					self.show_history();
					break;
				}
			}

			// Small delay to prevent CPU hogging
			std::thread::sleep(std::time::Duration::from_millis(50));
		}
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

	/// Draw a button with a settings icon
	fn draw_button_with_icon(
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

		// Draw a gear symbol using Font Awesome
		self.tft.set_text_color(COLOR_BUTTON_TEXT);
		self.tft.set_text_size(3);
		self.draw_text(&fa::COG.to_string(), x + w / 2 - 15, y + h / 4);

		// Draw the button text
		self.tft.set_text_color(COLOR_BUTTON_TEXT);
		self.tft.set_text_size(2);

		// Calculate text position to center it in the button
		let text_width = text.len() as i32 * 12; // Approximate width based on font size
		let text_x = x + (w - text_width) / 2;
		let text_y = y + (h - 16) / 2 + 20; // 16 is approximate height of text with size 2, +20 to position below icon

		self.draw_text(text, text_x, text_y);
	}

	/// Draw a button with a Font Awesome icon
	fn draw_button_with_fa_icon(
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

		// Draw the icon using Font Awesome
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

	/// Show the settings screen
	fn show_settings(&mut self) {
		// Create a settings screen
		let mut settings_screen =
			SettingsScreen::new(self.tft.clone(), self.touch.clone());

		// Display the settings screen
		settings_screen.display();

		// Redraw the home screen when returning from settings
		self.display();
	}

	/// Show the send screen
	fn show_send(&mut self) {
		// Clear the screen
		self.tft.fill_screen(COLOR_BACKGROUND);

		// Draw the title
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Send Bitcoin", 80, 50);

		// Draw a back button
		self.draw_button("Back", 40, 400, 120, 60, COLOR_BUTTON);

		// Handle touch events
		loop {
			let mut x = 0;
			let mut y = 0;
			if self.touch.touched(&mut x, &mut y) {
				if self.is_button_pressed(x, y, 40, 400, 120, 60) {
					// Back button pressed
					self.display();
					break;
				}
			}

			// Small delay to prevent CPU hogging
			std::thread::sleep(std::time::Duration::from_millis(50));
		}
	}

	/// Show the receive screen
	fn show_receive(&mut self) {
		// Clear the screen
		self.tft.fill_screen(COLOR_BACKGROUND);

		// Draw the title
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Receive Bitcoin", 80, 50);

		// Draw a back button
		self.draw_button("Back", 40, 400, 120, 60, COLOR_BUTTON);

		// Handle touch events
		loop {
			let mut x = 0;
			let mut y = 0;
			if self.touch.touched(&mut x, &mut y) {
				if self.is_button_pressed(x, y, 40, 400, 120, 60) {
					// Back button pressed
					self.display();
					break;
				}
			}

			// Small delay to prevent CPU hogging
			std::thread::sleep(std::time::Duration::from_millis(50));
		}
	}

	/// Show the history screen
	fn show_history(&mut self) {
		// Clear the screen
		self.tft.fill_screen(COLOR_BACKGROUND);

		// Draw the title
		self.tft.set_text_color(COLOR_TEXT);
		self.tft.set_text_size(3);
		self.draw_text("Transaction History", 40, 50);

		// Draw a back button
		self.draw_button("Back", 40, 400, 120, 60, COLOR_BUTTON);

		// Handle touch events
		loop {
			let mut x = 0;
			let mut y = 0;
			if self.touch.touched(&mut x, &mut y) {
				if self.is_button_pressed(x, y, 40, 400, 120, 60) {
					// Back button pressed
					self.display();
					break;
				}
			}

			// Small delay to prevent CPU hogging
			std::thread::sleep(std::time::Duration::from_millis(50));
		}
	}
}
