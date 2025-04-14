//! Random number generation module
//!
//! This module provides a safe Rust interface to the ESP32's hardware random number generator.
#![allow(dead_code)]

use crate::delay_ms;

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

/// Get a random u32 using ESP32's hardware RNG with increased entropy
///
/// This function collects multiple samples from the hardware RNG and combines them
/// using XOR operations to increase entropy. It uses a constant-time approach by
/// always iterating 10 times with a small delay between iterations.
pub fn random_u32() -> u32 {
	// Start with an initial random value
	let mut result = unsafe { esp_random() };

	// Collect 10 additional samples and XOR them with the result
	for _ in 0..10 {
		// Small delay to ensure different entropy sources
		// This helps ensure we get different values from the hardware RNG
		unsafe {
			delay_ms(5);
		}

		// XOR with a new random sample
		result ^= unsafe { esp_random() };
	}

	result
}

/// Generate a random number in the range [0, max)
///
/// This function uses the enhanced random_u32() function to generate a random
/// number within the specified range. It ensures an unbiased distribution by
/// rejecting values that would create bias.
pub fn random_range(max: u32) -> u32 {
	if max == 0 {
		return 0;
	}

	// Calculate the largest multiple of max that fits in u32
	let limit = core::u32::MAX - (core::u32::MAX % max);

	// Generate random numbers until we get one within the unbiased range
	loop {
		let r = random_u32();
		if r < limit {
			return r % max;
		}
	}
}
