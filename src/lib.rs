pub mod core;
pub mod ui;
pub mod utils;

mod drivers;

use std::mem::MaybeUninit;
use std::sync::{Arc, Mutex};
use std::thread;

use crate::drivers::lcd::TFT;
use ui::setup_wizard::SetupResult;

use lazy_static::lazy_static;

use esp_alloc as _;
use esp_backtrace as _;
use esp_println::logger::init_logger;

use log::LevelFilter;

use ui::pin_login::PinLoginScreen;
use ui::setup_wizard::utils::is_setup_complete;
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

// Define a global LCD instance using lazy_static
lazy_static! {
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
}

pub const RUN_DIAGNOSTICS: bool = false;

/// Initialize the heap with better error handling
fn init_heap() {
	log::debug!("Initializing heap with {} bytes...", HEAP_SIZE);

	static mut HEAP: MaybeUninit<[u8; HEAP_SIZE]> = MaybeUninit::uninit();

	unsafe {
		#[allow(static_mut_refs)]
		esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
			HEAP.as_mut_ptr() as *mut u8,
			HEAP_SIZE,
			esp_alloc::MemoryCapability::Internal.into(),
		));
	}

	log::info!("Heap initialized successfully");
}

/// Function to check memory usage and help diagnose memory issues
pub fn check_memory_usage() {
	// Print heap information
	log::debug!("Heap size: {} bytes", HEAP_SIZE);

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
	let log_level = if DEBUG_MODE {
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
	let sd_card = SD_CARD.lock().unwrap();
	let tft = LCD.lock().unwrap();
	let touch_screen = TOUCH.lock().unwrap();
	let flash_led = FLASH_LED.lock().unwrap();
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

/// Initialize and show the PIN login UI
pub fn init_ui() {
	if is_setup_complete() {
		// Create a new PIN login screen
		let mut pin_screen = PinLoginScreen::new();
		let pin_result = pin_screen.run();

		// Check if PIN login was successful
		if let Some(pin) = pin_result {
			log::debug!("PIN entered: {}", pin);
		} else {
			log::error!("PIN login failed or timed out");
		}
	} else {
		// Create a new setup wizard screen with LCD and TouchScreen
		let lcd_guard = LCD.lock().unwrap();
		let touch_guard = TOUCH.lock().unwrap();
		let setup_screen = SetupWizardScreen::new(&lcd_guard, &touch_guard);
		let setup_result = setup_screen.run();

		// Handle the setup result
		match setup_result {
			SetupResult::SetupComplete(bitcoin_address) => {
				// Setup is complete, display the Bitcoin address
				log::debug!("Setup completed successfully");
				log::debug!("Bitcoin address: {}", bitcoin_address);

				// Display the Bitcoin address on the screen
				TFT::draw_transaction(|| {
					// Clear the screen
					lcd_guard.fill_screen(0x0000); // Black

					// Draw the title
					lcd_guard.set_text_color(0xFFFF); // White
					lcd_guard.set_text_size(3);
					lcd_guard.set_cursor(80, 100);
					lcd_guard.print_text("Setup Complete!");

					// Draw the Bitcoin address
					lcd_guard.set_text_size(2);
					lcd_guard.set_cursor(40, 200);
					lcd_guard.print_text("Your Bitcoin Address:");

					// Split the address into two lines if it's too long
					if bitcoin_address.len() > 20 {
						let (first_half, second_half) =
							bitcoin_address.split_at(bitcoin_address.len() / 2);
						lcd_guard.set_cursor(40, 250);
						lcd_guard.print_text(first_half);
						lcd_guard.set_cursor(40, 280);
						lcd_guard.print_text(second_half);
					} else {
						lcd_guard.set_cursor(40, 250);
						lcd_guard.print_text(&bitcoin_address);
					}

					// Draw a message
					lcd_guard.set_cursor(40, 350);
					lcd_guard.print_text("Your wallet is ready to use!");

					// Wait for a touch to continue
					lcd_guard.set_cursor(40, 400);
					lcd_guard.print_text("Tap anywhere to continue");
				});

				// Wait for a touch to continue
				loop {
					if touch_guard.has_signal() {
						let mut touch_x: i32 = 0;
						let mut touch_y: i32 = 0;

						if touch_guard.touched(&mut touch_x, &mut touch_y) {
							break;
						}
					}

					// Small delay to prevent CPU hogging
					unsafe { delay_ms(20) };
				}
			}
			_ => {
				log::debug!("Setup was not completed");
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

	log::debug!("Starting system loop...");
	log::debug!("Creating UI thread with larger stack size");

	// Create a thread with a much larger stack size using the standard Rust API
	let builder = thread::Builder::new()
		.name("ui_thread".to_string())
		.stack_size(64 * 1024); // 64KB stack

	// Spawn the thread with the larger stack size
	let handle = match builder.spawn(|| {
		init_ui();
	}) {
		Ok(handle) => handle,
		Err(e) => {
			log::error!("Failed to spawn UI thread: {}", e);
			return 0;
		}
	};

	// Wait for the UI thread to finish
	match handle.join() {
		Ok(_) => {
			log::debug!("UI thread completed successfully");
			0
		}
		Err(e) => {
			log::error!("UI thread panicked: {:?}", e);
			1
		}
	}
}
