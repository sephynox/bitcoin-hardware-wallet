//! Setup Wizard Screen
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::random;
use crate::drivers::touch::TouchScreen;

use bdk_wallet::keys::bip39::Mnemonic;
/// Common UI constants
mod constants {
	// Colors
	pub const COLOR_BACKGROUND: u16 = 0x0000; // Black
	pub const COLOR_BUTTON: u16 = 0x18E3; // Dark blue
	pub const COLOR_BUTTON_PRESSED: u16 = 0x3186; // Light blue
	pub const COLOR_BUTTON_TEXT: u16 = 0xFFFF; // White
	pub const COLOR_TITLE: u16 = 0xFFFF; // White
}

/// Result of the setup wizard
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SetupResult {
	Words24,
	Words12,
	Cancelled,
}

/// Word Count Selector Screen
pub struct WordCountSelector<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
}

impl<'a> WordCountSelector<'a> {
	/// Button dimensions and positions
	const BUTTON_WIDTH: i16 = 240;
	const BUTTON_HEIGHT: i16 = 60;
	const BUTTON_SPACING: i16 = 30;
	const BUTTON_START_X: i16 = 120; // Centered for 480px width display
	const BUTTON_START_Y: i16 = 300;

	/// Title position
	const TITLE_X: i16 = 80;
	const TITLE_Y: i16 = 150;

