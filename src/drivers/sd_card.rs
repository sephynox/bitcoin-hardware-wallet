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
	fn sd_card_file_exists(filename: *const u8, len: u8) -> bool;
	fn sd_card_create_file(filename: *const u8, len: u8) -> bool;
	fn sd_card_write_bytes(buffer: *const u8, len: usize) -> bool;
}

static SD_CARD_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for SD Card functionality
#[derive(Clone)]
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
		log::debug!("Testing SD card...");
		log::debug!("Attempting to get SD card size...");

		// Get card info
		let card_size = unsafe { sd_card_get_size() } / (1024 * 1024);

		log::debug!("SD Size: {}MB", card_size);
		log::debug!("SD Card initialization complete");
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

	/// Checks if a file exists on the SD card
	pub fn file_exists(filename: &str) -> bool {
		unsafe { sd_card_file_exists(filename.as_ptr(), filename.len() as u8) }
	}

	/// Creates a new file on the SD card
	pub fn create_file(filename: &str) -> bool {
		unsafe { sd_card_create_file(filename.as_ptr(), filename.len() as u8) }
	}

	/// Writes bytes to the currently opened file
	pub fn write_bytes(data: &[u8]) -> bool {
		unsafe { sd_card_write_bytes(data.as_ptr(), data.len()) }
	}

	/// Creates the .setup_completed file to indicate that setup is complete
	pub fn mark_setup_complete() -> bool {
		// Create the .setup_completed file
		if Self::create_file(".setup_completed") {
			// Write a simple message to the file
			let data = "Setup completed successfully";
			let result = Self::write_bytes(data.as_bytes());

			// Close the file
			Self::close_file();

			result
		} else {
			false
		}
	}
}
