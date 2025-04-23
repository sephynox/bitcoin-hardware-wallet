//! Camera driver module
//!
//! This module provides a safe Rust interface to the camera hardware.
use core::sync::atomic::{AtomicBool, Ordering};

extern "C" {
	// Camera functions
	fn setup_camera() -> bool;
	fn camera_stream_to_lcd(duration_ms: u32) -> bool;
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

	/// Tests the camera by streaming to the LCD for a specified duration
	///
	/// This function streams the camera feed to the LCD display for testing
	/// purposes.
	pub fn test_camera(&self) {
		log::debug!("Testing camera...");

		// Stream camera to display for 5 seconds
		let success = unsafe { camera_stream_to_lcd(6000000) };

		if success {
			log::debug!("Camera test completed successfully");
		} else {
			log::error!("Camera test failed");
		}
	}
}
