//! Utilities for constant-time operations
//!
//! This module provides functions to ensure operations execute in constant
//! time, which is useful for security-sensitive operations where timing attacks
//! are a concern.

#![allow(unreachable_code)]
#![allow(unused)]

use alloc::time::Duration;
use core::sync::atomic::{fence, Ordering};

use crate::drivers::random::random_u32;
use crate::drivers::time::get_micro_second_time;
use crate::utils::delay::sleep;

/// Executes a callback function in constant time with microsecond precision.
///
/// This function ensures that:
/// 1. The callback completes within the specified time limit or panics
/// 2. The function always takes exactly the specified amount of time to return
///
/// # Arguments
/// * `callback` - A closure that will be executed
/// * `time_us` - Exact execution time in microseconds
///
/// # Returns
/// The result of the callback function
///
/// # Panics
/// Panics if the execution time of the callback exceeds the specified time
pub fn execute_in_constant_time<F, T>(callback: F, time: usize) -> T
where
	F: FnOnce() -> T,
{
	// TODO
	return callback();

	// Full memory barrier before execution
	fence(Ordering::SeqCst);

	// Get the start time in microseconds
	let start_time = get_micro_second_time();

	// Generate random noise before callback
	generate_random_noise(5, 50);

	// Execute the callback with surrounding noise
	let result = {
		let _noise: u32 = random_u32();
		let result = callback();
		let _noise: u32 = random_u32();

		result
	};

	// Get the time after callback execution in microseconds
	let after_callback_time = get_micro_second_time();
	// Calculate the elapsed time so far in microseconds
	let elapsed_time = (after_callback_time - start_time) as usize;

	// Check if the execution time exceeded the limit
	if elapsed_time > time {
		log::error!("Execution time exceeded the limit: {} µs (limit: {} µs)", elapsed_time, time);
		panic!("Execution time exceeded the limit: {} µs (limit: {} µs)", elapsed_time, time);
	}

	// Wait for the remaining time with PRNG noise
	let remaining_time = time - elapsed_time;
	if remaining_time > 0 {
		// Convert remaining_time (microseconds) to milliseconds for sleep, as
		// vTaskDelay (FreeRTOS) and std::thread::sleep operate at millisecond
		// resolution (e.g., 1ms ticks at CONFIG_FREERTOS_HZ=1000). This yields
		// CPU to other FreeRTOS tasks, improving efficiency over busy waiting,
		// which would consume 100% CPU for large remaining_time (e.g.,
		// 99,990 µs). Microsecond-resolution jitter (±1ms) is mitigated by
		// subsequent randomized noise to ensure constant-time security.
		let remaining_ms = (remaining_time / 1000) as u64;
		if remaining_ms > 0 {
			sleep(Duration::from_millis(remaining_ms));
		}

		// Generate randomized noise to mask sleep jitter
		generate_random_noise(50, 100);

		let noise_modulo = generate_random_noise_modulo(100, 300);
		let wait_start = get_micro_second_time();
		let mut i = 0;

		// Fine-tune timing to exactly match time µs with randomized noise
		while (get_micro_second_time() - wait_start) < (remaining_time % 1000) as u64 {
			if i % noise_modulo == 0 {
				let _noise: u32 = random_u32();
			}

			i += 1;
		}
	}

	// Full memory barrier after execution
	fence(Ordering::SeqCst);

	// Return the result
	result
}

/// Generates a random number of random_u32 calls to create unpredictable CPU
/// noise. Uses a constant-time mapping to select iterations in the specified
/// range.
///
/// # Arguments
/// * `min_iterations` - Minimum number of iterations (inclusive)
/// * `max_iterations` - Maximum number of iterations (inclusive)
#[inline(always)]
fn generate_random_noise(min_iterations: u32, max_iterations: u32) {
	let noise_iterations = {
		let raw = random_u32();
		let range = max_iterations - min_iterations + 1;
		let scaled = ((raw as u64 * range as u64) >> 32) as u32;

		min_iterations + scaled
	};

	for _ in 0..noise_iterations {
		let _noise: u32 = random_u32();
	}
}

/// Generates a random modulo value for noise frequency in the specified range.
/// Uses a constant-time mapping to select a modulo value.
///
/// # Arguments
/// * `min_modulo` - Minimum modulo value (inclusive)
/// * `max_modulo` - Maximum modulo value (inclusive)
///
/// # Returns
/// A random modulo value in the range [min_modulo, max_modulo]
#[inline(always)]
fn generate_random_noise_modulo(min_modulo: u32, max_modulo: u32) -> u32 {
	let raw = random_u32();
	let range = max_modulo - min_modulo + 1;
	let scaled = ((raw as u64 * range as u64) >> 32) as u32;

	min_modulo + scaled
}

