//! PIN Pad Component
//!
//! This module provides a reusable PIN pad component for entering PINs.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;

/// Button dimensions and positions
const BUTTON_RADIUS: i16 = 40;
const BUTTON_SPACING: i16 = 20;
const BUTTON_START_X: i16 = 140; // Adjusted for better horizontal centering
const BUTTON_START_Y: i16 = 250; // More space between PIN input and buttons

/// PIN display dimensions
const PIN_DISPLAY_X: i16 = 100; // Centered for 480px width display
const PIN_DISPLAY_Y: i16 = 120;
const PIN_DISPLAY_WIDTH: i16 = 280;
const PIN_DISPLAY_HEIGHT: i16 = 50;
const PIN_DOT_RADIUS: i16 = 10;
const PIN_DOT_SPACING: i16 = 30;

/// Colors
const COLOR_BACKGROUND: u16 = 0x0000; // Black
const COLOR_BUTTON: u16 = 0x18E3; // Dark blue
const COLOR_BUTTON_PRESSED: u16 = 0x3186; // Light blue
const COLOR_BUTTON_TEXT: u16 = 0xFFFF; // White
const COLOR_PIN_DISPLAY: u16 = 0x1082; // Dark gray
const COLOR_PIN_DOT: u16 = 0xFFFF; // White
const COLOR_TITLE: u16 = 0xFFFF; // White

/// Maximum PIN length
const MAX_PIN_LENGTH: usize = 8;

/// PIN Pad Component
pub struct PinPad<'a> {
    lcd: &'a MutexGuard<'a, TFT>,
    touch: &'a MutexGuard<'a, TouchScreen>,
    pin: String,
    button_pressed: Option<u8>,
    title: String,
}

impl<'a> PinPad<'a> {
    /// Create a new PIN pad component
    pub fn new(
        lcd: &'a MutexGuard<'a, TFT>,
        touch: &'a MutexGuard<'a, TouchScreen>,
        title: &str,
    ) -> Self {
        Self {
            lcd,
            touch,
            pin: String::new(),
            button_pressed: None,
            title: title.to_string(),
        }
    }

