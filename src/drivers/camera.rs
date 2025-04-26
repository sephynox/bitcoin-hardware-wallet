//! Camera driver module
//!
//! This module provides a safe Rust interface to the camera hardware.
use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;

use crate::drivers::flash::FlashLED;
use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::utils::mutex::MutexGuard;
use crate::utils::thread;
use crate::utils::delay::sleep;

extern "C" {
	// Camera functions
	fn setup_camera() -> bool;
	fn camera_start_streaming(resolution: u8) -> bool;
	fn camera_stop_streaming() -> bool;
	fn camera_set_autofocus_mode(mode: u8) -> bool;
	fn camera_get_frame(buffer: *mut *mut u8, size: *mut u32) -> bool;
	fn camera_close() -> bool;
	fn camera_set_picture_resolution(resolution: u8, format: u8) -> bool;
	fn camera_set_brightness(brightness: u8) -> bool;
	fn camera_take_picture() -> bool;
	fn camera_reset() -> bool;
	fn tick_camera_process(camera: *const core::ffi::c_void);

	// Utilities
	fn delay_ms(ms: u32);
}

static CAMERA_SETUP: AtomicBool = AtomicBool::new(false);
static CAMERA_TASK_RUNNING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CameraAutofocusMode {
	Open = 0,
	Single = 1,
	Persistent = 2,
	Stop = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CameraResolution {
	QVGA = 0,   // 320x240
	VGA = 1,    // 640x480
	SVGA = 2,   // 800x600
	HD = 3,     // 1280x720
	SXGAM = 4,  // 1280x960
	UXGA = 5,   // 1600x1200
	FHD = 6,    // 1920x1080
	QXGA = 7,   // 2048x1536
	WQXGA = 8,  // 2592x1944
}

impl From<CameraResolution> for (u32, u32) {
	fn from(resolution: CameraResolution) -> Self {
		match resolution {
			CameraResolution::QVGA => (320, 240),
			CameraResolution::VGA => (640, 480),
			CameraResolution::SVGA => (800, 600),
			CameraResolution::HD => (1280, 720),
			CameraResolution::SXGAM => (1280, 960),
			CameraResolution::UXGA => (1600, 1200),
			CameraResolution::FHD => (1920, 1080),
			CameraResolution::QXGA => (2048, 1536),
			CameraResolution::WQXGA => (2592, 1944),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CameraFormat {
	JPEG = 1,
	RGB565 = 2,
	YUV = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CameraBrightness {
	Default = 0,
	Plus1 = 1,
	Minus1 = 2,
	Plus2 = 3,
	Minus2 = 4,
	Plus3 = 5,
	Minus3 = 6,
	Plus4 = 7,
	Minus4 = 8,
}

impl From<CameraAutofocusMode> for u8 {
	fn from(mode: CameraAutofocusMode) -> Self {
		mode as u8
	}
}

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
		// Stop streaming
		self.stop_streaming();
		// Stop the camera task
		self.stop_camera_task();

		unsafe { camera_close() }
	}

	/// Start camera streaming with specified resolution
	///
	/// Resolution values:
	/// 0 - QVGA (160x120)
	/// 1 - QVGA (320x240)
	pub fn start_streaming(&self, resolution: u8) -> bool {
		// Call the C function directly
		unsafe { camera_start_streaming(resolution) }
	}

	/// Stop camera streaming
	pub fn stop_streaming(&self) -> bool {
		// Call the C function directly
		unsafe { camera_stop_streaming() }
	}

	/// Set autofocus mode
	///
	/// Mode values:
	/// 0 - Open (Enable basic autofocus configuration)
	/// 1 - Single (Trigger a single autofocus operation)
	/// 2 - Persistent (Enable continuous autofocus)
	/// 3 - Stop (Pause autofocus operation)
	/// 4 - Close (Turn off autofocus completely)
	pub fn set_autofocus(&self, mode: CameraAutofocusMode) -> bool {
		// Call the C function directly
		unsafe { camera_set_autofocus_mode(mode.into()) }
	}

	/// Get the current camera frame
	///
	/// Returns a tuple of (buffer_ptr, size) if a frame is available,
	/// or None if no frame is available
	pub fn get_frame(&self) -> Option<(*mut u8, u32)> {
		// First, call tick_camera_process to process any pending frames
		// This ensures the camera is actively capturing frames when not using the task
		unsafe { tick_camera_process(core::ptr::null()) };

		let mut buffer: *mut u8 = core::ptr::null_mut();
		let mut size: u32 = 0;

		let success = unsafe { camera_get_frame(&mut buffer, &mut size) };

		if success && !buffer.is_null() && size > 0 {
			Some((buffer, size))
		} else {
			None
		}
	}

	// We're now using the C functions directly (camera_start_streaming, camera_stop_streaming, etc.)
	// instead of sending commands through a common interface.

	/// Set the camera picture resolution and format
	///
	/// This sets the resolution and format for still pictures (not streaming).
	pub fn set_picture_resolution(&self, resolution: CameraResolution, format: CameraFormat) -> bool {
		// Format is in bits 6:4, resolution is in bits 3:0
		let format_value = (format as u8) << 4;
		let resolution_value = resolution as u8 & 0x0F;
		let combined = format_value | resolution_value;

		// Call the C function directly
		unsafe { camera_set_picture_resolution(resolution as u8, format as u8) }
	}

	/// Set the camera video resolution
	///
	/// This sets the resolution for video streaming.
	pub fn set_video_resolution(&self, resolution: CameraResolution) -> bool {
		// Only QVGA and QVGA are supported for streaming
		if resolution != CameraResolution::QVGA && resolution != CameraResolution::QVGA {
			log::warn!("Only QVGA and VGA resolutions are supported for streaming");
			// Default to QVGA
			return self.start_streaming(0); // Use the C function directly
		}

		// Convert enum to u8 (0 for QVGA, 1 for QVGA)
		let resolution_value = match resolution {
			CameraResolution::QVGA => 0,
			CameraResolution::VGA => 1,
			_ => 0, // Default to QVGA
		};

		// Use the start_streaming function which calls the C function
		self.start_streaming(resolution_value)
	}

	/// Set the camera brightness
	pub fn set_brightness(&self, brightness: CameraBrightness) -> bool {
		// Call the C function directly
		unsafe { camera_set_brightness(brightness as u8) }
	}

	/// Take a picture
	///
	/// This triggers the camera to take a still picture.
	/// The picture can then be retrieved with get_frame().
	pub fn take_picture(&self) -> bool {
		// Call the C function directly
		unsafe { camera_take_picture() }
	}

	/// Reset the camera
	///
	/// This resets the camera to its default state.
	pub fn reset(&self) -> bool {
		// Call the C function directly
		unsafe { camera_reset() }
	}

	// We're now using the C functions directly (camera_start_streaming, camera_stop_streaming, etc.)
	// instead of sending commands through a common interface.

	/// Start the camera task with a custom frame processor
	///
	/// This allows providing a custom function to process each frame
	pub fn start_camera_task_with_processor<F>(&self, resolution: CameraResolution, frame_processor: F) -> bool
	where
		F: Fn(*mut u8, u32) + Send + 'static
	{
		// Don't start if already running
		if CAMERA_TASK_RUNNING.load(Ordering::SeqCst) {
			log::warn!("Camera task already running");
			return true;
		}

		// Make sure the camera is initialized
		if !self.start_camera() {
			log::error!("Failed to initialize camera for task");
			return false;
		}

		// Set task running flag
		CAMERA_TASK_RUNNING.store(true, Ordering::SeqCst);

		// Clone self to move into thread
		let camera = self.clone();

		// Start camera task thread with larger stack size
		thread::Builder::new()
			.name("camera_processor".to_string())
			.stack_size(64 * 1024) // 64KB stack for more complex processing
			.spawn(move || {
				log::info!("Camera processor task started");

				// Start streaming with QVGA resolution (160x120)
				if !camera.start_streaming(resolution as u8) {
					log::error!("Failed to start streaming in camera processor task");
					CAMERA_TASK_RUNNING.store(false, Ordering::SeqCst);
					return;
				}

				// Set autofocus to persistent mode
				if !camera.set_autofocus(CameraAutofocusMode::Persistent) {
					log::warn!("Failed to set persistent autofocus mode");
					// Continue anyway, not critical
				}

				// Main task loop
				while CAMERA_TASK_RUNNING.load(Ordering::SeqCst) {
					// Call the C++ tick_camera_process function to process frames
					unsafe {
						tick_camera_process(core::ptr::null());
					}

					// Process any available frames
					if let Some((buffer, size)) = camera.get_frame() {
						// Call the custom frame processor
						frame_processor(buffer, size);
					}
				}

				log::info!("Camera processor task stopped");
			})
			.expect("Failed to spawn camera processor thread");

		true
	}

	/// Stop the camera task
	pub fn stop_camera_task(&self) -> bool {
		if !CAMERA_TASK_RUNNING.load(Ordering::SeqCst) {
			log::warn!("Camera task not running");
			return true;
		}

		// Set the running flag to false to signal the task to stop
		CAMERA_TASK_RUNNING.store(false, Ordering::SeqCst);

		// Give the task some time to clean up and exit
		sleep(Duration::from_millis(100));

		// Call stop_camera to ensure the camera streaming is stopped
		if !self.stop_camera() {
			log::error!("Failed to stop camera streaming");
			// Continue anyway to clean up resources
		}

		log::info!("Camera task stopped successfully");
		true
	}

	/// Tests the camera by streaming to the LCD until the user presses Continue
	///
	/// This function streams a low-resolution camera feed to a 300x300 area
	/// on the LCD display for testing purposes.
	pub fn test_camera(&self, lcd: &MutexGuard<TFT>, touch: &MutexGuard<TouchScreen>, flash: &MutexGuard<FlashLED>) {
		log::debug!("Testing camera streaming...");

		let mut flash_enabled = false;
		let mut streaming_enabled = true;
		let mut test_complete = false;

		// Start the camera
		if !self.start_camera() {
			log::error!("Failed to start camera");
			return;
		}

		// Start camera streaming with low resolution (QVGA - 0)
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

		// Button dimensions and positions
		let button_width = 160;
		let button_height = 50;
		let button_spacing = 10;

		// Calculate positions for three buttons stacked vertically
		let flash_button_x = (screen_width - button_width) / 2;
		let flash_button_y = screen_height - 3 * button_height - 2 * button_spacing - 50;

		let stream_button_x = (screen_width - button_width) / 2;
		let stream_button_y = flash_button_y + button_height + button_spacing;

		let continue_button_x = (screen_width - button_width) / 2;
		let continue_button_y = stream_button_y + button_height + button_spacing;

		// Draw initial button states
		Self::draw_flash_button(
			lcd,
			flash_button_x as i16,
			flash_button_y as i16,
			button_width as i16,
			button_height as i16,
			flash_enabled,
		);

		Self::draw_stream_button(
			lcd,
			stream_button_x as i16,
			stream_button_y as i16,
			button_width as i16,
			button_height as i16,
			streaming_enabled,
		);

		Self::draw_continue_button(
			lcd,
			continue_button_x as i16,
			continue_button_y as i16,
			button_width as i16,
			button_height as i16,
		);

		// Stream until user presses continue
		while !test_complete {
			// Only get frames if streaming is enabled
			if streaming_enabled {
				if let Some((buffer, size)) = self.get_frame() {
					// Display the frame on the LCD
					unsafe {
						lcd.display_jpeg(buffer, size, display_x, display_y);
					}
				}
			}

			// Check for touch input
			let mut touch_x = 0;
			let mut touch_y = 0;
			if touch.touched(&mut touch_x, &mut touch_y) {
				// Check if touch is within flash button bounds
				if touch.is_button_pressed(
					flash_button_x,
					flash_button_y,
					button_width,
					button_height,
					touch_x,
					touch_y,
				) {
					// Toggle flash state
					flash_enabled = !flash_enabled;

					if flash_enabled {
						flash.turn_on();
					} else {
						flash.turn_off();
					}

					// Redraw flash button with new state
					Self::draw_flash_button(
						lcd,
						flash_button_x as i16,
						flash_button_y as i16,
						button_width as i16,
						button_height as i16,
						flash_enabled,
					);

					// Small debounce delay
					unsafe { delay_ms(200) };
				}
				// Check if touch is within stream button bounds
				else if touch.is_button_pressed(
					stream_button_x,
					stream_button_y,
					button_width,
					button_height,
					touch_x,
					touch_y,
				) {
					// Toggle streaming state
					streaming_enabled = !streaming_enabled;

					// Small delay to show the button press
					unsafe { delay_ms(200) };

					// Actually start or stop the camera streaming
					if streaming_enabled {
						// Clear the camera area
						lcd.fill_rect(display_x, display_y, 300, 300, 0x0000);

						// Start streaming
						if !self.start_streaming(0) {
							log::error!("Failed to restart camera streaming");
							// Show error message on screen
							lcd.draw_string_center(
								"Failed to start stream",
								(screen_width / 2) as i16,
								(screen_height / 2) as i16,
								1,
								0xF800, // Red
								0x0000, // Black background
							);
						} else {
							log::debug!("Camera streaming restarted");
						}
					} else {
						// Stop streaming
						if !self.stop_streaming() {
							log::error!("Failed to stop camera streaming");
							// Show error message on screen
							lcd.draw_string_center(
								"Failed to stop stream",
								(screen_width / 2) as i16,
								(screen_height / 2) as i16,
								1,
								0xF800, // Red
								0x0000, // Black background
							);
						} else {
							log::debug!("Camera streaming stopped");
							// Clear the camera area and show a message
							lcd.fill_rect(display_x, display_y, 300, 300, 0x0000);
							lcd.draw_string_center(
								"Camera Stopped",
								(screen_width / 2) as i16,
								(screen_height / 2) as i16,
								1,
								0xFFFF, // White
								0x0000, // Black background
							);
						}
					}

					// Redraw stream button with new state
					Self::draw_stream_button(
						lcd,
						stream_button_x as i16,
						stream_button_y as i16,
						button_width as i16,
						button_height as i16,
						streaming_enabled,
					);

					// Small debounce delay
					unsafe { delay_ms(200) };
				}
				// Check if touch is within continue button bounds
				else if touch.is_button_pressed(
					continue_button_x,
					continue_button_y,
					button_width,
					button_height,
					touch_x,
					touch_y,
				) {
					// Small delay to show the button press
					unsafe { delay_ms(200) };

					// Set flag to exit the loop
					test_complete = true;
				}
			}

			// Small delay to prevent CPU hogging
			unsafe { delay_ms(10) };
		}

		// Ensure flash is off when test ends
		if flash_enabled {
			flash.turn_off();
		}

		// Make sure streaming is stopped
		if streaming_enabled {
			// Stop streaming
			if !self.stop_streaming() {
				log::error!("Failed to stop camera streaming");
			}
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

	/// Helper function to draw the continue button
	fn draw_continue_button(lcd: &MutexGuard<TFT>, x: i16, y: i16, width: i16, height: i16) {
		// Button colors
		let bg_color = 0x07E0; // Green
		let text_color = 0x0000; // Black text

		// Draw button background
		lcd.fill_rect(x, y, width, height, bg_color);
		lcd.draw_rect(x, y, width, height, 0x0000); // Black border

		// Draw button text
		let text = "Continue";
		let text_x = x + (width / 2);
		let text_y = y + (height / 2) - 8;
		lcd.draw_string_center(text, text_x, text_y, 1, text_color, bg_color);
	}

	/// Helper function to draw the stream toggle button
	fn draw_stream_button(lcd: &MutexGuard<TFT>, x: i16, y: i16, width: i16, height: i16, enabled: bool) {
		// Button colors
		let bg_color = if enabled {
			0x001F // Blue when streaming
		} else {
			0xF800 // Red when stopped
		};
		let text_color = 0xFFFF; // White text

		// Draw button background
		lcd.fill_rect(x, y, width, height, bg_color);
		lcd.draw_rect(x, y, width, height, 0x0000); // Black border

		// Draw button text
		let text = if enabled {
			"Stop Stream"
		} else {
			"Start Stream"
		};
		let text_x = x + (width / 2);
		let text_y = y + (height / 2) - 8;
		lcd.draw_string_center(text, text_x, text_y, 1, text_color, bg_color);
	}


}
