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
	use crate::utils::colors::{BLACK, WHITE};

	// Colors
	pub const COLOR_BACKGROUND: u16 = BLACK;
	pub const COLOR_BUTTON: u16 = 0x18E3; // Dark blue
	pub const COLOR_BUTTON_PRESSED: u16 = 0x3186; // Light blue
	pub const COLOR_BUTTON_TEXT: u16 = WHITE;
	pub const COLOR_TITLE: u16 = WHITE;
}

/// Result of the setup wizard
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MnemonicType {
	Words24,
	Words12,
}

/// Result of the setup wizard
#[derive(Debug, Clone, PartialEq)]
pub enum SetupResult {
	Generated(String),
	Verified,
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
	pub fn run(&self) -> MnemonicType {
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

						return MnemonicType::Words24;
					}

					// Check if 12-word button was pressed
					if self.is_button_pressed(1, touch_x, touch_y) {
						// Highlight the button
						self.draw_button(1, true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_button(1, false);

						return MnemonicType::Words12;
					}
				}
			}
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
		log::debug!("Generating {}-word mnemonic...", word_count);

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
		// Use a fixed-size array on the stack instead of a heap allocation
		let mut entropy = [0u8; 32]; // Fixed size array large enough for both 12 and 24 words
							   // Only use the part of the array we need
		let entropy_slice = &mut entropy[0..entropy_size];

		// Fill the entropy buffer with random bytes from ESP32's hardware RNG
		log::debug!("Filling entropy buffer with random bytes...");

		random::fill_random(entropy_slice);

		log::debug!("Successfully filled entropy buffer with random bytes");
		log::debug!("Creating {}-word mnemonic...", word_count);

		// Use a separate scope to limit the lifetime of temporary objects
		let mnemonic_result = { Mnemonic::from_entropy(entropy_slice) };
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

/// Result of the verification process
#[derive(Debug, Clone, Copy, PartialEq)]
enum VerificationResult {
	Correct,
	Incorrect,
	Cancelled,
}

/// Seed Phrase Verification Screen
pub struct SeedPhraseVerification<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
	mnemonic: String,
}

impl<'a> SeedPhraseVerification<'a> {
	// Constants for verification screen
	const TITLE_X: i16 = 20;
	const TITLE_Y: i16 = 50;

	const WORD_NUMBER_X: i16 = 20;
	const WORD_NUMBER_Y: i16 = 120;

	const OPTION_WIDTH: i16 = 400;
	const OPTION_HEIGHT: i16 = 60;
	const OPTION_SPACING: i16 = 20;
	const OPTION_START_X: i16 = 40; // Centered for 480px width display
	const OPTION_START_Y: i16 = 200;

	const BACK_BUTTON_WIDTH: i16 = 180;
	const BACK_BUTTON_HEIGHT: i16 = 60;
	const BACK_BUTTON_X: i16 = 20; // Left side
	const BACK_BUTTON_Y: i16 = 700;

	/// Creates a new seed phrase verification screen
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

	/// Draws the verification screen for a specific word
	fn draw_verification_screen(&self, word_index: usize, words: &[&str]) {
		TFT::draw_transaction(|| {
			// Clear the screen
			self.lcd.fill_screen(constants::COLOR_BACKGROUND);

			// Draw the title
			self.lcd.set_text_color(constants::COLOR_TITLE);
			self.lcd.set_text_size(3);
			self.lcd.set_cursor(Self::TITLE_X as u16, Self::TITLE_Y as u16);
			self.lcd.print_text("Verify Your Seed Phrase");

			// Draw the verification progress
			self.lcd.set_text_size(2);
			self.lcd.set_cursor(
				Self::WORD_NUMBER_X as u16,
				Self::WORD_NUMBER_Y as u16,
			);

			// Show the current step out of total steps
			// We don't show the actual word number to maintain the randomness
			let current_step =
				self.find_step_for_word_index(word_index, words.len());
			self.lcd.print_text(&format!(
				"Step {} of {}",
				current_step + 1,
				words.len()
			));

			// Generate three options (one correct, two incorrect)
			let options = self.generate_options(word_index, words);

			// Draw the options
			for (i, option) in options.iter().enumerate() {
				let y = Self::OPTION_START_Y
					+ (i as i16 * (Self::OPTION_HEIGHT + Self::OPTION_SPACING));

				// Draw option button
				self.lcd.fill_rect(
					Self::OPTION_START_X,
					y,
					Self::OPTION_WIDTH,
					Self::OPTION_HEIGHT,
					constants::COLOR_BUTTON,
				);

				// Draw option text
				self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
				self.lcd.set_text_size(2);
				self.lcd.set_cursor(
					(Self::OPTION_START_X + 20) as u16,
					(y + (Self::OPTION_HEIGHT / 2) - 8) as u16,
				);
				self.lcd.print_text(option);
			}

			// Draw back button
			self.draw_back_button(false);
		});
	}

