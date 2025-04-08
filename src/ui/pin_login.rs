//! PIN Login Screen
//!
//! This module provides a PIN login screen for the Bitcoin Hardware Wallet.

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;

/// Button dimensions and positions
const BUTTON_WIDTH: i16 = 80;
const BUTTON_HEIGHT: i16 = 80;
const BUTTON_SPACING: i16 = 20;
const BUTTON_START_X: i16 = 70;
const BUTTON_START_Y: i16 = 200;

/// PIN display dimensions
const PIN_DISPLAY_X: i16 = 100;
const PIN_DISPLAY_Y: i16 = 120;
const PIN_DISPLAY_WIDTH: i16 = 280;
const PIN_DISPLAY_HEIGHT: i16 = 50;
const PIN_DOT_RADIUS: i16 = 10;
const PIN_DOT_SPACING: i16 = 30;

/// Colors
const COLOR_BACKGROUND: u16 = 0x0000;      // Black
const COLOR_BUTTON: u16 = 0x18E3;          // Dark blue
const COLOR_BUTTON_PRESSED: u16 = 0x3186;  // Light blue
const COLOR_BUTTON_TEXT: u16 = 0xFFFF;     // White
const COLOR_PIN_DISPLAY: u16 = 0x1082;     // Dark gray
const COLOR_PIN_DOT: u16 = 0xFFFF;         // White
const COLOR_TITLE: u16 = 0xFFFF;           // White

/// Maximum PIN length
const MAX_PIN_LENGTH: usize = 6;

/// Timeout in milliseconds
const TIMEOUT_MS: u32 = 60000; // 1 minute

/// PIN Login Screen
pub struct PinLoginScreen {
    lcd: TFT,
    touch: TouchScreen,
    pin: String,
    button_pressed: Option<u8>,
    last_button_state: bool,
}

impl PinLoginScreen {
    /// Create a new PIN login screen
    pub fn new() -> Self {
        Self {
            lcd: TFT::new(),
            touch: TouchScreen::new(),
            pin: String::new(),
            button_pressed: None,
            last_button_state: false,
        }
    }

    /// Run the PIN login screen
    pub fn run(&mut self) -> Option<String> {
        log::debug!("Starting PIN login screen");

        // Draw the initial UI
        self.draw_ui();

        log::debug!("Initial UI drawn, entering main loop");

        // Track the start time for timeout
        let mut elapsed_ms = 0;

        // Main loop
        loop {
            // Check for timeout
            if elapsed_ms > TIMEOUT_MS {
                log::debug!("PIN login timed out");
                return None;
            }
            // Check for touch events
            let mut x: i32 = 0;
            let mut y: i32 = 0;

            let touched = self.touch.touched(&mut x, &mut y);

            if touched {
                log::debug!("Touch detected at ({}, {})", x, y);
            }

            // Handle button press/release
            if touched && !self.last_button_state {
                // Button press
                if let Some(digit) = self.get_button_at(x as i16, y as i16) {
                    self.button_pressed = Some(digit);
                    self.draw_button(digit, true);

                    // Handle digit press
                    if digit < 10 {
                        // Number button
                        if self.pin.len() < MAX_PIN_LENGTH {
                            self.pin.push((b'0' + digit) as char);
                            self.draw_pin();
                        }
                    } else if digit == 10 {
                        // Delete button
                        if !self.pin.is_empty() {
                            self.pin.pop();
                            self.draw_pin();
                        }
                    } else if digit == 11 {
                        // Enter button
                        if !self.pin.is_empty() {
                            // Return the entered PIN
                            let pin = self.pin.clone();
                            return Some(pin);
                        }
                    }
                }
            } else if !touched && self.last_button_state {
                // Button release
                if let Some(digit) = self.button_pressed {
                    self.draw_button(digit, false);
                    self.button_pressed = None;
                }
            }

            // Update last button state
            self.last_button_state = touched;

            // Small delay to prevent CPU hogging
            unsafe { crate::delay_ms(10) };

            // Increment elapsed time
            elapsed_ms += 10;
        }
    }

    /// Draw the UI
    fn draw_ui(&mut self) {
        log::debug!("Drawing PIN login UI");

        // Clear the screen
        self.lcd.fill_screen(COLOR_BACKGROUND);

        // Draw the title
        self.lcd.set_text_color(COLOR_TITLE);
        self.lcd.set_text_size(3);
        self.lcd.set_cursor(120, 50);
        self.lcd.print_text("Enter PIN");

        log::debug!("Title drawn");

        // Draw the PIN display area
        self.lcd.fill_rect(
            PIN_DISPLAY_X,
            PIN_DISPLAY_Y,
            PIN_DISPLAY_WIDTH,
            PIN_DISPLAY_HEIGHT,
            COLOR_PIN_DISPLAY,
        );

        log::debug!("PIN display area drawn");

        // Draw the PIN dots (empty)
        self.draw_pin();

        log::debug!("PIN dots drawn");

        // Draw the number buttons (0-9)
        for digit in 0..10 {
            self.draw_button(digit, false);
        }

        log::debug!("Number buttons drawn");

        // Draw the delete button (10)
        self.draw_button(10, false);

        // Draw the enter button (11)
        self.draw_button(11, false);

        log::debug!("All buttons drawn");
    }

