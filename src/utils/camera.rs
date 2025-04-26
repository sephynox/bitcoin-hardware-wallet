//! Camera controller for handling camera functionality
//!
//! This module provides a controller for managing camera operations
//! including initialization, streaming, and frame processing.

use alloc::sync::Arc;
use alloc::time::Duration;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::camera::{Camera, CameraAutofocusMode};
use crate::drivers::lcd::TFT;
use crate::utils::mutex::Mutex;
use crate::utils::thread;

/// Controller for camera operations
#[derive(Clone)]
pub struct CameraController {
    /// Camera instance
    camera: Arc<Mutex<Camera>>,
    /// LCD display instance
    lcd: Arc<Mutex<TFT>>,
    /// Flag to track if camera is streaming
    is_streaming: Arc<AtomicBool>,
    /// Flag to control the camera thread
    camera_thread_running: Arc<AtomicBool>,
}

impl CameraController {
    /// Create a new camera controller
    pub fn new(
        camera: Arc<Mutex<Camera>>,
        lcd: Arc<Mutex<TFT>>,
    ) -> Self {
        Self {
            camera,
            lcd,
            is_streaming: Arc::new(AtomicBool::new(false)),
            camera_thread_running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Initialize the camera and start streaming
    pub fn start_camera(&self) -> bool {
        // Get the camera mutex
        let camera_guard = match self.camera.lock() {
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

        // Try to start streaming with QQVGA resolution (320x240)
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
        self.is_streaming.store(true, Ordering::SeqCst);
        // Set thread running flag
        self.camera_thread_running.store(true, Ordering::SeqCst);

        true
    }

    /// Stop the camera and streaming
    pub fn stop_camera(&self) {
        // Stop the camera thread first
        self.camera_thread_running.store(false, Ordering::SeqCst);

        // Give the thread a moment to exit
        crate::utils::delay::sleep(Duration::from_millis(100));

        // Stop camera streaming if active
        if self.is_streaming.load(Ordering::SeqCst) {
            // Try to get the camera mutex with a timeout
            let camera_result = self.camera.try_lock();

            match camera_result {
                Ok(camera_guard) => {
                    // First try to stop streaming normally
                    if !camera_guard.stop_streaming() {
                        log::error!("Failed to stop camera streaming, attempting reset");
                    }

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
                        if let Ok(camera_guard) = self.camera.try_lock() {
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

            self.is_streaming.store(false, Ordering::SeqCst);
        }
    }

    /// Check if camera is streaming
    pub fn is_streaming(&self) -> bool {
        self.is_streaming.load(Ordering::SeqCst)
    }

    /// Start camera processing thread with a callback for frame processing
    pub fn start_camera_thread<F>(&self, frame_processor: F)
    where
        F: Fn(*mut u8, u32, &TFT) + Send + 'static,
    {
        let camera = Arc::clone(&self.camera);
        let lcd = Arc::clone(&self.lcd);
        let running = Arc::clone(&self.camera_thread_running);

        // Camera feed dimensions (QQVGA resolution)
        let camera_width = 320;
        let camera_height = 240;

        // Use the full camera resolution
        let display_width = camera_width;

        // Screen and UI dimensions
        let screen_width = 480;
        let header_height = 60;

        // Horizontal position: center the 320px wide image on the 480px wide screen
        // This will be 80, centering the image
        let display_x = (screen_width - display_width) / 2;
        // Vertical position: position the camera feed to align with the camera area
        // The camera area starts at header_height (60px) and is now 240px tall
        let display_y = header_height;

        // Import TouchScreen
        use crate::drivers::touch::TouchScreen;

        // Create a touch screen instance
        let touch = TouchScreen::new();

        // Track last autofocus time to prevent too frequent refocusing
        let mut last_autofocus_time = 0;
        // Minimum time between autofocus operations in milliseconds
        let autofocus_cooldown_ms = 1000;

        // Spawn a new thread for camera processing with a larger stack
        thread::Builder::new()
            .name("camera_thread".to_string())
            .stack_size(64 * 1024) // 64KB stack
            .spawn(move || {
                log::debug!("Camera thread started");

                // Try to acquire the camera mutex with a timeout and retry logic
                let camera_guard = camera.lock().expect("Failed to acquire camera mutex");
                // Counter for mutex retry attempts
                let mut mutex_retry_count = 0;

                // Loop until the running flag is set to false
                while running.load(Ordering::SeqCst) {
                    // Process touch events first
                    Self::handle_touch_events(
                        &touch,
                        &camera_guard,
                        &lcd,
                        display_x,
                        display_y,
                        camera_width,
                        camera_height,
                        &mut last_autofocus_time,
                        autofocus_cooldown_ms
                    );

                    // Process camera frame
                    Self::process_camera_frame(
                        &camera_guard,
                        &lcd,
                        &mut mutex_retry_count,
                        display_x,
                        display_y,
                        &frame_processor
                    );

                    // This helps maintain touch responsiveness
                    crate::utils::delay::sleep(Duration::from_millis(50));
                }
            })
            .expect("Failed to spawn camera thread");
    }

    /// Handle touch events for the camera feed
    fn handle_touch_events(
        touch: &crate::drivers::touch::TouchScreen,
        camera: &Camera,
        lcd: &Arc<Mutex<TFT>>,
        display_x: i32,
        display_y: i32,
        camera_width: i32,
        camera_height: i32,
        last_autofocus_time: &mut u64,
        autofocus_cooldown_ms: u64,
    ) {
        // Check for touch events
        let mut touch_x = 0;
        let mut touch_y = 0;
        if touch.touched(&mut touch_x, &mut touch_y) {
            // Define the camera feed area boundaries
            let feed_x_min = display_x;
            let feed_x_max = display_x + camera_width;
            let feed_y_min = display_y;
            let feed_y_max = display_y + camera_height;

            // Check if touch is within the camera feed area
            if touch_x >= feed_x_min as i32 && touch_x <= feed_x_max as i32 &&
               touch_y >= feed_y_min as i32 && touch_y <= feed_y_max as i32 {

                // Get current time
                let current_time = unsafe { crate::millis() as u64 };

                // Check if enough time has passed since last autofocus
                if current_time - *last_autofocus_time >= autofocus_cooldown_ms {
                    // Update last autofocus time
                    *last_autofocus_time = current_time;

                    // Log the touch event
                    log::info!("Touch detected on camera feed at ({}, {}), triggering autofocus", touch_x, touch_y);

                    // Trigger single autofocus
                    if !camera.set_autofocus(crate::drivers::camera::CameraAutofocusMode::Single) {
                        log::error!("Failed to trigger autofocus");
                    } else {
                        log::debug!("Autofocus triggered successfully");

                        // Draw a semi-transparent focus indicator
                        if let Ok(lcd_guard) = lcd.try_lock() {
                            Self::draw_focus_indicator(&lcd_guard, touch_x as i16, touch_y as i16);
                        }
                    }
                }
            }
        }
    }

    /// Process a camera frame
    fn process_camera_frame<F>(
        camera_guard: &Camera,
        lcd: &Arc<Mutex<TFT>>,
        mutex_retry_count: &mut u32,
        display_x: i32,
        display_y: i32,
        frame_processor: &F,
    ) where
        F: Fn(*mut u8, u32, &TFT) + Send + 'static,
    {
        // Use a block to ensure mutex guards are dropped
        {
            // Get LCD guard with timeout and retry logic
            let lcd_guard = match lcd.try_lock() {
                Ok(guard) => {
                    // Reset retry counter on success
                    *mutex_retry_count = 0;
                    guard
                },
                Err(_) => {
                    *mutex_retry_count += 1;
                    log::warn!("LCD mutex is locked, skipping frame (retry: {})", mutex_retry_count);

                    // If we've tried too many times, force a longer delay
                    if *mutex_retry_count > 5 {
                        log::warn!("Too many LCD mutex retries, taking a break");
                        // Take a longer break to allow other threads to release the mutex
                        crate::utils::delay::sleep(Duration::from_millis(500));
                        *mutex_retry_count = 0;
                    } else {
                        // Normal short delay
                        crate::utils::delay::sleep(Duration::from_millis(100));
                    }
                    return;
                }
            };

            // Try to get a frame from the camera and display it directly
            if let Some((buffer_ptr, size)) = camera_guard.get_frame() {
                // Always display the frame on the LCD
                unsafe {
                    lcd_guard.display_jpeg(buffer_ptr, size, display_x as i16, display_y as i16);
                }

                // Call the frame processor with the buffer and LCD
                frame_processor(buffer_ptr, size, &lcd_guard);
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

        let mut prev_x = x + (radius as f32 * (start_angle * std::f32::consts::PI / 180.0).cos()) as i16;
        let mut prev_y = y + (radius as f32 * (start_angle * std::f32::consts::PI / 180.0).sin()) as i16;

        for i in 1..=segments {
            let angle = start_angle + i as f32 * angle_step;
            let rad_angle = angle * std::f32::consts::PI / 180.0;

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