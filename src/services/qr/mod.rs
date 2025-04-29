//! QR code service module for generating and detecting QR codes
//!
//! This module provides functionality for:
//! - Generating QR codes from data
//! - Creating Bitcoin-specific QR codes with logos
//! - Detecting QR codes from camera input
//! - Displaying QR code data on screen

// Module definitions
mod detector;
pub mod generator;

// Re-export the public API
pub use detector::{has_finder_patterns, Point, QrDetectResult, QrDetectionState, QrLocation};
pub use generator::{
	// QrCode struct with fluent API
	QrCode,
	QrCodeResult,
};

/// Trait for converting types to QR codes
pub trait ToQrCode {
	/// Convert the type to a QR code
	///
	/// # Arguments
	/// * `size` - The size of the QR code in pixels
	///
	/// # Returns
	/// The QR code
	fn to_qr_code(&self, size: usize) -> QrCodeResult<QrCode>;
}
