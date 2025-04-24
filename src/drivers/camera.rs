//! Camera driver module
//!
//! This module provides a safe Rust interface to the camera hardware.
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::flash::FlashLED;
use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::utils::mutex::MutexGuard;

extern "C" {
	// Camera functions
	fn setup_camera() -> bool;
	fn camera_start_streaming(resolution: u8) -> bool;
	fn camera_stop_streaming() -> bool;
	fn camera_get_frame(buffer: *mut *mut u8, size: *mut u32) -> bool;
	fn camera_close() -> bool;

	// Utilities
	fn millis() -> u32;
	fn delay_ms(ms: u32);
}

static CAMERA_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for Camera functionality
#[derive(Clone)]
pub struct Camera;

impl Default for Camera {
	fn default() -> Self {
		Self::new()
	}
}

impl Camera {
	/// Creates a new Camera instance
	pub fn new() -> Self {
		// Only initialize once
		if !CAMERA_SETUP.load(Ordering::Relaxed) {
			// Any initializing if needed
			CAMERA_SETUP.store(true, Ordering::Relaxed);
		}

		Camera
	}

	/// Start the camera.
	///
	/// This is required before streaming or taking photos.
	pub fn start_camera(&self) -> bool {
		unsafe { setup_camera() }
	}

	/// Stop the camera.
	///
	/// This should be called when the camera is no longer needed.
	pub fn stop_camera(&self) -> bool {
		unsafe { camera_close() }
	}

	/// Start camera streaming with specified resolution
	///
	/// Resolution values:
	/// 0 - QQVGA
	/// 1 - QVGA
	/// 2 - VGA
	pub fn start_streaming(&self, resolution: u8) -> bool {
		unsafe { camera_start_streaming(resolution) }
	}

	/// Stop camera streaming
	pub fn stop_streaming(&self) -> bool {
		unsafe { camera_stop_streaming() }
	}

	/// Get the current camera frame
	///
	/// Returns a tuple of (buffer_ptr, size) if a frame is available,
	/// or None if no frame is available
	pub fn get_frame(&self) -> Option<(*mut u8, u32)> {
		let mut buffer: *mut u8 = core::ptr::null_mut();
		let mut size: u32 = 0;

		let success = unsafe { camera_get_frame(&mut buffer, &mut size) };

		if success && !buffer.is_null() && size > 0 {
			Some((buffer, size))
		} else {
			None
		}
	}

	/// Tests the camera by streaming to the LCD for 60 seconds
	///
	/// This function streams a low-resolution camera feed to a 300x300 area
	/// on the LCD display for testing purposes.
	pub fn test_camera(&self, lcd: &MutexGuard<TFT>, touch: &MutexGuard<TouchScreen>, flash: &MutexGuard<FlashLED>) {
		log::debug!("Testing camera streaming...");

		let mut flash_enabled = false;

		// Start the camera
		if !self.start_camera() {
			log::error!("Failed to start camera");
			return;
		}

		// Start camera streaming with low resolution (QQVGA - 0)
		if !self.start_streaming(0) {
			log::error!("Failed to start camera streaming");
			return;
		}

		log::debug!("Camera streaming started...");

		// Calculate center position for 300x300 display area
		let screen_width = lcd.get_width() as i32;
		let screen_height = lcd.get_height() as i32;
		let display_x = ((screen_width - 300) / 2) as i16;
		let display_y = ((screen_height - 300) / 2) as i16;

		// Clear the screen to black
		lcd.fill_screen(0x0000);

		let title = "Camera Test";
		let title_x = (screen_width / 2) as i16;
		let title_y = 30;

		// Add a title for the test
		lcd.draw_string_center(title, title_x, title_y, 2, 0xFFFF, 0x0000);

		// Draw flash toggle button
		let button_width = 160;
		let button_height = 50;
		let button_x = (screen_width - button_width) / 2;
		let button_y = screen_height - button_height - 50;

		// Draw initial button state
		Self::draw_flash_button(
			lcd,
			button_x as i16,
			button_y as i16,
			button_width as i16,
			button_height as i16,
			flash_enabled,
		);

		// Stream for a short while
		let start_time = unsafe { millis() };
		let duration = 10 * 1000;

		while unsafe { millis() } - start_time < duration {
			// Get a frame from the camera
			if let Some((buffer, size)) = self.get_frame() {
				// Display the frame on the LCD
				unsafe {
					lcd.display_jpeg(buffer, size, display_x, display_y);
				}
			}

			// Check for touch input on the flash button
			let mut touch_x = 0;
			let mut touch_y = 0;
			if touch.touched(&mut touch_x, &mut touch_y) {
				// Check if touch is within button bounds
				if touch.is_button_pressed(button_x, button_y, button_width, button_height, touch_x, touch_y) {
					// Toggle flash state
					flash_enabled = !flash_enabled;

					if flash_enabled {
						flash.turn_on();
					} else {
						flash.turn_off();
					}

					// Redraw button with new state
					Self::draw_flash_button(
						lcd,
						button_x as i16,
						button_y as i16,
						button_width as i16,
						button_height as i16,
						flash_enabled,
					);

					// Small debounce delay
					unsafe { delay_ms(200) };
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { delay_ms(10) };
		}

		// Ensure flash is off when test ends
		if flash_enabled {
			flash.turn_off();
		}

		// Stop streaming
		if !self.stop_streaming() {
			log::error!("Failed to stop camera streaming");
		}

		// Close the camera
		if !self.stop_camera() {
			log::error!("Failed to close camera");
		}

		log::debug!("Camera test completed");
	}

	/// Helper function to draw the flash toggle button
	fn draw_flash_button(lcd: &MutexGuard<TFT>, x: i16, y: i16, width: i16, height: i16, enabled: bool) {
		// Button colors
		let bg_color = if enabled {
			0xFFE0
		} else {
			0x7BEF
		}; // Yellow when on, gray when off
		let text_color = 0x0000; // Black text

		// Draw button background
		lcd.fill_rect(x, y, width, height, bg_color);
		lcd.draw_rect(x, y, width, height, 0x0000); // Black border

		// Draw button text
		let text = if enabled {
			"Flash: ON"
		} else {
			"Flash: OFF"
		};
		let text_x = x + (width / 2);
		let text_y = y + (height / 2) - 8;
		lcd.draw_string_center(text, text_x, text_y, 1, text_color, bg_color);
	}

	// pub fn process_qr_code(&self, buffer: &[u8]) -> Option<String> {}
}
