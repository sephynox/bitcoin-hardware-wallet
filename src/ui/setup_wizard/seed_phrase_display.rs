//! Seed Phrase Display Screen
//!
//! This screen displays the generated seed phrase to the user.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::random;
use crate::drivers::touch::TouchScreen;

use bdk_wallet::keys::bip39::Mnemonic;

use super::constants;

/// Result of the setup wizard
#[derive(Debug, Clone, PartialEq)]
pub enum SetupResult {
	Generated(String),
	Verified,
	PinCreated(String, String), // (mnemonic, pin)
	SetupComplete(String),      // Bitcoin address
	Cancelled,
}

/// Seed Phrase Display Screen
pub struct SeedPhraseDisplay<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
	mnemonic: String,
	word_count: u16,
}

impl<'a> SeedPhraseDisplay<'a> {
	// Constants for seed phrase display
	const TITLE_X: i16 = 20;
	const TITLE_Y: i16 = 50;
	const WORD_START_X: i16 = 40;
	const WORD_START_Y: i16 = 180; // Increased to make room for instruction message
	const WORD_SPACING_Y: i16 = 40;
	const WORD_COLUMN_WIDTH: i16 = 200;
	// Button dimensions
	const BUTTON_HEIGHT: i16 = 60;
	const BUTTON_Y: i16 = 700; // Near bottom of screen

	const CONTINUE_BUTTON_WIDTH: i16 = 180;
	const CONTINUE_BUTTON_X: i16 = 280; // Right side

	const BACK_BUTTON_WIDTH: i16 = 180;
	const BACK_BUTTON_X: i16 = 20; // Left side

