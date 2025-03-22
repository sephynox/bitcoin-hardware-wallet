#![no_std]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]

mod colors;

use core::cell::RefCell;
use core::fmt::Write;
use core::panic::PanicInfo;

use libm::{cosf, sinf};
use log::{Level, LevelFilter, Metadata, Record};
use spin::Mutex;

use colors::*;

extern "C" {
    fn serial_println(msg: *const u8);
    fn debug_println(level: u8, msg: *const u8);
    fn setup_serial();
    fn setup_TFT_eSPI();
    fn tft_fill_screen(color: u32);
    fn tft_draw_line(x0: i16, y0: i16, x1: i16, y1: i16, color: u32);
    fn tft_set_text_color(color: u32);
    fn tft_set_text_size(size: u32);
    fn tft_set_cursor(x: u32, y: u32);
    fn tft_print_text(text: *const u8);
    fn tft_start_write();
    fn tft_end_write();
    fn tft_draw_rgb_bitmap(x: i16, y: i16, bitmap: *const u16, w: i16, h: i16);

    // SD card functions
    fn init_sd_card() -> bool;
    fn sd_open_file(filename: *const u8, len: u8) -> bool;
    fn sd_read_bytes(buffer: *mut u8, len: usize) -> bool;
    fn sd_close_file();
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

/// Chunk size for reading SD card data
const CHUNK_SIZE: usize = 1024;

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

/// Safe wrapper for TFT functionality
pub struct TFT;

impl TFT {
    /// Creates a new TFT instance and initializes the display
    pub fn new() -> Self {
        unsafe {
            setup_TFT_eSPI();
        }

        TFT
    }

    /// Runs a boot animation on the TFT display
    pub fn boot_animation(&self) {
        // Quick color flash sequence
        unsafe {
            // Clear screen to black first
            tft_fill_screen(BLACK as u32);
        }

        // Bitcoin orange color (commonly used as #F7931A)
        const BTC_ORANGE: u16 = 0xFD40; // Converted to RGB565 format

        let center_x = SCREEN_X / 2; // Screen center X (assuming 320x240)
        let center_y = SCREEN_Y / 2; // Screen center Y

        // Start from center, draw rotating lines
        let mut angle = 0.0f32;
        let mut running = true;

        // More lines (12 instead of 6), spaced by 30 degrees (0.523599 rad)
        while running {
            // Draw multiple lines at different angles
            for offset in (0..12).map(|i| i as f32 * 0.523599) {
                for length in (20..200).step_by(20) {
                    // More dense lines
                    let x1 = center_x as i16 + (length as f32 * cosf(angle + offset)) as i16;
                    let y1 = center_y as i16 + (length as f32 * sinf(angle + offset)) as i16;

                    // Calculate a point slightly offset from center for spiral effect
                    let center_offset = (angle * 8.0) as i16; // Faster spiral growth

                    // Stop when center offset reaches 100 pixels
                    if center_offset > 100 {
                        running = false;
                        break;
                    }

                    let center_x_offset =
                        center_x as i16 + (center_offset as f32 * cosf(angle + offset)) as i16;
                    let center_y_offset =
                        center_y as i16 + (center_offset as f32 * sinf(angle + offset)) as i16;

                    unsafe {
                        // Draw line from offset center to point
                        tft_draw_line(center_x_offset, center_y_offset, x1, y1, BTC_ORANGE as u32);
                    }
                }
                if !running {
                    break;
                }
            }

            // Small delay for animation effect
            for _ in 0..2_000 {
                core::hint::spin_loop();
            }

            // Clear screen for next frame
            unsafe {
                tft_fill_screen(BLACK as u32);
            }

            angle += 0.1;
        }

        // Clear screen one last time before drawing the logo
        unsafe {
            tft_fill_screen(BLACK as u32);
        }

        // Draw the bitcoin logo slightly larger and centered
        // self.draw_image_from_sd(110, 50, "bitcoin.raw");

        // Display welcome text below the logo
        unsafe {
            tft_set_text_color(BTC_ORANGE as u32);
            tft_set_text_size(2);
            tft_set_cursor(40, 160);
            tft_print_text(b"Alloy Wallet\0".as_ptr());
        }
    }

    /// Fills the entire screen with the specified color
    pub fn fill_screen(&self, color: u16) {
        unsafe {
            tft_fill_screen(color as u32);
        }
    }

    /// Sets the text color for subsequent text operations
    pub fn set_text_color(&self, color: u16) {
        unsafe {
            tft_set_text_color(color as u32);
        }
    }

    /// Sets the text size (scale factor) for subsequent text operations
    pub fn set_text_size(&self, size: u8) {
        unsafe {
            tft_set_text_size(size as u32);
        }
    }

    /// Sets the cursor position for text operations
    pub fn set_cursor(&self, x: u16, y: u16) {
        unsafe {
            tft_set_cursor(x as u32, y as u32);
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
            tft_print_text(buffer.as_ptr());
        }
    }

    /// Draws an image from SD card at the specified coordinates
    pub fn draw_image_from_sd(&self, x: u16, y: u16, filename: &str) -> bool {
        let mut header = ImageHeader {
            width: 0,
            height: 0,
        };
        let mut buffer = [0u16; CHUNK_SIZE];

        unsafe {
            // Open the file and read the header
            if !sd_open_file(filename.as_ptr(), filename.len() as u8) {
                return false;
            }

            // Read image header
            if !sd_read_bytes(
                &mut header as *mut _ as *mut u8,
                core::mem::size_of::<ImageHeader>(),
            ) {
                sd_close_file();
                return false;
            }

            // Verify header dimensions are reasonable
            if header.width == 0 || header.height == 0 || header.width > 320 || header.height > 240
            {
                sd_close_file();
                return false;
            }

            let pixels_per_row = header.width as usize;
            let total_rows = header.height as usize;
            let mut current_y = y;
            let mut rows_remaining = total_rows;

            // Calculate max rows we can fit in our buffer
            let max_rows_per_chunk = CHUNK_SIZE / pixels_per_row;

            while rows_remaining > 0 {
                // Read complete rows only
                let rows_in_chunk = core::cmp::min(max_rows_per_chunk, rows_remaining);
                let pixels_in_chunk = rows_in_chunk * pixels_per_row;

                if !sd_read_bytes(
                    buffer.as_mut_ptr() as *mut u8,
                    pixels_in_chunk * 2, // multiply by 2 because each pixel is 2 bytes
                ) {
                    break;
                }

                tft_draw_rgb_bitmap(
                    x as i16,
                    current_y as i16,
                    buffer.as_ptr(),
                    header.width as i16,
                    rows_in_chunk as i16,
                );

                current_y += rows_in_chunk as u16;
                rows_remaining -= rows_in_chunk;
            }

            sd_close_file();
        }
        true
    }
}

pub struct SDCard;

impl SDCard {
    /// Creates a new SDCard instance and initializes the SD card
    pub fn new() -> Self {
        unsafe {
            init_sd_card();
        }

        SDCard
    }

    /// Opens a file on the SD card for reading
    pub fn open_file(&self, filename: &str) -> bool {
        unsafe { sd_open_file(filename.as_ptr(), filename.len() as u8) }
    }

    /// Reads bytes from the currently opened file into the provided buffer
    pub fn read_bytes(&self, buffer: &mut [u8]) -> bool {
        unsafe { sd_read_bytes(buffer.as_mut_ptr(), buffer.len()) }
    }

    /// Closes the currently opened file
    pub fn close_file(&self) {
        unsafe {
            sd_close_file();
        }
    }
}

static TFT_INSTANCE: Mutex<RefCell<Option<TFT>>> = Mutex::new(RefCell::new(None));
// static SD_CARD_INSTANCE: Mutex<RefCell<Option<SDCard>>> = Mutex::new(RefCell::new(None));

#[no_mangle]
extern "C" fn system_setup() {
    // Initialize logger
    init_logger();

    log::info!("Starting Bitcoin Price Tracker...");

    // Initialize SD card
    // let sd_card = SDCard::new();
    // Initialize TFT display
    let tft = TFT::new();

    // Run boot animation
    tft.boot_animation();

    TFT_INSTANCE.lock().replace(Some(tft));
    // SD_CARD_INSTANCE.lock().replace(Some(sd_card));

    log::info!("Initialization complete");
}

#[no_mangle]
pub extern "C" fn system_loop() {
    let lock = TFT_INSTANCE.lock();
    let tft_ref = lock.borrow();

    // Now check if the Option contains a TFT
    if let Some(tft) = tft_ref.as_ref() {
        static mut INITIALIZED: bool = false;
        unsafe {
            if !INITIALIZED {
                // Start with black
                tft.fill_screen(colors::BLACK);
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }

                // Fill screen with solid red
                tft.fill_screen(colors::RED);
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }

                // Fill screen with solid blue
                tft.fill_screen(colors::BLUE);
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }

                // Fill screen with solid green
                tft.fill_screen(colors::GREEN);
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }

                // Test pattern
                tft.fill_screen(colors::BLACK);
                tft.set_text_color(colors::WHITE);
                tft.set_text_size(2);
                tft.set_cursor(10, 10);
                tft.print_text("TEST 1");

                tft.set_text_color(colors::RED);
                tft.set_cursor(10, 40);
                tft.print_text("TEST 2");

                tft.set_text_color(colors::GREEN);
                tft.set_cursor(10, 70);
                tft.print_text("TEST 3");

                INITIALIZED = true;
            }
        }
    }
}
