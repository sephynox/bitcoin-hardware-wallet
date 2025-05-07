use alloc::format;
use alloc::string::String;
use image;
use rqrr;
use rqrr::PreparedImage;

/// QR code detection result
#[derive(Debug, Clone)]
pub struct QrDetectResult {
	/// The decoded content of the QR code
	pub content: Option<String>,
}

impl Default for QrDetectResult {
	fn default() -> Self {
		Self::new()
	}
}

impl QrDetectResult {
	/// Create a new empty QR detection result
	pub fn new() -> Self {
		Self { content: None }
	}

	/// Create a new QR detection result with content
	pub fn with_content(content: String) -> Self {
		Self { content: Some(content) }
	}
}

/// QR detection state for processing camera frames
pub struct QrDetectionState {
	/// Counter for frame processing
	frame_counter: u32,
	/// How often to process frames for QR detection
	detection_interval: u32,
	/// Last detected QR code content
	last_content: Option<String>,
}

// Manually implement Clone
impl Clone for QrDetectionState {
	fn clone(&self) -> Self {
		Self {
			frame_counter: self.frame_counter,
			detection_interval: self.detection_interval,
			last_content: self
				.last_content
				.clone(),
		}
	}
}

// Explicitly implement Send to indicate this type can be sent between threads
unsafe impl Send for QrDetectionState {}

impl Default for QrDetectionState {
	fn default() -> Self {
		Self::new()
	}
}

impl QrDetectionState {
	/// Create a new QR detection state
	pub fn new() -> Self {
		Self {
			frame_counter: 0,
			detection_interval: 15, // Process every 15th frame
			last_content: None,
		}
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
	) -> Option<QrDetectResult> {
		// Increment the frame counter and wrap around
		self.frame_counter += 1;
		if self.frame_counter >= self.detection_interval {
			self.frame_counter = 0;
		}

		// Process only when frame counter is 0 (every Nth frame)
		if self.frame_counter != 0 {
			// Skip this frame
			return None;
		}

		log::debug!("Processing frame for QR detection");

		// Draw a message on the screen to inform the user
		let message_x = (screen_width / 2) as i16;
		let message_y = display_y as i16 + camera_height as i16 + 20;

		// Get LCD for displaying status - use a separate scope to ensure mutex is
		// released
		{
			let lcd = match crate::LCD.try_lock() {
				Ok(guard) => guard,
				Err(_) => {
					log::warn!("Failed to lock LCD for QR scanning message");
					// Continue without displaying message
					return self.decode_qr_code_with_logging(buffer_ptr, size);
				}
			};

			// Display scanning message
			lcd.draw_string_center(
				"Scanning for QR Code",
				message_x,
				message_y,
				2,      // Larger font for visibility
				0xFFFF, // White text
				0x0000, // Black background
			);
		} // LCD mutex is released here

		// Decode QR code with logging
		let result = self.decode_qr_code_with_logging(buffer_ptr, size);

		// Display result in a separate scope to minimize mutex lock time
		{
			let lcd = match crate::LCD.try_lock() {
				Ok(guard) => guard,
				Err(_) => {
					log::warn!("Failed to lock LCD for QR result display");
					return result;
				}
			};

			// Process the result if we have one
			if let Some(ref qr_result) = result {
				if let Some(content) = &qr_result.content {
					// Truncate content if too long for display
					let display_content = if content.len() > 20 {
						format!("{}...", &content[0..17])
					} else {
						content.clone()
					};

					// Display the decoded content
					lcd.draw_string_center(
						&format!("Decoded: {}", display_content),
						message_x,
						message_y + 25,
						2,      // Larger font for visibility
						0xFFFF, // White text
						0x0000, // Black background
					);

					// Store the last content
					self.last_content = Some(content.clone());
				}
			} else {
				// Display last decoded content if available
				if let Some(content) = &self.last_content {
					let display_content = if content.len() > 20 {
						format!("{}...", &content[0..17])
					} else {
						content.clone()
					};

					lcd.draw_string_center(
						&format!("Last: {}", display_content),
						message_x,
						message_y + 25,
						2,      // Larger font for visibility
						0xFFFF, // White text
						0x0000, // Black background
					);
				} else {
					// No QR code detected
					lcd.draw_string_center(
						"No QR code detected",
						message_x,
						message_y + 25,
						2,      // Larger font for visibility
						0xFFFF, // White text
						0x0000, // Black background
					);
				}
			}
		} // LCD mutex is released here

		result
	}

	/// Helper function to decode QR code with logging
	unsafe fn decode_qr_code_with_logging(&mut self, buffer_ptr: *mut u8, size: u32) -> Option<QrDetectResult> {
		log::debug!("Decoding QR code");

		// Log stack usage before QR processing
		crate::utils::thread::log_stack_usage("QR decode - Before");

		// Use a separate scope to ensure memory is freed after QR processing
		let result = {
			// Try to decode the QR code with memory management
			self.decode_qr_code(buffer_ptr, size)
		};

		// Log stack usage after QR processing
		crate::utils::thread::log_stack_usage("QR decode - After");

		result
	}

