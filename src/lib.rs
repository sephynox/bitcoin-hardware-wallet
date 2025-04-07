#![cfg_attr(test, no_main)]

mod colors;
mod drivers;
mod utils;

use std::ffi::c_void;
use std::fmt::Write;
use std::sync::{LazyLock, Mutex};

use log::{Level, LevelFilter, Metadata, Record};

extern "C" {
	fn serial_println(msg: *const u8);
	fn debug_println(level: u8, msg: *const u8);
	fn setup_serial();
	fn millis() -> u32;
	fn delay_ms(ms: u32);
	fn disable_watchdog_timer();

	// SD card functions
	fn setup_sd_card() -> bool;
	fn sd_card_open_file(filename: *const u8, len: u8) -> bool;
	fn sd_card_read_bytes(buffer: *mut u8, len: usize) -> bool;
	fn sd_card_close_file();

	// Flash LED functions are now in drivers/flash.rs

	// Camera functions
	fn setup_camera() -> bool;
	fn camera_stream_to_lcd(duration_ms: u32) -> bool;

	// Utilities
	fn esp_twdt_reset();
	fn esp_twdt_delete(handle: *mut c_void);
}

// #[cfg(test)]
// fn test_runner(_tests: &[&dyn Fn()]) {}

// #[panic_handler]
// fn panic(_info: &PanicInfo) -> ! {
// 	unsafe {
// 		serial_println(b"[Rust] PANIC occurred!\0".as_ptr());
// 	}
// 	loop {}
// }

#[cfg(debug_assertions)]
pub const DEBUG_MODE: bool = true;
#[cfg(not(debug_assertions))]
pub const DEBUG_MODE: bool = false;

/// Logger implementation for Arduino
static LOGGER: EmbeddedLogger = EmbeddedLogger;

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
			self.buffer[self.pos..self.pos + len]
				.copy_from_slice(&bytes[..len]);
			self.pos += len;
		}
		Ok(())
	}
}

/// Logger implementation
struct EmbeddedLogger;

impl log::Log for EmbeddedLogger {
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
	// esp_idf_svc::log::EspLogger::initialize_default();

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

// Global static instances using LazyLock for thread-safe initialization
static LCD_INSTANCE: LazyLock<Mutex<Option<drivers::lcd::TFT>>> =
	LazyLock::new(|| Mutex::new(None));
static TOUCH_INSTANCE: LazyLock<Mutex<Option<drivers::touch::TouchScreen>>> =
	LazyLock::new(|| Mutex::new(None));
static SD_CARD_INSTANCE: LazyLock<Mutex<Option<SDCard>>> =
	LazyLock::new(|| Mutex::new(None));
static FLASH_LED_INSTANCE: LazyLock<Mutex<Option<drivers::flash::FlashLED>>> =
	LazyLock::new(|| Mutex::new(None));
static CAMERA_INSTANCE: LazyLock<Mutex<Option<Camera>>> =
	LazyLock::new(|| Mutex::new(None));

#[no_mangle]
extern "C" fn system_setup() {
	// Disable the watchdog timer
	unsafe {
		disable_watchdog_timer();
	}

	// Link patches for ESP-IDF
	esp_idf_svc::sys::link_patches();

	// Initialize logger
	init_logger();

	// Now safe to log since we've disabled debug output to LCD
	log::info!("Starting Alloy Wallet...");

	// Initialize SD card
	let sd_card = SDCard::new();
	// Initialize TFT display
	let tft = drivers::lcd::TFT::new();
	// Initialize touch screen
	let touch_screen = drivers::touch::TouchScreen::new();
	// Initialize flash LED
	let flash_led = drivers::flash::FlashLED::new();
	// TODO Initialize camera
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

	*LCD_INSTANCE.lock().expect("Failed to lock LCD") = Some(tft);
	*TOUCH_INSTANCE.lock().expect("Failed to lock Touch") = Some(touch_screen);
	*SD_CARD_INSTANCE.lock().expect("Failed to lock SD") = Some(sd_card);
	*FLASH_LED_INSTANCE.lock().expect("Failed to lock Flash") = Some(flash_led);
	// *CAMERA_INSTANCE.lock().expect("Failed to lock camera instance") = Some(camera);

	// Now safe to log since we've disabled debug output to LCD
	log::info!("Initialization complete");
}

#[no_mangle]
pub extern "C" fn system_loop() {
	// Reset the watchdog timer at the start of each loop
	unsafe {
		esp_twdt_reset();
	}

	let lock = LCD_INSTANCE.lock().expect("Failed to lock LCD instance");

	if let Some(tft) = lock.as_ref() {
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
