mod drivers;
pub mod ui;
pub mod utils;

use std::mem::MaybeUninit;
use std::thread;

use esp_alloc as _;
use esp_backtrace as _;
use esp_println::logger::init_logger;
use esp_println::println;

use log::LevelFilter;

use ui::pin_login::PinLoginScreen;
use ui::setup_wizard::SetupWizardScreen;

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

// Using esp_println's logger implementation instead of custom EmbeddedLogger

/// Initialize the heap with better error handling
fn init_heap() {
	println!("Initializing heap with {} bytes...", HEAP_SIZE);
	log::info!("Initializing heap with {} bytes...", HEAP_SIZE);

	static mut HEAP: MaybeUninit<[u8; HEAP_SIZE]> = MaybeUninit::uninit();

	// Use catch_unwind to handle potential panics during heap initialization
	let result = std::panic::catch_unwind(|| unsafe {
		#[allow(static_mut_refs)]
		esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
			HEAP.as_mut_ptr() as *mut u8,
			HEAP_SIZE,
			esp_alloc::MemoryCapability::Internal.into(),
		));
	});

	// Check if heap initialization was successful
	match result {
		Ok(_) => {
			println!("Heap initialized successfully with {} bytes", HEAP_SIZE);
			log::info!(
				"Heap initialized successfully with {} bytes",
				HEAP_SIZE
			);
		}
		Err(e) => {
			println!("Failed to initialize heap: {:?}", e);
			log::error!("Failed to initialize heap");
		}
	}
}

/// Set up a hook to print backtraces when a panic occurs
pub fn setup_panic_hook() {
	// Set up a panic hook to print backtraces
	std::panic::set_hook(Box::new(|panic_info| {
		// Print panic information with more details
		println!("\n\n********************");
		println!("*** PANIC DETECTED ***");
		println!("********************");

		// Print the panic info
		println!("\nPanic info: {}", panic_info);

		// Print location if available
		if let Some(location) = panic_info.location() {
			println!(
				"Location: {}:{}:{}",
				location.file(),
				location.line(),
				location.column()
			);
		}

		// Print the payload if available
		if let Some(payload) = panic_info.payload().downcast_ref::<&str>() {
			println!("Payload: {}", payload);
		}

		// Print memory information
		println!("\nMemory Information:");
		println!("Heap size: {} bytes", HEAP_SIZE);

		// Get backtrace
		let backtrace = esp_backtrace::arch::backtrace();

		// Print backtrace with more details
		println!(
			"\nBacktrace ({} frames):",
			backtrace.iter().filter(|f| f.is_some()).count()
		);
		for (i, frame) in backtrace.iter().enumerate() {
			if let Some(addr) = frame {
				// Print with more context
				println!("Frame #{}: 0x{:08x}", i, addr);
			} else {
				break;
			}
		}

		// Print system information
		println!("\nSystem Information:");
		println!("Debug mode: {}", DEBUG_MODE);

		// Print final message
		println!("\n********************");
		println!("System halted due to panic");
		println!("********************");
	}));
}

/// Function to demonstrate direct use of esp_println
pub fn print_debug_info() {
	// You can use println! directly from esp_println
	// This is useful for debugging when the logger might not be initialized yet
	println!("Direct debug output using esp_println");
	println!("System info: ESP32-S3 with {} bytes of heap", HEAP_SIZE);

	// You can also use it to print values during debugging
	let value = 42;
	println!("Debug value: {}", value);
}

/// Function to check memory usage and help diagnose memory issues
pub fn check_memory_usage() {
	// Print heap information
	println!("Heap size: {} bytes", HEAP_SIZE);

	// Create a small array on the stack to test stack usage
	let stack_array = [0u8; 128]; // 128 bytes on stack
	println!(
		"Stack array address: 0x{:08x}",
		stack_array.as_ptr() as usize
	);

	// Try to allocate memory with increasing sizes to find available heap
	let sizes = [16, 32, 64, 128, 256, 512, 1024];
	for &size in &sizes {
		println!("Trying to allocate {} bytes on heap...", size);
		let result = std::panic::catch_unwind(|| {
			let heap_vec = vec![0u8; size];
			println!(
				"  Success! Address: 0x{:08x}",
				heap_vec.as_ptr() as usize
			);
			log::info!("Heap allocation of {} bytes successful", size);
		});

		if result.is_err() {
			println!("  Failed to allocate {} bytes on heap", size);
			log::error!("Heap allocation of {} bytes failed", size);
			break;
		}
	}

	// Print thread information
	println!("Current thread: {:?}", thread::current().id());
	log::info!("Memory check completed");
}

pub fn init_logging() {
	// Initialize serial first
	unsafe {
		setup_serial();
	}

	// Print some debug info directly using esp_println
	println!("Initializing logger...");

	// Set log level based on debug mode
	let log_level = if DEBUG_MODE {
		LevelFilter::Debug
	} else {
		LevelFilter::Info
	};

	// Initialize esp_println's logger with the appropriate log level
	init_logger(log_level);

	// Set up panic hook for better backtraces
	setup_panic_hook();

	log::info!("Logger initialized with esp_println");
	log::info!("Panic hook set up for backtraces");
}

#[no_mangle]
extern "C" fn system_setup() {
	// Disable the watchdog timer
	unsafe {
		disable_watchdog_timer();
	}

	// Link patches for ESP-IDF
	esp_idf_svc::sys::link_patches();

	// Use esp_println directly for early debugging
	print_debug_info();

	// Initialize logger
	init_logging();

	// Initialize heap early
	init_heap();

	// Check memory usage to help diagnose stack issues
	check_memory_usage();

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

	// Heap already initialized earlier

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

	// Print debug info before starting UI
	println!("Starting system loop...");

	// Initialize UI with additional safety
	let result = std::panic::catch_unwind(|| {
		// Spawn UI in a separate thread
		let handle = thread::spawn(|| {
			// Print thread info
			println!("UI thread started: {:?}", thread::current().id());

			// Initialize UI
			init_ui();
		});

		// Wait for the UI thread to finish
		match handle.join() {
			Ok(_) => {
				println!("UI thread completed successfully");
				true
			}
			Err(e) => {
				println!("UI thread panicked: {:?}", e);
				false
			}
		}
	});

	// Check the result
	match result {
		Ok(true) => {
			log::info!("System loop completed successfully");
			0 // Success
		}
		Ok(false) => {
			log::error!("System loop failed but was caught");
			1 // Error
		}
		Err(e) => {
			println!("System loop panicked: {:?}", e);
			log::error!("System loop panicked");
			2 // Panic
		}
	}
}
