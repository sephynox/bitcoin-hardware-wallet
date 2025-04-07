#![no_std]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]

mod colors;
mod drivers;

use core::cell::RefCell;
use core::ffi::c_void;
use core::fmt::Write;
use core::panic::PanicInfo;

use log::{Level, LevelFilter, Metadata, Record};
use spin::Mutex;

extern "C" {
    fn serial_println(msg: *const u8);
    fn debug_println(level: u8, msg: *const u8);
    fn setup_serial();
    fn millis() -> u32;
    fn delay_ms(ms: u32);
    fn disable_watchdog_timer();

    // LCD functions
    fn setup_lcd();
    fn lcd_fill_screen(color: u32);
    fn lcd_draw_line(x0: i16, y0: i16, x1: i16, y1: i16, color: u32);
    fn lcd_set_text_color(color: u32);
    fn lcd_set_text_size(size: u32);
    fn lcd_set_cursor(x: u32, y: u32);
    fn lcd_print_text(text: *const u8);
    fn lcd_start_write();
    fn lcd_end_write();
    fn lcd_begin_transaction();
    fn lcd_end_transaction();
    fn lcd_draw_rgb_bitmap(x: i16, y: i16, bitmap: *const u16, w: i16, h: i16);
    fn lcd_get_width() -> u32;
    fn lcd_get_height() -> u32;

    // Touch screen functions
    fn setup_touch();
    fn touch_screen_has_signal() -> bool;
    fn touch_screen_touched(x: *mut i32, y: *mut i32) -> bool;
    fn touch_screen_released() -> bool;
    fn touch_draw_button(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: *const i8,
        color: u32,
        text_color: u32,
    ) -> bool;
    fn touch_is_button_pressed(x: i32, y: i32, w: i32, h: i32, touch_x: i32, touch_y: i32) -> bool;

    // SD card functions
    fn setup_sd_card() -> bool;
    fn sd_card_open_file(filename: *const u8, len: u8) -> bool;
    fn sd_card_read_bytes(buffer: *mut u8, len: usize) -> bool;
    fn sd_card_close_file();

    // Flash LED functions
    fn setup_flash();
    fn flash_on();
    fn flash_off();
    fn flash_pulse(duration_ms: u32);

    // Camera functions
    fn setup_camera() -> bool;
    fn camera_stream_to_lcd(duration_ms: u32) -> bool;

    // Utilities
    fn esp_twdt_reset();
    fn esp_twdt_delete(handle: *mut c_void);
}

#[cfg(test)]
fn test_runner(_tests: &[&dyn Fn()]) {}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        serial_println(b"[Rust] PANIC occurred!\0".as_ptr());
    }
    loop {}
}

#[cfg(debug_assertions)]
pub const DEBUG_MODE: bool = true;
#[cfg(not(debug_assertions))]
pub const DEBUG_MODE: bool = false;

/// Logger implementation for Arduino
static LOGGER: ArduinoLogger = ArduinoLogger;

// Add this helper struct for writing to a byte buffer
struct BufferWriter<'a> {
    buffer: &'a mut [u8],
    pos: usize,
}

impl<'a> BufferWriter<'a> {
    fn new(buffer: &'a mut [u8]) -> Self {
        BufferWriter { buffer, pos: 0 }
    }
}

impl<'a> core::fmt::Write for BufferWriter<'a> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let remaining = self.buffer.len() - self.pos;
        let bytes = s.as_bytes();
        let len = bytes.len().min(remaining);

        if len > 0 {
            self.buffer[self.pos..self.pos + len].copy_from_slice(&bytes[..len]);
            self.pos += len;
        }
        Ok(())
    }
}

/// Logger implementation for Arduino
struct ArduinoLogger;

impl log::Log for ArduinoLogger {
    /// Check if a log message with the specified metadata would be logged
    fn enabled(&self, metadata: &Metadata) -> bool {
        if DEBUG_MODE {
            metadata.level() <= Level::Debug
        } else {
            metadata.level() <= Level::Info
        }
    }

    /// Log a message with the specified level
    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            // Convert log level to u8
            let level = match record.level() {
                Level::Error => 0,
                Level::Warn => 1,
                Level::Info => 2,
                Level::Debug => 3,
                Level::Trace => 4,
            };

            // Create a buffer to hold the message
            let mut buffer = [0u8; 128];
            // Use write_str to format the message
            let _ = write!(BufferWriter::new(&mut buffer), "{}", record.args());

            // Ensure null termination
            if let Some(null_pos) = buffer.iter().position(|&x| x == 0) {
                buffer[null_pos] = b'\0';
            } else {
                buffer[buffer.len() - 1] = b'\0';
            }

