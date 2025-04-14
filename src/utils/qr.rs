use std::fmt;

use qrcode::types::Color;
use qrcode::{EcLevel, QrCode};

/// Error type for QR code operations
#[derive(Debug)]
pub enum QrCodeError {
	/// Error during QR code generation
	GenerationError(String),
	/// Error during image processing
	ImageError(String),
}

impl fmt::Display for QrCodeError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			QrCodeError::GenerationError(msg) => {
				write!(f, "QR code generation error: {}", msg)
			}
			QrCodeError::ImageError(msg) => {
				write!(f, "QR code image error: {}", msg)
			}
		}
	}
}

impl std::error::Error for QrCodeError {}

/// Generate a raw QR code buffer from input data
///
/// # Arguments
/// * `data` - The data to encode in the QR code
/// * `size` - The size of the QR code image in pixels
///
/// # Returns
/// * `Result<Vec<u8>, QrCodeError>` - The QR code buffer, or an error if generation failed
pub fn generate_qr_code(
	data: &str,
	size: usize,
) -> Result<Vec<u8>, QrCodeError> {
	// Create a QR code with medium error correction
	let qr_code = QrCode::with_error_correction_level(data, EcLevel::M)
		.map_err(|e| {
			log::error!("Failed to generate QR code: {}", e);
			QrCodeError::GenerationError(e.to_string())
		})?;

	// Create a buffer for the image
	let mut buffer = vec![0u8; size * size * 4]; // RGBA format

	// Get the QR code dimensions
	let module_count = qr_code.width() as usize;
	let module_size = size / module_count;

	// Fill the buffer with transparent pixels
	for i in 0..buffer.len() {
		if i % 4 == 3 {
			// Alpha channel
			buffer[i] = 0; // Transparent
		} else {
			buffer[i] = 0; // Black
		}
	}

	// Convert QR code to color matrix
	let qr_data = qr_code.to_colors();

	// Draw the QR code modules
	for y in 0..module_count {
		for x in 0..module_count {
			// Check if the module is dark
			let idx = y * module_count + x;
			if idx < qr_data.len() && qr_data[idx] == Color::Dark {
				// Fill a square for each module
				for dy in 0..module_size {
					for dx in 0..module_size {
						let px = x * module_size + dx;
						let py = y * module_size + dy;
						if px < size && py < size {
							let idx = (py * size + px) * 4;
							// White pixel (255, 255, 255, 255)
							buffer[idx] = 255; // R
							buffer[idx + 1] = 255; // G
							buffer[idx + 2] = 255; // B
							buffer[idx + 3] = 255; // A
						}
					}
				}
			}
		}
	}

	Ok(buffer)
}

/// Generate a QR code image from a Bitcoin address using BIP-21 format
///
/// # Arguments
/// * `address` - The Bitcoin address
/// * `size` - Optional size of the QR code image in pixels (default: 350)
///
/// # Returns
/// * `Result<Vec<u8>, QrCodeError>` - The QR code buffer, or an error if generation failed
pub fn generate_bip21_qr_code(
	address: &str,
	size: Option<usize>,
) -> Result<Vec<u8>, QrCodeError> {
	// Format the address according to BIP-21
	// Format: bitcoin:<address>[?amount=<amount>][&label=<label>][&message=<message>]
	let bip21_uri = format!("bitcoin:{}", address);
	// Use default size if not specified
	let size = size.unwrap_or(350);

	// Generate the QR code buffer
	generate_qr_code(&bip21_uri, size)
}