    /// Run the PIN pad component
    ///
    /// Returns the entered PIN when the user presses the Enter button
    pub fn run(&mut self) -> String {
        // Draw the initial UI
        self.draw_ui();

        // Variables to track UI update state
        let mut need_to_update_button = false;
        let mut need_to_update_pin = false;
        let mut button_to_update: Option<u8> = None;
        let mut button_pressed_state = false;

        // Main loop
        loop {
            // First phase: Check for touch events without updating the display

            // Check if touch is released and a button was previously pressed
            if self.button_pressed.is_some() && !self.touch.has_signal() {
                // Touch released, update the button to normal state
                button_to_update = self.button_pressed;
                button_pressed_state = false;
                need_to_update_button = true;
                self.button_pressed = None;
            }

            if self.touch.has_signal() {
                if let Some((touch_x, touch_y)) = self.touch.get_touch() {
                    // Check if any button is pressed
                    let num_buttons = 12; // Only 12 buttons (0-9, delete, enter)
                    for digit in 0..num_buttons {
                        let (button_x, button_y) = self.get_button_position(digit);
                        if self.touch.is_button_pressed(
                            button_x as i32,
                            button_y as i32,
                            (BUTTON_RADIUS * 2) as i32,
                            (BUTTON_RADIUS * 2) as i32,
                            touch_x,
                            touch_y,
                        ) {
                            // Only log and process if this is a new button press
                            if self.button_pressed != Some(digit) {
                                self.button_pressed = Some(digit);
                                button_to_update = Some(digit);
                                button_pressed_state = true;
                                need_to_update_button = true;

                                // Process the button press
                                match digit {
                                    0..=9 => {
                                        // Add digit to PIN if not at max length
                                        if self.pin.len() < MAX_PIN_LENGTH {
                                            self.pin.push_str(&digit.to_string());
                                            need_to_update_pin = true;
                                        }
                                    }
                                    10 => {
                                        // Delete last digit from PIN
                                        if !self.pin.is_empty() {
                                            self.pin.pop();
                                            need_to_update_pin = true;
                                        }
                                    }
                                    11 => {
                                        // Enter button - return the PIN if not empty
                                        if !self.pin.is_empty() {
                                            return self.pin.clone();
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            break;
                        }
                    }
                }
            }

            // Second phase: Update the display if needed
            // Use a single transaction for all updates to minimize screen corruption
            if need_to_update_button || need_to_update_pin {
                // Use LCD transaction to ensure proper synchronization
                TFT::draw_transaction(|| {
                    // Update button if needed
                    if need_to_update_button && button_to_update.is_some() {
                        self.draw_button(button_to_update.unwrap(), button_pressed_state);
                        need_to_update_button = false;
                    }

                    // Update PIN display if needed
                    if need_to_update_pin {
                        self.draw_pin();
                        need_to_update_pin = false;
                    }
                });
            }
        }
    }

    /// Draw the UI
    fn draw_ui(&mut self) {
        // Use LCD transaction to ensure proper synchronization
        TFT::draw_transaction(|| {
            // Clear the screen
            self.lcd.fill_screen(COLOR_BACKGROUND);

            // Draw the title
            self.lcd.set_text_color(COLOR_TITLE);
            self.lcd.set_text_size(3);
            
            // Calculate text position to center it
            let title_width = self.title.len() as i16 * 18; // Approximate width of text
            let title_x = (480 - title_width) / 2;
            
            self.lcd.set_cursor(title_x as u16, 50);
            self.lcd.print_text(&self.title);

            // Draw the PIN display area
            self.lcd.fill_rect(
                PIN_DISPLAY_X,
                PIN_DISPLAY_Y,
                PIN_DISPLAY_WIDTH,
                PIN_DISPLAY_HEIGHT,
                COLOR_PIN_DISPLAY,
            );

            // Draw the PIN dots (empty)
            self.draw_pin();

            // Draw the number buttons (0-9)
            for digit in 0..10 {
                self.draw_button(digit, false);
            }

            // Draw the delete button (10)
            self.draw_button(10, false);

            // Draw the enter button (11)
            self.draw_button(11, false);
        });
    }

    /// Draw a button
    fn draw_button(&mut self, digit: u8, pressed: bool) {
        let (x, y) = self.get_button_position(digit);
        let color = if pressed {
            COLOR_BUTTON_PRESSED
        } else {
            COLOR_BUTTON
        };

        // Draw the button background (circle)
        self.lcd.fill_circle(x, y, BUTTON_RADIUS, color);

        // Draw the button border (circle outline)
        self.lcd.draw_circle(x, y, BUTTON_RADIUS, COLOR_BUTTON_TEXT);

        // Draw the button text
        self.lcd.set_text_color(COLOR_BUTTON_TEXT);
        self.lcd.set_text_size(3);

        // Center text in the circle
        let text_x = x - 8; // Adjust for text width
        let text_y = y - 12; // Adjust for text height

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
                let del_x = if text_x >= 15 { text_x - 15 } else { 0 };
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
        let start_x = PIN_DISPLAY_X + (PIN_DISPLAY_WIDTH - total_width) / 2 + 10;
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
        // Calculate the diameter plus spacing for grid alignment
        let grid_unit = BUTTON_RADIUS * 2 + BUTTON_SPACING;

        match digit {
            0 => {
                // The 0 button is in the middle of the bottom row
                // Align with the grid of the 1-9 buttons
                let x = BUTTON_START_X + grid_unit;
                let y = BUTTON_START_Y + 3 * grid_unit;
                (x, y)
            }
            1..=9 => {
                // Buttons 1-9 are in a grid
                let row = (digit - 1) / 3;
                let col = (digit - 1) % 3;

                let x = BUTTON_START_X + col as i16 * grid_unit;
                let y = BUTTON_START_Y + row as i16 * grid_unit;

                (x, y)
            }
            10 => {
                // Delete button (left of 0)
                let x = BUTTON_START_X;
                let y = BUTTON_START_Y + 3 * grid_unit;
                (x, y)
            }
            11 => {
                // Enter button (right of 0)
                let x = BUTTON_START_X + 2 * grid_unit;
                let y = BUTTON_START_Y + 3 * grid_unit;
                (x, y)
            }
            _ => (0, 0),
        }
    }
}
