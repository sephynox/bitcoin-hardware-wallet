//! Loading Screen Component
//!
//! This component displays a loading screen with a message and optional progress indicator.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::utils::colors::{BLACK, WHITE};

/// Loading Screen Component
pub struct LoadingScreen<'a> {
    lcd: &'a MutexGuard<'a, TFT>,
    message: String,
}

impl<'a> LoadingScreen<'a> {
    // Constants for layout
    const TITLE_Y: i16 = 100;
    const MESSAGE_Y: i16 = 200;
    const SPINNER_Y: i16 = 300;
    const SPINNER_RADIUS: i16 = 20;
    const SPINNER_FRAMES: u8 = 8;
    const SPINNER_COLOR: u16 = 0x07E0; // Green
    const BACKGROUND_COLOR: u16 = BLACK;
    const TEXT_COLOR: u16 = WHITE;

    /// Create a new loading screen
    pub fn new(lcd: &'a MutexGuard<'a, TFT>, message: &str) -> Self {
        Self {
            lcd,
            message: message.to_string(),
        }
    }

    /// Display the loading screen
    pub fn display(&self) {
        // Clear the screen
        self.lcd.fill_screen(Self::BACKGROUND_COLOR);

        // Draw the title
        self.lcd.draw_string_center(
            "Loading...",
            240,
            Self::TITLE_Y,
            3,
            Self::TEXT_COLOR,
            Self::BACKGROUND_COLOR,
        );

        // Draw the message
        self.lcd.draw_string_center(
            &self.message,
            240,
            Self::MESSAGE_Y,
            2,
            Self::TEXT_COLOR,
            Self::BACKGROUND_COLOR,
        );

        // Draw initial spinner position
        self.draw_spinner(0);
    }

    /// Update the loading screen with a new message
    pub fn update_message(&mut self, message: &str) {
        // Clear the previous message area
        self.lcd.fill_rect(
            0,
            Self::MESSAGE_Y - 20,
            480,
            40,
            Self::BACKGROUND_COLOR,
        );

        // Update the message
        self.message = message.to_string();

        // Draw the new message
        self.lcd.draw_string_center(
            &self.message,
            240,
            Self::MESSAGE_Y,
            2,
            Self::TEXT_COLOR,
            Self::BACKGROUND_COLOR,
        );
    }

    /// Animate the spinner for a given number of frames
    pub fn animate(&self, frames: u8) {
        for i in 0..frames {
            // Clear previous spinner
            self.lcd.fill_circle(
                240,
                Self::SPINNER_Y,
                Self::SPINNER_RADIUS + 5,
                Self::BACKGROUND_COLOR,
            );

            // Draw new spinner position
            self.draw_spinner(i % Self::SPINNER_FRAMES);

            // Delay to control animation speed
            unsafe { crate::delay_ms(100) };
        }
    }

    /// Draw the spinner at a specific position
    fn draw_spinner(&self, position: u8) {
        // Calculate angle based on position (0-7)
        let angle = (position as f32 * 45.0) * std::f32::consts::PI / 180.0;
        
        // Calculate x and y offset for the spinner dot
        let offset_x = (angle.cos() * (Self::SPINNER_RADIUS as f32)) as i16;
        let offset_y = (angle.sin() * (Self::SPINNER_RADIUS as f32)) as i16;
        
        // Draw the spinner circle outline
        self.lcd.draw_circle(
            240,
            Self::SPINNER_Y,
            Self::SPINNER_RADIUS,
            Self::TEXT_COLOR,
        );
        
        // Draw the spinner dot at the calculated position
        self.lcd.fill_circle(
            240 + offset_x,
            Self::SPINNER_Y + offset_y,
            5,
            Self::SPINNER_COLOR,
        );
    }
}
