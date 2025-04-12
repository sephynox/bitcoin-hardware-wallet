//! Random number generation module
//!
//! This module provides a safe Rust interface to the ESP32's hardware random number generator.

#![allow(dead_code)]

extern "C" {
	// ESP-IDF random functions
	fn esp_random() -> u32;
	fn esp_fill_random(buf: *mut u8, len: usize);
}

/// Fill a buffer with random bytes using ESP32's hardware RNG
pub fn fill_random(buffer: &mut [u8]) {
	// Add detailed logging
	log::debug!("fill_random: buffer length = {}", buffer.len());
	log::debug!("fill_random: buffer pointer = {:p}", buffer.as_ptr());

	// Check for null or invalid pointers
	if buffer.is_empty() {
		log::error!("fill_random: buffer is empty");
		return;
	}

	// Call the C function with additional safety checks
	unsafe {
		log::debug!("fill_random: calling esp_fill_random");
		esp_fill_random(buffer.as_mut_ptr(), buffer.len());
		log::debug!("fill_random: esp_fill_random completed");
	}

	// Log the first few bytes for debugging
	if buffer.len() >= 4 {
		log::debug!(
			"fill_random: first 4 bytes = {:02x} {:02x} {:02x} {:02x}",
			buffer[0],
			buffer[1],
			buffer[2],
			buffer[3]
		);
	}
}

/// Get a random u32 using ESP32's hardware RNG
pub fn random_u32() -> u32 {
	unsafe { esp_random() }
}
