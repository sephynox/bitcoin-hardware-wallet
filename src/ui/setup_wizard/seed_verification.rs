//! Seed Phrase Verification Screen
//! 
//! This screen verifies that the user has written down their seed phrase correctly.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::random;
use crate::drivers::touch::TouchScreen;

use super::constants;
use super::seed_phrase_display::SetupResult;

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
    word_count: usize,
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
        // Count the number of words in the mnemonic
        let word_count = mnemonic.split_whitespace().count();
        
        Self {
            lcd,
            touch,
            mnemonic,
            word_count,
        }
    }
    
    /// Runs the seed phrase verification screen
    pub fn run(&self) -> SetupResult {
        // Split the mnemonic into words
        let words: Vec<&str> = self.mnemonic.split_whitespace().collect();
        
        // Create a vector of indices and randomize their order
        let mut indices: Vec<usize> = (0..self.word_count).collect();
        self.shuffle_indices(&mut indices);
        
        // Track the current verification step
        let mut current_step = 0;
        
        // Main verification loop - go through each word in random order
        while current_step < self.word_count {
            // Get the word index for this step
            let word_index = indices[current_step];
            
            // Log the verification step for debugging
            log::debug!("Verifying word #{} (index {}): '{}'", 
                current_step + 1, word_index, words[word_index]);
            
            // Generate options for this word
            let options = self.generate_options(word_index, &words);
            
            // Draw the verification screen
            self.draw_verification_screen(word_index, current_step, &words, &options);
            
            // Wait for user input
            let selection = self.wait_for_selection(word_index, &words, &options);
            
            // Handle the selection result
            match selection {
                VerificationResult::Correct => {
                    // Move to the next word
                    log::debug!("Correct selection for word #{}", current_step + 1);
                    current_step += 1;
                },
                VerificationResult::Cancelled => {
                    // If the user cancelled, return to the seed phrase display
                    log::debug!("Verification cancelled by user");
                    return SetupResult::Cancelled;
                },
                VerificationResult::Incorrect => {
                    // If incorrect, the screen has already been redrawn with the same word
                    log::debug!("Incorrect selection for word #{}, trying again", current_step + 1);
                    // No need to do anything, the loop will continue with the same word
                }
            }
        }
        
        // If we've verified all words, return success
        SetupResult::Verified
    }
    
    /// Draws the verification screen for a specific word
    fn draw_verification_screen(&self, _word_index: usize, current_step: usize, _words: &[&str], options: &[String; 3]) {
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
            self.lcd.print_text(&format!(
                "Step {} of {}",
                current_step + 1,
                self.word_count
            ));
            
            // Draw the options
            for (i, option) in options.iter().enumerate() {
                let y = Self::OPTION_START_Y + (i as i16 * (Self::OPTION_HEIGHT + Self::OPTION_SPACING));
                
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
    fn generate_options(&self, word_index: usize, words: &[&str]) -> [String; 3] {
        // Get the correct word
        let correct_word = words[word_index].to_string();
        log::debug!("Generating options for word_index={}, correct_word='{}'", word_index, correct_word);
        
        // Create a list of all available words except the correct one
        let mut available_words: Vec<String> = words.iter()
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
        let mut incorrect_options = Vec::new();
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
        if incorrect_options[1] == correct_word || incorrect_options[1] == incorrect_options[0] {
            incorrect_options[1] = "alternate2".to_string();
        }
        
        // Create the final options array
        let mut options = [String::new(), String::new(), String::new()];
        
        // Randomly arrange the options
        let correct_position = random::random_u32() as usize % 3;
        log::debug!("Placing correct word at position {}", correct_position);
        
        // Place the correct word at the random position
        options[correct_position] = correct_word.clone();
        
        // Place the incorrect words at the other positions
        let mut incorrect_index = 0;
        for i in 0..3 {
            if i != correct_position {
                options[i] = incorrect_options[incorrect_index].clone();
                log::debug!("Placing incorrect word '{}' at position {}", options[i], i);
                incorrect_index += 1;
            }
        }
        
        options
    }
    
    /// Waits for the user to select an option
    fn wait_for_selection(&self, word_index: usize, words: &[&str], options: &[String; 3]) -> VerificationResult {
        // Get the correct word
        let correct_word = words[word_index];
        log::debug!("wait_for_selection for word_index={}, correct_word='{}'", word_index, correct_word);
        
        // Find the correct option position
        let mut correct_position = 0;
        for (pos, opt) in options.iter().enumerate() {
            if opt.trim() == correct_word.trim() {
                correct_position = pos;
                break;
            }
        }
        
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
                    for (i, _) in options.iter().enumerate() {
                        let y = Self::OPTION_START_Y + (i as i16 * (Self::OPTION_HEIGHT + Self::OPTION_SPACING));
                        
                        // Check if this option was pressed
                        if self.is_option_pressed(touch_x, touch_y, y) {
                            // Highlight the option
                            self.highlight_option(i, options);
                            unsafe { crate::delay_ms(200) }; // Visual feedback
                            
                            // Check if the selected option is correct
                            if i == correct_position {
                                // Show success message
                                self.show_message("Correct!", constants::COLOR_BUTTON);
                                unsafe { crate::delay_ms(500) }; // Show message briefly
                                return VerificationResult::Correct;
                            } else {
                                // Show error message
                                log::debug!("Incorrect selection: '{}' instead of '{}'", 
                                    options[i].trim(), correct_word.trim());
                                self.show_message("Incorrect! Try again.", 0xF800); // Red color
                                unsafe { crate::delay_ms(1000) }; // Show error message longer
                                
                                // Redraw the screen after showing the error
                                self.draw_verification_screen(word_index, 0, words, options);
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
    
    /// Highlights an option
    fn highlight_option(&self, option_index: usize, options: &[String; 3]) {
        let y = Self::OPTION_START_Y + (option_index as i16 * (Self::OPTION_HEIGHT + Self::OPTION_SPACING));
        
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
        
        // Use the provided options
        self.lcd.print_text(&options[option_index]);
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
    
    /// Shows a message in the center of the screen
    fn show_message(&self, message: &str, color: u16) {
        TFT::draw_transaction(|| {
            // Draw a message box in the center of the screen
            let message_width = 400;
            let message_height = 100;
            let message_x = (480 - message_width) / 2;
            let message_y = (800 - message_height) / 2;
            
            // Draw the message box
            self.lcd.fill_rect(
                message_x as i16,
                message_y as i16,
                message_width as i16,
                message_height as i16,
                color,
            );
            
            // Draw a border around the message box
            self.lcd.draw_rect(
                message_x as i16,
                message_y as i16,
                message_width as i16,
                message_height as i16,
                constants::COLOR_TITLE,
            );
            
            // Draw the message text
            self.lcd.set_text_color(constants::COLOR_BUTTON_TEXT);
            self.lcd.set_text_size(3);
            
            // Calculate text position to center it
            let text_x = message_x + (message_width - message.len() * 18) / 2;
            let text_y = message_y + (message_height - 24) / 2;
            
            self.lcd.set_cursor(text_x as u16, text_y as u16);
            self.lcd.print_text(message);
        });
    }
    
    /// Checks if the back button was pressed
    fn is_back_button_pressed(&self, touch_x: i32, touch_y: i32) -> bool {
        touch_x >= Self::BACK_BUTTON_X as i32
            && touch_x <= (Self::BACK_BUTTON_X + Self::BACK_BUTTON_WIDTH) as i32
            && touch_y >= Self::BACK_BUTTON_Y as i32
            && touch_y <= (Self::BACK_BUTTON_Y + Self::BACK_BUTTON_HEIGHT) as i32
    }
    
    /// Checks if an option was pressed
    fn is_option_pressed(&self, touch_x: i32, touch_y: i32, option_y: i16) -> bool {
        touch_x >= Self::OPTION_START_X as i32
            && touch_x <= (Self::OPTION_START_X + Self::OPTION_WIDTH) as i32
            && touch_y >= option_y as i32
            && touch_y <= (option_y + Self::OPTION_HEIGHT) as i32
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
}
