//! Word Count Selector Screen
//! 
//! This screen allows the user to select the number of words for their seed phrase.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;

use super::constants;

/// Result of the setup wizard
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MnemonicType {
    Words24,
    Words12,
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

    /// Runs the word count selector screen
    pub fn run(&self) -> MnemonicType {
        // Draw the screen
        self.draw();

        // Wait for user input
        loop {
            if self.touch.has_signal() {
                let mut touch_x: i32 = 0;
                let mut touch_y: i32 = 0;

                if self.touch.touched(&mut touch_x, &mut touch_y) {
                    // Check if 24-word button was pressed
                    if self.is_button_pressed(0, touch_x, touch_y) {
                        // Highlight the button
                        self.draw_button(0, true);
                        unsafe { crate::delay_ms(200) }; // Visual feedback
                        return MnemonicType::Words24;
                    }

                    // Check if 12-word button was pressed
                    if self.is_button_pressed(1, touch_x, touch_y) {
                        // Highlight the button
                        self.draw_button(1, true);
                        unsafe { crate::delay_ms(200) }; // Visual feedback
                        return MnemonicType::Words12;
                    }
                }
            }

            // Small delay to prevent CPU hogging
            unsafe { crate::delay_ms(20) };
        }
    }

    /// Draws the word count selector screen
    fn draw(&self) {
        TFT::draw_transaction(|| {
            // Clear the screen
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

    /// Draws a button
    fn draw_button(&self, button_index: usize, pressed: bool) {
        let button_y = Self::BUTTON_START_Y + (button_index as i16 * (Self::BUTTON_HEIGHT + Self::BUTTON_SPACING));

        // Draw the button background
        let button_color = if pressed {
            constants::COLOR_BUTTON_PRESSED
        } else {
            constants::COLOR_BUTTON
        };

        self.lcd.fill_rect(
            Self::BUTTON_START_X,
            button_y,
            Self::BUTTON_WIDTH,
            Self::BUTTON_HEIGHT,
            button_color,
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
        button_index: usize,
        touch_x: i32,
        touch_y: i32,
    ) -> bool {
        let button_y = Self::BUTTON_START_Y + (button_index as i16 * (Self::BUTTON_HEIGHT + Self::BUTTON_SPACING));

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
