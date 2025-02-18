#![no_std]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]

use core::cell::RefCell;
use core::panic::PanicInfo;

use cortex_m::interrupt;
use cortex_m::interrupt::Mutex;

extern "C" {
    fn arduino_serial_println(msg: *const u8);
    fn setup_TFT_eSPI();
    //     fn tft_fill_screen(color: u32);
    //     fn tft_set_text_color(color: u32);
    //     fn tft_set_text_size(size: u32);
    //     fn tft_set_cursor(x: u32, y: u32);
    //     fn tft_print_text(text: *const u8);
    //     fn tft_start_write();
    //     fn tft_end_write();
    //     fn tft_set_window(x: u32, y: u32, w: u32, h: u32);
    //     fn tft_push_colors(colors: *const u16, len: u32);

    // SD card functions
    fn init_sd_card() -> bool;
    //     fn sd_open_file(filename: *const u8, len: u8) -> bool;
    //     fn sd_read_bytes(buffer: *mut u8, len: usize) -> bool;
    //     fn sd_close_file();
}

#[cfg(test)]
fn test_runner(_tests: &[&dyn Fn()]) {}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        arduino_serial_println(b"[Rust] PANIC occurred!\0".as_ptr());
    }
    loop {}
}

/// TFT Display color constants
pub mod colors {
    pub const BLACK: u16 = 0x0000;
    pub const BLUE: u16 = 0x001F;
    pub const RED: u16 = 0xF800;
    pub const GREEN: u16 = 0x07E0;
    pub const CYAN: u16 = 0x07FF;
    pub const MAGENTA: u16 = 0xF81F;
    pub const YELLOW: u16 = 0xFFE0;
    pub const WHITE: u16 = 0xFFFF;
}

const CHUNK_SIZE: usize = 512; // Size of chunks to read from SD card

// #[repr(C)]
// pub struct ImageHeader {
//     width: u16,
//     height: u16,
// }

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

    //     /// Fills the entire screen with the specified color
    //     pub fn fill_screen(&self, color: u16) {
    //         unsafe {
    //             tft_fill_screen(color as u32);
    //         }
    //     }

    //     /// Sets the text color for subsequent text operations
    //     pub fn set_text_color(&self, color: u16) {
    //         unsafe {
    //             tft_set_text_color(color as u32);
    //         }
    //     }

    //     /// Sets the text size (scale factor) for subsequent text operations
    //     pub fn set_text_size(&self, size: u8) {
    //         unsafe {
    //             tft_set_text_size(size as u32);
    //         }
    //     }

    //     /// Sets the cursor position for text operations
    //     pub fn set_cursor(&self, x: u16, y: u16) {
    //         unsafe {
    //             tft_set_cursor(x as u32, y as u32);
    //         }
    //     }

    //     /// Prints text at the current cursor position
    //     pub fn print_text(&self, text: &str) {
    //         let mut buffer = [0u8; 64];
    //         let bytes = text.as_bytes();
    //         let len = bytes.len().min(buffer.len() - 1);
    //         buffer[..len].copy_from_slice(&bytes[..len]);
    //         buffer[len] = 0;

    //         unsafe {
    //             tft_print_text(buffer.as_ptr());
    //         }
    //     }

    //     /// Draws an image from SD card at the specified coordinates
    //     pub fn draw_image_from_sd(&self, x: u16, y: u16, filename: &str) -> bool {
    //         let mut header = ImageHeader {
    //             width: 0,
    //             height: 0,
    //         };
    //         let mut buffer = [0u16; CHUNK_SIZE];

    //         unsafe {
    //             // Open the file and read the header
    //             if !sd_open_file(filename.as_ptr(), filename.len() as u8) {
    //                 return false;
    //             }

    //             // Read image header
    //             if !sd_read_bytes(
    //                 &mut header as *mut _ as *mut u8,
    //                 core::mem::size_of::<ImageHeader>(),
    //             ) {
    //                 sd_close_file();
    //                 return false;
    //             }

    //             // Verify header dimensions are reasonable
    //             if header.width == 0 || header.height == 0 || header.width > 320 || header.height > 240
    //             {
    //                 // Adjust these limits based on your display
    //                 sd_close_file();
    //                 return false;
    //             }

    //             // Start drawing the image
    //             tft_start_write();
    //             tft_set_window(
    //                 x as u32,
    //                 y as u32,
    //                 (x + header.width) as u32,  // Changed to include x offset
    //                 (y + header.height) as u32, // Changed to include y offset
    //             );

    //             // Read and draw image data in chunks
    //             let total_pixels = header.width as usize * header.height as usize;
    //             let mut pixels_remaining = total_pixels;

    //             while pixels_remaining > 0 {
    //                 let chunk_pixels = core::cmp::min(CHUNK_SIZE, pixels_remaining);
    //                 if !sd_read_bytes(
    //                     buffer.as_mut_ptr() as *mut u8,
    //                     chunk_pixels * 2, // multiply by 2 because each pixel is 2 bytes
    //                 ) {
    //                     break;
    //                 }
    //                 tft_push_colors(buffer.as_ptr(), chunk_pixels as u32);
    //                 pixels_remaining -= chunk_pixels;
    //             }

    //             tft_end_write();
    //             sd_close_file();
    //         }
    //         true
    //     }
}

static TFT_INSTANCE: Mutex<RefCell<Option<TFT>>> = Mutex::new(RefCell::new(None));

#[no_mangle]
extern "C" fn arduino_setup() {
    unsafe {
        init_sd_card();

        let tft = TFT::new();

        interrupt::free(|cs| {
            TFT_INSTANCE.borrow(cs).replace(Some(tft));
        });
    }
}

#[no_mangle]
pub extern "C" fn arduino_loop() {
    //interrupt::free(|cs| {
    // if let Some(tft) = TFT_INSTANCE.borrow(cs).borrow().as_ref() {
    //     static mut INITIALIZED: bool = false;
    //     unsafe {
    //         if !INITIALIZED {
    //             // Start with black
    //             tft.fill_screen(colors::BLACK);
    //             for _ in 0..1_000_000 {
    //                 core::hint::spin_loop();
    //             }

    //             // Fill screen with solid red
    //             tft.fill_screen(colors::RED);
    //             for _ in 0..1_000_000 {
    //                 core::hint::spin_loop();
    //             }

    //             // Fill screen with solid blue
    //             tft.fill_screen(colors::BLUE);
    //             for _ in 0..1_000_000 {
    //                 core::hint::spin_loop();
    //             }

    //             // Fill screen with solid green
    //             tft.fill_screen(colors::GREEN);
    //             for _ in 0..1_000_000 {
    //                 core::hint::spin_loop();
    //             }

    //             // Test pattern
    //             tft.fill_screen(colors::BLACK);
    //             tft.set_text_color(colors::WHITE);
    //             tft.set_text_size(2);
    //             tft.set_cursor(10, 10);
    //             tft.print_text("TEST 1");

    //             tft.set_text_color(colors::RED);
    //             tft.set_cursor(10, 40);
    //             tft.print_text("TEST 2");

    //             tft.set_text_color(colors::GREEN);
    //             tft.set_cursor(10, 70);
    //             tft.print_text("TEST 3");

    //             INITIALIZED = true;
    //         }
    //     }
    // }
    //});
}
