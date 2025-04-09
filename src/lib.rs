mod drivers;
pub mod ui;
pub mod utils;

use std::mem::MaybeUninit;
use std::thread;

use esp_alloc as _;
use log::LevelFilter;
use ui::pin_login::PinLoginScreen;
use ui::setup_wizard::SetupWizardScreen;

use drivers::log::EmbeddedLogger;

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

/// Size of the heap in bytes
const HEAP_SIZE: usize = 32 * 1024;

pub const RUN_DIAGNOSTICS: bool = false;

/// Logger implementation for Arduino
static LOGGER: EmbeddedLogger = EmbeddedLogger;

/// Initialize the heap
fn init_heap() {
	log::info!("Initializing heap...");

	static mut HEAP: MaybeUninit<[u8; HEAP_SIZE]> = MaybeUninit::uninit();

	unsafe {
		#[allow(static_mut_refs)]
		esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
			HEAP.as_mut_ptr() as *mut u8,
			HEAP_SIZE,
			esp_alloc::MemoryCapability::Internal.into(),
		));
	}

	log::info!("Heap initialized with {} bytes", HEAP_SIZE);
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

	if RUN_DIAGNOSTICS {
		// Run SD card test
		sd_card.test_sd_card();

		// Run display test
		tft.test_display();

		// Run flash LED test
		flash_led.test_flash();

		// TODO Run camera test
		// camera.test_camera();

		// Run touch screen test
		touch_screen.test_touch();
	}

	// Initialize heap
	init_heap();

	// Run boot animation
	tft.boot_animation();

	log::info!("Initialization complete");
}

/// Determine if the user has completed the setup process
pub fn is_setup_complete() -> bool {
	// Initialize the SD card
	let _sd_card = drivers::sd_card::SDCard::new();

	// First, log that we're checking for the setup file
	log::debug!("Checking if setup is complete...");

	// Check if the .setup_completed file exists
	let setup_complete =
		drivers::sd_card::SDCard::file_exists(".setup_completed");

	// Log the result
	if setup_complete {
		log::info!("Setup is complete. Found .setup_completed file.");
	} else {
		log::info!("Setup is not complete. .setup_completed file not found.");
	}

	setup_complete
}

/// Initialize and show the PIN login UI
pub fn init_ui() {
	if is_setup_complete() {
		log::debug!("Initializing PIN login screen");

		// Create a new PIN login screen
		let mut pin_screen = PinLoginScreen::new();

		// Run the PIN login screen directly
		log::info!("Running PIN login screen");
		let pin_result = pin_screen.run();
		log::debug!("PIN login screen completed");

		// Check if PIN login was successful
		if let Some(pin) = pin_result {
			log::info!("PIN entered: {}", pin);
		} else {
			log::error!("PIN login failed or timed out");
		}
	} else {
		log::debug!("Initializing setup wizard in a separate thread");

		// Spawn a new thread for the setup wizard
		let handle = thread::spawn(|| {
			// Create a new setup wizard screen
			let mut setup_screen = SetupWizardScreen::new();

			// Run the setup wizard
			log::info!("Running setup wizard");
			let setup_result = setup_screen.run();
			log::debug!("Setup wizard completed");

			// Return the setup result
			return setup_result;
		});

		// Wait for the thread to complete
		match handle.join() {
			Ok(result) => {
				log::debug!("Setup wizard thread completed successfully");
				log::info!("Setup result: {:?}", result);
				// Process the result if needed
			}
			Err(e) => {
				log::error!("Setup wizard thread panicked: {:?}", e);
			}
		}
	}
}

#[no_mangle]
pub extern "C" fn system_loop() -> i32 {
	// Reset the watchdog timer at the start of each loop
	unsafe {
		esp_twdt_reset();
	}

	// Initialize UI
	let handle = thread::spawn(|| {
		init_ui();
	});

	// Wait for the UI thread to finish
	handle.join().unwrap();

	// Return 0 for success
	0
}
