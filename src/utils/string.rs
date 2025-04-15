/// Utility functions for string handling
///
/// Converts a Rust string to a null-terminated C string
///
/// # Arguments
/// * `s` - The Rust string to convert
/// * `buffer` - A mutable buffer to store the null-terminated string
///
/// # Returns
/// The number of bytes written to the buffer (including the null terminator)
///
/// # Example
/// ```
/// let mut buffer = [0u8; 64];
/// let len = to_c_string("Hello, world!", &mut buffer);
/// ```
pub fn to_c_string(s: &str, buffer: &mut [u8]) -> usize {
	let bytes = s.as_bytes();
	let max_len = buffer.len();

	if max_len == 0 {
		return 0;
	}

	// Calculate the length to copy, leaving room for null terminator
	let copy_len = bytes
		.len()
		.min(max_len - 1);

	// Copy the string bytes
	buffer[..copy_len].copy_from_slice(&bytes[..copy_len]);

	// Add null terminator
	buffer[copy_len] = 0;

	// Return the total length including null terminator
	copy_len + 1
}

/// Converts a Rust string to a null-terminated C string in a fixed-size array
///
/// # Arguments
/// * `s` - The Rust string to convert
///
/// # Returns
/// A fixed-size array containing the null-terminated string
///
/// # Example
/// ```
/// let c_str = to_c_string_64("Hello, world!");
/// ```
pub fn to_c_string_64(s: &str) -> [u8; 64] {
	let mut buffer = [0u8; 64];
	to_c_string(s, &mut buffer);
	buffer
}

/// Converts a Rust string to a null-terminated C string in a fixed-size array
///
/// # Arguments
/// * `s` - The Rust string to convert
///
/// # Returns
/// A fixed-size array containing the null-terminated string
///
/// # Example
/// ```
/// let c_str = to_c_string_128("Hello, world!");
/// ```
pub fn to_c_string_128(s: &str) -> [u8; 128] {
	let mut buffer = [0u8; 128];
	to_c_string(s, &mut buffer);
	buffer
}

/// Converts a Rust string to a null-terminated C string in a fixed-size array
///
/// # Arguments
/// * `s` - The Rust string to convert
///
/// # Returns
/// A fixed-size array containing the null-terminated string
///
/// # Example
/// ```
/// let c_str = to_c_string_256("Hello, world!");
/// ```
pub fn to_c_string_256(s: &str) -> [u8; 256] {
	let mut buffer = [0u8; 256];
	to_c_string(s, &mut buffer);
	buffer
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_to_c_string_normal() {
		let mut buffer = [0u8; 64];
		let s = "Hello, world!";
		let len = to_c_string(s, &mut buffer);

		assert_eq!(len, s.len() + 1);

		for (i, &byte) in s
			.as_bytes()
			.iter()
			.enumerate()
		{
			assert_eq!(buffer[i], byte);
		}

		assert_eq!(buffer[s.len()], 0);
	}

	#[test]
	fn test_to_c_string_empty() {
		let mut buffer = [0u8; 64];
		let s = "";
		let len = to_c_string(s, &mut buffer);

		assert_eq!(len, 1);
		assert_eq!(buffer[0], 0);
	}

	#[test]
	fn test_to_c_string_buffer_too_small() {
		let mut small_buffer = [0u8; 5];
		let s = "Hello, world!";
		let len = to_c_string(s, &mut small_buffer);

		assert_eq!(len, 5);

		for (i, &byte) in s.as_bytes()[..4]
			.iter()
			.enumerate()
		{
			assert_eq!(small_buffer[i], byte);
		}

		assert_eq!(small_buffer[4], 0);
	}

	#[test]
	fn test_button_label_case() {
		let label = "Tap Me";
		let c_label = to_c_string_64(label);

		assert_eq!(c_label[label.len()], 0);

		for (i, &byte) in label
			.as_bytes()
			.iter()
			.enumerate()
		{
			assert_eq!(c_label[i], byte);
		}
	}
}