	/// Creates a new seed phrase display screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
		word_count: u16,
	) -> Self {
		// Generate a new mnemonic
		let mnemonic = Self::generate_mnemonic(word_count);

		Self {
			lcd,
			touch,
			mnemonic: mnemonic.to_string(),
			word_count,
		}
	}

	/// Generates a new mnemonic with the specified word count
	fn generate_mnemonic(word_count: u16) -> Mnemonic {
		// Determine the entropy size based on word count
		// 16 bytes (128 bits) for 12 words
		// 32 bytes (256 bits) for 24 words
		let entropy_size = match word_count {
			12 => 16,
			24 => 32,
			_ => 32, // Default to 24 words
		};

		// Generate random entropy
		let mut entropy = [0u8; 32]; // Max size
		let entropy_slice = &mut entropy[0..entropy_size];

		// Fill with random data
		for byte in entropy_slice.iter_mut() {
			*byte = random::random_u32() as u8;
		}

		// Log the entropy size to verify
		log::debug!(
			"Using entropy_slice of size {} for {}-word mnemonic",
			entropy_slice.len(),
			word_count
		);

		// Use a separate scope to limit the lifetime of temporary objects
		let mnemonic_result = { Mnemonic::from_entropy(entropy_slice) };

		match mnemonic_result {
			Ok(mnemonic) => {
				// Log the first few words of the mnemonic for debugging
				let mnemonic_str = mnemonic.to_string();
				let words: Vec<&str> =
					mnemonic_str.split_whitespace().collect();
				log::info!(
					"Generated {} word mnemonic (actual words: {})",
					word_count,
					words.len()
				);

				// Log the first few words to verify
				if !words.is_empty() {
					let preview = if words.len() > 3 {
						format!(
							"{}... (and {} more)",
							words[0..3].join(" "),
							words.len() - 3
						)
					} else {
						words.join(" ")
					};
					log::debug!("Mnemonic preview: {}", preview);
				}

				mnemonic
			}
			Err(e) => {
				log::error!("Failed to generate mnemonic: {}", e);
				// Fallback to a default mnemonic (should never happen)
				Mnemonic::from_entropy(&[0; 32]).unwrap()
			}
		}
	}

	/// Runs the seed phrase display screen
	pub fn run(&self) -> SetupResult {
		// Draw the screen
		self.draw();

		// Wait for user input
		loop {
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Check if continue button was pressed
					if self.is_continue_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.draw_continue_button(true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_continue_button(false);

						// Return verified to proceed to the next step
						return SetupResult::Generated(self.mnemonic.clone());
					}

					// Check if back button was pressed
					if self.is_back_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.draw_back_button(true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_back_button(false);

						// Return cancelled to go back to the word count selection
						return SetupResult::Cancelled;
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(20) };
		}
	}

	/// Draw the seed phrase display screen
	fn draw(&self) {
		TFT::draw_transaction(|| {
			self.lcd.fill_screen(constants::COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(constants::COLOR_TITLE);
			self.lcd.set_text_size(3);
			self.lcd.set_cursor(Self::TITLE_X as u16, Self::TITLE_Y as u16);
			self.lcd.print_text("Your Seed Phrase");

			// Draw the instruction message
			self.lcd.set_text_size(2);
			self.lcd
				.set_cursor(Self::TITLE_X as u16, (Self::TITLE_Y + 40) as u16);
			self.lcd.print_text("Please securely backup seed words");

			// Draw the seed phrase
			self.lcd.set_text_size(2);
			self.lcd.set_text_color(constants::COLOR_TITLE);

			// Split the mnemonic into words
			let words: Vec<&str> = self.mnemonic.split_whitespace().collect();
			log::debug!("Split mnemonic into {} words", words.len());

			// Draw the words
			self.lcd.set_text_size(2);
			self.lcd.set_text_color(constants::COLOR_TITLE);

			// Adjust layout based on word count
			if self.word_count == 24 {
				// For 24 words: 2 columns with 12 words each
				let words_per_column = 12;

				for (i, word) in words.iter().enumerate() {
					let column = i / words_per_column;
					let row = i % words_per_column;

					let x = Self::WORD_START_X
						+ column as i16 * Self::WORD_COLUMN_WIDTH;
					let y =
						Self::WORD_START_Y + row as i16 * Self::WORD_SPACING_Y;

					// Draw word number
					self.lcd.set_cursor(x as u16, y as u16);
					self.lcd.print_text(&format!("{:2}. {}", i + 1, word));
				}
			} else {
				// For 12 words: 2 columns with 6 words each, but with more spacing
				let words_per_column = 6;
				let word_spacing_y = Self::WORD_SPACING_Y * 2; // Double the spacing for better readability

				for (i, word) in words.iter().enumerate() {
					let column = i / words_per_column;
					let row = i % words_per_column;

					let x = Self::WORD_START_X
						+ column as i16 * Self::WORD_COLUMN_WIDTH;
					let y = Self::WORD_START_Y + row as i16 * word_spacing_y;

					// Draw word number
					self.lcd.set_cursor(x as u16, y as u16);
					self.lcd.print_text(&format!("{:2}. {}", i + 1, word));
				}
			}

			// Draw the continue button
			self.draw_continue_button(false);

			// Draw the back button
			self.draw_back_button(false);
		});
	}

	/// Draws the continue button
	fn draw_continue_button(&self, pressed: bool) {
		let button_color = if pressed {
			constants::COLOR_BUTTON_PRESSED
		} else {
			constants::COLOR_BUTTON
		};

		// Draw the button background
		self.lcd.fill_rect(
			Self::CONTINUE_BUTTON_X,
			Self::BUTTON_Y,
			Self::CONTINUE_BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			button_color,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);
		self.lcd.set_cursor(
			(Self::CONTINUE_BUTTON_X + 20) as u16,
			(Self::BUTTON_Y + (Self::BUTTON_HEIGHT / 2) - 8) as u16,
		);
		self.lcd.print_text("Continue");
	}

	/// Draws the back button
	fn draw_back_button(&self, pressed: bool) {
		let button_color = if pressed {
			constants::COLOR_BUTTON_PRESSED
		} else {
			constants::COLOR_BUTTON
		};

		// Draw the button background
		self.lcd.fill_rect(
			Self::BACK_BUTTON_X,
			Self::BUTTON_Y,
			Self::BACK_BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			button_color,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);
		self.lcd.set_cursor(
			(Self::BACK_BUTTON_X + 50) as u16,
			(Self::BUTTON_Y + (Self::BUTTON_HEIGHT / 2) - 8) as u16,
		);
		self.lcd.print_text("Back");
	}

	/// Checks if the continue button was pressed
	fn is_continue_button_pressed(&self, touch_x: i32, touch_y: i32) -> bool {
		self.touch.is_button_pressed(
			Self::CONTINUE_BUTTON_X as i32,
			Self::BUTTON_Y as i32,
			Self::CONTINUE_BUTTON_WIDTH as i32,
			Self::BUTTON_HEIGHT as i32,
			touch_x,
			touch_y,
		)
	}

	/// Checks if the back button was pressed
	fn is_back_button_pressed(&self, touch_x: i32, touch_y: i32) -> bool {
		self.touch.is_button_pressed(
			Self::BACK_BUTTON_X as i32,
			Self::BUTTON_Y as i32,
			Self::BACK_BUTTON_WIDTH as i32,
			Self::BUTTON_HEIGHT as i32,
			touch_x,
			touch_y,
		)
	}
}