	/// Creates a new word count selector screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
	) -> Self {
		Self { lcd, touch }
	}

	/// Runs the word count selector and returns the result
	pub fn run(&self) -> SetupResult {
		// Initialize the screen
		self.draw();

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

	/// Draw the word count selector screen
	fn draw(&self) {
		TFT::draw_transaction(|| {
			self.lcd.fill_screen(constants::COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(constants::COLOR_TITLE);
			self.lcd.set_text_size(3);
			self.lcd.set_cursor(Self::TITLE_X as u16, Self::TITLE_Y as u16);
			self.lcd.print_text("Create New Wallet");

			// Draw the buttons
			self.draw_button(0, false); // 24-word button
			self.draw_button(1, false); // 12-word button
		});
	}

	/// Draw a button
	fn draw_button(&self, button_index: u8, pressed: bool) {
		let button_y = Self::BUTTON_START_Y
			+ (button_index as i16)
				* (Self::BUTTON_HEIGHT + Self::BUTTON_SPACING);
		let button_color = if pressed {
			constants::COLOR_BUTTON_PRESSED
		} else {
			constants::COLOR_BUTTON
		};

		// Draw the button background
		self.lcd.fill_rect(
			Self::BUTTON_START_X,
			button_y,
			Self::BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			button_color,
		);

		// Draw a border around the button
		self.lcd.draw_rect(
			Self::BUTTON_START_X,
			button_y,
			Self::BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			constants::COLOR_BUTTON_TEXT,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);

		let text = match button_index {
			0 => "24-Words",
			1 => "12-Words",
			_ => "",
		};

		// Center the text in the button
		let text_width = text.len() as i16 * 12; // Approximate width of text
		let text_x =
			Self::BUTTON_START_X + (Self::BUTTON_WIDTH - text_width) / 2;
		let text_y = button_y + (Self::BUTTON_HEIGHT - 16) / 2; // 16 is approximate height of text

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
		let button_y = Self::BUTTON_START_Y
			+ (button_index as i16)
				* (Self::BUTTON_HEIGHT + Self::BUTTON_SPACING);

		self.touch.is_button_pressed(
			Self::BUTTON_START_X as i32,
			button_y as i32,
			Self::BUTTON_WIDTH as i32,
			Self::BUTTON_HEIGHT as i32,
			touch_x,
			touch_y,
		)
	}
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
	const WORD_START_Y: i16 = 160;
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
		log::debug!(
			"START SeedPhraseDisplay::new with word_count={}",
			word_count
		);

		// Generate a new mnemonic of the specified length using ESP32's hardware RNG
		// Validate the word count
		match word_count {
			12 | 24 => {} // Valid word counts
			_ => panic!("Invalid word count: {}", word_count),
		};

		log::debug!("Filling {} bytes of entropy...", word_count);

		// Generate entropy for the mnemonic
		// 16 bytes (128 bits) for 12 words, 32 bytes (256 bits) for 24 words
		let entropy_size = if word_count == 12 { 16 } else { 32 };
		log::debug!(
			"About to allocate entropy buffer of {} bytes",
			entropy_size
		);

		// Use a fixed-size array on the stack instead of a heap allocation
		let mut entropy = [0u8; 32]; // Fixed size array large enough for both 12 and 24 words
		log::debug!(
			"Step 1: Entropy buffer created on stack at {:p}",
			&entropy
		);

		// Only use the part of the array we need
		let entropy_slice = &mut entropy[0..entropy_size];
		log::debug!(
			"Step 2: Entropy slice created with size {} at {:p}",
			entropy_slice.len(),
			entropy_slice
		);

		// Fill the entropy buffer with random bytes from ESP32's hardware RNG
		log::debug!("About to call random::fill_random");

		log::debug!("Calling random::fill_random directly");
		random::fill_random(entropy_slice);
		log::debug!("Successfully filled entropy buffer with random bytes");

		log::debug!("Step 3: Entropy buffer filled with random bytes");
		log::debug!("Step 4: Creating {}-word mnemonic...", word_count);

		// Log the entropy size to verify
		log::debug!(
			"Using entropy_slice of size {} for {}-word mnemonic",
			entropy_slice.len(),
			word_count
		);

		// Use a separate scope to limit the lifetime of temporary objects
		let mnemonic_result = { Mnemonic::from_entropy(entropy_slice) };

		log::debug!("Step 5: Mnemonic created");

		// Handle the result properly instead of using unwrap()
		let mnemonic = match mnemonic_result {
			Ok(m) => {
				log::debug!(
					"Successfully created {}-word mnemonic",
					word_count
				);
				m
			}
			Err(e) => {
				log::error!(
					"Failed to create {}-word mnemonic: {}",
					word_count,
					e
				);

				// Panic with a clear error message
				panic!("Failed to create {}-word mnemonic: {}", word_count, e)
			}
		};

		log::debug!("Generated {} word mnemonic", word_count);

		Self {
			lcd: lcd,
			touch: touch,
			mnemonic: mnemonic.to_string(),
			word_count,
		}
	}

	/// Runs the seed phrase display screen
	pub fn run(&self) -> SetupResult {
		// Draw the seed phrase
		self.draw();

		// Main loop - wait for user to press a button
		loop {
			// Check for touch events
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

						// Return the appropriate result based on word count
						return match self.word_count {
							12 => SetupResult::Words12,
							24 => SetupResult::Words24,
							_ => SetupResult::Cancelled,
						};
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
			self.lcd.print_text("Backup Your Seed Phrase");

			// Draw subtitle
			self.lcd.set_text_size(2);
			self.lcd
				.set_cursor(Self::TITLE_X as u16, (Self::TITLE_Y + 40) as u16);
			self.lcd.print_text("Keep this phrase safe and secret!");

			// Split the mnemonic into words
			let words: Vec<&str> = self.mnemonic.split_whitespace().collect();

			// Draw the words
			self.lcd.set_text_size(2);
			self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);

			let words_per_column = if self.word_count == 24 { 12 } else { 6 };

			for (i, word) in words.iter().enumerate() {
				let column = i / words_per_column;
				let row = i % words_per_column;

				let x = Self::WORD_START_X
					+ column as i16 * Self::WORD_COLUMN_WIDTH;
				let y = Self::WORD_START_Y + row as i16 * Self::WORD_SPACING_Y;

				// Draw word number
				self.lcd.set_cursor(x as u16, y as u16);
				self.lcd.print_text(&format!("{:2}. {}", i + 1, word));
			}

			// Draw the buttons
			self.draw_continue_button(false);
			self.draw_back_button(false);
		});
	}

	/// Draw the continue button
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

		// Draw a border around the button
		self.lcd.draw_rect(
			Self::CONTINUE_BUTTON_X,
			Self::BUTTON_Y,
			Self::CONTINUE_BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			constants::COLOR_BUTTON_TEXT,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);

		let text = "Continue";

		// Center the text in the button
		let text_width = text.len() as i16 * 12; // Approximate width of text
		let text_x = Self::CONTINUE_BUTTON_X
			+ (Self::CONTINUE_BUTTON_WIDTH - text_width) / 2;
		let text_y = Self::BUTTON_Y + (Self::BUTTON_HEIGHT - 16) / 2; // 16 is approximate height of text

		self.lcd.set_cursor(text_x as u16, text_y as u16);
		self.lcd.print_text(text);
	}

	/// Draw the back button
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

		// Draw a border around the button
		self.lcd.draw_rect(
			Self::BACK_BUTTON_X,
			Self::BUTTON_Y,
			Self::BACK_BUTTON_WIDTH,
			Self::BUTTON_HEIGHT,
			constants::COLOR_BUTTON_TEXT,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);

		let text = "Back";

		// Center the text in the button
		let text_width = text.len() as i16 * 12; // Approximate width of text
		let text_x =
			Self::BACK_BUTTON_X + (Self::BACK_BUTTON_WIDTH - text_width) / 2;
		let text_y = Self::BUTTON_Y + (Self::BUTTON_HEIGHT - 16) / 2; // 16 is approximate height of text

		self.lcd.set_cursor(text_x as u16, text_y as u16);
		self.lcd.print_text(text);
	}

	/// Check if the continue button is pressed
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

	/// Check if the back button is pressed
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

