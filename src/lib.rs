#[cfg(not(feature = "std"))]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std as alloc;

pub mod constants;
pub mod core;
pub mod drivers;
pub mod services;
pub mod ui;
pub mod utils;

use core::Wallet;

use alloc::sync::Arc;

use esp_alloc as _;
use esp_backtrace as _;
use esp_println::logger::init_logger;

use lazy_static::lazy_static;
use log::LevelFilter;

use crate::core::export::ExportDataManager;
use crate::ui::main::MainAppWindow;
use crate::ui::setup_wizard::utils::set_setup_complete;
use crate::ui::setup_wizard::SetupData;
use crate::ui::slint_backend::ESP32Backend;
use crate::utils::helpers;
use crate::utils::mutex::Mutex;
use crate::utils::thread;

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

// We're not using this as a global allocator because it conflicts with
// esp_alloc Instead, we're configuring ESP-IDF to use PSRAM for its heap in
// init_heap()

// Define a global LCD instance using lazy_static
lazy_static! {
	pub static ref PSRAM_DRIVER: Arc<Mutex<drivers::psram::PSRAM>> = {
		log::debug!("Initializing global PSRAM driver instance");
		Arc::new(Mutex::new(drivers::psram::PSRAM::new()))
	};
	pub static ref FS: Arc<Mutex<drivers::fs::FS>> = {
		log::debug!("Initializing global FS driver instance");
		Arc::new(Mutex::new(drivers::fs::FS::new()))
	};
	pub static ref LCD: Arc<Mutex<drivers::lcd::TFT>> = {
		log::debug!("Initializing global LCD instance");
		Arc::new(Mutex::new(drivers::lcd::TFT::new()))
	};
	pub static ref TOUCH: Arc<Mutex<drivers::touch::TouchScreen>> = {
		log::debug!("Initializing global TouchScreen instance");
		Arc::new(Mutex::new(drivers::touch::TouchScreen::new()))
	};
	pub static ref CAMERA: Arc<Mutex<drivers::camera::Camera>> = {
		log::debug!("Initializing global Camera instance");
		Arc::new(Mutex::new(drivers::camera::Camera::new()))
	};
	pub static ref FLASH_LED: Arc<Mutex<drivers::flash::FlashLED>> = {
		log::debug!("Initializing global FlashLED instance");
		Arc::new(Mutex::new(drivers::flash::FlashLED::new()))
	};
	pub static ref TROPIC: Arc<Mutex<drivers::tropic::Tropic>> = {
		log::debug!("Initializing global Tropic secure element instance");
		Arc::new(Mutex::new(drivers::tropic::Tropic::new()))
	};
	static ref WALLET: Arc<Mutex<Option<Box<dyn Wallet>>>> = Arc::new(Mutex::new(None));
}

/// Initialize the heap with better error handling
fn init_heap() {
	log::debug!("Initializing heap with {} bytes...", constants::HEAP_SIZE);

	// Initialize PSRAM
	if !drivers::psram::PsramUtils::init() {
		panic!("Failed to initialize PSRAM");
	}

	if !drivers::psram::PsramUtils::is_available() {
		panic!("PSRAM is not available");
	}

	let psram_size = drivers::psram::PsramUtils::total_size();
	log::debug!("PSRAM available: {}KB", psram_size / 1024);

	// Use HEAP_SIZE for the PSRAM allocation
	log::debug!("Adding {}KB of PSRAM to heap", constants::HEAP_SIZE / 1024);

	unsafe {
		// Allocate PSRAM buffer using ps_malloc
		let psram_ptr = drivers::psram::ps_malloc(constants::HEAP_SIZE);
		if psram_ptr.is_null() {
			panic!("Failed to allocate PSRAM buffer");
		}

		// Add PSRAM region to ESP-IDF heap
		esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
			psram_ptr,
			constants::HEAP_SIZE,
			esp_alloc::MemoryCapability::External.into(),
		));

		log::debug!("PSRAM added to heap successfully");
	}

	log::info!("Heap initialized successfully");
}

