//! Secure element driver module
//!
//! This module provides a safe Rust interface to various secure element
//! hardware.

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::errors::{DriverError, DriverResult};
use crate::utils::thread;

// Static flag to track initialization state
static SECURE_ELEMENT_SETUP: AtomicBool = AtomicBool::new(false);

/// ECC key slot indexes
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EccSlot {
	Slot0 = 0,
	Slot1 = 1,
	Slot2 = 2,
	Slot3 = 3,
	Slot4 = 4,
	Slot5 = 5,
	Slot6 = 6,
	Slot7 = 7,
	Slot8 = 8,
	Slot9 = 9,
	Slot10 = 10,
	Slot11 = 11,
	Slot12 = 12,
	Slot13 = 13,
	Slot14 = 14,
	Slot15 = 15,
	Slot16 = 16,
	Slot17 = 17,
	Slot18 = 18,
	Slot19 = 19,
	Slot20 = 20,
	Slot21 = 21,
	Slot22 = 22,
	Slot23 = 23,
	Slot24 = 24,
	Slot25 = 25,
	Slot26 = 26,
	Slot27 = 27,
	Slot28 = 28,
	Slot29 = 29,
	Slot30 = 30,
	Slot31 = 31,
}

/// ECC curve types
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EccCurveType {
	P256 = 1,
	Ed25519 = 2,
}

/// ECC key origin
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EccKeyOrigin {
	Generated = 1,
	Stored = 2,
}

extern "C" {
	// Initialization functions
	fn secure_element_init() -> bool;
	fn secure_element_deinit() -> bool;

	// Higher-level functions
	fn secure_element_ping() -> bool;
	fn secure_element_get_chip_id() -> u32;
	fn secure_element_is_attached() -> bool;
	fn secure_element_get_fw_version() -> u32;

	// Transaction support functions - these handle device readiness internally
	fn secure_element_transaction_begin() -> bool;
	fn secure_element_transaction_end();
}

/// Secure element driver
///
/// This struct provides a safe Rust interface to the TROPIC01 secure element.
/// It abstracts away the low-level details like pin state management,
/// focusing only on the high-level functionality.
#[derive(Clone, Copy, Debug)]
pub struct SecureElement;

impl Default for SecureElement {
	fn default() -> Self {
		Self::new()
	}
}

impl SecureElement {
	// Stack size for the secure element transaction thread
	// Set to 32KB to prevent stack overflow during session management
	const TRANSACTION_THREAD_STACK_SIZE: usize = 32 * 1024;

	/// Creates a new SecureElement instance and initializes the secure element
	pub fn new() -> Self {
		// Initialize if needed
		Self::init();

		SecureElement
	}

	/// Check if the secure element is initialized
	pub fn is_initialized() -> bool {
		SECURE_ELEMENT_SETUP.load(Ordering::Relaxed)
	}

	/// Check if the secure element is physically attached
	///
	/// This method attempts to communicate with the secure element
	/// to determine if it is physically attached to the system.
	pub fn is_attached() -> bool {
		unsafe { secure_element_is_attached() }
	}

	/// Assert that the secure element is initialized
	fn assert_initialized() -> DriverResult<()> {
		// Check if attached first
		Self::assert_attached()?;

		if !Self::is_initialized() {
			Err(DriverError::DeviceUnavailable { message: "Secure element not initialized".to_string() })
		} else {
			Ok(())
		}
	}

	/// Assert that the secure element is attached
	fn assert_attached() -> DriverResult<()> {
		if !Self::is_attached() {
			Err(DriverError::DeviceUnavailable { message: "Secure element not attached".to_string() })
		} else {
			Ok(())
		}
	}

	pub fn init() -> bool {
		if !Self::is_initialized() {
			unsafe {
				if secure_element_init() {
					SECURE_ELEMENT_SETUP.store(true, Ordering::Relaxed);
					log::debug!("Secure element initialized successfully");
				} else {
					log::error!("Failed to initialize secure element");
				}
			}
		}

		Self::is_initialized()
	}

