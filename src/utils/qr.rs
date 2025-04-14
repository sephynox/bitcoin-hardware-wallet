use image::{imageops, DynamicImage, Rgba, RgbaImage};
use qrcodegen::{QrCode, QrCodeEcc};
use resvg::render;
use resvg::usvg::Tree;

/// Error type for QR code operations
#[derive(Debug)]
pub enum QrCodeError {
	/// Error during QR code generation
	GenerationError(String),
	/// Error during image processing
	ImageError(String),
}

impl core::fmt::Display for QrCodeError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

impl core::error::Error for QrCodeError {}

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
	let qr_code = QrCode::encode_text(data, QrCodeEcc::High).map_err(|e| {
		log::error!("Failed to generate QR code: {}", e);
		QrCodeError::GenerationError(e.to_string())
	})?;

	// Create a buffer for the image
	let mut buffer = vec![0u8; size * size * 4]; // RGBA format

	// Get the QR code dimensions
	let module_count = qr_code.size() as usize;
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

	// Draw the QR code modules
	for y in 0..module_count {
		for x in 0..module_count {
			// Check if the module is dark (true = dark, false = light)
			if qr_code.get_module(x as i32, y as i32) {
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

/// Generate a Bitcoin QR code with the Bitcoin logo
///
/// # Arguments
/// * `address` - The Bitcoin address
/// * `size` - Optional size of the QR code in pixels (default: 350)
///
/// # Returns
/// * `Result<Vec<u8>, QrCodeError>` - The QR code buffer with logo, or an error if generation failed
pub fn generate_bitcoin_logo_qr_code(
	address: &str,
	size: Option<usize>,
) -> Result<Vec<u8>, QrCodeError> {
	// Use default size if not specified
	let size = size.unwrap_or(350);
	// Generate the QR code buffer
	let qr_buffer = generate_bip21_qr_code(address, Some(size))?;
	// Calculate logo size (1/5 of QR code size)
	let logo_size = size / 5;
	// Bitcoin logo SVG data
	let btc_logo_data = include_bytes!("../ui/assets/icons/btc-brands.svg");

	// Add the Bitcoin logo
	watermark_qr_code(&qr_buffer, size, btc_logo_data, logo_size)
}

/// Add a watermark/logo to a QR code buffer
///
/// # Arguments
/// * `qr_buffer` - The QR code buffer
/// * `qr_size` - The size of the QR code in pixels
/// * `logo_data` - The logo image data as bytes
/// * `logo_size` - The desired size of the logo in pixels
///
/// # Returns
/// * `Result<Vec<u8>, QrCodeError>` - The watermarked QR code buffer, or an error if watermarking failed
pub fn watermark_qr_code(
	qr_buffer: &[u8],
	qr_size: usize,
	logo_data: &[u8],
	logo_size: usize,
) -> Result<Vec<u8>, QrCodeError> {
	// Validate buffer size
	if qr_buffer.len() != qr_size * qr_size * 4 {
		return Err(QrCodeError::ImageError(format!(
			"Invalid QR buffer size: expected {}, got {}",
			qr_size * qr_size * 4,
			qr_buffer.len()
		)));
	}

	// Convert QR code buffer to image
	let mut qr_img =
		RgbaImage::from_raw(qr_size as u32, qr_size as u32, qr_buffer.to_vec())
			.ok_or_else(|| {
				QrCodeError::ImageError(
					"Failed to create QR code image from buffer".to_string(),
				)
			})?;
	// Load and render SVG logo
	let svg_tree = Tree::from_data(logo_data, &resvg::usvg::Options::default())
		.map_err(|e| {
			QrCodeError::ImageError(format!("Failed to parse SVG: {}", e))
		})?;
	// Calculate scaling to fit logo_size while preserving aspect ratio
	let svg_size = svg_tree.size();
	let svg_aspect_ratio = svg_size.width() / svg_size.height();

	// Determine dimensions based on aspect ratio
	let (logo_width, logo_height) = if svg_aspect_ratio > 1.0 {
		// Wider than tall
		(
			logo_size as u32,
			(logo_size as f32 / svg_aspect_ratio) as u32,
		)
	} else {
		// Taller than wide or square
		(
			(logo_size as f32 * svg_aspect_ratio) as u32,
			logo_size as u32,
		)
	};

	// Ensure minimum size of 1 pixel
	let logo_width = logo_width.max(1);
	let logo_height = logo_height.max(1);

	// Calculate scale to fit the logo in the allocated space
	let scale_x = logo_width as f32 / svg_size.width();
	let scale_y = logo_height as f32 / svg_size.height();

	// Render SVG to a pixmap with correct dimensions
	let mut pixmap = resvg::tiny_skia::Pixmap::new(logo_width, logo_height)
		.ok_or_else(|| {
			QrCodeError::ImageError(
				"Failed to create pixmap for SVG rendering".to_string(),
			)
		})?;
	let transform = resvg::tiny_skia::Transform::from_scale(scale_x, scale_y);

	// Render the SVG to the pixmap
	render(&svg_tree, transform, &mut pixmap.as_mut());

	// Convert pixmap to RgbaImage
	let logo_buffer = pixmap.take();
	let logo_img = RgbaImage::from_raw(logo_width, logo_height, logo_buffer)
		.ok_or_else(|| {
			QrCodeError::ImageError(
				"Failed to convert SVG pixmap to image".to_string(),
			)
		})?;
	let mut logo_img = DynamicImage::ImageRgba8(logo_img);

	// Apply Bitcoin orange color (#f7931a)
	let bitcoin_orange_r = 0xf7;
	let bitcoin_orange_g = 0x93;
	let bitcoin_orange_b = 0x1a;

	let mut colored_logo = logo_img.to_rgba8();
	for pixel in colored_logo.pixels_mut() {
		if pixel[3] > 0 {
			pixel[0] = bitcoin_orange_r; // R
			pixel[1] = bitcoin_orange_g; // G
			pixel[2] = bitcoin_orange_b; // B
			pixel[3] = 255; // Full opacity for logo
		}
	}

	logo_img = DynamicImage::ImageRgba8(colored_logo);

	// Calculate logo position (center)
	let x_offset = (qr_size - logo_width as usize) / 2;
	let y_offset = (qr_size - logo_height as usize) / 2;
	// Add padding around logo (e.g., 10% of logo_size)
	let padding = (logo_size as f32 * 0.1) as usize;

	// Clear QR pixels in the logo area (including padding)
	let clear_x_start = x_offset.saturating_sub(padding);
	let clear_y_start = y_offset.saturating_sub(padding);

	// Calculate the maximum extent of the clearing area
	let clear_x_end = (x_offset + logo_width as usize + padding).min(qr_size);
	let clear_y_end = (y_offset + logo_height as usize + padding).min(qr_size);

	// Clear QR pixels in the logo area (including padding)
	for y in clear_y_start..clear_y_end {
		for x in clear_x_start..clear_x_end {
			qr_img.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 0]));
		}
	}

	// Update dynamic image after clearing
	let mut qr_img_dynamic = DynamicImage::ImageRgba8(qr_img);

	// Overlay logo at the center position
	imageops::overlay(
		&mut qr_img_dynamic,
		&logo_img,
		x_offset as i64,
		y_offset as i64,
	);

	// Convert back to buffer
	let rgba_img = qr_img_dynamic.to_rgba8();
	let mut buffer = Vec::with_capacity(qr_size * qr_size * 4);

	buffer.extend_from_slice(rgba_img.as_raw());

	Ok(buffer)
}