            unsafe {
                debug_println(level, buffer.as_ptr());
            }
        }
    }

    fn flush(&self) {}
}

pub fn init_logger() {
    log::set_logger(&LOGGER)
        .map(|()| {
            log::set_max_level(if DEBUG_MODE {
                LevelFilter::Debug
            } else {
                LevelFilter::Info
            })
        })
        .expect("Failed to initialize logger");

    unsafe {
        setup_serial();
    }

    log::info!("Logger initialized");
}

#[repr(C)]
pub struct ImageHeader {
    width: u16,
    height: u16,
}

// Flash LED wrapper
pub struct FlashLED;

impl FlashLED {
    pub fn new() -> Self {
        unsafe {
            setup_flash();
        }

        FlashLED
    }

    pub fn turn_on(&self) {
        unsafe {
            flash_on();
        }
    }

    pub fn turn_off(&self) {
        unsafe {
            flash_off();
        }
    }

    pub fn pulse(&self, duration_ms: u32) {
        unsafe {
            flash_pulse(duration_ms);
        }
    }

    pub fn test_flash(&self) {
        log::info!("Testing flash LED...");
        log::debug!("Turning on LED...");

        // Turn on the LED
        self.turn_on();

        log::debug!("LED turned on");

        // Wait for a moment
        unsafe {
            delay_ms(1000);
        }

        log::debug!("Turning off LED...");

        // Turn off the LED
        self.turn_off();

        // Wait for a moment
        unsafe {
            delay_ms(1000);
        }

        log::debug!("LED turned off");
        log::debug!("Pulsing LED...");

        // Pulse the LED
        self.pulse(1000);

        log::debug!("LED pulse complete");
        log::info!("Flash LED test complete");
    }
}

// Camera struct
pub struct Camera;

impl Camera {
    pub fn new() -> Self {
        Camera
    }

    pub fn initialize(&self) -> bool {
        unsafe { setup_camera() }
    }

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

pub struct TouchScreen;

impl TouchScreen {
    /// Creates a new TouchScreen instance and initializes the touch screen
    pub fn new() -> Self {
        unsafe {
            setup_touch();
        }

        TouchScreen
    }

    /// Checks if the touch screen has a signal
    pub fn has_signal(&self) -> bool {
        unsafe { touch_screen_has_signal() }
    }

    /// Checks if the touch screen is touched and returns the coordinates
    /// Includes debounce logic to ensure touch is stable
    pub fn touched(&self) -> Option<(i32, i32)> {
        // First check for touch
        let mut initial_x = 0;
        let mut initial_y = 0;
        let initial_touch = unsafe { touch_screen_touched(&mut initial_x, &mut initial_y) };

        // If no initial touch, return None immediately
        if !initial_touch {
            return None;
        }

        // Add debounce delay
        unsafe {
            delay_ms(50);
        }

        // Check for touch again after debounce
        let mut second_x = 0;
        let mut second_y = 0;
        let second_touch = unsafe { touch_screen_touched(&mut second_x, &mut second_y) };

        // If no second touch, return None
        if !second_touch {
            return None;
        }

        // Ensure the second touch is close to the first one (within 10 pixels)
        if (second_x - initial_x).abs() < 10 && (second_y - initial_y).abs() < 10 {
            Some((second_x, second_y))
        } else {
            None
        }
    }

    /// Checks if the touch screen is released
    pub fn released(&self) -> bool {
        unsafe { touch_screen_released() }
    }