	/// Deinitialize the secure element
	pub fn deinit(&self) -> bool {
		if Self::is_initialized() {
			let result = unsafe { secure_element_deinit() };
			if result {
				SECURE_ELEMENT_SETUP.store(false, Ordering::Relaxed);
				log::debug!("Secure element deinitialized");
			} else {
				log::error!("Failed to deinitialize secure element");
			}
			result
		} else {
			// Already deinitialized
			true
		}
	}

	/// Send a ping command to check if the secure element is responsive
	///
	/// The underlying implementation handles device readiness.
	pub fn ping() -> DriverResult<bool> {
		Self::assert_initialized()?;

		let result = unsafe { secure_element_ping() };
		Ok(result)
	}

	/// Get the chip ID of the secure element
	///
	/// The underlying implementation handles device readiness.
	pub fn get_chip_id() -> DriverResult<u32> {
		Self::assert_initialized()?;

		let chip_id = unsafe { secure_element_get_chip_id() };
		Ok(chip_id)
	}

	/// Get the firmware version of the secure element
	///
	/// The underlying implementation handles device readiness.
	pub fn get_fw_version() -> DriverResult<u32> {
		Self::assert_initialized()?;

		let fw_version = unsafe { secure_element_get_fw_version() };
		Ok(fw_version)
	}

	/// Perform a transaction with the  secure element
	///
	/// This method handles the complete transaction by creating a dedicated
	/// thread with a larger stack for secure session management.
	pub fn transaction<F, T>(&self, f: F) -> DriverResult<T>
	where
		F: FnOnce() -> DriverResult<T> + Send + 'static,
		T: Send + 'static,
	{
		Self::assert_initialized()?;

		// Create a thread builder with a larger stack
		let builder = thread::Builder::new()
			.name(String::from("secure_element_transaction"))
			.stack_size(Self::TRANSACTION_THREAD_STACK_SIZE);

		// Spawn the thread to handle the transaction
		let handle = builder
			.spawn(move || {
				// Begin transaction
				log::debug!("Starting secure transaction in dedicated thread");
				let transaction_started = unsafe { secure_element_transaction_begin() };
				if !transaction_started {
					return Err(DriverError::DeviceBusy {
						message: "Failed to start transaction with secure element".to_string(),
					});
				}

				// Execute the function within the transaction
				let result = f();

				// End transaction
				unsafe { secure_element_transaction_end() };

				// Return the result
				result
			})
			.map_err(|e| DriverError::IOError { message: format!("Failed to spawn transaction thread: {:?}", e) })?;

		// Wait for the transaction to complete
		handle
			.join()
			.map_err(|_| DriverError::IOError { message: "Transaction thread panicked".to_string() })?
	}

	/// TODO
	/// Generate a random key in the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn generate_ecc_key(&self, slot: EccSlot, curve_type: EccCurveType) -> DriverResult<()> {
		Self::assert_initialized()?;