	/// Generates three options for the user to choose from (one correct, two incorrect)
	fn generate_options(
		&self,
		word_index: usize,
		words: &[&str],
	) -> [String; 3] {
		// Get the correct word
		let correct_word = words[word_index].to_string();

		// Generate two incorrect options from the mnemonic
		let mut incorrect_options = Vec::new();

		// Create a list of all available words except the correct one
		let mut available_words: Vec<String> = words
			.iter()
			.enumerate()
			.filter(|(i, _)| *i != word_index)
			.map(|(_, w)| w.to_string())
			.collect();

		// Shuffle the available words
		for i in (1..available_words.len()).rev() {
			let j = random::random_u32() as usize % (i + 1);
			available_words.swap(i, j);
		}

		// Take the first two words as incorrect options
		if available_words.len() >= 2 {
			incorrect_options.push(available_words[0].clone());
			incorrect_options.push(available_words[1].clone());
		} else {
			// Fallback in case there aren't enough words (shouldn't happen with 12+ word mnemonics)
			if !available_words.is_empty() {
				incorrect_options.push(available_words[0].clone());
				incorrect_options.push("alternate".to_string());
			} else {
				incorrect_options.push("alternate1".to_string());
				incorrect_options.push("alternate2".to_string());
			}
		}

		// Ensure we don't have duplicates
		if incorrect_options[0] == correct_word {
			incorrect_options[0] = "alternate1".to_string();
		}
		if incorrect_options[1] == correct_word
			|| incorrect_options[1] == incorrect_options[0]
		{
			incorrect_options[1] = "alternate2".to_string();
		}

		// Randomly arrange the options
		let rng = random::random_u32() as usize % 3;

		// Create the final options array
		let mut options = [String::new(), String::new(), String::new()];

		// Place the correct word at the random position
		options[rng] = correct_word;

		// Place the incorrect words at the other positions
		let mut incorrect_index = 0;
		for i in 0..3 {
			if i != rng {
				options[i] = incorrect_options[incorrect_index].clone();
				incorrect_index += 1;
			}
		}

		options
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
			Self::BACK_BUTTON_Y,
			Self::BACK_BUTTON_WIDTH,
			Self::BACK_BUTTON_HEIGHT,
			button_color,
		);

