//! SPIFFS (SPI Flash File System) driver
//!
//! This module provides a driver for working with the internal flash storage
//! on the ESP32 using the SPIFFS file system. It provides a simple interface
//! for reading and writing files to the internal 4MB SPIFFS partition.

use alloc::string::String;
use alloc::vec::Vec;
use core::str;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::errors::{DriverError, DriverResult};
use crate::utils::string::to_c_string;

extern "C" {
	// SPIFFS functions
	fn setup_spiffs_storage() -> bool;
	fn spiffs_storage_file_exists(filename: *const u8, len: u8) -> bool;
	fn spiffs_storage_open_file(filename: *const u8, len: u8) -> bool;
	fn spiffs_storage_read_bytes(buffer: *mut u8, len: usize) -> bool;
	fn spiffs_storage_close_file();
	fn spiffs_storage_get_file_size() -> u64;
	fn spiffs_storage_create_file(filename: *const u8, len: u8) -> bool;
	fn spiffs_storage_write_bytes(buffer: *const u8, len: usize) -> bool;
	fn spiffs_storage_delete_file(filename: *const u8, len: u8) -> bool;
	fn spiffs_storage_create_dir(dirname: *const u8, len: u8) -> bool;
	fn spiffs_storage_list_files(dirname: *const u8, len: u8, buffer: *mut u8, buffer_len: usize) -> i32;
}

/// Static flag to track if SPIFFS has been initialized
static SPIFFS_SETUP: AtomicBool = AtomicBool::new(false);

/// SPIFFS driver for internal flash storage
pub struct SPIFFS;

impl Default for SPIFFS {
	fn default() -> Self {
		Self::new()
	}
}

impl SPIFFS {
	/// Creates a new SPIFFS instance and initializes the file system if needed
	pub fn new() -> Self {
		// Only initialize once
		if !SPIFFS_SETUP.load(Ordering::Relaxed) {
			// Initialize SPIFFS
			let result = unsafe { setup_spiffs_storage() };
			if result {
				log::debug!("SPIFFS initialized successfully");
				SPIFFS_SETUP.store(true, Ordering::Relaxed);
			} else {
				log::error!("Failed to initialize SPIFFS");
			}
		}
		Self {}
	}

	/// Check if SPIFFS is initialized
	pub fn is_initialized() -> bool {
		SPIFFS_SETUP.load(Ordering::Relaxed)
	}

	/// Assert that SPIFFS is initialized
	pub fn assert_initialized() -> DriverResult<()> {
		if !Self::is_initialized() {
			Err(DriverError::DeviceUnavailable { message: "SPIFFS not initialized".to_string() })
		} else {
			Ok(())
		}
	}

	/// Check if a file exists in SPIFFS
	///
	/// # Parameters
	/// * `path` - Path to the file in SPIFFS
	///
	/// # Returns
	/// * `bool` - True if the file exists, false otherwise
	pub fn file_exists(path: &str) -> bool {
		if !Self::is_initialized() {
			log::error!("SPIFFS not initialized");
			return false;
		}

		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(path, &mut buffer);

		// Call the C function with the properly null-terminated string
		unsafe { spiffs_storage_file_exists(buffer.as_ptr(), (len - 1) as u8) }
	}

	/// Write data to a file in SPIFFS
	///
	/// # Parameters
	/// * `path` - Path to the file in SPIFFS
	/// * `data` - Data to write to the file
	///
	/// # Returns
	/// Success or an error message
	pub fn write_file(path: &str, data: &[u8]) -> DriverResult<()> {
		Self::assert_initialized()?;

		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(path, &mut buffer);

		// Create the file
		let result = unsafe { spiffs_storage_create_file(buffer.as_ptr(), (len - 1) as u8) };
		if !result {
			return Err(DriverError::IOError { message: format!("Failed to create file: {}", path) });
		}

		// Write the data
		let result = unsafe { spiffs_storage_write_bytes(data.as_ptr(), data.len()) };

		// Close the file
		unsafe { spiffs_storage_close_file() };

		if result {
			Ok(())
		} else {
			Err(DriverError::IOError { message: format!("Failed to write to file: {}", path) })
		}
	}

