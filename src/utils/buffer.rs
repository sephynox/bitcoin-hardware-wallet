// Buffer utility module
//
// This module provides utilities for working with buffers.

use core::fmt::Write;

/// A writer that writes to a byte buffer
///
/// This struct is used to write formatted text to a byte buffer.
/// It keeps track of the current position in the buffer and ensures
/// that writes don't exceed the buffer's capacity.
pub struct BufferWriter<'a> {
	buffer: &'a mut [u8],
	pos: usize,
}

impl<'a> BufferWriter<'a> {
	/// Creates a new BufferWriter with the given buffer
	///
	/// # Arguments
	/// * `buffer` - The buffer to write to
	///
	/// # Returns
	/// A new BufferWriter instance
	pub fn new(buffer: &'a mut [u8]) -> Self {
		BufferWriter { buffer, pos: 0 }
	}

	/// Returns the current position in the buffer
	pub fn position(&self) -> usize {
		self.pos
	}

	/// Returns the number of bytes written to the buffer
	pub fn bytes_written(&self) -> usize {
		self.pos
	}

	/// Returns the remaining capacity in the buffer
	pub fn remaining_capacity(&self) -> usize {
		self.buffer
			.len()
			.saturating_sub(self.pos)
	}

	/// Resets the position to the beginning of the buffer
	pub fn reset(&mut self) {
		self.pos = 0;
	}

	/// Returns a slice of the buffer containing the written data
	pub fn as_slice(&self) -> &[u8] {
		&self.buffer[..self.pos]
	}
}

impl Write for BufferWriter<'_> {
	fn write_str(&mut self, s: &str) -> core::fmt::Result {
		let remaining = self
			.buffer
			.len() - self.pos;
		let bytes = s.as_bytes();
		let len = bytes
			.len()
			.min(remaining);

		if len > 0 {
			self.buffer[self.pos..self.pos + len].copy_from_slice(&bytes[..len]);
			self.pos += len;
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_new_buffer_writer() {
		let mut buffer = [0u8; 10];
		let writer = BufferWriter::new(&mut buffer);
		assert_eq!(writer.position(), 0);
		assert_eq!(writer.remaining_capacity(), 10);
	}

	#[test]
	fn test_write_str() {
		let mut buffer = [0u8; 10];
		let mut writer = BufferWriter::new(&mut buffer);

		// Write a string that fits in the buffer
		write!(writer, "Hello").unwrap();
		assert_eq!(writer.position(), 5);
		assert_eq!(writer.remaining_capacity(), 5);
		assert_eq!(writer.as_slice(), b"Hello");

		// Write another string that fits in the remaining space
		write!(writer, ", Wor").unwrap();
		assert_eq!(writer.position(), 10);
		assert_eq!(writer.remaining_capacity(), 0);
		assert_eq!(writer.as_slice(), b"Hello, Wor");

		// Try to write more than the buffer can hold
		write!(writer, "ld!").unwrap();
		// Position should not change
		assert_eq!(writer.position(), 10);
		assert_eq!(writer.remaining_capacity(), 0);
		// Buffer should not be modified beyond its capacity
		assert_eq!(writer.as_slice(), b"Hello, Wor");
	}

	#[test]
	fn test_reset() {
		let mut buffer = [0u8; 10];
		let mut writer = BufferWriter::new(&mut buffer);

		write!(writer, "Hello").unwrap();
		assert_eq!(writer.position(), 5);

		writer.reset();
		assert_eq!(writer.position(), 0);

		// Write again after reset
		write!(writer, "World").unwrap();
		assert_eq!(writer.position(), 5);
		assert_eq!(writer.as_slice(), b"World");
	}

	#[test]
	fn test_empty_write() {
		let mut buffer = [0u8; 10];
		let mut writer = BufferWriter::new(&mut buffer);

		write!(writer, "").unwrap();
		assert_eq!(writer.position(), 0);
		assert_eq!(writer.as_slice(), b"");
	}

	#[test]
	fn test_zero_length_buffer() {
		let mut buffer = [0u8; 0];
		let mut writer = BufferWriter::new(&mut buffer);

		// Writing to a zero-length buffer should not panic
		write!(writer, "Hello").unwrap();
		assert_eq!(writer.position(), 0);
		assert_eq!(writer.remaining_capacity(), 0);
		assert_eq!(writer.as_slice(), b"");
	}
}