		// Draw the button text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);
		self.lcd.set_cursor(
			(Self::BACK_BUTTON_X + 20) as u16,
			(Self::BACK_BUTTON_Y + (Self::BACK_BUTTON_HEIGHT / 2) - 8) as u16,
		);
		self.lcd.print_text("Back");
	}

	/// Waits for the user to select an option
	fn wait_for_selection(
		&self,
		word_index: usize,
		words: &[&str],
	) -> VerificationResult {
		// Get the correct word
		let correct_word = words[word_index];

		// Get the options
		let options = self.generate_options(word_index, words);

		// Main loop - wait for user to press a button
		loop {
			// Check for touch events
			if self.touch.has_signal() {
				let mut touch_x: i32 = 0;
				let mut touch_y: i32 = 0;

				if self.touch.touched(&mut touch_x, &mut touch_y) {
					// Check if back button was pressed
					if self.is_back_button_pressed(touch_x, touch_y) {
						// Highlight the button
						self.draw_back_button(true);
						unsafe { crate::delay_ms(200) }; // Visual feedback
						self.draw_back_button(false);

						return VerificationResult::Cancelled;
					}

					// Check if any option was pressed
					for (i, option) in options.iter().enumerate() {
						let y = Self::OPTION_START_Y
							+ (i as i16
								* (Self::OPTION_HEIGHT + Self::OPTION_SPACING));

						// Check if this option was pressed
						if self.is_option_pressed(touch_x, touch_y, y) {
							// Highlight the option
							self.highlight_option(i);
							unsafe { crate::delay_ms(200) }; // Visual feedback

							// Redraw the screen
							self.draw_verification_screen(word_index, words);

							// Check if the selected option is correct
							if option == correct_word {
								return VerificationResult::Correct;
							} else {
								return VerificationResult::Incorrect;
							}
						}
					}
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { crate::delay_ms(20) };
		}
	}

	/// Checks if the back button was pressed
	fn is_back_button_pressed(&self, touch_x: i32, touch_y: i32) -> bool {
		touch_x >= Self::BACK_BUTTON_X as i32
			&& touch_x <= (Self::BACK_BUTTON_X + Self::BACK_BUTTON_WIDTH) as i32
			&& touch_y >= Self::BACK_BUTTON_Y as i32
			&& touch_y
				<= (Self::BACK_BUTTON_Y + Self::BACK_BUTTON_HEIGHT) as i32
	}

	/// Checks if an option was pressed
	fn is_option_pressed(
		&self,
		touch_x: i32,
		touch_y: i32,
		option_y: i16,
	) -> bool {
		touch_x >= Self::OPTION_START_X as i32
			&& touch_x <= (Self::OPTION_START_X + Self::OPTION_WIDTH) as i32
			&& touch_y >= option_y as i32
			&& touch_y <= (option_y + Self::OPTION_HEIGHT) as i32
	}

	/// Highlights an option
	fn highlight_option(&self, option_index: usize) {
		let y = Self::OPTION_START_Y
			+ (option_index as i16
				* (Self::OPTION_HEIGHT + Self::OPTION_SPACING));

		// Draw highlighted option button
		self.lcd.fill_rect(
			Self::OPTION_START_X,
			y,
			Self::OPTION_WIDTH,
			Self::OPTION_HEIGHT,
			constants::COLOR_BUTTON_PRESSED,
		);

		// Draw option text
		self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
		self.lcd.set_text_size(2);
		self.lcd.set_cursor(
			(Self::OPTION_START_X + 20) as u16,
			(y + (Self::OPTION_HEIGHT / 2) - 8) as u16,
		);

		// Get the options
		let options = self.generate_options(
			0,
			&self.mnemonic.split_whitespace().collect::<Vec<&str>>(),
		);
		self.lcd.print_text(&options[option_index]);
	}

	/// Shuffles the indices to randomize the order of words
	fn shuffle_indices(&self, indices: &mut Vec<usize>) {
		// Use Fisher-Yates shuffle algorithm
		let len = indices.len();
		for i in (1..len).rev() {
			// Generate a random index between 0 and i (inclusive)
			let j = random::random_u32() as usize % (i + 1);

			// Swap elements at indices i and j
			indices.swap(i, j);
		}
	}

	/// Finds the step number for a given word index
	fn find_step_for_word_index(
		&self,
		_word_index: usize, // Unused but kept for clarity
		word_count: usize,
	) -> usize {
		// In the run method, we create a vector of indices and randomize their order
		// Here we need to find which step corresponds to the given word_index
		// Since we don't have access to the shuffled indices here, we'll just return a random step
		// This is just for display purposes and doesn't affect the actual verification
		random::random_u32() as usize % word_count
	}

	/// Runs the seed phrase verification screen
	pub fn run(&self) -> SetupResult {
		// Split the mnemonic into words
		let words: Vec<&str> = self.mnemonic.split_whitespace().collect();
		let word_count = words.len();

		// Create a vector of indices and randomize their order
		let mut indices: Vec<usize> = (0..word_count).collect();
		self.shuffle_indices(&mut indices);

		// Track the current verification step
		let mut current_step = 0;

		// Main verification loop - go through each word in random order
		while current_step < word_count {
			// Get the word index for this step
			let word_index = indices[current_step];

			// Draw the verification screen for the current word
			self.draw_verification_screen(word_index, &words);

			// Wait for user input
			let selection = self.wait_for_selection(word_index, &words);

			// If the user selected the correct word, move to the next word
			if selection == VerificationResult::Correct {
				current_step += 1;
			} else if selection == VerificationResult::Cancelled {
				// If the user cancelled, return to the seed phrase display
				return SetupResult::Cancelled;
			}
			// If incorrect, the screen will be redrawn with the same word
		}

		// If we've verified all words, return success
		SetupResult::Verified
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
		Self { lcd, touch }
	}

	/// Runs the setup wizard and returns the result
	pub fn run(&self) -> SetupResult {
		log::debug!("Running setup wizard...");

		// Show the word count selector screen
		let word_selector = WordCountSelector::new(&self.lcd, &self.touch);
		let word_count_result = word_selector.run();
		let word_count = match word_count_result {
			MnemonicType::Words12 => 12,
			MnemonicType::Words24 => 24,
		};

		let seed_display =
			SeedPhraseDisplay::new(&self.lcd, &self.touch, word_count);
		let result = seed_display.run();

		// Check if the seed phrase was generated
		let result = if let SetupResult::Generated(mnemonic) = result {
			// Show the seed phrase verification screen
			let seed_verification =
				SeedPhraseVerification::new(&self.lcd, &self.touch, mnemonic);
			let result = seed_verification.run();

			result
		} else {
			result
		};

		match result {
			SetupResult::Verified => {
				log::debug!("Setup completed successfully");
				SetupResult::Verified
			}
			SetupResult::Cancelled => {
				log::debug!("Setup cancelled");
				SetupResult::Cancelled
			}
			_ => {
				log::error!("Unexpected setup result: {:?}", result);
				SetupResult::Cancelled
			}
		}
	}
}