    /// Draw a button
    fn draw_button(&mut self, digit: u8, pressed: bool) {
        let (x, y) = self.get_button_position(digit);
        let color = if pressed { COLOR_BUTTON_PRESSED } else { COLOR_BUTTON };

        // Draw the button background
        self.lcd.fill_rect(x, y, BUTTON_WIDTH, BUTTON_HEIGHT, color);

        // Draw the button border
        self.lcd.draw_rect(x, y, BUTTON_WIDTH, BUTTON_HEIGHT, COLOR_BUTTON_TEXT);

        // Draw the button text
        self.lcd.set_text_color(COLOR_BUTTON_TEXT);
        self.lcd.set_text_size(3);

        let text_x = x + BUTTON_WIDTH / 2 - 10;
        let text_y = y + BUTTON_HEIGHT / 2 - 10;

        // Convert i16 to u16 for set_cursor
        let text_x_u16 = text_x as u16;
        let text_y_u16 = text_y as u16;

        match digit {
            0..=9 => {
                // Number button
                self.lcd.set_cursor(text_x_u16, text_y_u16);
                self.lcd.print_text(&digit.to_string());
            }
            10 => {
                // Delete button
                // Ensure we don't underflow when converting to u16
                let del_x = if text_x >= 10 { text_x - 10 } else { 0 };
                self.lcd.set_cursor(del_x as u16, text_y_u16);
                self.lcd.print_text("DEL");
            }
            11 => {
                // Enter button
                // Ensure we don't underflow when converting to u16
                let ok_x = if text_x >= 10 { text_x - 10 } else { 0 };
                self.lcd.set_cursor(ok_x as u16, text_y_u16);
                self.lcd.print_text("OK");
            }
            _ => {}
        }
    }

    /// Draw the PIN dots
    fn draw_pin(&mut self) {
        // Clear the PIN display area
        self.lcd.fill_rect(
            PIN_DISPLAY_X,
            PIN_DISPLAY_Y,
            PIN_DISPLAY_WIDTH,
            PIN_DISPLAY_HEIGHT,
            COLOR_PIN_DISPLAY,
        );

        // Calculate the starting position for the dots
        let total_width = (MAX_PIN_LENGTH as i16 - 1) * PIN_DOT_SPACING + PIN_DOT_RADIUS * 2;
        let start_x = PIN_DISPLAY_X + (PIN_DISPLAY_WIDTH - total_width) / 2;
        let center_y = PIN_DISPLAY_Y + PIN_DISPLAY_HEIGHT / 2;

        // Draw the dots
        for i in 0..MAX_PIN_LENGTH {
            let x = start_x + (i as i16) * PIN_DOT_SPACING;

            if i < self.pin.len() {
                // Filled dot for entered PIN digits
                self.lcd.fill_circle(x, center_y, PIN_DOT_RADIUS, COLOR_PIN_DOT);
            } else {
                // Empty dot for remaining PIN digits
                self.lcd.draw_circle(x, center_y, PIN_DOT_RADIUS, COLOR_PIN_DOT);
            }
        }
    }

    /// Get the position of a button
    fn get_button_position(&self, digit: u8) -> (i16, i16) {
        match digit {
            0 => {
                // The 0 button is in the middle of the bottom row
                let x = BUTTON_START_X + BUTTON_WIDTH + BUTTON_SPACING;
                let y = BUTTON_START_Y + 3 * (BUTTON_HEIGHT + BUTTON_SPACING);
                (x, y)
            }
            1..=9 => {
                // Buttons 1-9 are in a grid
                let row = (digit - 1) / 3;
                let col = (digit - 1) % 3;

                let x = BUTTON_START_X + col as i16 * (BUTTON_WIDTH + BUTTON_SPACING);
                let y = BUTTON_START_Y + row as i16 * (BUTTON_HEIGHT + BUTTON_SPACING);

                (x, y)
            }
            10 => {
                // Delete button (left of 0)
                let x = BUTTON_START_X;
                let y = BUTTON_START_Y + 3 * (BUTTON_HEIGHT + BUTTON_SPACING);
                (x, y)
            }
            11 => {
                // Enter button (right of 0)
                let x = BUTTON_START_X + 2 * (BUTTON_WIDTH + BUTTON_SPACING);
                let y = BUTTON_START_Y + 3 * (BUTTON_HEIGHT + BUTTON_SPACING);
                (x, y)
            }
            _ => (0, 0),
        }
    }

    /// Get the button at a specific position
    fn get_button_at(&self, touch_x: i16, touch_y: i16) -> Option<u8> {
        // Check each button
        for digit in 0..=11 {
            let (x, y) = self.get_button_position(digit);

            // Check if the touch is within the button
            if touch_x >= x && touch_x < x + BUTTON_WIDTH &&
               touch_y >= y && touch_y < y + BUTTON_HEIGHT {
                return Some(digit);
            }
        }

        None
    }
}
