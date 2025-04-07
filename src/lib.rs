mod drivers;
pub mod utils;

use std::ffi::c_void;
use std::sync::{LazyLock, Mutex};

use drivers::log::EmbeddedLogger;
use log::LevelFilter;

extern "C" {
	fn debug_println(level: u8, msg: *const u8);
	fn setup_serial();
	fn millis() -> u32;
	fn delay_ms(ms: u32);
	fn disable_watchdog_timer();

	// SD card functions are in drivers/sd_card.rs
	// Flash LED functions are in drivers/flash.rs
	// Camera functions are in drivers/camera.rs

	// Utilities
	fn esp_twdt_reset();
	fn esp_twdt_delete(handle: *mut c_void);
}

#[cfg(debug_assertions)]
pub const DEBUG_MODE: bool = true;
#[cfg(not(debug_assertions))]
pub const DEBUG_MODE: bool = false;

/// Logger implementation for Arduino
static LOGGER: EmbeddedLogger = EmbeddedLogger;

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

// Global static instances using LazyLock for thread-safe initialization
static LCD_INSTANCE: LazyLock<Mutex<Option<drivers::lcd::TFT>>> =
	LazyLock::new(|| Mutex::new(None));
static TOUCH_INSTANCE: LazyLock<Mutex<Option<drivers::touch::TouchScreen>>> =
	LazyLock::new(|| Mutex::new(None));
static SD_CARD_INSTANCE: LazyLock<Mutex<Option<drivers::sd_card::SDCard>>> =
	LazyLock::new(|| Mutex::new(None));
static FLASH_LED_INSTANCE: LazyLock<Mutex<Option<drivers::flash::FlashLED>>> =
	LazyLock::new(|| Mutex::new(None));
static CAMERA_INSTANCE: LazyLock<Mutex<Option<drivers::camera::Camera>>> =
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
	let sd_card = drivers::sd_card::SDCard::new();
	// Initialize TFT display
	let tft = drivers::lcd::TFT::new();
	// Initialize touch screen
	let touch_screen = drivers::touch::TouchScreen::new();
	// Initialize flash LED
	let flash_led = drivers::flash::FlashLED::new();
	// Initialize camera
	// let camera = drivers::camera::Camera::new();

	// Run color test
	tft.color_test();

	// Run flash LED test
	flash_led.test_flash();

	// TODO Run camera test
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
				tft.set_text_color(crate::utils::colors::WHITE);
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
