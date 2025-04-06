#![no_std]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]

mod colors;

use core::cell::RefCell;
use core::fmt::Write;
use core::panic::PanicInfo;

use log::{Level, LevelFilter, Metadata, Record};
use spin::Mutex;

use colors::*;

extern "C" {
    fn serial_println(msg: *const u8);
    fn debug_println(level: u8, msg: *const u8);
    fn setup_serial();
    fn setup_lcd();
    fn lcd_fill_screen(color: u32);
    fn lcd_draw_line(x0: i16, y0: i16, x1: i16, y1: i16, color: u32);
    fn lcd_set_text_color(color: u32);
    fn lcd_set_text_size(size: u32);
    fn lcd_set_cursor(x: u32, y: u32);
    fn lcd_print_text(text: *const u8);
    fn lcd_start_write();
    fn lcd_end_write();
    fn lcd_draw_rgb_bitmap(x: i16, y: i16, bitmap: *const u16, w: i16, h: i16);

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
    fn delay_ms(ms: u32);
    fn esp_twdt_reset();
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

/// Screen dimensions
static SCREEN_X: u16 = 480;
static SCREEN_Y: u16 = 800;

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

/// Safe wrapper for TFT functionality
pub struct TFT;

impl TFT {
    /// Creates a new TFT instance and initializes the display
    pub fn new() -> Self {
        unsafe {
            setup_lcd();
        }

        TFT
    }

    pub fn color_test(&self) {
        unsafe {
            // Fill screen with black
            lcd_fill_screen(BLACK as u32);

            // Draw color blocks
            let block_width = SCREEN_X as i16 / 3;
            let block_height = 50;

            // Row 1: Basic colors
            for i in 0..3 {
                let color = match i {
                    0 => RED,
                    1 => GREEN,
                    _ => BLUE,
                };

                let x = (i * block_width) as i16;

                for j in 0..block_height {
                    lcd_draw_line(x, j, x + block_width - 1, j, color as u32);
                }
            }

            // Row 2: More colors
            for i in 0..3 {
                let color = match i {
                    0 => YELLOW,
                    1 => CYAN,
                    _ => MAGENTA,
                };

                let x = (i * block_width) as i16;

                for j in 0..block_height {
                    lcd_draw_line(
                        x,
                        block_height + j,
                        x + block_width - 1,
                        block_height + j,
                        color as u32,
                    );
                }
            }

            // Row 3: Black, White, BTC_ORANGE
            for i in 0..3 {
                let color = match i {
                    0 => BLACK,
                    1 => WHITE,
                    _ => BTC_ORANGE,
                };

                let x = (i * block_width) as i16;

                for j in 0..block_height {
                    lcd_draw_line(
                        x,
                        2 * block_height + j,
                        x + block_width - 1,
                        2 * block_height + j,
                        color as u32,
                    );
                }
            }

            // Add labels
            lcd_set_text_color(WHITE as u32);
            lcd_set_text_size(1);

            // Row 1 labels
            lcd_set_cursor(
                (block_width / 2 - 10).try_into().unwrap(),
                (block_height - 10).try_into().unwrap(),
            );
            lcd_print_text(b"RED\0".as_ptr());

            lcd_set_cursor(
                (block_width + block_width / 2 - 20).try_into().unwrap(),
                (block_height - 10).try_into().unwrap(),
            );
            lcd_print_text(b"GREEN\0".as_ptr());

            lcd_set_cursor(
                (2 * block_width + block_width / 2 - 15).try_into().unwrap(),
                (block_height - 10).try_into().unwrap(),
            );
            lcd_print_text(b"BLUE\0".as_ptr());

            // Wait for a moment
            delay_ms(5000);
        }
    }

    /// Runs a simplified boot animation on the TFT display
    pub fn boot_animation(&self) {
        // Clear screen to black
        unsafe {
            lcd_fill_screen(BLACK as u32);
        }

        // Reset watchdog timer
        unsafe {
            esp_twdt_reset();
        }

        // Calculate center position for the bitcoin logo
        let logo_width = 100;
        let logo_height = 100;
        let logo_x = (SCREEN_X as u16 - logo_width) / 2;
        let logo_y = (SCREEN_Y as u16 - logo_height) / 3; // Position in upper third

        // Draw the bitcoin logo centered
        self.draw_image_from_sd(logo_x, logo_y, "/bitcoin.raw");

        // Reset watchdog timer again
        unsafe {
            esp_twdt_reset();
        }

        // Display welcome text below the logo
        unsafe {
            lcd_set_text_color(BTC_ORANGE as u32);
            lcd_set_text_size(3); // Slightly larger text

            // Calculate center position for text (assuming "Alloy Wallet" is about 12 chars)
            let text_width = 12 * 18; // Approximate width based on character count and size
            let text_x = (SCREEN_X as u32 - text_width) / 2;
            let text_y = logo_y as u32 + logo_height as u32 + 40; // Position below logo with some spacing

            lcd_set_cursor(text_x, text_y);
            lcd_print_text(b"Alloy Wallet\0".as_ptr());
        }

        // Final watchdog reset
        unsafe {
            esp_twdt_reset();
        }

        // Small delay to ensure text is visible
        unsafe {
            delay_ms(100);
        }
    }

    /// Fills the entire screen with the specified color
    pub fn fill_screen(&self, color: u16) {
        unsafe {
            lcd_fill_screen(color as u32);
        }
    }

    /// Sets the text color for subsequent text operations
    pub fn set_text_color(&self, color: u16) {
        unsafe {
            lcd_set_text_color(color as u32);
        }
    }

    /// Sets the text size (scale factor) for subsequent text operations
    pub fn set_text_size(&self, size: u8) {
        unsafe {
            lcd_set_text_size(size as u32);
        }
    }

    /// Sets the cursor position for text operations
    pub fn set_cursor(&self, x: u16, y: u16) {
        unsafe {
            lcd_set_cursor(x as u32, y as u32);
        }
    }

    /// Prints text at the current cursor position
    pub fn print_text(&self, text: &str) {
        let mut buffer = [0u8; 64];
        let bytes = text.as_bytes();
        let len = bytes.len().min(buffer.len() - 1);

        buffer[..len].copy_from_slice(&bytes[..len]);
        buffer[len] = 0;

        unsafe {
            lcd_print_text(buffer.as_ptr());
        }
    }

    /// Draws an image from SD card at the specified coordinates
    pub fn draw_image_from_sd(&self, x: u16, y: u16, filename: &str) -> bool {
        // Use a smaller buffer size to prevent stack overflow
        const SAFE_CHUNK_SIZE: usize = 512;

        let mut header = ImageHeader {
            width: 0,
            height: 0,
        };
        // Allocate buffer on heap to avoid stack overflow
        let mut buffer = [0u16; SAFE_CHUNK_SIZE];

        // Ensure the filename starts with a slash
        let filename_bytes = filename.as_bytes();

        unsafe {
            // Log the file opening attempt
            debug_println(2, b"Attempting to open image file\0".as_ptr());

            // Open the file and read the header
            if !sd_card_open_file(filename_bytes.as_ptr(), filename_bytes.len() as u8) {
                debug_println(0, b"Failed to open image file\0".as_ptr());
                return false;
            }

            // Reset watchdog before reading header
            esp_twdt_reset();

            // Read image header
            if !sd_card_read_bytes(
                &mut header as *mut _ as *mut u8,
                core::mem::size_of::<ImageHeader>(),
            ) {
                debug_println(0, b"Failed to read image header\0".as_ptr());
                sd_card_close_file();
                return false;
            }

            // Reset watchdog after reading header
            esp_twdt_reset();

            // Verify header dimensions are reasonable
            if header.width == 0 || header.height == 0 || header.width > 320 || header.height > 240
            {
                debug_println(0, b"Invalid image dimensions\0".as_ptr());
                sd_card_close_file();
                return false;
            }

            let pixels_per_row = header.width as usize;
            let total_rows = header.height as usize;
            let mut current_y = y;
            let mut rows_remaining = total_rows;

            // Calculate max rows we can fit in our buffer
            let max_rows_per_chunk = SAFE_CHUNK_SIZE / pixels_per_row;

            if max_rows_per_chunk == 0 {
                debug_println(0, b"Image too wide for buffer\0".as_ptr());
                sd_card_close_file();
                return false;
            }

            while rows_remaining > 0 {
                // Reset watchdog in each iteration
                esp_twdt_reset();

                // Read complete rows only
                let rows_in_chunk = core::cmp::min(max_rows_per_chunk, rows_remaining);
                let pixels_in_chunk = rows_in_chunk * pixels_per_row;

                if !sd_card_read_bytes(
                    buffer.as_mut_ptr() as *mut u8,
                    pixels_in_chunk * 2, // multiply by 2 because each pixel is 2 bytes
                ) {
                    debug_println(0, b"Failed to read image data\0".as_ptr());
                    break;
                }

                debug_println(3, b"Drawing bitmap chunk\0".as_ptr());
                lcd_draw_rgb_bitmap(
                    x as i16,
                    current_y as i16,
                    buffer.as_ptr(),
                    header.width as i16,
                    rows_in_chunk as i16,
                );

                current_y += rows_in_chunk as u16;
                rows_remaining -= rows_in_chunk;
            }

            sd_card_close_file();
        }
        true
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
    pub fn open_file(&self, filename: &str) -> bool {
        unsafe { sd_card_open_file(filename.as_ptr(), filename.len() as u8) }
    }

    /// Reads bytes from the currently opened file into the provided buffer
    pub fn read_bytes(&self, buffer: &mut [u8]) -> bool {
        unsafe { sd_card_read_bytes(buffer.as_mut_ptr(), buffer.len()) }
    }

    /// Closes the currently opened file
    pub fn close_file(&self) {
        unsafe {
            sd_card_close_file();
        }
    }
}

static lcd_INSTANCE: Mutex<RefCell<Option<TFT>>> = Mutex::new(RefCell::new(None));
static SD_CARD_INSTANCE: Mutex<RefCell<Option<SDCard>>> = Mutex::new(RefCell::new(None));
static FLASH_LED_INSTANCE: Mutex<RefCell<Option<FlashLED>>> = Mutex::new(RefCell::new(None));
static CAMERA_INSTANCE: Mutex<RefCell<Option<Camera>>> = Mutex::new(RefCell::new(None));

#[no_mangle]
extern "C" fn system_setup() {
    // Initialize logger
    init_logger();

    log::info!("Starting Bitcoin Price Tracker...");

    // Initialize SD card
    let sd_card = SDCard::new();
    // Initialize TFT display
    let tft = TFT::new();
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

    // Run boot animation
    tft.boot_animation();

    lcd_INSTANCE.lock().replace(Some(tft));
    SD_CARD_INSTANCE.lock().replace(Some(sd_card));
    FLASH_LED_INSTANCE.lock().replace(Some(flash_led));
    // CAMERA_INSTANCE.lock().replace(Some(camera));

    log::info!("Initialization complete");
}

#[no_mangle]
pub extern "C" fn system_loop() {
    // Reset the watchdog timer at the start of each loop
    unsafe {
        esp_twdt_reset();
    }

    let lock = lcd_INSTANCE.lock();
    let lcd_ref = lock.borrow();

    if let Some(tft) = lcd_ref.as_ref() {
        static mut INITIALIZED: bool = false;

        unsafe {
            if !INITIALIZED {
                // Center the text at the bottom of the screen
                tft.set_text_color(colors::WHITE);
                tft.set_text_size(2);

                // Calculate center position for text (assuming "Hello, world!" is about 13 chars)
                let text_width = 13 * 12; // Approximate width based on character count and size
                let x_pos = (SCREEN_X as u16 - text_width) / 2;
                let y_pos = SCREEN_Y as u16 - 50; // Position near bottom of screen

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
