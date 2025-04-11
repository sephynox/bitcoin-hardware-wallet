pub mod constants;
pub mod core;
pub mod ui;
pub mod utils;

mod drivers;

// Include the Slint UI components
slint::include_modules!();

use std::mem::MaybeUninit;
use std::sync::{Arc, Mutex};
use std::thread;

use ui::setup_wizard::SetupResult;

use lazy_static::lazy_static;

use esp_alloc as _;
use esp_backtrace as _;
use esp_println::logger::init_logger;

use log::LevelFilter;

use ui::home::HomeScreen;
use ui::pin_login::PinLoginScreen;
use ui::setup_wizard::utils::is_setup_complete;
use ui::setup_wizard::SetupWizardScreen;
use ui::slint_backend::ESP32Backend;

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

// Define a global LCD instance using lazy_static
lazy_static! {
	pub static ref PSRAM_DRIVER: Arc<Mutex<drivers::psram::PSRAM>> = {
		log::debug!("Initializing global PSRAM driver instance");
		Arc::new(Mutex::new(drivers::psram::PSRAM::new()))
	};
	pub static ref LCD: Arc<Mutex<drivers::lcd::TFT>> = {
		log::debug!("Initializing global LCD instance");
		Arc::new(Mutex::new(drivers::lcd::TFT::new()))
	};
	pub static ref TOUCH: Arc<Mutex<drivers::touch::TouchScreen>> = {
		log::debug!("Initializing global TouchScreen instance");
		Arc::new(Mutex::new(drivers::touch::TouchScreen::new()))
	};
	pub static ref SD_CARD: Arc<Mutex<drivers::sd_card::SDCard>> = {
		log::debug!("Initializing global SDCard instance");
		Arc::new(Mutex::new(drivers::sd_card::SDCard::new()))
	};
	pub static ref FLASH_LED: Arc<Mutex<drivers::flash::FlashLED>> = {
		log::debug!("Initializing global FlashLED instance");
		Arc::new(Mutex::new(drivers::flash::FlashLED::new()))
	};

	// Use lazy_static to initialize the Slint platform once
	static ref SLINT_PLATFORM: () = {
		log::debug!("Initializing Slint platform with ESP32 backend");
		let backend = ESP32Backend::new();
		slint::platform::set_platform(Box::new(backend))
			.expect("Failed to set Slint platform");
	};

	// Store a weak reference to the Slint UI
	static ref SLINT_UI: Mutex<Option<slint::Weak<TestApp>>> = {
		log::debug!("Creating Slint UI reference container");
		Mutex::new(None)
	};
}

/// Initialize the heap with better error handling
fn init_heap() {
	log::debug!("Initializing heap with {} bytes...", constants::HEAP_SIZE);

	static mut HEAP: MaybeUninit<[u8; constants::HEAP_SIZE]> =
		MaybeUninit::uninit();

	unsafe {
		#[allow(static_mut_refs)]
		esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
			HEAP.as_mut_ptr() as *mut u8,
			constants::HEAP_SIZE,
			esp_alloc::MemoryCapability::Internal.into(),
		));
	}

	log::info!("Heap initialized successfully");
}

/// Function to check memory usage and help diagnose memory issues
pub fn check_memory_usage() {
	// Print heap information
	log::debug!("Heap size: {} bytes", constants::HEAP_SIZE);

	// Create a small array on the stack to test stack usage
	let stack_array = [0u8; 128]; // 128 bytes on stack
	log::debug!(
		"Stack array address: 0x{:08x}",
		stack_array.as_ptr() as usize
	);

	// Try to allocate memory with increasing sizes to find available heap
	let sizes = [16, 32, 64, 128, 256, 512, 1024];
	for &size in &sizes {
		log::debug!("Trying to allocate {} bytes on heap...", size);
		let result = std::panic::catch_unwind(|| {
			let heap_vec = vec![0u8; size];
			log::debug!(
				"  Success! Address: 0x{:08x}",
				heap_vec.as_ptr() as usize
			);
			log::debug!("Heap allocation of {} bytes successful", size);
		});

		if result.is_err() {
			log::debug!("  Failed to allocate {} bytes on heap", size);
			log::error!("Heap allocation of {} bytes failed", size);
			break;
		}
	}

	// Print thread information
	log::debug!("Current thread: {:?}", thread::current().id());
	log::info!("Memory check completed");
}

pub fn init_logging() {
	// Initialize serial first
	unsafe {
		setup_serial();
	}

	// Print some debug info directly using esp_println
	log::debug!("Initializing logger...");

	// Set log level based on debug mode
	let log_level = if constants::DEBUG_MODE {
		LevelFilter::Debug
	} else {
		LevelFilter::Warn
	};

	// Initialize esp_println's logger with the appropriate log level
	init_logger(log_level);

	log::debug!("Logger initialized with esp_println");
}