	/// Read data from a file in SPIFFS
	///
	/// # Parameters
	/// * `path` - Path to the file in SPIFFS
	///
	/// # Returns
	/// File contents or an error message
	pub fn read_file(path: &str) -> DriverResult<Vec<u8>> {
		Self::assert_initialized()?;

		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(path, &mut buffer);

		// Open the file
		let result = unsafe { spiffs_storage_open_file(buffer.as_ptr(), (len - 1) as u8) };
		if !result {
			return Err(DriverError::IOError { message: format!("Failed to open file: {}", path) });
		}

		// Get the file size
		let file_size = unsafe { spiffs_storage_get_file_size() } as usize;
		if file_size == 0 {
			unsafe { spiffs_storage_close_file() };
			return Ok(Vec::new());
		}

		// Create a zeroed buffer to avoid uninitialized memory
		let mut data = vec![0u8; file_size];
		// Read the file contents
		let result = unsafe { spiffs_storage_read_bytes(data.as_mut_ptr(), file_size) };

		// Close the file
		unsafe { spiffs_storage_close_file() };

		if result {
			Ok(data)
		} else {
			Err(DriverError::IOError { message: format!("Failed to read from file: {}", path) })
		}
	}

	/// Read a file as a string from SPIFFS
	///
	/// # Parameters
	/// * `path` - Path to the file in SPIFFS
	///
	/// # Returns
	/// File contents as a string or an error message
	pub fn read_file_string(path: &str) -> DriverResult<String> {
		match Self::read_file(path) {
			Ok(data) => {
				match str::from_utf8(&data) {
					Ok(s) => Ok(s.to_string()),
					Err(_) => Err(DriverError::IOError { message: "File contains invalid UTF-8".to_string() }),
				}
			}
			Err(e) => Err(e),
		}
	}

	/// Delete a file from SPIFFS
	///
	/// # Parameters
	/// * `path` - Path to the file in SPIFFS
	///
	/// # Returns
	/// Success or an error message
	pub fn delete_file(path: &str) -> DriverResult<()> {
		Self::assert_initialized()?;

		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(path, &mut buffer);

		// Delete the file
		let result = unsafe { spiffs_storage_delete_file(buffer.as_ptr(), (len - 1) as u8) };

		if result {
			Ok(())
		} else {
			Err(DriverError::IOError { message: format!("Failed to delete file: {}", path) })
		}
	}

	/// List all files in a directory in SPIFFS
	///
	/// # Parameters
	/// * `dir` - Directory path in SPIFFS (use "" for root)
	///
	/// # Returns
	/// List of file names or an error message
	pub fn list_files(dir: &str) -> DriverResult<Vec<String>> {
		Self::assert_initialized()?;

		// Prepare a buffer for the null-terminated string
		let mut path_buffer = [0u8; 256];
		let len = to_c_string(dir, &mut path_buffer);

		// Prepare a buffer for the results
		let mut result_buffer = vec![0u8; 4096]; // 4KB buffer for results

		// List the files
		let result = unsafe {
			spiffs_storage_list_files(
				path_buffer.as_ptr(),
				(len - 1) as u8,
				result_buffer.as_mut_ptr(),
				result_buffer.len(),
			)
		};

		if result <= 0 {
			return if result == 0 {
				// Empty directory
				Ok(Vec::new())
			} else {
				// Error
				Err(DriverError::IOError { message: format!("Failed to list files in directory: {}", dir) })
			};
		}

		// Parse the result buffer into a vector of strings
		let result_str = unsafe { core::str::from_utf8_unchecked(&result_buffer[0..result as usize]) };

		// Split by newlines
		let files: Vec<String> = result_str
			.split('\n')
			.filter(|s| !s.is_empty())
			.map(|s| s.to_string())
			.collect();

		Ok(files)
	}