		// This would call the appropriate libtropic function
		// For now, we'll just return a success
		log::debug!("Generated ECC key in slot {:?} with curve type {:?}", slot, curve_type);
		Ok(())
	}

	/// TODO
	/// Read the public key from the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn read_ecc_key(&self, slot: EccSlot) -> DriverResult<(Vec<u8>, EccCurveType, EccKeyOrigin)> {
		Self::assert_initialized()?;

		// This would call the appropriate libtropic function
		// For now, we'll just return a dummy key
		log::debug!("Read ECC key from slot {:?}", slot);

		// Return a dummy key (32 bytes of zeros), P256 curve, Generated origin
		Ok((vec![0u8; 32], EccCurveType::P256, EccKeyOrigin::Generated))
	}

	/// TODO
	/// Sign a message using the private key in the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn sign_ecdsa(&self, slot: EccSlot, message: &[u8]) -> DriverResult<Vec<u8>> {
		Self::assert_initialized()?;

		// This would call the appropriate libtropic function
		// For now, we'll just return a dummy signature
		log::debug!("Signed message ({} bytes) with key in slot {:?}", message.len(), slot);

		// Return a dummy signature (64 bytes of zeros)
		Ok(vec![0u8; 64])
	}

	/// TODO
	/// Sign a message using the private key in the specified ECC slot with
	/// EdDSA
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn sign_eddsa(&self, slot: EccSlot, message: &[u8]) -> DriverResult<Vec<u8>> {
		Self::assert_initialized()?;

		// This would call the appropriate libtropic function
		// For now, we'll just return a dummy signature
		log::debug!("Signed message ({} bytes) with EdDSA key in slot {:?}", message.len(), slot);

		// Return a dummy signature (64 bytes of zeros)
		Ok(vec![0u8; 64])
	}

	/// Verify an EdDSA signature
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn verify_eddsa(message: &[u8], public_key: &[u8], signature: &[u8]) -> DriverResult<bool> {
		// This would call the appropriate libtropic function
		// For now, we'll just return success
		log::debug!(
			"Verified EdDSA signature for message ({} bytes) with key ({} bytes) and signature ({} bytes)",
			message.len(),
			public_key.len(),
			signature.len()
		);
		Ok(true)
	}

	/// Run a basic test of the secure element
	///
	/// This method tests the basic functionality of the secure element,
	/// including initialization, ping, and chip ID.
	pub fn test_tropic(&self) {
		log::info!("Testing secure element...");

		// Initialize if needed
		Self::init();

		// Create a thread builder with a larger stack
		let builder = thread::Builder::new()
			.name(String::from("secure_element_transaction"))
			.stack_size(64 * 1024);

		// Spawn the thread to handle the transaction
		let handle = builder
			.spawn(move || {
				// Check if the device is attached
				if !Self::is_attached() {
					log::warn!("Secure element not attached");
				} else {
					log::info!("Secure element attached.");
				}
				// Wait for the transaction to complete
			})
			.expect("Failed to spawn transaction thread");

		handle
			.join()
			.map_err(|_| DriverError::IOError { message: "Transaction thread panicked".to_string() })
			.unwrap();

		// Check if the secure element is initialized
		if !Self::is_initialized() {
			log::error!("Secure element not initialized");
		}

		// Test chip ID
		match Self::get_chip_id() {
			Ok(chip_id) => {
				if chip_id == 0 {
					log::error!("Chip ID is 0, which indicates no response from the device");
				} else if chip_id == 0xFFFFFFFF {
					log::error!("Chip ID is 0xFFFFFFFF, which likely indicates no device connected");
					log::warn!("This is typical when the SPI bus is working but no device is responding");
				} else {
					log::info!("Secure element chip ID: 0x{:08X}", chip_id);
				}
			}
			Err(e) => {
				log::error!("Failed to get secure element chip ID: {}", e);
			}
		}

		// Test firmware version
		match Self::get_fw_version() {
			Ok(fw_version) => {
				if fw_version == 0 {
					log::error!("Firmware version is 0, which indicates no response from the device");
				} else {
					log::info!("Secure element firmware version: 0x{:08X}", fw_version);
				}
			}
			Err(e) => {
				log::error!("Failed to get secure element firmware version: {}", e);
			}
		}

		// Start a transaction
		if let Err(e) = self.transaction(move || {
			// Test ping
			match Self::ping() {
				Ok(result) => {
					if result {
						log::info!("Secure element ping test passed");
					} else {
						log::error!("Secure element ping test failed");
					}
				}
				Err(e) => {
					log::error!("Secure element ping test error: {}", e);
				}
			}

			// Test chip ID
			match Self::get_chip_id() {
				Ok(chip_id) => {
					if chip_id == 0 {
						log::error!("Chip ID is 0, which indicates no response from the device");
					} else if chip_id == 0xFFFFFFFF {
						log::error!("Chip ID is 0xFFFFFFFF, which likely indicates no device connected");
						log::warn!("This is typical when the SPI bus is working but no device is responding");
					} else {
						log::info!("Secure element chip ID: 0x{:08X}", chip_id);
					}
				}
				Err(e) => {
					log::error!("Failed to get secure element chip ID: {}", e);
				}
			}

			Ok(())
		}) {
			log::error!("Secure element transaction test error: {}", e);
		}

		// Clean up
		self.deinit();

		log::info!("Secure element test completed");
	}
}
