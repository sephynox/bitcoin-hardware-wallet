use image::{imageops, DynamicImage, Rgba, RgbaImage};
use qrcodegen_no_heap::{QrCode as QrCodeGen, QrCodeEcc, Version};
use resvg::usvg::Tree;

use crate::utils::errors::QrCodeError;
use crate::utils::image::colorize_image;

/// Result type that uses the QrCodeError type
pub type QrCodeResult<T = ()> = Result<T, QrCodeError>;

/// Maximum buffer length for QR code generation
const BUFFER_LEN_MAX: usize = Version::MAX.buffer_len();

/// A QR code generator with fluent API for customization
#[derive(Debug, Default, Clone)]
pub struct QrCode {
	/// The raw buffer data of the QR code (RGBA format)
	pub buffer: Vec<u8>,
	/// Width and height of the QR code in pixels
	pub size: usize,
}

impl QrCode {
	/// Create a new QR code.
	///
	/// # Returns
	/// * `QrCode` - The QR code, or an error if generation failed
	pub fn new<T: AsRef<str> + ?Sized>(data: &T) -> QrCodeResult<Self> {
		let buffer = generate_qr_buffer(data.as_ref(), 350)?;
		Ok(Self { buffer, size: 300 })
	}

	/// Get the size of the QR code in pixels
	///
	/// # Returns
	/// The size of the QR code in pixels
	pub fn get_size(&self) -> usize {
		self.size
	}

	/// Set the size of the QR code in pixels
	///
	///
	/// # Arguments
	/// * `size` - The desired size of the QR code in pixels
	pub fn with_size(mut self, size: usize) -> Self {
		self.size = size;
		self
	}

	/// Add a Bitcoin logo to the QR code
	///
	/// # Returns
	/// The QR code with the Bitcoin logo, or an  error if generation failed
	pub fn with_bitcoin_logo(&mut self) -> QrCodeResult<&mut Self> {
		// Calculate logo size (1/5 of QR code size)
		let logo_size = self.size / 5;
		// Generate the Bitcoin logo
		let (logo_buffer, logo_width, logo_height) = generate_bitcoin_logo(logo_size, None)?;
		// Add the logo to the QR code and return a new instance
		let buffer = watermark_qr_buffer(&self.buffer, self.size, &logo_buffer, logo_width, logo_height)?;

		self.buffer = buffer;
		Ok(self)
	}

	/// Add a custom watermark image to the QR code
	///
	/// # Arguments
	/// * `logo_buffer` - The pre-rendered logo image buffer (RGBA format)
	/// * `logo_width` - The width of the logo in pixels
	/// * `logo_height` - The height of the logo in pixels
	///
	/// # Returns
	/// The QR code with the watermark, or an error if generation failed
	pub fn with_watermark(&mut self, logo_buffer: &[u8], logo_width: u32, logo_height: u32) -> QrCodeResult<&mut Self> {
		let buffer = watermark_qr_buffer(&self.buffer, self.size, logo_buffer, logo_width, logo_height)?;

		self.buffer = buffer;
		Ok(self)
	}

	/// Finalize the QR code and return the instance
	pub fn build(&mut self) -> Self {
		core::mem::take(self)
	}
}

impl From<QrCode> for Vec<u8> {
	fn from(qr_code: QrCode) -> Self {
		qr_code.buffer
	}
}

impl AsRef<[u8]> for QrCode {
	fn as_ref(&self) -> &[u8] {
		&self.buffer
	}
}

// Private implementation functions

