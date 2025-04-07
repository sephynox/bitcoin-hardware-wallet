use std::fmt::Write;

use log::{Level, Metadata, Record};

use crate::utils::buffer::BufferWriter;
use crate::{debug_println, DEBUG_MODE};

/// Logger implementation
pub struct EmbeddedLogger;

impl log::Log for EmbeddedLogger {
	/// Check if a log message with the specified metadata would be logged
	fn enabled(&self, metadata: &Metadata) -> bool {
		if DEBUG_MODE {
			metadata.level() <= Level::Debug
		} else {
			metadata.level() <= Level::Info
		}
	}

	/// Log a message with the specified level
	fn log(&self, record: &Record) {
		if self.enabled(record.metadata()) {
			// Convert log level to u8
			let level = match record.level() {
				Level::Error => 0,
				Level::Warn => 1,
				Level::Info => 2,
				Level::Debug => 3,
				Level::Trace => 4,
			};

			// Create a buffer to hold the message
			let mut buffer = [0u8; 128];
			// Use write_str to format the message
			let _ = write!(BufferWriter::new(&mut buffer), "{}", record.args());

			// Ensure null termination
			if let Some(null_pos) = buffer.iter().position(|&x| x == 0) {
				buffer[null_pos] = b'\0';
			} else {
				buffer[buffer.len() - 1] = b'\0';
			}

			unsafe {
				debug_println(level, buffer.as_ptr());
			}
		}
	}

	fn flush(&self) {}
}