	/// Create a directory in SPIFFS
	///
	/// # Parameters
	/// * `dir` - Directory path in SPIFFS
	///
	/// # Returns
	/// Success or an error message
	pub fn create_dir(dir: &str) -> DriverResult<()> {
		Self::assert_initialized()?;

		// Prepare a buffer for the null-terminated string
		let mut buffer = [0u8; 256];
		let len = to_c_string(dir, &mut buffer);

		// Create the directory
		let result = unsafe { spiffs_storage_create_dir(buffer.as_ptr(), (len - 1) as u8) };

		if result {
			Ok(())
		} else {
			Err(DriverError::IOError { message: format!("Failed to create directory: {}", dir) })
		}
	}

	/// Test SPIFFS functionality
	///
	/// This method tests basic SPIFFS operations: write, read, and delete
	pub fn test_spiffs(&self) {
		log::info!("=== SPIFFS TEST ===");

		// Test file path
		let test_file = "/test.txt";
		let test_content = b"Hello, SPIFFS!";

		log::debug!("Writing test file...");

		// Write test file
		match Self::write_file(test_file, test_content) {
			Ok(_) => log::debug!("Write successful"),
			Err(e) => {
				log::error!("Write failed: {}", e);
				return;
			}
		}

		// Verify file exists
		if !Self::file_exists(test_file) {
			log::error!("Test file was not created");
			return;
		}

		log::debug!("File exists check passed");
		log::debug!("Reading test file...");

		// Read test file
		match Self::read_file(test_file) {
			Ok(data) => {
				if data == test_content {
					log::debug!("Read successful, content matches");
				} else {
					log::error!("Content mismatch. Expected: {:?}, Got: {:?}", test_content, data);
					return;
				}
			}
			Err(e) => {
				log::error!("Read failed: {}", e);
				return;
			}
		}

		log::debug!("Deleting test file...");

		// Delete test file
		match Self::delete_file(test_file) {
			Ok(_) => log::debug!("Delete successful"),
			Err(e) => {
				log::error!("Delete failed: {}", e);
				return;
			}
		}

		// Verify file was deleted
		if Self::file_exists(test_file) {
			log::error!("Failed to delete test file");
			return;
		}

		log::debug!("File deletion check passed");
		log::debug!("Creating test directory...");

		// Test directory creation
		let test_dir = "/test_dir";
		match Self::create_dir(test_dir) {
			Ok(_) => log::info!("Directory creation successful"),
			Err(e) => {
				log::error!("Directory creation failed: {}", e);
				return;
			}
		}

		log::debug!("Writing file in test directory...");

		// Test file in directory
		let test_file_in_dir = "/test_dir/test.txt";
		match Self::write_file(test_file_in_dir, test_content) {
			Ok(_) => log::debug!("Write to directory successful"),
			Err(e) => {
				log::error!("Write to directory failed: {}", e);
				return;
			}
		}

		log::debug!("Listing files in test directory...");

		// List files in directory
		match Self::list_files(test_dir) {
			Ok(files) => {
				log::debug!("Files in directory: {:?}", files);
				if files.contains(&"test.txt".to_string()) {
					log::debug!("Directory listing successful");
				} else {
					log::error!("File not found in directory listing");
					return;
				}
			}
			Err(e) => {
				log::error!("Directory listing failed: {}", e);
				return;
			}
		}

		log::debug!("Cleaning up test directory...");

		// Clean up test directory
		match Self::delete_file(test_file_in_dir) {
			Ok(_) => log::debug!("Test file in directory deleted"),
			Err(e) => log::error!("Failed to delete test file in directory: {}", e),
		}

		log::info!("SPIFFS test completed successfully");
	}
}