    pub fn test_touch(&self) {
        // Disable the watchdog timer
        unsafe {
            disable_watchdog_timer();

            // Also disable the watchdog timer for the current task
            esp_twdt_reset();
            esp_twdt_delete(0 as *mut c_void);
        }

        // Now safe to log since we've disabled debug output to LCD
        log::info!("Testing touch screen...");

        unsafe {
            esp_twdt_reset();
        }

        // First, clear the entire screen to black
        unsafe {
            // Completely disable touch interrupts before drawing
            lcd_start_write();

            // Clear the screen to black
            lcd_fill_screen(0x0000);

            // Re-enable touch after drawing
            lcd_end_write();
            // Small delay to ensure the display is stable
            delay_ms(50);
            esp_twdt_reset();
        }

        // Now draw the instructions
        unsafe {
            lcd_start_write();

            // Set text properties
            lcd_set_text_color(0xFFFF); // White
            lcd_set_text_size(2);

            // Draw instructions
            lcd_set_cursor(50, 50);
            lcd_print_text(b"Touch Test\0".as_ptr());
            lcd_set_cursor(50, 80);
            lcd_print_text(b"Please tap the button below:\0".as_ptr());

            lcd_end_write();
            delay_ms(50);
            esp_twdt_reset();
        }

        // Reset the LCD state completely
        unsafe {
            // End any ongoing LCD operations
            lcd_end_write();

            // Clear the screen again to ensure a clean state
            lcd_start_write();
            lcd_fill_screen(0x0000);
            lcd_end_write();

            // Reset text settings to default values
            lcd_set_text_color(0xFFFF); // White
            lcd_set_text_size(1);
            lcd_set_cursor(0, 0);

            // Small delay to ensure the display is stable
            delay_ms(50);
        }

        // Draw a button in the center of the screen
        let button_width = 200;
        let button_height = 80;

        // Get the actual screen dimensions
        let screen_width;
        let screen_height;
        unsafe {
            // Call the LCD functions to get the screen dimensions
            screen_width = lcd_get_width();
            screen_height = lcd_get_height();
        }

        // Calculate button position to center it on the screen
        let button_x = (screen_width as i32 - button_width) / 2;
        let button_y = (screen_height as i32 - button_height) / 2;

        // Log the screen dimensions and button position for debugging
        log::debug!("Screen dimensions: {}x{}", screen_width, screen_height);
        log::debug!("Button position: ({}, {})", button_x, button_y);

        // Draw the button
        unsafe {
            // Completely disable touch interrupts before drawing
            lcd_start_write();

            // Clear the entire screen again
            lcd_fill_screen(0x0000);

            // Redraw the instructions
            lcd_set_text_color(0xFFFF); // White
            lcd_set_text_size(2);
            lcd_set_cursor(50, 50);
            lcd_print_text(b"Touch Test\0".as_ptr());
            lcd_set_cursor(50, 80);
            lcd_print_text(b"Please tap the button below:\0".as_ptr());

            // Re-enable touch after clearing
            lcd_end_write();
            delay_ms(20);
        }

        // Now draw the button
        unsafe {
            lcd_start_write();
        }

        self.draw_button(
            button_x,
            button_y,
            button_width,
            button_height,
            "Tap Me!",
            0x001F,
            0xFFFF,
        ); // Blue button with white text

        unsafe {
            // Re-enable touch after drawing
            lcd_end_write();
            // Small delay to ensure the display is stable
            delay_ms(50);
            esp_twdt_reset();
        }

        // Variables to track test state
        let mut test_passed = false;
        let mut test_completed = false;

        // Main test loop
        while !test_completed {
            // Check for touch
            if self.has_signal() {
                // The touched() method now includes debounce logic
                if let Some((touch_x, touch_y)) = self.touched() {
                    // Check if button is pressed
                    let button_pressed = self.is_button_pressed(
                        button_x,
                        button_y,
                        button_width,
                        button_height,
                        touch_x,
                        touch_y,
                    );

                    if button_pressed {
                        // Button is pressed, change its color
                        // Only log to debug, not to serial directly
                        log::debug!("Test button pressed!");

                        drivers::lcd::TFT::draw_transaction(|| {
                            unsafe {
                                // Clear the screen first
                                lcd_fill_screen(0x0000);

                                // Draw a message indicating the button was pressed
                                lcd_set_text_color(0xFFFF); // White
                                lcd_set_text_size(2);
                                lcd_set_cursor(50, 50);
                                lcd_print_text(b"Button Pressed!\0".as_ptr());
                                lcd_set_cursor(50, 80);
                                lcd_print_text(b"Processing...\0".as_ptr());
                            }
                        });

                        // Wait a moment to show the pressed state
                        unsafe {
                            for _ in 0..2 {
                                delay_ms(100);
                            }
                        }

                        // No need for another delay, we already have one above

                        // Test passed and completed
                        test_passed = true;
                        test_completed = true;
                    }
                }
            }
        }

        // Display test result
        // Capture the test result for use in the closure
        let result = test_passed;

        // Use the TFT::draw_transaction from the drivers module
        drivers::lcd::TFT::draw_transaction(move || {
            unsafe {
                lcd_fill_screen(0x0000); // Black
                lcd_set_text_color(0xFFFF); // White
                lcd_set_text_size(2);
                lcd_set_cursor(50, 50);

                if result {
                    lcd_print_text(b"Touch Test PASSED!\0".as_ptr());
                    lcd_set_cursor(50, 80);
                    lcd_print_text(b"Touch screen is working correctly.\0".as_ptr());
                } else {
                    lcd_print_text(b"Touch Test FAILED!\0".as_ptr());
                    lcd_set_cursor(50, 80);
                    lcd_print_text(b"No touch detected within timeout period.\0".as_ptr());
                }
            }
        });

        // Wait for a moment before returning, resetting watchdog timer
        unsafe {
            for _ in 0..10 {
                delay_ms(100);
            }
        }
    }

