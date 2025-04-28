//! QR code utility module for generating and detecting QR codes
//!
//! This module provides functionality for:
//! - Generating QR codes from data
//! - Creating Bitcoin-specific QR codes with logos
//! - Detecting QR codes from camera input
//! - Displaying QR code data on screen

// Module definitions
mod generation {
	use image::{imageops, DynamicImage, Rgba, RgbaImage};
	use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};
	use resvg::usvg::Tree;

	use crate::utils::errors::QrCodeError;
	use crate::utils::image::colorize_image;

	/// Result type that uses the QrCodeError type
	pub type QrCodeResult<T = ()> = Result<T, QrCodeError>;

	/// Maximum buffer length for QR code generation
	const BUFFER_LEN_MAX: usize = Version::MAX.buffer_len();

	/// Generate a raw QR code buffer from input data
	///
	/// # Arguments
	/// * `data` - The data to encode in the QR code
	/// * `size` - The size of the QR code image in pixels
	///
	/// # Returns
	/// * `QrCodeResult<Vec<u8>>` - The QR code buffer, or an error if
	///   generation failed
	pub fn generate_qr_code(data: &str, size: usize) -> QrCodeResult<Vec<u8>> {
		// Create QR code with high error correction
		let mut temp_buffer = [0u8; BUFFER_LEN_MAX];
		let mut qr_buffer = [0u8; BUFFER_LEN_MAX];

		let qr_code = QrCode::encode_text(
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

	/// Generate a QR code image from a Bitcoin address using BIP-21 format
	///
	/// # Arguments
	/// * `address` - The Bitcoin address
	/// * `size` - Optional size of the QR code image in pixels (default: 350)
	///
	/// # Returns
	/// * `QrCodeResult<Vec<u8>>` - The QR code buffer, or an error if
	///   generation failed
	pub fn generate_bip21_qr_code(address: &str, size: Option<usize>) -> QrCodeResult<Vec<u8>> {
		// Format the address according to BIP-21
		let bip21_uri = format!("bitcoin:{}", address);
		let size = size.unwrap_or(350);

		// Generate the QR code buffer
		generate_qr_code(&bip21_uri, size)
	}

	/// Generate a Bitcoin logo image buffer with the specified size and color
	///
	/// # Arguments
	/// * `logo_size` - The desired size of the logo in pixels
	/// * `color` - Optional RGB color tuple (r, g, b). If None, Bitcoin orange
	///   (#f7931a) is used
	///
	/// # Returns
	/// * `QrCodeResult<(Vec<u8>, u32, u32)>` - A tuple containing the logo
	///   buffer, width, and height
	pub fn generate_bitcoin_logo(logo_size: usize, color: Option<(u8, u8, u8)>) -> QrCodeResult<(Vec<u8>, u32, u32)> {
		// Bitcoin logo SVG data
		let btc_logo_data = include_bytes!("../ui/assets/icons/btc-brands.svg");

		// Load and render the logo
		let svg_tree = Tree::from_data(btc_logo_data, &resvg::usvg::Options::default())
			.map_err(|e| QrCodeError::ImageError { message: format!("Failed to parse SVG: {}", e) })?;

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
		let mut pixmap = resvg::tiny_skia::Pixmap::new(logo_width, logo_height).ok_or_else(|| {
			QrCodeError::ImageError { message: "Failed to create pixmap for SVG rendering".to_string() }
		})?;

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

	/// Generate a QR code with the Bitcoin logo for a Bitcoin address
	///
	/// # Arguments
	/// * `address` - The Bitcoin address to encode in the QR code
	/// * `size` - Optional size of the QR code in pixels. Default is 350px
	///
	/// # Returns
	/// * `QrCodeResult<Vec<u8>>` - The QR code buffer with the Bitcoin logo
	pub fn generate_bitcoin_logo_qr_code(address: &str, size: Option<usize>) -> QrCodeResult<Vec<u8>> {
		// Use default size if not specified
		let size = size.unwrap_or(350);
		// Generate the QR code buffer
		let qr_buffer = generate_bip21_qr_code(address, Some(size))?;
		// Calculate logo size (1/5 of QR code size)
		let logo_size = size / 5;
		// Generate the Bitcoin logo
		let (logo_buffer, logo_width, logo_height) = generate_bitcoin_logo(logo_size, None)?;

		// Add the logo to the QR code
		watermark_qr_code(&qr_buffer, size, &logo_buffer, logo_width, logo_height)
	}

	/// Add a watermark/logo to a QR code buffer
	///
	/// # Arguments
	/// * `qr_buffer` - The QR code buffer
	/// * `qr_size` - The size of the QR code in pixels
	/// * `logo_buffer` - The pre-rendered logo image buffer (RGBA format)
	/// * `logo_width` - The width of the logo in pixels
	/// * `logo_height` - The height of the logo in pixels
	///
	/// # Returns
	/// * `QrCodeResult<Vec<u8>>` - The watermarked QR code buffer, or an error
	///   if watermarking failed
	pub fn watermark_qr_code(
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
		let mut qr_img = RgbaImage::from_raw(qr_size as u32, qr_size as u32, qr_buffer.to_vec()).ok_or_else(|| {
			QrCodeError::ImageError { message: "Failed to create QR code image from buffer".to_string() }
		})?;

		// Load the logo from the buffer with the provided dimensions
		let logo_img = RgbaImage::from_raw(logo_width, logo_height, logo_buffer.to_vec()).ok_or_else(|| {
			QrCodeError::ImageError { message: "Failed to create logo image from buffer".to_string() }
		})?;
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
}

mod detection {
	/// QR code detection result
	#[derive(Debug, Clone)]
	pub struct QrDetectResult {
		/// The decoded content of the QR code
		pub content: Option<String>,
		/// The location of the QR code in the image
		pub location: Option<QrLocation>,
	}

	/// QR code location in the image
	#[derive(Debug, Clone)]
	pub struct QrLocation {
		/// Top-left corner of the QR code
		pub top_left: Point,
		/// Top-right corner of the QR code
		pub top_right: Point,
		/// Bottom-left corner of the QR code
		pub bottom_left: Point,
		/// Module size (size of a single QR code square)
		pub module_size: f64,
		/// QR code version (1-40)
		pub version: u32,
	}

	/// Point in 2D space
	#[derive(Debug, Clone, Copy)]
	pub struct Point {
		pub x: f64,
		pub y: f64,
	}

	impl Point {
		/// Create a new point
		pub fn new(x: f64, y: f64) -> Self {
			Self { x, y }
		}

		/// Calculate the distance between two points
		pub fn distance(&self, other: &Point) -> f64 {
			let dx = self.x - other.x;
			let dy = self.y - other.y;
			(dx * dx + dy * dy).sqrt()
		}
	}

	/// QR detection state for processing camera frames
	#[derive(Clone)]
	pub struct QrDetectionState {
		/// Counter for frame processing
		frame_counter: u32,
		/// How often to process frames for QR detection
		detection_interval: u32,
		/// Flag to indicate if we've recently detected a QR code
		qr_detected: bool,
		/// Store the last detected QR code content
		last_qr_content: String,
		/// Counter for how many frames to skip after detecting a QR code
		skip_counter: u32,
		/// How many frames to skip after detecting a QR code
		skip_frames_after_detection: u32,
	}

	impl QrDetectionState {
		/// Create a new QR detection state
		pub fn new() -> Self {
			Self {
				frame_counter: 0,
				detection_interval: 60,
				qr_detected: false,
				last_qr_content: String::new(),
				skip_counter: 0,
				skip_frames_after_detection: 30, // About 1.5 seconds at 20fps
			}
		}

		/// Process a camera frame for QR detection
		pub fn process_frame(
			&mut self,
			buffer_ptr: *mut u8,
			size: u32,
			screen_width: i32,
			display_y: i32,
			camera_height: i32,
		) {
			// If we've recently detected a QR code, display it and skip processing
			if self.qr_detected {
				// Display the QR code content
				super::display::display_qr_data(&self.last_qr_content, screen_width, display_y, camera_height);

				// Decrement the skip counter
				if self.skip_counter > 0 {
					self.skip_counter -= 1;
				} else {
					// Reset the QR detected flag after skipping enough frames
					self.qr_detected = false;
				}

			// Process only every N frames for QR detection
			} else if self.frame_counter % self.detection_interval == 0 {
				// Draw a message on the screen to inform the user
				let message_x = (screen_width / 2) as i16;
				let message_y = display_y as i16 + camera_height as i16 + 20;

				// First, check if there are any finder patterns (quick check)
				// This is a very lightweight operation that shouldn't cause stack overflow
				let has_patterns = has_finder_patterns(buffer_ptr, size);

				{
					let lcd = crate::LCD
						.lock()
						.expect("Failed to lock LCD");

					if has_patterns {
						// If we found patterns, display a message
						lcd.draw_string_center(
							"QR Code Detected",
							message_x,
							message_y,
							2,      // Larger font for visibility6
							0xFFFF, // White text
							0x0000, // Black background
						);

						lcd.draw_string_center(
							"Please hold steady",
							message_x,
							message_y + 30,
							1,      // Normal font
							0xFFFF, // White text
							0x0000, // Black background
						);
					} else {
						// If no patterns found, display a different message
						lcd.draw_string_center(
							"Scanning for QR Code",
							message_x,
							message_y,
							2,      // Larger font for visibility
							0xFFFF, // White text
							0x0000, // Black background
						);

						lcd.draw_string_center(
							"Please center the code in view",
							message_x,
							message_y + 30,
							1,      // Normal font
							0xFFFF, // White text
							0x0000, // Black background
						);
					}
				}
			}

			// Increment the frame counter
			self.frame_counter = (self.frame_counter + 1) % 1000; // Prevent overflow
		}
	}

	/// Core constants for QR detection - balanced pattern matching
	const QR_QUITE_ZONE: f32 = 4.0;

	// More generous tolerance for real-world QR codes
	const RATIO_THRESHOLD: f32 = 0.4;

	// Minimum size requirement to reject noise
	const MIN_MODULE_SIZE: u32 = 2;

	// Standard QR finder pattern has a 1:1:3:1:1 ratio
	const FINDER_PATTERN: [f32; 5] = [1.0, 1.0, 3.0, 1.0, 1.0];
	const FINDER_PATTERN_TOTAL: f32 = 7.0; // Sum of the pattern ratio (1+1+3+1+1)

	/// Modified linescan QR code detector with stricter validation
	/// Adapted from Bardecoder's implementation but with more selective pattern
	/// matching
	///
	/// # Arguments
	/// * `buffer` - JPEG buffer from the camera
	/// * `size` - Size of the buffer in bytes
	///
	/// # Returns
	/// * `bool` - True if QR finder patterns are detected, false otherwise
	pub fn has_finder_patterns(buffer: *mut u8, size: u32) -> bool {
		log::debug!("Running Bardecoder LineScan QR detection (direct port)");

		if buffer.is_null() || size == 0 {
			log::error!("Invalid JPEG buffer");
			return false;
		}

		// Safety: We trust that the buffer is valid for 'size' bytes
		let jpeg_data = unsafe { core::slice::from_raw_parts(buffer, size as usize) };
		log::debug!("JPEG data loaded, size: {} bytes", jpeg_data.len());

		// Extract image data from JPEG by finding SOS marker
		let mut data_start = 0;
		for i in 0..jpeg_data
			.len()
			.saturating_sub(2)
		{
			if jpeg_data[i] == 0xFF && jpeg_data[i + 1] == 0xDA {
				data_start = i + 2;
				log::debug!("Found JPEG SOS marker at offset {}", data_start);
				break;
			}
		}

		// If no SOS marker found, use conservative offset
		if data_start == 0 {
			data_start = 200;
			log::debug!("No SOS marker found, using default offset: {}", data_start);
		}

		// Define camera resolution dimensions
		const WIDTH: u32 = 320; // Camera width
		const HEIGHT: u32 = 240; // Camera height

		// Track horizontal and vertical patterns separately
		let mut h_pattern_count = 0;
		let mut v_pattern_count = 0;

		// ---------------------------------------------------------------
		// HORIZONTAL SCANS - Exactly matching Bardecoder's implementation
		// ---------------------------------------------------------------
		log::debug!("Starting horizontal scans");

		// Determine step size based on image height
		// Bardecoder uses steps of 1/20 of height, minimum 1
		let h_step = core::cmp::max(HEIGHT / 20, 1);

		// Horizontal scan lines (rows)
		for y in (0..HEIGHT).step_by(h_step as usize) {
			log::debug!("Scanning horizontal line at y={}", y);

			// Start with state tracking from beginning of line
			let mut state_changes = Vec::with_capacity(WIDTH as usize / 3);
			let mut current_state = sample_jpeg_pixel(jpeg_data, data_start, WIDTH, HEIGHT, 0, y);
			let mut run_length = 1;

			// Scan this line pixel by pixel (exactly like Bardecoder)
			for x in 1..WIDTH {
				let pixel = sample_jpeg_pixel(jpeg_data, data_start, WIDTH, HEIGHT, x, y);

				if pixel == current_state {
					// Same state, continue run
					run_length += 1;
				} else {
					// State changed, record run length
					state_changes.push(run_length);
					current_state = pixel;
					run_length = 1;
				}
			}

			// Don't forget the last run
			state_changes.push(run_length);

			// Now scan through state changes looking for finder patterns
			// Need at least 5 state changes for a finder pattern
			if state_changes.len() >= 5 {
				let mut i = match current_state {
					// If ending in black (true), the first pattern would be at index 4
					true => 4,
					// If ending in white (false), the first pattern would be at index 3
					false => 3,
				};

				// Advance to first pattern that could be a finder pattern
				// We need one starting with black
				if i > state_changes.len() {
					i = state_changes.len() - (state_changes.len() % 2);
				}

				// Now step through looking at 5-tuples
				while i + 4 < state_changes.len() {
					// Check for valid finder pattern with stricter validation
					if is_valid_finder_pattern(&state_changes[i..i + 5]) {
						h_pattern_count += 1;
						log::debug!("Found horizontal finder pattern at y={}, count={}", y, h_pattern_count);

						// Skip ahead to avoid double-counting
						// Bardecoder skips 5 state changes
						i += 5;
					} else {
						// Move to next position that could start a pattern
						i += 2;
					}
				}
			}
		}

		// ---------------------------------------------------------------
		// VERTICAL SCANS - Exactly matching Bardecoder's implementation
		// ---------------------------------------------------------------
		log::debug!("Starting vertical scans");

		// Determine step size based on image width
		let v_step = core::cmp::max(WIDTH / 20, 1);

		// Vertical scan lines (columns)
		for x in (0..WIDTH).step_by(v_step as usize) {
			log::debug!("Scanning vertical line at x={}", x);

			// Start with state tracking from beginning of line
			let mut state_changes = Vec::with_capacity(HEIGHT as usize / 3);
			let mut current_state = sample_jpeg_pixel(jpeg_data, data_start, WIDTH, HEIGHT, x, 0);
			let mut run_length = 1;

			// Scan this column pixel by pixel
			for y in 1..HEIGHT {
				let pixel = sample_jpeg_pixel(jpeg_data, data_start, WIDTH, HEIGHT, x, y);

				if pixel == current_state {
					// Same state, continue run
					run_length += 1;
				} else {
					// State changed, record run length
					state_changes.push(run_length);
					current_state = pixel;
					run_length = 1;
				}
			}

			// Don't forget the last run
			state_changes.push(run_length);

			// Now scan through state changes looking for finder patterns
			if state_changes.len() >= 5 {
				let mut i = match current_state {
					true => 4,
					false => 3,
				};

				if i > state_changes.len() {
					i = state_changes.len() - (state_changes.len() % 2);
				}

				while i + 4 < state_changes.len() {
					if is_valid_finder_pattern(&state_changes[i..i + 5]) {
						v_pattern_count += 1;
						log::debug!("Found vertical finder pattern at x={}, count={}", x, v_pattern_count);

						i += 5;
					} else {
						i += 2;
					}
				}
			}
		}

		// Count total patterns across both directions
		let total_patterns = h_pattern_count + v_pattern_count;

		log::debug!(
			"Search complete, found {} horizontal and {} vertical patterns",
			h_pattern_count,
			v_pattern_count
		);

		// Only require at least 2 patterns in any direction
		// This is more balanced for real-world QR codes
		total_patterns >= 2
	}

	/// Sample a pixel from JPEG data with more selective black/white
	/// determination
	///
	/// Uses multiple sampling points for more reliable detection
	/// Returns true for black, false for white
	#[inline(always)]
	fn sample_jpeg_pixel(jpeg_data: &[u8], data_start: usize, width: u32, height: u32, x: u32, y: u32) -> bool {
		// Calculate block position aligned with JPEG's 8x8 block structure
		let block_x = x / 8;
		let block_y = y / 8;

		// Safely handle data length
		let jpeg_size = jpeg_data
			.len()
			.saturating_sub(data_start);
		if jpeg_size == 0 {
			return false;
		}

		// Calculate multiple sample points for better reliability
		let block_width = (width + 7) / 8;

		// Primary position
		let pos_a = data_start + ((block_y * block_width + block_x) as usize * 64) % jpeg_size;

		// Additional positions for more reliable sampling
		let pos_b = data_start + ((block_y * block_width + block_x + 1) as usize * 64) % jpeg_size;
		let pos_c = data_start + ((block_y * block_width + block_x + block_width) as usize * 64) % jpeg_size;

		// Get values, safely handling bounds
		let val_a = if pos_a < jpeg_data.len() {
			jpeg_data[pos_a]
		} else {
			255
		};
		let val_b = if pos_b < jpeg_data.len() {
			jpeg_data[pos_b]
		} else {
			255
		};
		let val_c = if pos_c < jpeg_data.len() {
			jpeg_data[pos_c]
		} else {
			255
		};

		// Use average to reduce noise impact
		let avg_val = (val_a as u16 + val_b as u16 + val_c as u16) / 3;

		// More moderate threshold for better QR code detection
		avg_val < 90
	}

	/// Check if a sequence of 5 run lengths matches the QR finder pattern ratio
	/// With enhanced validation for more reliable detection
	#[inline(always)]
	fn is_valid_finder_pattern(runs: &[u32]) -> bool {
		if runs.len() < 5 {
			return false;
		}

		// Calculate total size and module size
		let total = runs
			.iter()
			.sum::<u32>() as f32;
		let module_size = total / FINDER_PATTERN_TOTAL;

		// Reject patterns that are too small (likely noise)
		if module_size < MIN_MODULE_SIZE as f32 {
			return false;
		}

		// Relax the center module size requirement for real-world QR codes
		let center_dark = runs[2] as f32;
		if center_dark < module_size * 2.0 {
			return false;
		}

		// Check for symmetry - outer modules should be similar sized
		let first_pair_ratio = runs[0] as f32 / runs[1] as f32;
		let last_pair_ratio = runs[3] as f32 / runs[4] as f32;

		// Allow more variability in real-world QR code patterns
		if first_pair_ratio < 0.4 || first_pair_ratio > 2.5 || last_pair_ratio < 0.4 || last_pair_ratio > 2.5 {
			return false;
		}

		// Now check each run length against expected proportions with tighter tolerance
		for i in 0..5 {
			let expected = module_size * FINDER_PATTERN[i];
			let actual = runs[i] as f32;

			if (actual < expected * (1.0 - RATIO_THRESHOLD)) || (actual > expected * (1.0 + RATIO_THRESHOLD)) {
				return false;
			}
		}

		// All validation passed - this is likely a real finder pattern
		true
	}
}

mod display {
	/// Display QR code data on the screen
	///
	/// # Arguments
	/// * `lcd` - LCD display
	/// * `qr_content` - QR code content
	/// * `screen_width` - Screen width
	/// * `display_y` - Display Y position
	/// * `camera_height` - Camera height
	pub fn display_qr_data(qr_content: &str, screen_width: i32, display_y: i32, camera_height: i32) {
		// Create a background rectangle for better visibility
		let bg_width = 400;
		let bg_height = 100;
		let bg_x = (screen_width - bg_width) / 2;
		let bg_y = display_y + camera_height as i32 + 10;

		// Determine what type of QR code we have
		let title = if qr_content.starts_with("bitcoin:") {
			// BIP21 URI
			"Bitcoin Payment"
		} else if qr_content.starts_with("1") || qr_content.starts_with("3") || qr_content.starts_with("bc1") {
			// Bitcoin address
			"Bitcoin Address"
		} else {
			// Generic QR code
			"QR Code"
		};

		// Display the title
		let title_x = (screen_width / 2) as i16;
		let title_y = bg_y as i16 + 20;

		// Display the content (truncate if too long)
		let max_content_length = 30; // Maximum characters to display
		let display_content = if qr_content.len() > max_content_length {
			// Truncate and add ellipsis
			format!("{}...", &qr_content[0..max_content_length])
		} else {
			qr_content.to_string()
		};

		let content_x = (screen_width / 2) as i16;
		let content_y = title_y + 30; // Below the title

		{
			let lcd = crate::LCD
				.lock()
				.expect("Failed to lock LCD");

			// Draw a black background
			lcd.fill_rect(bg_x as i16, bg_y as i16, bg_width as i16, bg_height as i16, 0x0000);
			// Display the title and content
			lcd.draw_string_center(
				title, title_x, title_y, 2,      // Larger font for title
				0xFFFF, // White text
				0x0000, // Black background
			);
			// Display the content
			lcd.draw_string_center(
				&display_content,
				content_x,
				content_y,
				1,      // Normal font for content
				0xFFFF, // White text
				0x0000, // Black background
			);
		}

		// If it's a BIP21 URI, try to extract and display the amount
		if qr_content.starts_with("bitcoin:") {
			if let Some(amount_start) = qr_content.find("amount=") {
				let amount_str = &qr_content[amount_start + 7..];
				let amount_end = amount_str
					.find('&')
					.unwrap_or(amount_str.len());
				let amount = &amount_str[..amount_end];

				let amount_text = format!("Amount: {} BTC", amount);
				let amount_y = content_y + 25; // Below the content

				{
					let lcd = crate::LCD
						.lock()
						.expect("Failed to lock LCD");
					lcd.draw_string_center(
						&amount_text,
						content_x,
						amount_y,
						1,      // Normal font
						0xFFFF, // White text
						0x0000, // Black background
					);
				}
			}
		}
	}
}

// Re-export the public API
pub use detection::{has_finder_patterns, Point, QrDetectResult, QrDetectionState, QrLocation};
pub use display::display_qr_data;
pub use generation::{
	generate_bip21_qr_code, generate_bitcoin_logo, generate_bitcoin_logo_qr_code, generate_qr_code, watermark_qr_code,
	QrCodeResult,
};
