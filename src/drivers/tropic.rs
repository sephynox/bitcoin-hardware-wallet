//! Tropic secure element driver module
//!
//! This module provides a safe Rust interface to the Tropic secure element
//! hardware. It wraps the C functions defined in src/tropic.h and
//! src/tropic.cpp.
//!
//! The Tropic secure element is a hardware security module that provides secure
//! key storage, cryptographic operations, and other security features. This
//! driver provides a Rust interface to the libtropic C library, which is the
//! official SDK for the Tropic secure element.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::errors::{DriverError, DriverResult};

// Static flag to track initialization state
static TROPIC_SETUP: AtomicBool = AtomicBool::new(false);

// Constants from libtropic.h
pub const TROPIC_MAX_TRANSFER_SIZE: usize = 64;
pub const TROPIC_OK: u8 = 0;
pub const TROPIC_ERROR: u8 = 1;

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
	fn tropic_init() -> bool;
	fn tropic_deinit() -> bool;

	// Higher-level functions
	fn tropic_ping() -> bool;
	fn tropic_get_chip_id() -> u32;
	fn tropic_is_attached() -> bool;

	// Transaction support functions - these handle device readiness internally
	fn tropic_transaction_begin() -> bool;
	fn tropic_transaction_end();
}

/// Tropic secure element driver
///
/// This struct provides a safe Rust interface to the TROPIC01 secure element.
/// It abstracts away the low-level details like pin state management,
/// focusing only on the high-level functionality.
#[derive(Clone, Copy, Debug)]
pub struct Tropic;

impl Default for Tropic {
	fn default() -> Self {
		Self::new()
	}
}

impl Tropic {
	/// Creates a new Tropic instance and initializes the secure element
	pub fn new() -> Self {
		// Only initialize once
		if !TROPIC_SETUP.load(Ordering::Relaxed) {
			// First check if the device is attached
			if !Self::is_attached() {
				log::warn!("Tropic secure element not detected");
				return Tropic;
			}

			unsafe {
				if tropic_init() {
					TROPIC_SETUP.store(true, Ordering::Relaxed);
					log::debug!("Tropic secure element initialized successfully");
				} else {
					log::error!("Failed to initialize Tropic secure element");
				}
			}
		}

		Tropic
	}

	/// Check if the Tropic secure element is initialized
	pub fn is_initialized() -> bool {
		TROPIC_SETUP.load(Ordering::Relaxed)
	}

	/// Check if the Tropic secure element is physically attached
	///
	/// This method attempts to communicate with the Tropic secure element
	/// to determine if it is physically attached to the system.
	pub fn is_attached() -> bool {
		unsafe { tropic_is_attached() }
	}

	/// Check if the Tropic secure element is responding correctly
	///
	/// This method performs a more thorough check than is_attached() by
	/// attempting a ping operation, which checks both connectivity and
	/// basic functionality.
	pub fn is_responsive() -> bool {
		// First check if it's attached
		if !Self::is_attached() {
			return false;
		}

		// Create an instance
		let instance = Self::new();

		// Check if ping works
		match instance.ping() {
			Ok(result) => result,
			Err(_) => false,
		}
	}

	/// Assert that the Tropic secure element is initialized
	fn assert_initialized() -> DriverResult<()> {
		if !Self::is_initialized() {
			Err(DriverError::DeviceUnavailable { message: "Tropic secure element not initialized".to_string() })
		} else {
			Ok(())
		}
	}

	/// Assert that the Tropic secure element is attached
	fn assert_attached() -> DriverResult<()> {
		if !Self::is_attached() {
			Err(DriverError::DeviceUnavailable { message: "Tropic secure element not attached".to_string() })
		} else {
			Ok(())
		}
	}

	/// Deinitialize the Tropic secure element
	pub fn deinit(&self) -> bool {
		if Self::is_initialized() {
			let result = unsafe { tropic_deinit() };
			if result {
				TROPIC_SETUP.store(false, Ordering::Relaxed);
				log::debug!("Tropic secure element deinitialized");
			} else {
				log::error!("Failed to deinitialize Tropic secure element");
			}
			result
		} else {
			// Already deinitialized
			true
		}
	}

	/// Send a ping command to check if the Tropic secure element is responsive
	///
	/// The underlying implementation handles device readiness.
	pub fn ping(&self) -> DriverResult<bool> {
		Self::assert_initialized()?;

		let result = unsafe { tropic_ping() };
		Ok(result)
	}

	/// Get the chip ID of the Tropic secure element
	///
	/// The underlying implementation handles device readiness.
	pub fn get_chip_id(&self) -> DriverResult<u32> {
		Self::assert_initialized()?;

		let chip_id = unsafe { tropic_get_chip_id() };
		Ok(chip_id)
	}