#[no_mangle]
extern "C" fn system_setup() {
	// Link patches for ESP-IDF
	esp_idf_svc::sys::link_patches();

	// Disable the watchdog timer
	unsafe {
		disable_watchdog_timer();
	}

	// Initialize logger
	init_logging();

	// Initialize heap
	init_heap();

	// Check memory usage to help diagnose stack issues
	check_memory_usage();

	// Now safe to log since we've disabled debug output to LCD
	log::info!("Starting Alloy Wallet...");

	// Get drivers
	let psram = PSRAM_DRIVER.lock().unwrap();
	let sd_card = SD_CARD.lock().unwrap();
	let tft = LCD.lock().unwrap();
	let touch_screen = TOUCH.lock().unwrap();
	let flash_led = FLASH_LED.lock().unwrap();
	// let camera = drivers::camera::Camera::new();

	if constants::RUN_DIAGNOSTICS {
		// Run PSRAM test
		psram.test_psram();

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

	// Heap already initialized earlier

	// Run boot animation
	tft.boot_animation();

	log::info!("Initialization complete");
}

/// Initialize and show the PIN login UI
pub fn init_ui() {
	let lcd_guard = LCD.lock().unwrap();
	let touch_guard = TOUCH.lock().unwrap();

	if is_setup_complete() {
		// Get hardware locks
		let sdcard_guard = SD_CARD.lock().unwrap();

		// Create a new PIN login screen
		let mut pin_screen =
			PinLoginScreen::new(&lcd_guard, &touch_guard, &sdcard_guard);
		let pin_result = pin_screen.run();

		// Check if PIN login was successful
		if let Some(_pin) = pin_result {
			log::debug!("PIN login successful");
			// The home screen is already displayed by the PIN login screen
		} else {
			log::error!("PIN login failed or timed out");
		}
	} else {
		let setup_screen = SetupWizardScreen::new(&lcd_guard, &touch_guard);
		let setup_result = setup_screen.run();

		// Handle the setup result
		match setup_result {
			SetupResult::SetupComplete(bitcoin_address) => {
				// Setup is complete, display the Bitcoin address
				log::debug!("Setup completed successfully");
				log::debug!("Bitcoin address: {}", bitcoin_address);

				// Now show the home screen
				let mut home_screen = HomeScreen::new(
					&lcd_guard,
					&touch_guard,
					bitcoin_address.clone(),
				);
				home_screen.display();
			}
			_ => {
				log::debug!("Setup was not completed");
			}
		}
	}
}

/// A generic function to initialize and show a Slint UI component
pub fn init_slint_ui<T: slint::ComponentHandle>(
	ui: T,
) -> Result<T, slint::PlatformError> {
	log::debug!("Initializing a Slint UI component");

	// Make sure the Slint platform is initialized
	let _ = *SLINT_PLATFORM;

	// Show the UI
	log::debug!("Showing Slint UI");
	ui.show()?;

	// Initial update
	slint::platform::update_timers_and_animations();

	log::debug!("Slint UI initialized successfully");
	Ok(ui)
}

/// Our App struct that holds the UI, following the working example pattern
pub struct SlintApp {
	ui: TestApp,
}

impl SlintApp {
	/// Create a new App struct that holds the UI and platform.
	fn new() -> Result<Self, slint::PlatformError> {
		// Create the platform directly
		log::debug!("Setting global Slint platform");
		// Manually handle the error instead of using ? to avoid type conversion issues
		if let Err(e) =
			slint::platform::set_platform(Box::new(ESP32Backend::new()))
		{
			return Err(slint::PlatformError::Other(format!(
				"Failed to set platform: {}",
				e
			)));
		}

		// Create the UI instance
		log::debug!("Creating TestApp UI instance");
		let ui = TestApp::new()?;

		// Store a weak reference to the UI
		let ui_ref = ui.as_weak();
		if let Ok(mut slint_ui) = SLINT_UI.lock() {
			log::debug!("Storing weak reference to Slint UI");
			*slint_ui = Some(ui_ref);
			log::info!("✅ TestApp reference successfully stored in SLINT_UI");
		}

		Ok(Self { ui })
	}

	/// Run the app
	fn run(&self) -> Result<(), slint::PlatformError> {
		// Run the UI (blocking call)
		log::info!("Running TestApp UI");
		self.ui.run()
	}

	/// Process a single iteration of the event loop
	fn process_events(&self) {
		// Update animations
		slint::platform::update_timers_and_animations();
	}
}

/// Global app instance flag
static mut INITIALIZED: bool = false;

#[no_mangle]
pub extern "C" fn system_loop() -> i32 {
	// Reset the watchdog timer
	unsafe {
		esp_twdt_reset();
	}

	// Initialize app if needed - but only once
	if unsafe { !INITIALIZED } {
		log::debug!("Starting UI initialization...");

		// Mark as initialized
		unsafe {
			INITIALIZED = true;
		}

		// Create a new SlintApp instance
		match SlintApp::new() {
			Ok(app) => {
				// Start the event loop - note: this should never return until shutdown
				// since it contains an infinite loop in the run_event_loop method
				log::info!("Starting Slint event loop - this will block");
				if let Err(e) = app.run() {
					log::error!("Slint event loop failed: {:?}", e);
					return -1;
				}

				// This line should never be reached in normal operation
				log::info!("Slint event loop ended normally");
			}
			Err(e) => {
				log::error!("Failed to create SlintApp: {:?}", e);
				return -1;
			}
		}
	}

	// The code beyond this point should never be reached in normal operation
	// since run_event_loop contains an infinite loop
	log::warn!("system_loop reached after event loop - this is unexpected");

	0
}
