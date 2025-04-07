/// Camera driver module
/// 
/// This module provides a safe Rust interface to the camera hardware.

extern "C" {
    // Camera functions
    fn setup_camera() -> bool;
    fn camera_stream_to_lcd(duration_ms: u32) -> bool;
}

/// Safe wrapper for Camera functionality
pub struct Camera;

impl Camera {
    /// Creates a new Camera instance
    pub fn new() -> Self {
        Camera
    }

    /// Initializes the camera hardware
    /// 
    /// # Returns
    /// `true` if initialization was successful, `false` otherwise
    pub fn initialize(&self) -> bool {
        unsafe { setup_camera() }
    }

    /// Tests the camera by streaming to the LCD for a specified duration
    /// 
    /// This function streams the camera feed to the LCD display for testing purposes.
    pub fn test_camera(&self) {
        log::info!("Testing camera...");

        // Stream camera to display for 5 seconds
        let success = unsafe { camera_stream_to_lcd(5000) };

        if success {
            log::info!("Camera test completed successfully");
        } else {
            log::error!("Camera test failed");
        }
    }
}