/// Function to check memory usage and help diagnose memory issues
pub fn check_memory_usage() {
	// Print heap information
	log::debug!("Internal heap size: {} bytes", constants::HEAP_SIZE);

	// Check PSRAM usage if available
	if drivers::psram::PsramUtils::is_available() {
		let total_psram = drivers::psram::PsramUtils::total_size();
		let free_psram = drivers::psram::PsramUtils::available_size();
		let used_psram = total_psram - free_psram;

		log::info!(
			"psram:: {}KB total, {}KB used, {}KB free",
			total_psram / 1024,
			used_psram / 1024,
			free_psram / 1024
		);
	}

	// Create a small array on the stack to test stack usage
	let stack_array = [0u8; 128]; // 128 bytes on stack
	log::debug!("Stack array address: 0x{:08x}", stack_array.as_ptr() as usize);

	// Try to allocate memory with increasing sizes to find available heap
	let sizes = [16, 32, 64, 128, 256, 512, 1024];
	for &size in &sizes {
		log::debug!("Trying to allocate {} bytes on heap...", size);

		let heap_vec = vec![0u8; size];

		log::debug!("Success! Address: 0x{:08x}", heap_vec.as_ptr() as usize);
		log::debug!("Heap allocation of {} bytes successful", size);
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

pub fn init_slint() {
	log::debug!("Initializing Slint platform...");

	// Initialize platform
	slint::platform::set_platform(Box::new(ESP32Backend::new())).expect("Failed to set Slint platform");

	log::debug!("Slint platform initialized successfully");
}

/// Reboot the device
pub fn reboot_device() {
	log::debug!("Rebooting device...");
	unsafe {
		esp_idf_sys::esp_restart();
	}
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
	// We do this here to ensure they're initialized
	let psram = PSRAM_DRIVER
		.lock()
		.expect("Failed to lock PSRAM driver");
	let fs = FS
		.lock()
		.expect("Failed to lock FS driver");
	let tft = LCD
		.lock()
		.expect("Failed to lock LCD driver");
	let touch_screen = TOUCH
		.lock()
		.expect("Failed to lock TouchScreen driver");
	let flash_led = FLASH_LED
		.lock()
		.expect("Failed to lock FlashLED driver");
	let camera = CAMERA
		.lock()
		.expect("Failed to lock Camera driver");
	let tropic = TROPIC
		.lock()
		.expect("Failed to lock Tropic driver");

	// Check if Tropic secure element is attached and responsive
	if drivers::tropic::Tropic::is_attached() {
		log::info!("Tropic secure element detected");

		// Check if it's responsive
		if drivers::tropic::Tropic::is_responsive() {
			log::info!("Tropic secure element is responsive");
		} else {
			log::warn!("Tropic secure element is detected but not responding correctly");
		}
	} else {
		log::warn!("Tropic secure element not detected");
	}

	if constants::RUN_DIAGNOSTICS {
		// Run PSRAM test
		psram.test_psram();

		// Run FS test
		fs.test_fs();

		// Run display test
		tft.test_display();

		// Run flash LED test
		flash_led.test_flash();

		// Run touch screen test
		touch_screen.test_touch();

		// Run camera test
		camera.test_camera(&tft, &touch_screen, &flash_led);

		// Run Tropic secure element test
		tropic.test_tropic();

		log::debug!("Diagnostics completed.");
	}

	// Run boot animation
	tft.boot_animation();

	// Drop locks
	drop(tropic);
	drop(camera);
	drop(flash_led);
	drop(touch_screen);
	drop(tft);
	drop(fs);
	drop(psram);

	// Testing Reset
	if constants::RESET_DEVICE_ON_BOOT {
		log::debug!("Resetting device on boot...");
		if helpers::reset_device().is_ok() {
			log::debug!("Device reset successfully");
		} else {
			log::debug!("Failed to reset device");
		}
	}

	// Initialize Slint
	init_slint();

	log::info!("Setup process completed.");
}

/// Status of the UI thread, used for signaling between threads
#[derive(Debug, Clone, Copy, PartialEq)]
enum ApplicationStatus {
	Error,
	SetupCompleted,
	Restart,
}

// Internal implementation of system_loop with the actual logic
fn system_loop_impl() -> i32 {
	loop {
		// Reset watchdog timer
		unsafe {
			esp_twdt_reset();
		}

		log::info!("Starting UI system");

		// Run either main app or setup wizard based on setup status
		let status = if ui::setup_wizard::utils::is_setup_complete() {
			run_main_app()
		} else {
			run_setup_wizard()
		};

		// Log status (all paths restart the loop)
		match status {
			ApplicationStatus::SetupCompleted => log::info!("Setup completed, restarting"),
			ApplicationStatus::Restart => log::info!("UI requested restart"),
			ApplicationStatus::Error => log::warn!("UI reported error, restarting"),
		}

		// Small delay before restarting
		unsafe {
			delay_ms(500);
		}
	}
}

// Wrapper function that creates a thread with a larger stack
#[no_mangle]
pub extern "C" fn system_loop() -> i32 {
	// Create a thread builder with a larger stack.
	let builder = thread::Builder::new()
		.name("system_loop_thread".to_string())
		.stack_size(constants::UI_THREAD_STACK_SIZE);

	// Spawn the thread and wait for it to complete
	match builder.spawn(|| {
		// Call the actual implementation
		system_loop_impl()
	}) {
		Ok(handle) => {
			// Wait for the thread to complete (it shouldn't unless there's an error)
			match handle.join() {
				Ok(result) => result,
				Err(_) => {
					log::error!("system_loop_thread panicked");
					-1
				}
			}
		}
		Err(e) => {
			log::error!("Failed to spawn system_loop_thread: {:?}", e);
			-1
		}
	}
}

// Function to run the main app
fn run_main_app() -> ApplicationStatus {
	log::info!("Running main app UI");

	match MainAppWindow::new() {
		Ok(mut app) => {
			app.init();
			unsafe {
				esp_twdt_reset();
			}

			match app.run() {
				Ok(_) => ApplicationStatus::Restart,
				Err(e) => {
					log::error!("Main app error: {:?}", e);
					ApplicationStatus::Error
				}
			}
		}
		Err(e) => {
			log::error!("Failed to create MainAppWindow: {:?}", e);
			ApplicationStatus::Error
		}
	}
}

// Function to run the setup wizard
fn run_setup_wizard() -> ApplicationStatus {
	log::info!("Running setup wizard");
	unsafe {
		esp_twdt_reset();
	}

	let mut wizard = crate::ui::setup_wizard::SetupWizardWindow::new();

	match wizard.run() {
		crate::ui::setup_wizard::SetupResult::Complete(setup_data) => {
			log::debug!("Setup completed, saving data");

			// Process export data
			let SetupData { export_data, standard_export, .. } = setup_data;

			let bip39_data = match export_data {
				crate::core::export::ExportData::Bip39(data) => data,
				_ => {
					log::error!("Unsupported export format");
					return ApplicationStatus::Error;
				}
			};

			unsafe {
				esp_twdt_reset();
			}

			// Save all data, return error status if any operation fails
			if let Err(e) = bip39_data.save_mnemonic_to_file(constants::ENCRYPTED_SEED_FILE) {
				log::error!("Failed to save encrypted seed: {}", e);
				return ApplicationStatus::Error;
			}

			if let Err(e) = standard_export.save_to_file(constants::XPUB_FILE) {
				log::error!("Failed to save XPUB: {}", e);
				return ApplicationStatus::Error;
			}

			if let Err(e) = set_setup_complete() {
				log::error!("Failed to mark setup as complete: {}", e);
				return ApplicationStatus::Error;
			}

			ApplicationStatus::SetupCompleted
		}
		_ => {
			log::info!("Setup not completed");
			ApplicationStatus::Restart
		}
	}
}
