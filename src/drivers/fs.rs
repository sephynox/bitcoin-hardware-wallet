//! Unified filesystem driver
//!
//! This module provides a unified interface for working with files on both
//! the internal SPIFFS storage and external SD card. It automatically routes
//! operations to the appropriate storage based on the path prefix.
//!
//! Path format:
//! - `/path/to/file.ext` - Stored in SPIFFS (internal flash)
//! - `/sd/path/to/file.ext` - Stored on SD card

use alloc::string::String;
use alloc::sync::atomic::{AtomicBool, Ordering};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::str;

use lazy_static::lazy_static;

use crate::drivers::sd_card::SDCard;
use crate::drivers::spiffs::SPIFFS;
use crate::utils::mutex::Mutex;

/// Prefix for SD card paths
const SD_PREFIX: &str = "/sd/";

static FS_SETUP: AtomicBool = AtomicBool::new(false);

lazy_static! {
	pub(crate) static ref SD_CARD: Arc<Mutex<Option<SDCard>>> = Arc::new(Mutex::new(None));
	pub(crate) static ref SPIFFS_STORAGE: Arc<Mutex<Option<SPIFFS>>> = Arc::new(Mutex::new(None));
}

/// Unified filesystem driver
pub struct FS {
	spiffs_available: bool,
	sd_available: bool,
}

impl Default for FS {
	fn default() -> Self {
		Self::new()
	}
}

impl FS {
	/// Creates a new FS instance and initializes the available storage systems
	pub fn new() -> Self {
		// Only initialize once
		if Self::is_initialized() {
			// Get the status from the stored instances
			let spiffs_available = SPIFFS_STORAGE
				.try_lock()
				.expect("Failed to try_lock SPIFFS_STORAGE")
				.is_some();
			let sd_available = SD_CARD
				.try_lock()
				.expect("Failed to try_lock SD_CARD")
				.is_some();

			return Self { spiffs_available, sd_available };
		}

		// Initialize SPIFFS
		let spiffs = SPIFFS::new();
		let spiffs_available = SPIFFS::is_initialized();

		// Initialize SD card if enabled in constants
		let sd_card = if crate::constants::SD_CARD_ENABLED {
			let sd_card = SDCard::new();
			if SDCard::is_mounted() {
				Some(sd_card)
			} else {
				None
			}
		} else {
			None
		};

		let sd_available = sd_card.is_some();

		if spiffs_available {
			log::debug!("SPIFFS is available");
		} else {
			log::error!("SPIFFS is not available");
		}

		if sd_available {
			log::debug!("SD card is available");
		} else if crate::constants::SD_CARD_ENABLED {
			log::error!("SD card is enabled but not available");
		} else {
			log::debug!("SD card is disabled");
		}

		// Store the instances in the static variables
		FS_SETUP.store(true, Ordering::Relaxed);

		// Update the SD_CARD static variable
		let mut sd_card_guard = SD_CARD
			.try_lock()
			.expect("Failed to try_lock SD_CARD");
		*sd_card_guard = sd_card;

		// Update the SPIFFS_STORAGE static variable
		let mut spiffs_guard = SPIFFS_STORAGE
			.try_lock()
			.expect("Failed to try_lock SPIFFS_STORAGE");
		*spiffs_guard = if spiffs_available {
			Some(spiffs)
		} else {
			None
		};

		Self { spiffs_available, sd_available }
	}

	/// Check if SPIFFS is initialized
	pub fn is_initialized() -> bool {
		FS_SETUP.load(Ordering::Relaxed)
	}