	/// Decode a QR code from a camera frame using rqrr
	///
	/// # Safety
	/// This function is unsafe because it directly accesses raw memory.
	///
	/// # Arguments
	///
	/// * `buffer_ptr` - Pointer to the camera frame buffer
	/// * `size` - Size of the camera frame buffer
	///
	/// # Returns
	/// * `Option<QrDetectResult>` - The decoded QR code, or None if no QR code
	///   was found
	unsafe fn decode_qr_code(&mut self, buffer_ptr: *mut u8, size: u32) -> Option<QrDetectResult> {
		if buffer_ptr.is_null() || size == 0 {
			log::error!("Invalid JPEG buffer");
			return None;
		}

		// Safety: We trust that the buffer is valid for 'size' bytes
		let jpeg_data = core::slice::from_raw_parts(buffer_ptr, size as usize);

		// Process in a separate function to better manage stack
		self.process_jpeg_data_with_rqrr(jpeg_data)
	}

	/// Enhance image for better QR code detection
	fn enhance_image(img: &mut image::GrayImage) {
		// Apply contrast enhancement
		for pixel in img.iter_mut() {
			// Increase contrast by stretching the histogram
			// Use saturating arithmetic to prevent overflow
			if *pixel < 128 {
				*pixel = ((*pixel as f32) * 0.8) as u8;
			} else {
				// Use saturating_add to prevent overflow
				*pixel = 128u8.saturating_add(((*pixel as u16 - 128) as f32 * 1.2) as u8);
			}
		}

		// Apply a light sharpening filter
		let width = img.width();
		let height = img.height();

		// Create a copy of the image for reference
		let img_copy = img.clone();

		// Apply a simple sharpening filter with overflow protection
		for y in 1..height.saturating_sub(1) {
			for x in 1..width.saturating_sub(1) {
				let center = img_copy.get_pixel(x, y)[0] as i32;
				let neighbors_sum = img_copy.get_pixel(x.saturating_sub(1), y)[0] as i32
					+ img_copy.get_pixel(x.saturating_add(1), y)[0] as i32
					+ img_copy.get_pixel(x, y.saturating_sub(1))[0] as i32
					+ img_copy.get_pixel(x, y.saturating_add(1))[0] as i32;

				// Sharpening formula: 5*center - neighbors
				// Use i32 for calculations to prevent overflow
				let sharpened = (5 * center - neighbors_sum).clamp(0, 255) as u8;
				img.put_pixel(x, y, image::Luma([sharpened]));
			}
		}
	}

	/// Process JPEG data to find QR codes using rqrr
	fn process_jpeg_data_with_rqrr(&mut self, jpeg_data: &[u8]) -> Option<QrDetectResult> {
		// Create a heap-allocated closure to process the image
		// This moves the processing to the heap instead of the stack
		let process_fn = Box::new(|| -> Option<String> {
			// Try to decode the JPEG data into an image
			match image::load_from_memory_with_format(jpeg_data, image::ImageFormat::Jpeg) {
				Ok(img) => {
					// Log image dimensions for debugging
					log::debug!("Processing image: {}x{}", img.width(), img.height());

					let mut luma_img = img.to_luma8();

					Self::enhance_image(&mut luma_img);

					// Display the grayscale image on screen for debugging
					if let Ok(lcd) = crate::LCD.try_lock() {
						log::info!("Displaying grayscale image for debugging");

						let x_start = 480 / 4;
						let y_start = 800 / 2 + 100;

						// Clear a portion of the screen
						lcd.fill_rect(x_start, y_start, luma_img.width() as i16, luma_img.height() as i16, 0x0000);

						// Draw the grayscale image pixel by pixel
						for y in 0..luma_img.height() {
							for x in 0..luma_img.width() {
								let pixel = luma_img.get_pixel(x, y)[0];
								// Convert grayscale to RGB565 format (same value for R, G, B)
								let color = (((pixel as u16) >> 3) << 11) | (((pixel as u16) >> 2) << 5) |  // G
                                        ((pixel as u16) >> 3); // B
								lcd.draw_pixel(x_start + x as i16, y_start + y as i16, color);
							}
						}

						// Draw a message6a
						lcd.draw_string_center(
							"Grayscale Debug View",
							x_start + (luma_img.width() / 2) as i16,
							y_start + (luma_img.height() + 20) as i16,
							2,      // Larger font for visibility
							0xFFFF, // White text
							0x0000, // Black background
						);
					} else {
						log::warn!("Could not lock LCD for debug display");
					}
					// Use rqrr to detect QR codes
					log::debug!("Preparing image for QR detection");
					let mut prepared = PreparedImage::prepare(luma_img);

					// Find grids with debug logging
					log::debug!("Detecting QR code grids...");
					let grids = prepared.detect_grids();
					log::debug!("Found {} potential QR code grids", grids.len());

					// Process each grid
					for (i, grid) in grids
						.into_iter()
						.enumerate()
					{
						log::debug!("Processing grid {}", i);

						// Decode the grid
						match grid.decode() {
							Ok((metadata, content)) => {
								log::info!("Successfully decoded QR code with rqrr: {}", content);
								log::debug!(
									"QR code metadata: version={:?}, ecc_level={:?}",
									metadata.version,
									metadata.ecc_level
								);
								return Some(content);
							}
							Err(e) => {
								log::error!("Error decoding QR grid {}: {:?}", i, e);
							}
						}
					}

					// If we get here, no QR codes were successfully decoded
					log::debug!("No QR codes detected in this frame");
					None
				}
				Err(e) => {
					log::error!("Failed to decode JPEG data: {}", e);
					None
				}
			}
		});

		// Execute the heap-allocated function
		let result = process_fn();

		// Convert the result to QrDetectResult
		result.map(QrDetectResult::with_content)
	}
}
