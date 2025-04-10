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
	fn sd_card_delete_file(filename: *const u8, len: u8) -> bool;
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
				if setup_sd_card() {
					SD_CARD_SETUP.store(true, Ordering::Relaxed);
					log::debug!("SD card initialized successfully");
				} else {
					log::error!("Failed to initialize SD card");
				}
			}
		}

		SDCard
	}

	/// Opens a file on the SD card
	pub fn open_file(filename: &str) -> bool {
		unsafe { sd_card_open_file(filename.as_ptr(), filename.len() as u8) }
	}

	/// Reads bytes from the currently opened file
	pub fn read_bytes(buffer: &mut [u8]) -> bool {
		unsafe { sd_card_read_bytes(buffer.as_mut_ptr(), buffer.len()) }
	}

	/// Closes the currently opened file
	pub fn close_file() {
		unsafe { sd_card_close_file() }
	}

	/// Gets the size of the currently opened file
	pub fn get_size() -> u64 {
		unsafe { sd_card_get_size() }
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
		if SDCard::create_file("/.setup_completed") {
			// Write a simple message to the file
			let data = "Setup completed successfully";
			let result = SDCard::write_bytes(data.as_bytes());

			// Close the file
			SDCard::close_file();

			return result;
		} else {
			return false;
		}
	}

	/// Writes data to a file on the SD card
	pub fn write_file(filename: &str, data: &[u8]) -> bool {
		// Create the file
		if SDCard::create_file(filename) {
			// Write the data to the file
			let result = SDCard::write_bytes(data);

			// Close the file
			SDCard::close_file();

			return result;
		} else {
			return false;
		}
	}

	/// Removes a file from the SD card
	pub fn remove_file(filename: &str) -> bool {
		unsafe { sd_card_delete_file(filename.as_ptr(), filename.len() as u8) }
	}

	/// Tests the SD card functionality
	pub fn test_sd_card(&self) {
		log::debug!("Testing SD card...");

		// Create a test file
		let test_filename = "test.txt";
		let test_data = "This is a test file.";

		// Write the test file
		if SDCard::write_file(test_filename, test_data.as_bytes()) {
			log::debug!("Successfully wrote test file");

			// Check if the file exists
			if SDCard::file_exists(test_filename) {
				log::debug!("Test file exists");

				// Remove the test file
				if SDCard::remove_file(test_filename) {
					log::debug!("Successfully removed test file");
				} else {
					log::error!("Failed to remove test file");
				}
			} else {
				log::error!("Test file does not exist after writing");
			}
		} else {
			log::error!("Failed to write test file");
		}
	}
}