/// Generate a raw QR code buffer from input data (internal function)
///
/// # Arguments
/// * `data` - The data to encode in the QR code
/// * `size` - The size of the QR code image in pixels
///
/// # Returns
/// * `QrCodeResult<Vec<u8>>` - The QR code buffer, or an error if generation
///   failed
fn generate_qr_buffer(data: &str, size: usize) -> QrCodeResult<Vec<u8>> {
	// Create QR code with high error correction
	let mut temp_buffer = [0u8; BUFFER_LEN_MAX];
	let mut qr_buffer = [0u8; BUFFER_LEN_MAX];

	let qr_code = QrCodeGen::encode_text(
		data,
		&mut temp_buffer,
		&mut qr_buffer,
		QrCodeEcc::High,
		Version::MIN,
		Version::MAX,
		None,
		true,
	)
	.map_err(|e| QrCodeError::GenerationError { message: e.to_string() })?;

	// Get QR code dimensions and calculate module size
	let module_count = qr_code.size() as usize;
	let module_size = size / module_count;

	// Create buffer for transparent pixels (RGBA format)
	let mut buffer: Vec<u8> = vec![0; size * size * 4];

	// Draw the QR code modules
	for y in 0..module_count {
		for x in 0..module_count {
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

/// Add a watermark/logo to a QR code buffer (internal function)
///
/// # Arguments
/// * `qr_buffer` - The QR code buffer
/// * `qr_size` - The size of the QR code in pixels
/// * `logo_buffer` - The pre-rendered logo image buffer (RGBA format)
/// * `logo_width` - The width of the logo in pixels
/// * `logo_height` - The height of the logo in pixels
///
/// # Returns
/// * `QrCodeResult<Vec<u8>>` - The watermarked QR code buffer, or an error if
///   watermarking failed
fn watermark_qr_buffer(
	qr_buffer: &[u8],
	qr_size: usize,
	logo_buffer: &[u8],
	logo_width: u32,
	logo_height: u32,
) -> QrCodeResult<Vec<u8>> {
	// Validate buffer size
	if qr_buffer.len() != qr_size * qr_size * 4 {
		return Err(QrCodeError::ImageError {
			message: format!(
				"Invalid QR buffer size: expected {}, got {}",
				qr_size * qr_size * 4,
				qr_buffer.len()
			),
		});
	}

	// Convert QR code buffer to image
	let mut qr_img = RgbaImage::from_raw(qr_size as u32, qr_size as u32, qr_buffer.to_vec())
		.ok_or_else(|| QrCodeError::ImageError { message: "Failed to create QR code image from buffer".to_string() })?;

	// Load the logo from the buffer with the provided dimensions
	let logo_img = RgbaImage::from_raw(logo_width, logo_height, logo_buffer.to_vec())
		.ok_or_else(|| QrCodeError::ImageError { message: "Failed to create logo image from buffer".to_string() })?;
	let logo_img = DynamicImage::ImageRgba8(logo_img);

	// Calculate logo position (center)
	let x_offset = (qr_size - logo_width as usize) / 2;
	let y_offset = (qr_size - logo_height as usize) / 2;
	// Add padding around logo (10% of logo width)
	let padding = (logo_width as f32 * 0.1) as usize;

	// Clear QR pixels in the logo area (including padding)
	let clear_x_start = x_offset.saturating_sub(padding);
	let clear_y_start = y_offset.saturating_sub(padding);

	// Calculate the maximum extent of the clearing area
	let clear_x_end = (x_offset + logo_width as usize + padding).min(qr_size);
	let clear_y_end = (y_offset + logo_height as usize + padding).min(qr_size);

	// Clear QR pixels in the logo area (including padding)
	(clear_y_start..clear_y_end)
		.flat_map(|y| (clear_x_start..clear_x_end).map(move |x| (x, y)))
		.for_each(|(x, y)| {
			qr_img.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 0]));
		});

	// Update dynamic image after clearing
	let mut qr_img_dynamic = DynamicImage::ImageRgba8(qr_img);

	// Overlay logo at the center position
	imageops::overlay(&mut qr_img_dynamic, &logo_img, x_offset as i64, y_offset as i64);

	// Convert back to buffer
	let rgba_img = qr_img_dynamic.to_rgba8();
	let buffer = rgba_img.into_raw();

	Ok(buffer)
}

/// Generate a Bitcoin logo image buffer with the specified size and color
///
/// # Arguments
/// * `logo_size` - The desired size of the logo in pixels
/// * `color` - Optional RGB color tuple (r, g, b). If None, Bitcoin orange
///   (#f7931a) is used
///
/// # Returns
/// * `QrCodeResult<(Vec<u8>, u32, u32)>` - A tuple containing the logo buffer,
///   width, and height
pub fn generate_bitcoin_logo(logo_size: usize, color: Option<(u8, u8, u8)>) -> QrCodeResult<(Vec<u8>, u32, u32)> {
	// Bitcoin logo SVG data
	let btc_logo_data = include_bytes!("../../ui/assets/icons/btc-brands.svg");

	// Load and render the logo
	let svg_tree = Tree::from_data(btc_logo_data, &resvg::usvg::Options::default())?;
	// Calculate scaling to fit logo_size while preserving aspect ratio
	let svg_size = svg_tree.size();
	let svg_aspect_ratio = svg_size.width() / svg_size.height();

	// Determine dimensions based on aspect ratio
	let (logo_width, logo_height) = if svg_aspect_ratio > 1.0 {
		// Wider than tall
		(logo_size as u32, (logo_size as f32 / svg_aspect_ratio) as u32)
	} else {
		// Taller than wide or square
		((logo_size as f32 * svg_aspect_ratio) as u32, logo_size as u32)
	};

	// Ensure minimum size of 1 pixel
	let logo_width = logo_width.max(1);
	let logo_height = logo_height.max(1);

	// Calculate scale to fit the logo in the allocated space
	let scale_x = logo_width as f32 / svg_size.width();
	let scale_y = logo_height as f32 / svg_size.height();

	// Render SVG to a pixmap with correct dimensions
	let mut pixmap = resvg::tiny_skia::Pixmap::new(logo_width, logo_height)
		.ok_or_else(|| QrCodeError::ImageError { message: "Failed to create pixmap for SVG rendering".to_string() })?;

	let transform = resvg::tiny_skia::Transform::from_scale(scale_x, scale_y);

	// Render the SVG to the pixmap
	resvg::render(&svg_tree, transform, &mut pixmap.as_mut());

	// Convert pixmap to image
	let logo_buffer = pixmap.take();
	let logo_img = RgbaImage::from_raw(logo_width, logo_height, logo_buffer)
		.ok_or_else(|| QrCodeError::ImageError { message: "Failed to convert SVG pixmap to image".to_string() })?;
	let logo_img = DynamicImage::ImageRgba8(logo_img);

	// Apply color if specified, otherwise use default Bitcoin orange (#f7931a)
	let color = color.unwrap_or((0xf7, 0x93, 0x1a));
	let colored_logo = colorize_image(&logo_img, color);

	// Get the dimensions of the colored logo
	let colored_img = colored_logo.to_rgba8();
	let colored_width = colored_img.width();
	let colored_height = colored_img.height();

	// Convert the colored logo back to a buffer
	let colored_buffer = colored_img.into_raw();

	// Return the logo buffer and dimensions
	Ok((colored_buffer, colored_width, colored_height))
}