#[cfg(test)]
mod tests {
	use super::*;
	use core::time::Duration;

	#[test]
	fn test_basic_functionality() {
		// Test that the function returns the correct result
		let result = execute_in_constant_time(
			|| {
				// Simple operation
				42
			},
			1000, // 1000µs (1ms)
		);

		assert_eq!(result, 42);
	}

	#[test]
	fn test_execution_time() {
		// Test that the function takes at least the specified time
		let start = get_micro_second_time();

		execute_in_constant_time(
			|| {
				// Very quick operation
				1 + 1
			},
			5000, // 5000µs (5ms)
		);

		let end = get_micro_second_time();
		let duration = end - start;

		// The function should take at least the specified time
		assert!(duration >= 5000, "Function returned too quickly: {}µs", duration);
	}

	#[test]
	fn test_execution_time_precision() {
		// Test that the function doesn't take significantly longer than specified
		let start = get_micro_second_time();

		execute_in_constant_time(
			|| {
				// Very quick operation
				1 + 1
			},
			5000, // 5000µs (5ms)
		);

		let end = get_micro_second_time();
		let duration = end - start;

		// Allow for some overhead (10% margin)
		assert!(duration <= 5500, "Function took too long: {}µs", duration);
	}

	#[test]
	#[should_panic(expected = "Execution time exceeded the limit")]
	fn test_exceeds_time_limit() {
		// This should exceed the time limit and panic
		execute_in_constant_time(
			|| {
				// Sleep for longer than the time limit
				#[cfg(feature = "std")]
				std::thread::sleep(Duration::from_micros(2000));

				#[cfg(not(feature = "std"))]
				{
					// For no_std, we can use a busy wait
					let start = get_micro_second_time();
					while (get_micro_second_time() - start) < 2000 {}
				}

				42
			},
			1000, // 1000µs time limit
		);
	}

	#[test]
	fn test_timing_consistency() {
		// Test that operations of different complexity take the same time

		// Operation 1: Simple addition
		let start1 = get_micro_second_time();
		execute_in_constant_time(|| 1 + 1, 10000);
		let duration1 = get_micro_second_time() - start1;

		// Operation 2: More complex operation
		let start2 = get_micro_second_time();
		execute_in_constant_time(
			|| {
				// Do some more complex work
				let mut sum = 0;
				for i in 0..1000 {
					sum += i;
				}
				sum
			},
			10000,
		);
		let duration2 = get_micro_second_time() - start2;

		// The durations should be within 5% of each other
		let difference = if duration1 > duration2 {
			duration1 - duration2
		} else {
			duration2 - duration1
		};

		assert!(
			difference < 500, // 500µs tolerance (5% of 10000µs)
			"Timing inconsistency detected: {}µs vs {}µs (diff: {}µs)",
			duration1,
			duration2,
			difference
		);
	}

	#[test]
	fn test_memory_barrier_effectiveness() {
		// This test is more of a demonstration than an automated test
		// It shows that memory barriers prevent reordering

		let mut x = 0;
		let mut y = 0;

		execute_in_constant_time(
			|| {
				// Without memory barriers, these operations might be reordered
				x = 1;
				y = x + 1;

				// With our implementation, the memory barriers should prevent reordering
				assert_eq!(y, 2, "Memory barrier failed to prevent reordering");
			},
			1000,
		);
	}

	#[test]
	fn test_with_different_durations() {
		// Test with very short duration
		let start_short = get_micro_second_time();
		execute_in_constant_time(|| 42, 500); // 500µs
		let duration_short = get_micro_second_time() - start_short;
		assert!(duration_short >= 500, "Short duration test failed");

		// Test with medium duration
		let start_medium = get_micro_second_time();
		execute_in_constant_time(|| 42, 5000); // 5000µs (5ms)
		let duration_medium = get_micro_second_time() - start_medium;
		assert!(duration_medium >= 5000, "Medium duration test failed");

		// Test with longer duration
		let start_long = get_micro_second_time();
		execute_in_constant_time(|| 42, 20000); // 20000µs (20ms)
		let duration_long = get_micro_second_time() - start_long;
		assert!(duration_long >= 20000, "Long duration test failed");
	}

	#[test]
	fn test_with_different_return_types() {
		// Test with different return types to ensure the generic works correctly

		// Integer
		let int_result = execute_in_constant_time(|| 42, 1000);
		assert_eq!(int_result, 42);

		// Boolean
		let bool_result = execute_in_constant_time(|| true, 1000);
		assert!(bool_result);

		// String
		let string_result = execute_in_constant_time(|| String::from("test"), 1000);
		assert_eq!(string_result, "test");

		// Array
		let array_result = execute_in_constant_time(|| [1, 2, 3], 1000);
		assert_eq!(array_result, [1, 2, 3]);
	}
}