    // Helper function to draw a button
    fn draw_button(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: &str,
        color: u32,
        text_color: u32,
    ) {
        unsafe {
            // The touch_draw_button function now handles all LCD state management
            // so we don't need to do anything special here
            touch_draw_button(x, y, w, h, label.as_ptr() as *const i8, color, text_color);

            // After drawing, ensure the LCD is in a clean state for subsequent operations
            lcd_set_text_color(0xFFFF); // White
            lcd_set_text_size(1);
            lcd_set_cursor(0, 0);
        }
    }

    // Helper function to check if a button is pressed
    fn is_button_pressed(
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

pub struct SDCard;

impl SDCard {
    /// Creates a new SDCard instance and initializes the SD card
    pub fn new() -> Self {
        unsafe {
            setup_sd_card();
        }

        SDCard
    }

    /// Opens a file on the SD card for reading
    pub fn open_file(filename: &str) -> bool {
        unsafe { sd_card_open_file(filename.as_ptr(), filename.len() as u8) }
    }

    /// Reads bytes from the currently opened file into the provided buffer
    pub fn read_bytes(buffer: &mut [u8]) -> bool {
        unsafe { sd_card_read_bytes(buffer.as_mut_ptr(), buffer.len()) }
    }

    /// Closes the currently opened file
    pub fn close_file() {
        unsafe {
            sd_card_close_file();
        }
    }
}

// Global static instances
static LCD_INSTANCE: Mutex<RefCell<Option<drivers::lcd::TFT>>> = Mutex::new(RefCell::new(None));
static TOUCH_INSTANCE: Mutex<RefCell<Option<TouchScreen>>> = Mutex::new(RefCell::new(None));
static SD_CARD_INSTANCE: Mutex<RefCell<Option<SDCard>>> = Mutex::new(RefCell::new(None));
static FLASH_LED_INSTANCE: Mutex<RefCell<Option<FlashLED>>> = Mutex::new(RefCell::new(None));
static CAMERA_INSTANCE: Mutex<RefCell<Option<Camera>>> = Mutex::new(RefCell::new(None));

#[no_mangle]
extern "C" fn system_setup() {
    // Disable the watchdog timer
    unsafe {
        disable_watchdog_timer();
    }

    // Initialize logger
    init_logger();

    // Now safe to log since we've disabled debug output to LCD
    log::info!("Starting Alloy Wallet...");

    // Initialize SD card
    let sd_card = SDCard::new();
    // Initialize TFT display
    let tft = drivers::lcd::TFT::new();
    // Initialize touch screen
    let touch_screen = TouchScreen::new();
    // Initialize flash LED
    let flash_led = FlashLED::new();
    // Initialize camera
    // let camera = Camera::new();

    // Run color test
    tft.color_test();

    // Run flash LED test
    flash_led.test_flash();

    // Run camera test
    // camera.test_camera();

    // Run touch screen test
    touch_screen.test_touch();

    // Run boot animation
    tft.boot_animation();

    LCD_INSTANCE.lock().replace(Some(tft));
    TOUCH_INSTANCE.lock().replace(Some(touch_screen));
    SD_CARD_INSTANCE.lock().replace(Some(sd_card));
    FLASH_LED_INSTANCE.lock().replace(Some(flash_led));
    // CAMERA_INSTANCE.lock().replace(Some(camera));

    // Now safe to log since we've disabled debug output to LCD
    log::info!("Initialization complete");
}

#[no_mangle]
pub extern "C" fn system_loop() {
    // Reset the watchdog timer at the start of each loop
    unsafe {
        esp_twdt_reset();
    }

    let lock = LCD_INSTANCE.lock();
    let lcd_ref = lock.borrow();

    if let Some(tft) = lcd_ref.as_ref() {
        static mut INITIALIZED: bool = false;

        unsafe {
            if !INITIALIZED {
                // Center the text at the bottom of the screen
                tft.set_text_color(crate::colors::WHITE);
                tft.set_text_size(2);

                // Calculate center position for text (assuming "Hello, world!" is about 13 chars)
                let text_width = 13 * 12; // Approximate width based on character count and size
                let x_pos = (drivers::lcd::SCREEN_X as u16 - text_width) / 2;
                let y_pos = drivers::lcd::SCREEN_Y as u16 - 50; // Position near bottom of screen

                tft.set_cursor(x_pos, y_pos);
                tft.print_text("V0.1 ALPHA");

                INITIALIZED = true;
            }

            // Add a small delay that yields to the scheduler
            delay_ms(10);

            // Reset watchdog again before exiting
            esp_twdt_reset();
        }
    }
}
