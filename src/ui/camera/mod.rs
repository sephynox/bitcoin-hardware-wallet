//! Camera management module
//! 
//! This module handles camera initialization, streaming, and frame processing.

use alloc::sync::Arc;
use alloc::time::Duration;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::camera::Camera;
use crate::drivers::lcd::TFT;
use crate::utils::mutex::Mutex;
use crate::utils::thread;

/// Camera manager for handling camera functionality
#[derive(Clone)]
pub struct CameraManager {
    /// Camera instance
    camera: Arc<Mutex<Camera>>,
    /// LCD display instance
    lcd: Arc<Mutex<TFT>>,
    /// Flag to track if camera is streaming
    is_streaming: Arc<AtomicBool>,
    /// Flag to control the camera thread
    camera_thread_running: Arc<AtomicBool>,
}

impl CameraManager {
    /// Create a new camera manager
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

        drop(camera_guard);

        // Set streaming flag
        self.is_streaming.store(true, Ordering::SeqCst);
        // Set thread running flag
        self.camera_thread_running.store(true, Ordering::SeqCst);

        // Start the camera processing thread
        self.start_camera_thread();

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

    /// Start camera processing thread
    fn start_camera_thread(&self) {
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

        // Spawn a new thread for camera processing with much larger stack
        // Increase stack size to 256KB to prevent stack overflow during QR code detection
        thread::Builder::new()
            .name("camera_thread".to_string())
            .stack_size(256 * 1024) // 256KB stack
            .spawn(move || {
                log::debug!("Camera thread started");

                // Try to acquire the camera mutex with a timeout and retry logic
                let camera_guard = match camera.try_lock() {
                    Ok(guard) => guard,
                    Err(_) => {
                        // Log the error and retry a few times
                        log::warn!("Failed to acquire camera mutex, retrying...");
                        
                        // Use a loop instead of for to allow breaking with a value
                        let mut retry = 1;
                        let guard = loop {
                            // Sleep for an increasing amount of time
                            crate::utils::delay::sleep(Duration::from_millis(100 * retry));
                            
                            // Try again
                            match camera.try_lock() {
                                Ok(guard) => {
                                    log::debug!("Acquired camera mutex after {} retries", retry);
                                    break guard;
                                },
                                Err(_) => {
                                    if retry >= 5 {
                                        // Last retry failed, panic with a clear message
                                        log::error!("Failed to acquire camera mutex after 5 retries");
                                        panic!("Failed to acquire camera mutex after 5 retries");
                                    }
                                    retry += 1;
                                }
                            }
                        };
                        
                        guard
                    }
                };

                // Counter for frame processing (process every N frames)
                let mut frame_counter = 0;
                // How often to process frames for QR detection (every 15 frames - reduced frequency to prevent stack overflow)
                const QR_DETECTION_INTERVAL: u32 = 15; // Increased interval to reduce processing frequency
                // Counter for mutex retry attempts
                let mut mutex_retry_count = 0;

                // Loop until the running flag is set to false
                while running.load(Ordering::SeqCst) {
                    // Use a block to ensure mutex guards are dropped
                    {
                        // Get LCD guard with timeout and retry logic
                        let lcd_guard = match lcd.try_lock() {
                            Ok(guard) => {
                                // Reset retry counter on success
                                mutex_retry_count = 0;
                                guard
                            },
                            Err(_) => {
                                mutex_retry_count += 1;
                                log::warn!("LCD mutex is locked, skipping frame (retry: {})", mutex_retry_count);

                                // If we've tried too many times, force a longer delay
                                if mutex_retry_count > 5 {
                                    log::warn!("Too many LCD mutex retries, taking a break");
                                    // Take a longer break to allow other threads to release the mutex
                                    crate::utils::delay::sleep(Duration::from_millis(500));
                                    mutex_retry_count = 0;
                                } else {
                                    // Normal short delay
                                    crate::utils::delay::sleep(Duration::from_millis(100));
                                }
                                continue;
                            }
                        };

                        // Try to get a frame from the camera and display it directly
                        if let Some((buffer_ptr, size)) = camera_guard.get_frame() {
                            // Always display the frame on the LCD
                            unsafe {
                                lcd_guard.display_jpeg(buffer_ptr, size, display_x as i16, display_y as i16);
                            }

                            // Process only every N frames for QR detection
                            if frame_counter % QR_DETECTION_INTERVAL == 0 {
                                // Log that we're skipping QR detection for now to prevent stack overflow
                                log::debug!("QR detection temporarily disabled to prevent stack overflow");

                                // TODO: Implement a more memory-efficient QR detection algorithm
                                // For now, we'll just display a message on the screen

                                // Draw a message on the screen to inform the user
                                let message_x = (screen_width / 2) as i16;
                                let message_y = display_y as i16 + camera_height as i16 + 20;

                                lcd_guard.draw_string_center(
                                    "QR Detection Disabled",
                                    message_x,
                                    message_y,
                                    2, // Larger font for visibility
                                    0xFFFF, // White text
                                    0x0000, // Black background
                                );

                                lcd_guard.draw_string_center(
                                    "Please enter address manually",
                                    message_x,
                                    message_y + 30,
                                    1, // Normal font
                                    0xFFFF, // White text
                                    0x0000, // Black background
                                );

                                // Small delay to ensure UI responsiveness
                                crate::utils::delay::sleep(Duration::from_millis(10));
                            }

                            // Increment the frame counter
                            frame_counter = (frame_counter + 1) % 1000; // Prevent overflow
                        }
                    }

                    // This helps maintain touch responsiveness
                    crate::utils::delay::sleep(Duration::from_millis(50));
                }
            })
            .expect("Failed to spawn camera thread");
    }
}
