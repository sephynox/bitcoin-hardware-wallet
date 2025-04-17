//! Random number generation module
//!
//! This module provides a safe Rust interface to the ESP32's hardware random
//! number generator.

use alloc::sync::Arc;

use lazy_static::lazy_static;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;

use crate::utils::mutex::Mutex;

extern "C" {
	// ESP-IDF random functions
	fn esp_random() -> u32;
}

lazy_static! {
	static ref CHACHA_RNG: Arc<Mutex<ChaCha20Rng>> = {
		// For ChaCha20, we need a 32-byte seed (256 bits)
		let mut seed = [0u8; 32];
		for i in 0..8 {
			let random_value = unsafe { esp_random() };
			if random_value == 0 {
				panic!("Random value is 0, cannot use as seed");
			}

			seed[i*4] = (random_value >> 24) as u8;
			seed[i*4 + 1] = (random_value >> 16) as u8;
			seed[i*4 + 2] = (random_value >> 8) as u8;
			seed[i*4 + 3] = random_value as u8;
		}

		Arc::new(Mutex::new(ChaCha20Rng::from_seed(seed)))
	};
}

/// Get a cryptographically secure random u32 using ChaCha20.
///
/// This function uses the ChaCha20 algorithm, which is designed for
/// cryptographic security. It's suitable for security-sensitive operations
/// where the randomness quality is critical.
///
/// ChaCha20 provides:
/// 1. Cryptographic security (suitable for keys, nonces, etc.)
/// 2. Excellent statistical properties
/// 3. Good performance on embedded systems
///
/// # Returns
/// A cryptographically secure random 32-bit unsigned integer
pub fn random_u32() -> u32 {
	let mut rng = CHACHA_RNG
		.lock()
		.expect("Failed to lock mutex");

	rng.next_u32()
}

/// Fill a buffer with cryptographically secure random bytes using ChaCha20.
///
/// This function uses the ChaCha20 algorithm, which is designed for
/// cryptographic security. It's suitable for security-sensitive operations
/// where the randomness quality is critical.
///
/// # Arguments
/// * `buf` - The buffer to fill with random bytes
pub fn random_fill(buf: &mut [u8]) {
	let mut rng = CHACHA_RNG
		.lock()
		.expect("Failed to lock mutex");

	rng.fill_bytes(buf);
}