	/// Check if a file exists
	///
	/// # Parameters
	/// * `path` - Path to the file
	///   - `/path/to/file.ext` for SPIFFS
	///   - `/sd/path/to/file.ext` for SD card
	///
	/// # Returns
	/// * `bool` - True if the file exists, false otherwise
	pub fn file_exists(&self, path: &str) -> bool {
		if path.starts_with(SD_PREFIX) {
			// SD card path
			if !self.sd_available {
				log::debug!("SD card not available, cannot check if file exists: {}", path);
				return false;
			}

			log::debug!("Checking if file exists on SD card: {}", path);

			// SD card path
			let sd_path = Self::to_sd_path(path);
			SDCard::file_exists(&sd_path)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				log::debug!("SPIFFS not available, cannot check if file exists: {}", path);
				return false;
			}

			log::debug!("Checking if file exists on SPIFFS: {}", path);

			let spiffs_path = Self::to_spiffs_path(path);
			SPIFFS::file_exists(&spiffs_path)
		}
	}

	/// Write data to a file
	///
	/// # Parameters
	/// * `path` - Path to the file
	///   - `/path/to/file.ext` for SPIFFS
	///   - `/sd/path/to/file.ext` for SD card
	/// * `data` - Data to write to the file
	///
	/// # Returns
	/// * `Result<(), String>` - Success or an error message
	pub fn write_file(&self, path: &str, data: &[u8]) -> Result<(), String> {
		if path.starts_with(SD_PREFIX) {
			if !self.sd_available {
				return Err(format!("SD card not available, cannot write to: {}", path));
			}

			log::debug!("Writing to SD card: {}", path);

			// SD card path
			let sd_path = Self::to_sd_path(path);
			SDCard::write_file(&sd_path, data)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				return Err(format!("SPIFFS not available, cannot write to: {}", path));
			}

			log::debug!("Writing to SPIFFS: {}", path);

			// SPIFFS path
			let spiffs_path = Self::to_spiffs_path(path);
			SPIFFS::write_file(&spiffs_path, data)
		}
	}

	/// Read data from a file
	///
	/// # Parameters
	/// * `path` - Path to the file
	///   - `/path/to/file.ext` for SPIFFS
	///   - `/sd/path/to/file.ext` for SD card
	///
	/// # Returns
	/// * `Result<Vec<u8>, String>` - File contents or an error message
	pub fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
		if path.starts_with(SD_PREFIX) {
			// SD card path
			if !self.sd_available {
				return Err(format!("SD card not available, cannot read from: {}", path));
			}

			log::debug!("Reading from SD card: {}", path);

			let sd_path = Self::to_sd_path(path);
			SDCard::read_file(&sd_path)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				return Err(format!("SPIFFS not available, cannot read from: {}", path));
			}

			log::debug!("Reading from SPIFFS: {}", path);

			let spiffs_path = Self::to_spiffs_path(path);
			SPIFFS::read_file(&spiffs_path)
		}
	}

	/// Read a file as a string
	///
	/// # Parameters
	/// * `path` - Path to the file
	///   - `/path/to/file.ext` for SPIFFS
	///   - `/sd/path/to/file.ext` for SD card
	///
	/// # Returns
	/// * `Result<String, String>` - File contents as a string or an error
	///   message
	pub fn read_file_string(&self, path: &str) -> Result<String, String> {
		match self.read_file(path) {
			Ok(data) => {
				match str::from_utf8(&data) {
					Ok(s) => Ok(s.to_string()),
					Err(_) => Err("File contains invalid UTF-8".to_string()),
				}
			}
			Err(e) => Err(e),
		}
	}

	/// Delete a file
	///
	/// # Parameters
	/// * `path` - Path to the file
	///   - `/path/to/file.ext` for SPIFFS
	///   - `/sd/path/to/file.ext` for SD card
	///
	/// # Returns
	/// * `Result<(), String>` - Success or an error message
	pub fn delete_file(&self, path: &str) -> Result<(), String> {
		if path.starts_with(SD_PREFIX) {
			// SD card path
			if !self.sd_available {
				return Err(format!("SD card not available, cannot delete: {}", path));
			}

			log::debug!("Deleting from SD card: {}", path);

			let sd_path = Self::to_sd_path(path);
			SDCard::delete_file(&sd_path)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				return Err(format!("SPIFFS not available, cannot delete: {}", path));
			}

			log::debug!("Deleting from SPIFFS: {}", path);

			let spiffs_path = Self::to_spiffs_path(path);
			SPIFFS::delete_file(&spiffs_path)
		}
	}

	/// List files in a directory
	///
	/// # Parameters
	/// * `dir` - Directory path
	///   - `/path/to/dir` for SPIFFS
	///   - `/sd/path/to/dir` for SD card
	///
	/// # Returns
	/// * `Result<Vec<String>, String>` - List of file names or an error message
	pub fn list_files(&self, dir: &str) -> Result<Vec<String>, String> {
		if dir.starts_with(SD_PREFIX) {
			// SD card path
			if !self.sd_available {
				return Err(format!("SD card not available, cannot list files in: {}", dir));
			}

			log::debug!("Listing files from SD card: {}", dir);

			let sd_path = Self::to_sd_path(dir);
			SDCard::list_files(&sd_path)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				return Err(format!("SPIFFS not available, cannot list files in: {}", dir));
			}

			log::debug!("Listing files from SPIFFS: {}", dir);

			let spiffs_path = Self::to_spiffs_path(dir);
			SPIFFS::list_files(&spiffs_path)
		}
	}

	/// Create a directory
	///
	/// # Parameters
	/// * `dir` - Directory path
	///   - `/path/to/dir` for SPIFFS
	///   - `/sd/path/to/dir` for SD card
	///
	/// # Returns
	/// * `Result<(), String>` - Success or an error message
	pub fn create_dir(&self, dir: &str) -> Result<(), String> {
		if dir.starts_with(SD_PREFIX) {
			// SD card path
			if !self.sd_available {
				return Err(format!("SD card not available, cannot create directory: {}", dir));
			}

			log::debug!("Creating directory on SD card: {}", dir);

			let sd_path = Self::to_sd_path(dir);
			SDCard::create_dir(&sd_path)
		} else {
			// SPIFFS path
			if !self.spiffs_available {
				return Err(format!("SPIFFS not available, cannot create directory: {}", dir));
			}

			log::debug!("Creating directory on SPIFFS: {}", dir);

			let spiffs_path = Self::to_spiffs_path(dir);
			SPIFFS::create_dir(&spiffs_path)
		}
	}

	/// Get the preferred storage location based on file size and availability
	///
	/// This method helps decide where to store a file based on its size:
	/// - Small files (<= 1MB) go to SPIFFS if available
	/// - Larger files go to SD card if available
	/// - Falls back to the other storage if preferred one isn't available
	///
	/// # Parameters
	/// * `file_size` - Size of the file in bytes
	///
	/// # Returns
	/// * `String` - Recommended path prefix for the file
	pub fn get_preferred_storage(&self, file_size: usize) -> String {
		let sd_available = self.sd_available;
		let spiffs_available = self.spiffs_available;

		// Size threshold for SPIFFS (1MB)
		const SPIFFS_SIZE_THRESHOLD: usize = 1024 * 1024;

		if file_size <= SPIFFS_SIZE_THRESHOLD {
			// Prefer SPIFFS for small files
			if spiffs_available {
				String::from("/")
			} else if sd_available {
				String::from(SD_PREFIX)
			} else {
				log::error!("No storage available");
				String::from("/") // Default to SPIFFS path even if not available
			}
		} else {
			// Prefer SD card for large files
			if sd_available {
				String::from(SD_PREFIX)
			} else if spiffs_available {
				String::from("/")
			} else {
				log::error!("No storage available");
				String::from(SD_PREFIX) // Default to SD card path even if not available
			}
		}
	}

	/// Test the unified filesystem
	///
	/// This method tests basic operations on both SPIFFS and SD card
	pub fn test_fs(&self) {
		log::info!("=== Unified Filesystem Test ===");

		// Create a new FS instance
		let fs = FS::new();

		if self.sd_available {
			let sd_card = SD_CARD
				.try_lock()
				.expect("Failed to try_lock SD_CARD");
			// Test SD card driver
			sd_card
				.as_ref()
				.unwrap()
				.test_sd_card();
		}

		if self.spiffs_available {
			let spiffs = SPIFFS_STORAGE
				.try_lock()
				.expect("Failed to try_lock SPIFFS_STORAGE");
			// Test SPIFFS driver
			spiffs
				.as_ref()
				.unwrap()
				.test_spiffs();
		}

		// Test data
		let test_content = b"Hello, Unified Filesystem!";

		// Test SPIFFS
		if fs.spiffs_available {
			let spiffs_path = "/test_unified.txt";
			log::debug!("Testing SPIFFS with path: {}", spiffs_path);

			// Write test file
			match fs.write_file(spiffs_path, test_content) {
				Ok(_) => {
					log::debug!("SPIFFS write successful");

					// Read test file
					match fs.read_file(spiffs_path) {
						Ok(data) => {
							if data == test_content {
								log::debug!("SPIFFS read successful, content matches");
							} else {
								log::error!("SPIFFS content mismatch");
							}
						}
						Err(e) => log::error!("SPIFFS read failed: {}", e),
					}

					// Delete test file
					match fs.delete_file(spiffs_path) {
						Ok(_) => log::debug!("SPIFFS delete successful"),
						Err(e) => log::error!("SPIFFS delete failed: {}", e),
					}
				}
				Err(e) => log::error!("SPIFFS write failed: {}", e),
			}
		} else {
			log::debug!("SPIFFS not initialized, skipping test");
		}

		// Test SD card
		if fs.sd_available {
			let sd_path = "/sd/test_unified.txt";
			log::debug!("Testing SD card with path: {}", sd_path);

			// Write test file
			match fs.write_file(sd_path, test_content) {
				Ok(_) => {
					log::debug!("SD card write successful");

					// Read test file
					match fs.read_file(sd_path) {
						Ok(data) => {
							if data == test_content {
								log::debug!("SD card read successful, content matches");
							} else {
								log::debug!("SD card content mismatch");
							}
						}
						Err(e) => log::error!("SD card read failed: {}", e),
					}

					// Delete test file
					match fs.delete_file(sd_path) {
						Ok(_) => log::debug!("SD card delete successful"),
						Err(e) => log::error!("SD card delete failed: {}", e),
					}
				}
				Err(e) => log::error!("SD card write failed: {}", e),
			}
		} else {
			log::debug!("SD card not mounted, skipping test");
		}

		log::info!("Unified Filesystem test completed");
	}

	/// Creates a path compatible with the SD card driver from a unified path
	fn to_sd_path(path: &str) -> String {
		// SD card path
		let mut sd_path = path
			.trim_start_matches(SD_PREFIX)
			.to_string();

		// SD requires a leading slash so add if it does not exist
		if !sd_path.starts_with("/") {
			sd_path = format!("{}{}", "/", sd_path);
		}

		sd_path
	}

	fn to_spiffs_path(path: &str) -> String {
		let mut spiffs_path = path.to_string();

		// SPIFFS requires a leading slash so add if it does not exist
		if !spiffs_path.starts_with("/") {
			spiffs_path = format!("{}{}", "/", spiffs_path);
		}

		spiffs_path
	}
}
