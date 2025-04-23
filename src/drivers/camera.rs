//! Camera driver module
//!
//! This module provides a safe Rust interface to the camera hardware.
use core::sync::atomic::{AtomicBool, Ordering};

use crate::utils::mutex::MutexGuard;
use crate::drivers::lcd::TFT;

extern "C" {
	// Camera functions
	fn setup_camera() -> bool;
    fn camera_start_streaming(resolution: u8) -> bool;
    fn camera_stop_streaming() -> bool;
    fn camera_get_frame(buffer: *mut *mut u8, size: *mut u32) -> bool;

	// Utilities
	fn millis() -> u32;
	fn delay_ms(ms: u32);
}

static CAMERA_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for Camera functionality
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
			unsafe {
				if setup_camera() {
					CAMERA_SETUP.store(true, Ordering::Relaxed);
					log::debug!("Camera initialized successfully");
				} else {
					log::error!("Failed to initialize camera");
				}
			}
		}

		Camera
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
			log::debug!("Got frame: {} bytes", size);
            Some((buffer, size))
        } else {
			log::debug!("No frame available");
            None
        }
    }

	/// Tests the camera by streaming to the LCD for 60 seconds
	///
	/// This function streams a low-resolution camera feed to a 300x300 area
	/// on the LCD display for testing purposes.
	pub fn test_camera(&self, lcd: &MutexGuard<TFT>) {
		log::debug!("Testing camera streaming...");
		
		// Start camera streaming with low resolution (QQVGA - 0)
		if !self.start_streaming(0) {
			log::error!("Failed to start camera streaming");
			return;
		}
		
		log::debug!("Camera streaming started, displaying for 60 seconds");
		
		// Calculate center position for 300x300 display area
		let screen_width = lcd.get_width() as i32;
		let screen_height = lcd.get_height() as i32;
		let display_x = ((screen_width - 300) / 2) as i16;
		let display_y = ((screen_height - 300) / 2) as i16;
		
		// Stream for 60 seconds
		let start_time = unsafe { millis() };
		let duration = 60 * 1000; // 60 seconds in milliseconds
		
		while unsafe { millis() } - start_time < duration {
			// Get a frame from the camera
			if let Some((buffer, size)) = self.get_frame() {
				// Check if the data is valid
				if size >= 2 && unsafe { *buffer.offset(0) == 0xFF && *buffer.offset(1) == 0xD8 } {
					// Valid JPEG image (starts with JPEG SOI marker)
					log::debug!("Valid JPEG image received");
				} else {
					log::error!("Invalid JPEG image received");
					continue;
				}

				// Display the frame on the LCD
				lcd.display_jpeg(
					buffer, 
					size, 
					display_x, 
					display_y, 
				);
			}
			
			// Small delay to prevent CPU hogging
			unsafe { delay_ms(10) };
		}
		
		// Stop streaming
		if !self.stop_streaming() {
			log::error!("Failed to stop camera streaming");
		}
		
		log::debug!("Camera test completed");
	}
}
