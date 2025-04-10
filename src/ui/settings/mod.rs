mod reset;

pub use reset::ResetScreen;
pub use settings_screen::SettingsScreen;

mod settings_screen {
	use crate::drivers::lcd::TFT;
	use crate::drivers::touch::TouchScreen;
	use crate::ui::colors::*;
	use crate::ui::settings::ResetScreen;
	use font_awesome::chars as fa;

	/// Settings screen for the wallet application
	pub struct SettingsScreen {
		tft: TFT,
		touch: TouchScreen,
	}

	impl SettingsScreen {
		/// Create a new settings screen
		pub fn new(tft: TFT, touch: TouchScreen) -> Self {
			Self { tft, touch }
		}

		/// Display the settings screen and handle user interactions
		pub fn display(&mut self) {
			// Clear the screen
			self.tft.fill_screen(COLOR_BACKGROUND);

			// Draw the title
			self.tft.set_text_color(COLOR_TEXT);
			self.tft.set_text_size(3);
			self.draw_text("Settings", 80, 50);

			// Draw the settings options
			self.draw_setting_row(
				"Reset Device",
				&fa::TRASH.to_string(),
				40,
				120,
				400,
				60,
			);

			// Draw a back button
			self.draw_button("Back", 40, 400, 120, 60, COLOR_BUTTON);

			// Handle touch events
			self.handle_touch_events();
		}

		/// Handle touch events for the settings screen
		fn handle_touch_events(&mut self) {
			loop {
				let mut x = 0;
				let mut y = 0;
				if self.touch.touched(&mut x, &mut y) {
					// Check which option was pressed
					if self.is_button_pressed(x, y, 40, 120, 400, 60) {
						// Reset Device option pressed
						let mut reset_screen = ResetScreen::new(
							self.tft.clone(),
							self.touch.clone(),
						);
						let reset_result = reset_screen.display();

						if reset_result {
							// Device was reset, return to main screen
							return;
						} else {
							// User cancelled reset, redraw settings screen
							self.display();
							return;
						}
					} else if self.is_button_pressed(x, y, 40, 400, 120, 60) {
						// Back button pressed
						return;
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

		/// Draw a setting row on the screen
		fn draw_setting_row(
			&mut self,
			text: &str,
			icon: &str,
			x: i32,
			y: i32,
			w: i32,
			h: i32,
		) {
			// Draw the row background
			self.tft.fill_rect(
				x as i16,
				y as i16,
				w as i16,
				h as i16,
				COLOR_BACKGROUND,
			);

			// Draw the row border (bottom only)
			self.tft.draw_line(
				x as i16,
				(y + h) as i16,
				(x + w) as i16,
				(y + h) as i16,
				COLOR_BORDER,
			);

			// Draw the icon
			self.tft.set_text_color(COLOR_TEXT);
			self.tft.set_text_size(2);
			self.draw_text(icon, x + 20, y + (h - 16) / 2);

			// Draw the row text
			self.tft.set_text_color(COLOR_TEXT);
			self.tft.set_text_size(2);

			// Position text on the left side of the row
			let text_x = x + 60; // 60 pixels padding from the left (after icon)
			let text_y = y + (h - 16) / 2; // 16 is approximate height of text with size 2

			self.draw_text(text, text_x, text_y);

			// Draw a right arrow or indicator
			self.tft.set_text_color(COLOR_BORDER);
			self.tft.set_text_size(2);
			self.draw_text(&fa::CHEVRON_RIGHT.to_string(), x + w - 30, text_y);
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
	}
}
