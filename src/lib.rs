mod drivers;
pub mod utils;

// Import the compiled Slint UI
slint::include_modules!();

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
	
	// Run SD card test
	sd_card.test_sd_card();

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

	log::info!("Initialization complete");

	// Initialize and show the Slint UI
	init_ui();
}

// Initialize and show the Slint UI
pub fn init_ui() {
	log::debug!("Starting init_ui()");
	log::debug!("Getting display dimensions...");

	let lcd = drivers::lcd::TFT::new();
	// Get the display dimensions
	let width = lcd.get_width();
	let height = lcd.get_height();

	log::debug!("Display dimensions: {}x{}", width, height);
	log::debug!("Initializing Slint UI with dimensions {}x{}", width, height);

	// Try to initialize Slint UI with error handling and detailed logging
	let result = std::panic::catch_unwind(|| {
		log::debug!("Creating custom Slint platform...");
		log::debug!("Memory check before platform creation");
		let platform = drivers::slint_platform::EspBackend::default();
		log::debug!("Custom Slint platform created successfully");
		log::debug!("Setting custom Slint platform...");
		log::debug!("Memory check before setting platform");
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

	// Try to create and run the UI with error handling and detailed logging
	let ui_result = std::panic::catch_unwind(|| {
		log::debug!("Creating MainWindow...");
		log::debug!("Memory check before UI creation");
		let ui = MainWindow::new().expect("Failed to create UI");
		log::debug!("UI created successfully, waiting before running...");
		std::thread::sleep(std::time::Duration::from_millis(500));
		log::debug!("Memory check before running UI");
		log::debug!("Running UI...");
		ui.run()
	});

	// Check if UI creation and running was successful
	match ui_result {
		Ok(Ok(_)) => log::debug!("UI ran successfully"),
		Ok(Err(e)) => {
			log::error!("Failed to run UI: {:?}", e);
		}
		Err(_) => {
			log::error!("Panic during UI creation or running");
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
