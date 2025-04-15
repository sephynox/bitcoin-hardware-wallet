use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::lcd::TFT;

extern "C" {
	// Touch screen functions
	fn setup_touch();
	fn touch_screen_has_signal() -> bool;
	fn touch_screen_touched(x: *mut i32, y: *mut i32) -> bool;
	fn touch_screen_released() -> bool;
	fn touch_is_button_pressed(
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		touch_x: i32,
		touch_y: i32,
	) -> bool;
	fn touch_screen_get_x() -> i32;
	fn touch_screen_get_y() -> i32;
	fn touch_is_in_progress() -> bool;

	// LCD functions needed for touch test
	fn lcd_draw_button(
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		label: *const i8,
		color: u32,
		text_color: u32,
	) -> bool;
	fn lcd_fill_screen(color: u32);
	fn lcd_set_text_color(color: u32);
	fn lcd_set_text_size(size: u32);
	fn lcd_set_cursor(x: u32, y: u32);
	fn lcd_print_text(text: *const u8);

	// Utilities
	fn delay_ms(ms: u32);
	fn disable_watchdog_timer();
	fn esp_twdt_delete(handle: *mut c_void);
}

static TOUCH_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for TouchScreen functionality
#[derive(Clone)]
pub struct TouchScreen;

impl Default for TouchScreen {
	fn default() -> Self {
		Self::new()
	}
}

impl TouchScreen {
	/// Creates a new TouchScreen instance and initializes the touch screen
	pub fn new() -> Self {
		// Only initialize once
		if !TOUCH_SETUP.load(Ordering::Relaxed) {
			unsafe {
				setup_touch();
			}

			// Set touch setup flag
			TOUCH_SETUP.store(true, Ordering::Relaxed);
		}

		TouchScreen
	}

	/// Checks if the touch screen has a signal
	pub fn has_signal(&self) -> bool {
		unsafe { touch_screen_has_signal() }
	}

	/// Checks if the touch screen is touched and returns the coordinates
	/// Includes improved debounce logic to ensure touch is stable
	pub fn get_touch(&self) -> Option<(i32, i32)> {
		// First check for touch
		let mut initial_x = 0;
		let mut initial_y = 0;
		let initial_touch =
			unsafe { touch_screen_touched(&mut initial_x, &mut initial_y) };

		// If no initial touch, return None immediately
		if !initial_touch {
			return None;
		}

		// Add debounce delay - increased for better stability
		unsafe {
			delay_ms(50);
		}

		// Check for touch again after debounce
		let mut second_x = 0;
		let mut second_y = 0;
		let second_touch =
			unsafe { touch_screen_touched(&mut second_x, &mut second_y) };

		// If no second touch, return None
		if !second_touch {
			return None;
		}

		// Return the coordinates if both touches are detected
		Some((second_x, second_y))
	}

	/// Checks if the touch screen is touched and updates the provided coordinates
	/// This version is used by the Slint platform integration
	pub fn touched(&self, x: &mut i32, y: &mut i32) -> bool {
		if let Some((touch_x, touch_y)) = self.get_touch() {
			*x = touch_x;
			*y = touch_y;
			return true;
		}
		false
	}

	/// Checks if the touch screen was released
	pub fn released(&self) -> bool {
		unsafe { touch_screen_released() }
	}

	/// Gets the last touch X coordinate
	pub fn get_x(&self) -> i32 {
		unsafe { touch_screen_get_x() }
	}

	/// Gets the last touch Y coordinate
	pub fn get_y(&self) -> i32 {
		unsafe { touch_screen_get_y() }
	}

	/// Checks if touch detection is currently in progress
	pub fn is_in_progress(&self) -> bool {
		unsafe { touch_is_in_progress() }
	}