/// Setup Wizard Screen - Main orchestrator for the setup process
pub struct SetupWizardScreen<'a> {
	lcd: MutexGuard<'a, TFT>,
	touch: MutexGuard<'a, TouchScreen>,
}

impl<'a> SetupWizardScreen<'a> {
	/// Creates a new setup wizard screen
	pub fn new(
		lcd: MutexGuard<'a, TFT>,
		touch: MutexGuard<'a, TouchScreen>,
	) -> Self {
		// Create a single instance of each hardware resource
		Self { lcd, touch }
	}

	/// Runs the setup wizard and returns the result
	pub fn run(&self) -> SetupResult {
		// Show the word count selector screen
		let word_selector = WordCountSelector::new(&self.lcd, &self.touch);
		let word_count_result = word_selector.run();

		// Process the result
		match word_count_result {
			SetupResult::Words24 => {
				// Generate and display 24-word seed phrase
				log::debug!("Generating 24-word seed phrase");

				let seed_display =
					SeedPhraseDisplay::new(&self.lcd, &self.touch, 24);
				let result = seed_display.run();

				// Mark setup as complete if the user confirmed the seed phrase
				if result != SetupResult::Cancelled {
					if crate::drivers::sd_card::SDCard::mark_setup_complete() {
						log::debug!("Setup marked as complete");
					} else {
						log::error!("Failed to mark setup as complete");
					}
				}

				result
			}
			SetupResult::Words12 => {
				// Generate and display 12-word seed phrase
				log::debug!("Generating 12-word seed phrase");

				let seed_display =
					SeedPhraseDisplay::new(&self.lcd, &self.touch, 12);
				let result = seed_display.run();

				// Mark setup as complete if the user confirmed the seed phrase
				if result != SetupResult::Cancelled {
					if crate::drivers::sd_card::SDCard::mark_setup_complete() {
						log::debug!("Setup marked as complete");
					} else {
						log::error!("Failed to mark setup as complete");
					}
				}

				result
			}
			SetupResult::Cancelled => {
				log::debug!("Setup cancelled");
				SetupResult::Cancelled
			}
		}
	}
}
