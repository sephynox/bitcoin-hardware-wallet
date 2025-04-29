//! Camera service module
//!
//! This module provides a high-level interface for camera operations
//! including initialization, streaming, and frame processing.

use alloc::sync::Arc;
use alloc::time::Duration;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::camera::{Camera, CameraAutofocusMode, CameraFormat, CameraResolution};
use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;
use crate::utils::mutex::Mutex;

/// Controller for camera operations
#[derive(Clone)]
pub struct CameraController {
    /// Camera instance
    camera: Arc<Mutex<Camera>>,
    /// LCD display instance
    lcd: Arc<Mutex<TFT>>,
    /// Touch screen instance
    touch: Arc<Mutex<TouchScreen>>,
    /// Flag to track if camera is streaming
    is_streaming: Arc<AtomicBool>,
    /// Flag to control the camera thread
    camera_thread_running: Arc<AtomicBool>,
    /// Camera resolution
    resolution: CameraResolution,
}

impl CameraController {
    /// Create a new camera controller
    pub fn new(
        camera: Arc<Mutex<Camera>>,
        lcd: Arc<Mutex<TFT>>,
        touch: Arc<Mutex<TouchScreen>>,
        resolution: CameraResolution,
    ) -> Self {
        Self {
            camera,
            lcd,
            touch,
            resolution,
            is_streaming: Arc::new(AtomicBool::new(false)),
            camera_thread_running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Get the camera resolution
    pub fn get_resolution(&self) -> CameraResolution {
        self.resolution
    }

    /// Initialize the camera and start streaming
    pub fn start_camera(&self) -> bool {
        // Get the camera mutex
        let camera_guard = match self
            .camera
            .lock()
        {
            Ok(guard) => guard,
            Err(_) => {
                log::error!("Failed to acquire camera mutex");
                return false;
            }
        };

        // First make sure camera is initialized
        if !camera_guard.start_camera() {
            log::error!("Failed to initialize camera");
            return false;
        }

        // Set resolution
        if !camera_guard.set_picture_resolution(self.resolution, CameraFormat::RGB565) {
            log::error!("Failed to set camera resolution");
            return false;
        }

        // Try to start streaming with QGA resolution (320x240)
        if !camera_guard.start_streaming(0) {
            log::error!("Failed to start camera streaming");
            return false;
        }

        // Set autofocus mode
        if !camera_guard.set_autofocus(CameraAutofocusMode::Persistent) {
            log::error!("Failed to set autofocus mode");
            return false;
        }

        drop(camera_guard);

        // Set streaming flag
        self.is_streaming
            .store(true, Ordering::SeqCst);
        // Set thread running flag
        self.camera_thread_running
            .store(true, Ordering::SeqCst);

        true
    }

    /// Stop the camera and streaming
    pub fn stop_camera(&self) {
        // Stop the camera thread first
        self.camera_thread_running
            .store(false, Ordering::SeqCst);

        // Give the thread a moment to exit
        crate::utils::delay::sleep(Duration::from_millis(100));

        // Stop camera streaming if active
        if self
            .is_streaming
            .load(Ordering::SeqCst)
        {
            // Try to get the camera mutex with a timeout
            let camera_result = self
                .camera
                .try_lock();

            match camera_result {
                Ok(camera_guard) => {
                    if !camera_guard.stop_camera() {
                        log::error!("Failed to close camera, attempting reset");
                    }

                    // Guard is dropped here
                }
                Err(_) => {
                    log::error!("Could not acquire camera mutex to stop streaming");
                    // Try again with a longer timeout
                    for _ in 0..5 {
                        crate::utils::delay::sleep(Duration::from_millis(100));
                        if let Ok(camera_guard) = self
                            .camera
                            .try_lock()
                        {
                            if !camera_guard.stop_streaming() {
                                log::error!("Failed to stop camera streaming on retry");
                            }
                            if !camera_guard.stop_camera() {
                                log::error!("Failed to close camera on retry");
                            }
                            break;
                        }
                    }
                }
            }

            self.is_streaming
                .store(false, Ordering::SeqCst);
        }
    }

    /// Check if camera is streaming
    pub fn is_streaming(&self) -> bool {
        self.is_streaming
            .load(Ordering::SeqCst)
    }

    /// Start camera processing thread with a callback for frame processing
    ///
    /// # Arguments
    ///
    /// * `display_x` - X position to display the camera feed
    /// * `display_y` - Y position to display the camera feed
    /// * `frame_processor` - Callback function to process each frame
    pub fn start_camera_thread<F>(&self, display_x: i16, display_y: i16, frame_processor: F)
    where
        F: Fn(*mut u8, u32) + Send + 'static,
    {
        // Get the camera mutex
        let camera_guard = match self
            .camera
            .lock()
        {
            Ok(guard) => guard,
            Err(_) => {
                log::error!("Failed to acquire camera mutex");
                return;
            }
        };

        // Camera feed dimensions
        let (camera_width, camera_height) = self
            .resolution
            .into();

        // Create a wrapper for the frame processor that handles LCD access and display
        let touch_clone = Arc::clone(&self.touch);
        let lcd_clone = Arc::clone(&self.lcd);
        let camera_clone = Arc::clone(&self.camera);
        let processor_wrapper = move |buffer_ptr: *mut u8, size: u32| {
            {
                // Try to get LCD guard with timeout and retry logic
                let lcd_guard = match lcd_clone.try_lock() {
                    Ok(guard) => guard,
                    Err(_) => {
                        log::warn!("LCD mutex is locked, skipping frame processing");
                        return;
                    }
                };

                unsafe {
                    // Display the frame on the LCD
                    lcd_guard.display_jpeg(buffer_ptr, size, display_x, display_y);
                }

                // Handle touch events for autofocus - pass the already locked LCD guard
                if let Ok(camera_guard) = camera_clone.try_lock() {
                    Self::handle_touch_events(
                        &touch_clone,
                        &camera_guard,
                        &lcd_guard, // Pass the already locked LCD guard
                        display_x as i32,
                        display_y as i32,
                        camera_width as i32,
                        camera_height as i32,
                    );
                }
            }

            // Call the user's frame processor with the buffer
            frame_processor(buffer_ptr, size);
        };

        // Start the camera task with our processor wrapper
        if !camera_guard.start_camera_task_with_processor(self.resolution, processor_wrapper) {
            log::error!("Failed to start camera task with processor");
        } else {
            // Set thread running flag
            self.camera_thread_running
                .store(true, Ordering::SeqCst);
        }
    }

    /// Handle touch events for the camera feed
    fn handle_touch_events(
        touch: &Arc<Mutex<TouchScreen>>,
        camera: &Camera,
        lcd_guard: &TFT, // Already locked LCD guard
        display_x: i32,
        display_y: i32,
        camera_width: i32,
        camera_height: i32,
    ) {
        // Get touch guard. We can just unwrap here as the slint backend
        // is designed to give priority to application tasks.
        let touch_guard = touch
            .lock()
            .unwrap();

        // Check for touch events
        let mut touch_x = 0;
        let mut touch_y = 0;
        if touch_guard.touched(&mut touch_x, &mut touch_y) {
            // Define the camera feed area boundaries
            let feed_x_min = display_x;
            let feed_x_max = display_x + camera_width;
            let feed_y_min = display_y;
            let feed_y_max = display_y + camera_height;

            // Check if touch is within the camera feed area
            if touch_x >= feed_x_min
                && touch_x <= feed_x_max
                && touch_y >= feed_y_min
                && touch_y <= feed_y_max
            {
                // Log the touch event
                log::info!(
                    "Touch detected on camera feed at ({}, {}), triggering autofocus",
                    touch_x,
                    touch_y
                );

                // Trigger single autofocus immediately on every touch
                if !camera.set_autofocus(crate::drivers::camera::CameraAutofocusMode::Single) {
                    log::error!("Failed to trigger autofocus");
                } else {
                    // Draw focus indicator directly with the provided LCD guard
                    Self::draw_focus_indicator(lcd_guard, touch_x as i16, touch_y as i16);
                }
            }
        }
    }

    /// Draw a semi-transparent focus indicator
    fn draw_focus_indicator(lcd: &TFT, x: i16, y: i16) {
        // Use a transaction to ensure all drawing operations are atomic
        TFT::draw_transaction(|| {
            // Draw concentric circles for focus indicator
            // Outer circle - semi-transparent effect by using a dashed pattern
            for i in 0..8 {
                let angle_start = i as f32 * 45.0;
                let angle_end = angle_start + 22.5;
                Self::draw_arc(lcd, x, y, 30, angle_start, angle_end, 0xFFFF); // White
            }

            // Middle circle - semi-transparent effect by using a dashed pattern
            for i in 0..6 {
                let angle_start = (i as f32 * 60.0) + 30.0;
                let angle_end = angle_start + 30.0;
                Self::draw_arc(lcd, x, y, 20, angle_start, angle_end, 0xFFFF); // White
            }

            // Inner circle - solid
            lcd.draw_circle(x, y, 10, 0xFFFF); // White

            // Center dot
            lcd.fill_circle(x, y, 2, 0xFFFF); // White
        });
    }

    /// Helper function to draw an arc (part of a circle)
    fn draw_arc(lcd: &TFT, x: i16, y: i16, radius: i16, start_angle: f32, end_angle: f32, color: u16) {
        let segments = 20;
        let angle_step = (end_angle - start_angle) / segments as f32;

        let mut prev_x = x + (radius as f32 * (start_angle * core::f32::consts::PI / 180.0).cos()) as i16;
        let mut prev_y = y + (radius as f32 * (start_angle * core::f32::consts::PI / 180.0).sin()) as i16;

        for i in 1..=segments {
            let angle = start_angle + i as f32 * angle_step;
            let rad_angle = angle * core::f32::consts::PI / 180.0;

            let curr_x = x + (radius as f32 * rad_angle.cos()) as i16;
            let curr_y = y + (radius as f32 * rad_angle.sin()) as i16;

            lcd.draw_line(prev_x, prev_y, curr_x, curr_y, color);

            prev_x = curr_x;
            prev_y = curr_y;
        }
    }

    /// Get a reference to the camera
    pub fn camera(&self) -> Arc<Mutex<Camera>> {
        Arc::clone(&self.camera)
    }

    /// Get a reference to the LCD
    pub fn lcd(&self) -> Arc<Mutex<TFT>> {
        Arc::clone(&self.lcd)
    }

    /// Get a reference to the camera thread running flag
    pub fn camera_thread_running(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.camera_thread_running)
    }
}