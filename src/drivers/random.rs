//! Random number generation module
//!
//! This module provides a safe Rust interface to the ESP32's hardware random number generator.

extern "C" {
    // ESP-IDF random functions
    fn esp_random() -> u32;
    fn esp_fill_random(buf: *mut u8, len: usize);
}

/// Fill a buffer with random bytes using ESP32's hardware RNG
pub fn fill_random(buffer: &mut [u8]) {
    unsafe {
        esp_fill_random(buffer.as_mut_ptr(), buffer.len());
    }
}

/// Get a random u32 using ESP32's hardware RNG
pub fn random_u32() -> u32 {
    unsafe {
        esp_random()
    }
}
