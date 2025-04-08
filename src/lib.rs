mod drivers;
pub mod utils;

// Import the compiled Slint UI
slint::include_modules!();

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

	// Initialize and show the Slint UI
	init_ui();
}

// Initialize and show the Slint UI
pub fn init_ui() {
	log::debug!("Starting init_ui()");
	log::debug!("Acquiring LCD lock...");

	// Get the LCD instance
	let lcd_guard = LCD_INSTANCE.lock().expect("Failed to lock LCD");
	let lcd = lcd_guard.as_ref().expect("LCD not initialized");

	log::debug!("LCD lock acquired successfully");
	log::debug!("Acquiring touch screen lock...");

	// Get the touch screen instance
	let touch_guard = TOUCH_INSTANCE.lock().expect("Failed to lock Touch");
	let touch = touch_guard.as_ref().expect("Touch not initialized");

	log::debug!("Touch screen lock acquired successfully");
	log::debug!("Getting display dimensions...");

	// Get the display dimensions
	let width = lcd.get_width();
	let height = lcd.get_height();

	log::debug!("Display dimensions: {}x{}", width, height);
	log::debug!("Initializing Slint UI with dimensions {}x{}", width, height);

	// Try to initialize Slint UI with error handling
	let result = std::panic::catch_unwind(|| {
		log::debug!("Creating custom Slint platform...");
		let platform = drivers::slint_platform::EspPlatform::new(lcd, touch);
		log::debug!("Custom Slint platform created successfully");
		log::debug!("Setting custom Slint platform...");
		slint::platform::set_platform(Box::new(platform))
	});

	// Check if Slint initialization was successful
	if result.is_err() {
		log::error!("Failed to initialize Slint platform, falling back to direct LCD drawing");
		// Return early since we can't use Slint
		return;
	}

	log::debug!("Successfully created custom Slint platform");
	log::debug!("Creating UI...");

	// Try to create and run the UI with error handling
	let ui_result = std::panic::catch_unwind(|| {
		log::debug!("Creating MainWindow...");
		let ui = MainWindow::new().expect("Failed to create UI");
		log::debug!("UI created successfully, waiting before running...");
		std::thread::sleep(std::time::Duration::from_millis(500));
		log::debug!("Running UI...");
		ui.run()
	});

	// Check if UI creation and running was successful
	match ui_result {
		Ok(Ok(_)) => log::debug!("UI ran successfully"),
		Ok(Err(e)) => {
			log::error!("Failed to run UI: {:?}", e);

			// Fall back to direct LCD drawing
			drivers::lcd::TFT::draw_transaction(|| {
				// Clear the screen
				lcd.fill_screen(0x0000); // Black

				// Draw a title
				lcd.set_text_color(0xFFFF); // White
				lcd.set_text_size(2);
				lcd.set_cursor(20, 10);
				lcd.print_text("Bitcoin Price Tracker");

				// Draw an error message
				lcd.set_text_color(0xF800); // Red
				lcd.set_text_size(1);
				lcd.set_cursor(10, 40);
				lcd.print_text("Failed to run Slint UI");

				// Draw the error details
				lcd.set_text_color(0xFFFF); // White
				lcd.set_cursor(10, 60);
				lcd.print_text(&format!("Error: {:?}", e));
			});
		}
		Err(_) => {
			log::error!("Panic during UI creation or running");

			// Fall back to direct LCD drawing
			drivers::lcd::TFT::draw_transaction(|| {
				// Clear the screen
				lcd.fill_screen(0x0000); // Black

				// Draw a title
				lcd.set_text_color(0xFFFF); // White
				lcd.set_text_size(2);
				lcd.set_cursor(20, 10);
				lcd.print_text("Bitcoin Price Tracker");

				// Draw an error message
				lcd.set_text_color(0xF800); // Red
				lcd.set_text_size(1);
				lcd.set_cursor(10, 40);
				lcd.print_text("Panic during UI creation or running");

				// Draw the price display box
				lcd.draw_rect(20, 60, width as i16 - 40, 60, 0x1111); // Dark gray
				lcd.fill_rect(20, 60, width as i16 - 40, 60, 0x1111); // Dark gray

				// Draw the price
				lcd.set_text_color(0xF800); // Bitcoin orange (approximation)
				lcd.set_text_size(3);
				lcd.set_cursor(50, 80);
				lcd.print_text("$45,123.45");
			});
		}
	}
}

#[no_mangle]
pub extern "C" fn system_loop() -> i32 {
	// Reset the watchdog timer at the start of each loop
	unsafe {
		esp_twdt_reset();
	}

	unsafe {
		log::debug!("Running system loop");
		delay_ms(1000);
	}

	// Return 0 for success
	0
}
