use alloc::string::String;
use alloc::vec::Vec;
use core::str;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::errors::{DriverError, DriverResult};
use crate::ui::setup_wizard::utils::set_setup_complete;
use crate::utils::string::to_c_string;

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
	fn sd_get_file_size() -> u64;
	fn sd_card_file_exists(filename: *const u8, len: u8) -> bool;
	fn sd_card_create_file(filename: *const u8, len: u8) -> bool;
	fn sd_card_write_bytes(buffer: *const u8, len: usize) -> bool;
	fn sd_card_delete_file(filename: *const u8, len: u8) -> bool;
	fn sd_card_create_dir(dirname: *const u8, len: u8) -> bool;
	fn sd_card_list_files(dirname: *const u8, len: u8, buffer: *mut u8, buffer_len: usize) -> i32;
}

static SD_CARD_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for SD Card functionality
#[derive(Clone)]
pub struct SDCard;

impl Default for SDCard {
	fn default() -> Self {
		Self::new()
	}
}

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

	/// Check if the SD card is mounted and ready
	pub fn is_mounted() -> bool {
		SD_CARD_SETUP.load(Ordering::Relaxed)
	}

	/// Assert that the SD card is mounted and ready
	pub fn assert_available() -> DriverResult<()> {
		if !Self::is_mounted() {
			Err(DriverError::DeviceUnavailable { message: "SD card not mounted".to_string() })
		} else {
			Ok(())
		}
	}

	/// Gets the size of the SD card
	pub fn get_sd_card_size(&self) -> u64 {
		unsafe { sd_card_get_size() }
	}

	/// Opens a file on the SD card
	pub fn open_file(filename: &str) -> bool {
		// Convert the filename to a null-terminated C string
		let mut buffer = [0u8; 256]; // Use a fixed-size buffer
		let len = to_c_string(filename, &mut buffer);

		// Call the C function with the properly null-terminated string
		unsafe { sd_card_open_file(buffer.as_ptr(), (len - 1) as u8) }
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
	pub fn get_file_size() -> u64 {
		unsafe { sd_get_file_size() }
	}

	/// Checks if a file exists on the SD card
	pub fn file_exists(filename: &str) -> bool {
		// Convert the filename to a null-terminated C string
		let mut buffer = [0u8; 256]; // Use a fixed-size buffer
		let len = to_c_string(filename, &mut buffer);

		// Call the C function with the properly null-terminated string
		unsafe { sd_card_file_exists(buffer.as_ptr(), (len - 1) as u8) }
	}

	/// Creates a new file on the SD card
	pub fn create_file(filename: &str) -> bool {
		// Convert the filename to a null-terminated C string
		let mut buffer = [0u8; 256]; // Use a fixed-size buffer
		let len = to_c_string(filename, &mut buffer);

		// Call the C function with the properly null-terminated string
		unsafe { sd_card_create_file(buffer.as_ptr(), (len - 1) as u8) }
	}

	/// Writes bytes to the currently opened file
	pub fn write_bytes(data: &[u8]) -> bool {
		unsafe { sd_card_write_bytes(data.as_ptr(), data.len()) }
	}

	/// Creates the .setup_completed file to indicate that setup is complete
	pub fn mark_setup_complete() -> bool {
		// Create the .setup_completed file
		matches!(set_setup_complete(), Ok(()))
	}

	/// Writes data to a file on the SD card
	pub fn write_file(filename: &str, data: &[u8]) -> DriverResult<()> {
		// Create the file
		if SDCard::create_file(filename) {
			// Write the data to the file
			let result = SDCard::write_bytes(data);

			// Close the file
			SDCard::close_file();

			if result {
				Ok(())
			} else {
				Err(DriverError::IOError { message: format!("Failed to write to file: {}", filename) })
			}
		} else {
			Err(DriverError::IOError { message: format!("Failed to create file: {}", filename) })
		}
	}

	/// Removes a file from the SD card
	pub fn delete_file(filename: &str) -> DriverResult<()> {
		// Convert the filename to a null-terminated C string
		let mut buffer = [0u8; 256]; // Use a fixed-size buffer
		let len = to_c_string(filename, &mut buffer);

		// Call the C function with the properly null-terminated string
		let result = unsafe { sd_card_delete_file(buffer.as_ptr(), (len - 1) as u8) };

		if result {
			Ok(())
		} else {
			Err(DriverError::IOError { message: format!("Failed to delete file: {}", filename) })
		}
	}

	/// Read data from a file on the SD card
	///
	/// # Parameters
	/// * `filename` - Path to the file on the SD card
	///
	/// # Returns
	/// File contents or an error message
	pub fn read_file(filename: &str) -> DriverResult<Vec<u8>> {
		if !Self::file_exists(filename) {
			return Err(DriverError::IOError { message: format!("File does not exist: {}", filename) });
		}

		if !Self::open_file(filename) {
			return Err(DriverError::IOError { message: format!("Failed to open file: {}", filename) });
		}

		// Get the file size
		let file_size = Self::get_file_size() as usize;
		if file_size == 0 {
			Self::close_file();
			return Ok(Vec::new());
		}

		// Read the file contents
		let mut buffer = vec![0u8; file_size];
		if !Self::read_bytes(&mut buffer) {
			Self::close_file();

			return Err(DriverError::IOError { message: format!("Failed to read file: {}", filename) });
		}

		Self::close_file();
		Ok(buffer)
	}

	/// Create a directory on the SD card
	///
	/// # Parameters
	/// * `dirname` - Path to the directory to create
	///
	/// # Returns
	/// Success or an error message
	pub fn create_dir(dirname: &str) -> DriverResult<()> {
		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(dirname, &mut buffer);

		// Call the C function with the properly null-terminated string
		let result = unsafe { sd_card_create_dir(buffer.as_ptr(), (len - 1) as u8) };

		if result {
			Ok(())
		} else {
			Err(DriverError::IOError { message: format!("Failed to create directory: {}", dirname) })
		}
	}

	/// List files in a directory on the SD card
	///
	/// # Parameters
	/// * `dirname` - Path to the directory to list
	///
	/// # Returns
	/// * `Result<Vec<String>, String>` - List of file names or an error message
	pub fn list_files(dirname: &str) -> DriverResult<Vec<String>> {
		// Prepare a buffer for the null-terminated string
		let mut path_buffer = [0u8; 256];
		let len = to_c_string(dirname, &mut path_buffer);

		// Prepare a buffer for the file list
		let mut file_buffer = [0u8; 4096];

		// Call the C function with the properly null-terminated string
		let result = unsafe {
			sd_card_list_files(
				path_buffer.as_ptr(),
				(len - 1) as u8,
				file_buffer.as_mut_ptr(),
				file_buffer.len(),
			)
		};

		match result.cmp(&0) {
			core::cmp::Ordering::Greater => {
				// Parse the file list
				let file_list = unsafe { core::str::from_utf8_unchecked(&file_buffer[0..result as usize]) };

				// Split the file list by newlines
				let files: Vec<String> = file_list
					.split('\n')
					.filter(|s| !s.is_empty())
					.map(|s| s.to_string())
					.collect();

				Ok(files)
			}
			core::cmp::Ordering::Equal => {
				// Empty directory
				Ok(Vec::new())
			}
			core::cmp::Ordering::Less => {
				// Error
				Err(DriverError::IOError { message: format!("Failed to list files in directory: {}", dirname) })
			}
		}
	}

	/// Tests the SD card functionality
	pub fn test_sd_card(&self) {
		log::debug!("Testing SD card...");
		log::debug!("SD Card size: {} bytes", self.get_sd_card_size());

		// Create a test file
		let test_filename = "/test.txt";
		let test_data = "Hello World";

		log::debug!("Step 1: Writing '{}' to {}", test_data, test_filename);

		// Step 1: Write to file
		if SDCard::write_file(test_filename, test_data.as_bytes()).is_err() {
			log::error!("Failed to write test file");
			return;
		}

		log::debug!("Successfully wrote test file");
		log::debug!("Step 2: Verifying file exists");

		// Step 2: Verify file exists
		if !SDCard::file_exists(test_filename) {
			log::error!("Test file does not exist after writing");
			return;
		}

		log::debug!("Test file exists");
		log::debug!("Step 3: Reading file contents");

		// Step 3: Read file contents
		if !SDCard::open_file(test_filename) {
			log::error!("Failed to open file for reading");
			return;
		}

		// Get the file size
		let file_size = SDCard::get_file_size() as usize;
		let mut buffer = vec![0u8; file_size];

		log::debug!("File size: {} bytes", file_size);

		// Read the file contents
		if !SDCard::read_bytes(&mut buffer) {
			log::error!("Failed to read file");
			SDCard::close_file();
			return;
		}

		// Close the file
		SDCard::close_file();

		// Convert to string and verify contents
		let content = match String::from_utf8(buffer) {
			Ok(content) => content,
			Err(e) => {
				log::error!("Failed to convert file content to string: {}", e);
				return;
			}
		};

		log::debug!("Read content: {}", content);

		if content != test_data {
			log::error!("Content verification failed. Expected: '{}', Got: '{}'", test_data, content);
			return;
		}

		log::debug!("Content verification successful");
		log::debug!("Step 4: Deleting file");

		// Step 4: Delete file
		if SDCard::delete_file(test_filename).is_err() {
			log::error!("Failed to remove test file");
			return;
		}

		log::debug!("Successfully removed test file");
		log::debug!("Step 5: Verifying file no longer exists");

		// Step 5: Verify file no longer exists
		if SDCard::file_exists(test_filename) {
			log::error!("File still exists after deletion");
			return;
		}

		log::debug!("File deletion verification successful");
		log::debug!("SD card test completed successfully");
	}
}