	/// Runs a touch screen test
	pub fn test_touch(&self) {
		// Disable the watchdog timer
		unsafe {
			disable_watchdog_timer();

			// Also disable the watchdog timer for the current task
			esp_twdt_delete(std::ptr::null_mut::<c_void>());
		}

		// Now safe to log since we've disabled debug output to LCD
		log::debug!("Testing touch screen...");

		// Test button parameters
		let button_x = 150;
		let button_y = 200;
		let button_width = 180;
		let button_height = 80;

		// Now draw the instructions
		TFT::draw_transaction(|| {
			unsafe {
				// Clear the screen to black
				lcd_fill_screen(0x0000);

				// Set text properties
				lcd_set_text_color(0xFFFF); // White
				lcd_set_text_size(2);

				// Draw instructions
				lcd_set_cursor(50, 50);
				lcd_print_text(c"Touch Test".as_ptr());
				lcd_set_cursor(50, 80);
				lcd_print_text(c"Please tap the button below:".as_ptr());

				// Draw a test button
				self.draw_button(
					button_x,
					button_y,
					button_width,
					button_height,
					"Tap Me",
					0x001F, // Blue
					0xFFFF, // White text
				);
			}
		});

		// Variables to track test state
		let mut test_passed = false;
		let mut test_completed = false;
		let timeout_ms = 30000; // 30 second timeout
		let start_time = unsafe { crate::millis() };

		// Log the start of the test loop
		log::debug!("Starting touch test loop with {} ms timeout", timeout_ms);

		// Main test loop
		while !test_completed {
			// Check for timeout
			if unsafe { crate::millis() - start_time > timeout_ms } {
				test_completed = true;
				log::warn!("Touch test timed out");
			}

			// Check for touch
			if self.has_signal() {
				log::debug!("Touch signal detected");

				// The get_touch() method now includes debounce logic
				if let Some((touch_x, touch_y)) = self.get_touch() {
					log::debug!(
						"Touch coordinates: ({}, {})",
						touch_x,
						touch_y
					);
					// Check if button is pressed
					log::debug!(
						"Checking if button at ({}, {}, {}, {}) is pressed",
						button_x,
						button_y,
						button_width,
						button_height
					);
					let button_pressed = self.is_button_pressed(
						button_x,
						button_y,
						button_width,
						button_height,
						touch_x,
						touch_y,
					);
					log::debug!("Button pressed: {}", button_pressed);

					if button_pressed {
						// Button is pressed, log first before any drawing
						log::debug!("Test button pressed!");

						// Set flags first before drawing anything
						test_passed = true;
						test_completed = true;

						// Now draw the pressed state
						TFT::draw_transaction(|| {
							unsafe {
								// Clear the screen first
								lcd_fill_screen(0x0000);

								// Draw a message indicating the button was pressed
								lcd_set_text_color(0xFFFF); // White
								lcd_set_text_size(2);
								lcd_set_cursor(50, 50);
								lcd_print_text(c"Button Pressed!".as_ptr());
								lcd_set_cursor(50, 80);
								lcd_print_text(c"Touch confirmed!".as_ptr());
							}
						});

						// Wait a moment to show the pressed state
						unsafe {
							delay_ms(1000);
						}
					}
				}
			}
		}

		// Display test result
		// Capture the test result for use in the closure
		let result = test_passed;

		log::debug!("Touch test completed. Result: {}", result);

		TFT::draw_transaction(|| {
			unsafe {
				lcd_fill_screen(0x0000); // Black
				lcd_set_text_color(0xFFFF); // White
				lcd_set_text_size(2);
				lcd_set_cursor(50, 50);

				if result {
					lcd_print_text(c"Touch Test PASSED!".as_ptr());
					lcd_set_cursor(50, 80);
					lcd_print_text(
						c"Touch screen is working correctly.".as_ptr(),
					);
				} else {
					lcd_print_text(c"Touch Test FAILED!".as_ptr());
					lcd_set_cursor(50, 80);
					lcd_print_text(
						c"No touch detected within timeout period.".as_ptr(),
					);
				}
			}
		});

		// Wait for a moment before returning
		unsafe {
			delay_ms(1000);
		}
	}

	// Helper function to draw a button
	#[allow(clippy::too_many_arguments)]
	pub fn draw_button(
		&self,
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		label: &str,
		color: u32,
		text_color: u32,
	) {
		// Use the utility function to create a null-terminated C string
		let c_label = crate::utils::string::to_c_string_64(label);

		log::debug!("Drawing button with label: {}", label);

		unsafe {
			// The lcd_draw_button function now handles all LCD state management
			lcd_draw_button(
				x,
				y,
				w,
				h,
				c_label.as_ptr() as *const i8,
				color,
				text_color,
			);

			// After drawing, ensure the LCD is in a clean state for subsequent operations
			lcd_set_text_color(0xFFFF); // White
			lcd_set_text_size(1);
			lcd_set_cursor(0, 0);
		}
	}

	// Helper function to check if a button is pressed
	pub fn is_button_pressed(
		&self,
		x: i32,
		y: i32,
		w: i32,
		h: i32,
		touch_x: i32,
		touch_y: i32,
	) -> bool {
		unsafe { touch_is_button_pressed(x, y, w, h, touch_x, touch_y) }
	}
}