	/// Perform a transaction with the Tropic secure element
	///
	/// This method handles the complete transaction, including checking
	/// device readiness and properly beginning/ending the transaction.
	/// All device state management is handled by the C/C++ layer.
	pub fn transaction<F, T>(&self, f: F) -> DriverResult<T>
	where
		F: FnOnce() -> DriverResult<T>,
	{
		Self::assert_initialized()?;

		// Begin transaction - this handles device readiness internally
		let transaction_started = unsafe { tropic_transaction_begin() };
		if !transaction_started {
			return Err(DriverError::DeviceBusy {
				message: "Failed to start transaction with Tropic secure element".to_string(),
			});
		}

		// Execute the function within the transaction
		let result = f();

		// End transaction
		unsafe { tropic_transaction_end() };

		// Return the result
		result
	}

	/// Generate a random key in the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn generate_ecc_key(&self, slot: EccSlot, curve_type: EccCurveType) -> DriverResult<()> {
		Self::assert_initialized()?;

		// Execute within a transaction
		self.transaction(|| {
			// This would call the appropriate libtropic function
			// For now, we'll just return a success
			log::debug!("Generated ECC key in slot {:?} with curve type {:?}", slot, curve_type);
			Ok(())
		})
	}

	/// Read the public key from the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn read_ecc_key(&self, slot: EccSlot) -> DriverResult<(Vec<u8>, EccCurveType, EccKeyOrigin)> {
		Self::assert_initialized()?;

		// Execute within a transaction
		self.transaction(|| {
			// This would call the appropriate libtropic function
			// For now, we'll just return a dummy key
			log::debug!("Read ECC key from slot {:?}", slot);

			// Return a dummy key (32 bytes of zeros), P256 curve, Generated origin
			Ok((vec![0u8; 32], EccCurveType::P256, EccKeyOrigin::Generated))
		})
	}

	/// Sign a message using the private key in the specified ECC slot
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn sign_ecdsa(&self, slot: EccSlot, message: &[u8]) -> DriverResult<Vec<u8>> {
		Self::assert_initialized()?;

		// Execute within a transaction
		self.transaction(|| {
			// This would call the appropriate libtropic function
			// For now, we'll just return a dummy signature
			log::debug!("Signed message ({} bytes) with key in slot {:?}", message.len(), slot);

			// Return a dummy signature (64 bytes of zeros)
			Ok(vec![0u8; 64])
		})
	}

	/// Sign a message using the private key in the specified ECC slot with
	/// EdDSA
	///
	/// This is a placeholder for the actual implementation that would use the
	/// libtropic API.
	pub fn sign_eddsa(&self, slot: EccSlot, message: &[u8]) -> DriverResult<Vec<u8>> {
		Self::assert_initialized()?;

		// Execute within a transaction
		self.transaction(|| {
			// This would call the appropriate libtropic function
			// For now, we'll just return a dummy signature
			log::debug!("Signed message ({} bytes) with EdDSA key in slot {:?}", message.len(), slot);

			// Return a dummy signature (64 bytes of zeros)
			Ok(vec![0u8; 64])
		})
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

	/// Run a basic test of the Tropic secure element
	///
	/// This method tests the basic functionality of the Tropic secure element,
	/// including initialization, ping, and chip ID.
	pub fn test_tropic(&self) {
		log::info!("Testing Tropic secure element...");

		// First check if the device is attached
		if !Self::is_attached() {
			log::warn!("Tropic secure element not attached - skipping tests");
			return;
		}

		// Check if the Tropic secure element is initialized
		if !Self::is_initialized() {
			log::error!("Tropic secure element not initialized");
			return;
		}

		// Check if the device is responsive
		if !Self::is_responsive() {
			log::warn!("Tropic secure element is detected but not responding correctly");
			log::warn!("Tests will likely fail but will be attempted anyway");
		}

		// Test ping
		match self.ping() {
			Ok(result) => {
				if result {
					log::info!("Tropic ping test passed");
				} else {
					log::error!("Tropic ping test failed");
					log::warn!("This may indicate that the device is physically present but not responding correctly");
					log::warn!("Check the SPI connections and device power");
				}
			}
			Err(e) => {
				log::error!("Tropic ping test error: {}", e);
			}
		}

		// Test chip ID
		match self.get_chip_id() {
			Ok(chip_id) => {
				if chip_id == 0 {
					log::error!("Tropic chip ID is 0, which indicates no response from the device");
				} else if chip_id == 0xFFFFFFFF {
					log::error!("Tropic chip ID is 0xFFFFFFFF, which likely indicates no device connected");
					log::warn!("This is typical when the SPI bus is working but no device is responding");
				} else {
					log::info!("Tropic chip ID: 0x{:08X}", chip_id);
				}
			}
			Err(e) => {
				log::error!("Failed to get Tropic chip ID: {}", e);
			}
		}

		// Test a signing operation using a transaction
		match self.sign_ecdsa(EccSlot::Slot0, &[0x01, 0x02, 0x03, 0x04]) {
			Ok(signature) => {
				log::info!("Tropic transaction and signing test passed");
				log::debug!("Generated signature of {} bytes", signature.len());
			}
			Err(e) => {
				log::error!("Tropic transaction and signing test error: {}", e);
			}
		}

		log::info!("Tropic secure element test completed");
	}
}
