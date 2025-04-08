use std::sync::atomic::{AtomicBool, Ordering};

// SD Card driver module
//
// This module provides a safe Rust interface to the SD card hardware.

extern "C" {
	// SD card functions
	fn setup_sd_card() -> bool;
	fn sd_card_open_file(filename: *const u8, len: u8) -> bool;
	fn sd_card_read_bytes(buffer: *mut u8, len: usize) -> bool;
	fn sd_card_close_file();
	fn sd_card_get_size() -> u64;
}

static SD_CARD_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for SD Card functionality
pub struct SDCard;

impl SDCard {
	/// Creates a new SDCard instance and initializes the SD card
	pub fn new() -> Self {
		// Only initialize once
		if !SD_CARD_SETUP.load(Ordering::Relaxed) {
			unsafe {
				setup_sd_card();
			}

			// Set SD card setup flag
			SD_CARD_SETUP.store(true, Ordering::Relaxed);
		}

		SDCard
	}

	pub fn test_sd_card(&self) {
		log::info!("Testing SD card...");
		log::debug!("Attempting to get SD card size...");

		// Get card info
		let card_size = unsafe { sd_card_get_size() } / (1024 * 1024);

		log::info!("SD Size: {}MB", card_size);
		log::info!("SD Card initialization complete");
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
