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
	/// Counter for how many frames to skip after detecting a QR code
	skip_counter: u32,
}

impl Default for QrDetectionState {
	fn default() -> Self {
		Self::new()
	}
}

impl QrDetectionState {
	/// Create a new QR detection state
	pub fn new() -> Self {
		Self { frame_counter: 0, detection_interval: 60, qr_detected: false, skip_counter: 0 }
	}

	/// Process a camera frame for QR detection
	///
	/// # Safety
	/// This function is unsafe because it directly accesses raw memory.
	///
	/// # Arguments
	///
	/// * `buffer_ptr` - Pointer to the camera frame buffer
	/// * `size` - Size of the camera frame buffer
	/// * `screen_width` - Width of the screen in pixels
	/// * `display_y` - Y position to display the camera feed
	/// * `camera_height` - Height of the camera feed in pixels
	pub unsafe fn process_frame(
		&mut self,
		buffer_ptr: *mut u8,
		size: u32,
		screen_width: i32,
		display_y: i32,
		camera_height: i32,
	) {
		// If we've recently detected a QR code, display it and skip processing
		if self.qr_detected {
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
			let has_patterns = unsafe { has_finder_patterns(buffer_ptr, size) };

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

/// More generous tolerance for real-world QR codes
const RATIO_THRESHOLD: f32 = 0.4;
/// Minimum size requirement to reject noise
const MIN_MODULE_SIZE: u32 = 2;
/// Standard QR finder pattern has a 1:1:3:1:1 ratio
const FINDER_PATTERN: [f32; 5] = [1.0, 1.0, 3.0, 1.0, 1.0];
/// Total sum of the finder pattern ratio (1+1+3+1+1)
const FINDER_PATTERN_TOTAL: f32 = 7.0;

/// Modified linescan QR code detector with stricter validation
/// Adapted from Bardecoder's implementation but with more selective pattern
/// matching
///
/// # Safety
/// This function is unsafe because it directly accesses raw memory.
///
/// # Arguments
/// * `buffer` - JPEG buffer from the camera6
/// * `size` - Size of the buffer in bytes
///
/// # Returns
/// * `bool` - True if QR finder patterns are detected, false otherwise
pub unsafe fn has_finder_patterns(buffer: *mut u8, size: u32) -> bool {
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
/// // TODO height
#[inline(always)]
fn sample_jpeg_pixel(jpeg_data: &[u8], data_start: usize, width: u32, _height: u32, x: u32, y: u32) -> bool {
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
	if !(0.4..=2.5).contains(&first_pair_ratio) || !(0.4..=2.5).contains(&last_pair_ratio) {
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
