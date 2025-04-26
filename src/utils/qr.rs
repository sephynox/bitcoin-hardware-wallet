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
    /// * `QrCodeResult<Vec<u8>>` - The QR code buffer, or an error if generation failed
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
                                buffer[idx] = 255;     // R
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
    /// * `QrCodeResult<Vec<u8>>` - The QR code buffer, or an error if generation failed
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
    /// * `color` - Optional RGB color tuple (r, g, b). If None, Bitcoin orange (#f7931a) is used
    ///
    /// # Returns
    /// * `QrCodeResult<(Vec<u8>, u32, u32)>` - A tuple containing the logo buffer, width, and height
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
    /// * `QrCodeResult<Vec<u8>>` - The watermarked QR code buffer, or an error if watermarking failed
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
}

mod detection {
    use image::{GrayImage, DynamicImage};
    use crate::drivers::lcd::TFT;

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
        pub fn process_frame(&mut self, buffer_ptr: *mut u8, size: u32, lcd: &TFT, screen_width: i32, display_y: i32, camera_height: i32) {
            // If we've recently detected a QR code, display it and skip processing
            if self.qr_detected {
                // Display the QR code content
                super::display::display_qr_data(lcd, &self.last_qr_content, screen_width, display_y, camera_height);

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
                let has_patterns = has_finder_patterns_lightweight(buffer_ptr, size);

                if has_patterns {
                    // If we found patterns, display a message
                    lcd.draw_string_center(
                        "QR Code Detected",
                        message_x,
                        message_y,
                        2, // Larger font for visibility6
                        0xFFFF, // White text
                        0x0000, // Black background
                    );

                    lcd.draw_string_center(
                        "Please hold steady",
                        message_x,
                        message_y + 30,
                        1, // Normal font
                        0xFFFF, // White text
                        0x0000, // Black background
                    );
                } else {
                    // If no patterns found, display a different message
                    lcd.draw_string_center(
                        "Scanning for QR Code",
                        message_x,
                        message_y,
                        2, // Larger font for visibility
                        0xFFFF, // White text
                        0x0000, // Black background
                    );

                    lcd.draw_string_center(
                        "Please center the code in view",
                        message_x,
                        message_y + 30,
                        1, // Normal font
                        0xFFFF, // White text
                        0x0000, // Black background
                    );
                }
            }

            // Increment the frame counter
            self.frame_counter = (self.frame_counter + 1) % 1000; // Prevent overflow
        }
    }

    /// Quick check for QR finder patterns in a JPEG buffer
    ///
    /// # Arguments
    /// * `buffer` - JPEG buffer from the camera
    /// * `size` - Size of the buffer in bytes
    ///
    /// # Returns
    /// * `bool` - True if finder patterns are detected, false otherwise
    pub fn has_finder_patterns(buffer: *mut u8, size: u32) -> bool {
        // Convert JPEG buffer to grayscale image with reduced resolution to save memory
        let gray_image = match jpeg_to_grayscale_reduced(buffer, size) {
            Some(img) => img,
            None => return false,
        };

        // Find potential QR finder patterns with a limit to save memory
        let finder_positions = find_finder_patterns_limited(&gray_image, 10); // Limit to 10 patterns

        // We need at least 3 finder patterns for a valid QR code
        finder_positions.len() >= 3
    }

    /// Lightweight implementation of QR finder patterns detection
    /// This is a simplified version that uses minimal memory to prevent stack overflow
    ///
    /// # Arguments
    /// * `buffer` - JPEG buffer from the camera
    /// * `size` - Size of the buffer in bytes
    ///
    /// # Returns
    /// * `bool` - True if finder patterns are detected, false otherwise
    pub fn has_finder_patterns_lightweight(buffer: *mut u8, size: u32) -> bool {
        // Safety: We trust that the buffer is valid for 'size' bytes
        let jpeg_data = unsafe { std::slice::from_raw_parts(buffer, size as usize) };

        // Skip JPEG header (typically starts with FF D8 FF)
        let mut data_start = 0;
        for i in 0..jpeg_data.len().saturating_sub(3) {
            if jpeg_data[i] == 0xFF && jpeg_data[i+1] == 0xD8 && jpeg_data[i+2] == 0xFF {
                data_start = i + 10; // Skip a bit more to get to the image data
                break;
            }
        }

        // If we couldn't find the JPEG header or the data is too small, return false
        if data_start >= jpeg_data.len() || jpeg_data.len() < 1000 {
            return false;
        }

        // Look for finder pattern sequences (1:1:3:1:1 ratio of black/white/black/white/black)
        // We'll sample the data at regular intervals to avoid using too much stack
        let mut finder_pattern_count = 0;
        let mut consecutive_white = 0;
        let mut consecutive_black = 0;
        let mut pattern_state = 0; // 0=looking for white, 1=looking for black, etc.
        let mut last_was_black = false;

        // Sample the data at regular intervals
        for i in (data_start..jpeg_data.len().saturating_sub(100)).step_by(5).take(500) {
            // Use a simple threshold to determine if a byte is black or white
            // JPEG data is complex, but we're just looking for significant changes
            let is_black = jpeg_data[i] < 100;

            if is_black != last_was_black {
                // We've found a transition from black to white or vice versa
                match pattern_state {
                    0 => {
                        // First white segment
                        if !is_black {
                            consecutive_white += 1;
                            if consecutive_white >= 2 && consecutive_white <= 6 {
                                pattern_state = 1;
                                consecutive_black = 0;
                            }
                        } else {
                            consecutive_white = 0;
                        }
                    },
                    1 => {
                        // First black segment
                        if is_black {
                            consecutive_black += 1;
                            if consecutive_black >= 2 && consecutive_black <= 6 {
                                pattern_state = 2;
                                consecutive_white = 0;
                            }
                        } else {
                            // Back to looking for white
                            pattern_state = 0;
                            consecutive_white = 1;
                        }
                    },
                    2 => {
                        // Second white segment (should be about 3x wider)
                        if !is_black {
                            consecutive_white += 1;
                            if consecutive_white >= 6 && consecutive_white <= 18 {
                                pattern_state = 3;
                                consecutive_black = 0;
                            } else if consecutive_white > 18 {
                                // Too wide, reset
                                pattern_state = 0;
                                consecutive_white = 0;
                            }
                        } else {
                            // Back to looking for first black
                            pattern_state = 1;
                            consecutive_black = 1;
                        }
                    },
                    3 => {
                        // Second black segment
                        if is_black {
                            consecutive_black += 1;
                            if consecutive_black >= 2 && consecutive_black <= 6 {
                                pattern_state = 4;
                                consecutive_white = 0;
                            } else if consecutive_black > 6 {
                                // Too wide, reset
                                pattern_state = 0;
                                consecutive_black = 0;
                            }
                        } else {
                            // Back to looking for white
                            pattern_state = 0;
                            consecutive_white = 1;
                        }
                    },
                    4 => {
                        // Third white segment
                        if !is_black {
                            consecutive_white += 1;
                            if consecutive_white >= 2 && consecutive_white <= 6 {
                                // We've found a complete finder pattern!
                                finder_pattern_count += 1;
                                log::debug!("Found potential finder pattern #{}", finder_pattern_count);

                                // Reset to look for the next pattern
                                pattern_state = 0;
                                consecutive_white = 0;
                            } else if consecutive_white > 6 {
                                // Too wide, reset
                                pattern_state = 0;
                                consecutive_white = 0;
                            }
                        } else {
                            // Back to looking for first black
                            pattern_state = 1;
                            consecutive_black = 1;
                        }
                    },
                    _ => {
                        // Should never happen
                        pattern_state = 0;
                        consecutive_white = 0;
                        consecutive_black = 0;
                    }
                }
            }

            last_was_black = is_black;
        }

        // We need at least 2 finder patterns for a potential QR code
        // A real QR code has 3, but we're being lenient to avoid false negatives
        log::debug!("Found {} potential finder patterns", finder_pattern_count);
        finder_pattern_count >= 2
    }

    // Internal helper functions for QR detection

    /// Convert JPEG buffer to grayscale image with reduced resolution
    ///
    /// # Arguments
    /// * `buffer` - JPEG buffer from the camera
    /// * `size` - Size of the buffer in bytes
    ///
    /// # Returns
    /// * `Option<GrayImage>` - Grayscale image with reduced resolution, or None if conversion failed
    fn jpeg_to_grayscale_reduced(buffer: *mut u8, size: u32) -> Option<GrayImage> {
        // Safety: We trust that the buffer is valid for 'size' bytes
        let jpeg_data = unsafe { std::slice::from_raw_parts(buffer, size as usize) };

        // Load the JPEG data into a DynamicImage
        let img = match image::load_from_memory(jpeg_data) {
            Ok(img) => img,
            Err(_) => return None,
        };

        // Resize the image to half the original size to save memory
        let resized = img.resize(
            img.width() / 2,
            img.height() / 2,
            image::imageops::FilterType::Nearest
        );

        // Convert to grayscale
        Some(resized.to_luma8())
    }

    /// Find potential QR finder patterns with a limit on the number of patterns
    ///
    /// # Arguments
    /// * `image` - Grayscale image
    /// * `max_patterns` - Maximum number of patterns to find
    ///
    /// # Returns
    /// * `Vec<FinderPosition>` - Vector of potential finder pattern positions
    fn find_finder_patterns_limited(image: &GrayImage, max_patterns: usize) -> Vec<FinderPosition> {
        let mut candidates = Vec::with_capacity(max_patterns);
        let mut last_pixel;
        let mut pattern;

        // Scan horizontally line by line, but only every other line to save processing
        for y in (0..image.height()).step_by(2) {
            // Reset for each new row
            last_pixel = 127;
            pattern = FinderPattern::new();

            // Only process every other pixel in the row to save processing
            for x in (0..image.width()).step_by(2) {
                let p = image.get_pixel(x, y)[0]; // Get the grayscale value

                // If the pixel is the same color as the last one, increment the count
                if p == last_pixel {
                    pattern.counts[pattern.count_index] += 1;
                    continue;
                }

                // Check if the current pattern looks like a finder pattern
                if pattern.looks_like_finder() {
                    let module_size = pattern.estimate_module_size();

                    // Calculate the center of the finder pattern
                    let center_x = (x as f64) - module_size * 3.5;
                    let center_y = y as f64;

                    // Create a finder position
                    let finder = FinderPosition {
                        location: Point::new(center_x, center_y),
                        module_size,
                    };

                    // Check if this finder is too close to an existing one
                    let is_duplicate = candidates.iter().any(|candidate: &FinderPosition| {
                        finder.location.distance(&candidate.location) < 7.0 * module_size
                    });

                    if !is_duplicate {
                        candidates.push(finder);

                        // If we've found enough patterns, return early
                        if candidates.len() >= max_patterns {
                            return candidates;
                        }
                    }
                }

                // Update for the next pixel
                last_pixel = p;
                pattern.slide();
            }
        }

        candidates
    }

    /// Finder pattern structure for QR code detection
    #[derive(Clone)]
    struct FinderPattern {
        /// Counts of consecutive pixels of the same color
        /// [0] = white, [1] = black, [2] = white, [3] = black, [4] = white
        counts: [u32; 5],
        /// Current index in the counts array
        count_index: usize,
    }

    impl FinderPattern {
        /// Create a new finder pattern
        fn new() -> Self {
            Self {
                counts: [0, 0, 0, 0, 0],
                count_index: 0,
            }
        }

        /// Slide the pattern by one position
        fn slide(&mut self) {
            // Shift all counts left
            for i in 0..4 {
                self.counts[i] = self.counts[i + 1];
            }

            // Reset the last count
            self.counts[4] = 1;
        }

        /// Check if the pattern looks like a QR finder pattern (1:1:3:1:1 ratio)
        fn looks_like_finder(&self) -> bool {
            // Need a minimum size to avoid noise
            let total_size: u32 = self.counts.iter().sum();
            if total_size < 7 {
                return false;
            }

            // Calculate the ideal module size
            let module_size = total_size as f64 / 7.0;

            // Allow some variance in the pattern
            let max_variance = module_size / 1.5;

            // Check if each segment is close to the expected size
            for (i, &count) in self.counts.iter().enumerate() {
                let expected = if i == 2 { module_size * 3.0 } else { module_size };
                if (expected - count as f64).abs() > max_variance {
                    return false;
                }
            }

            true
        }

        /// Estimate the module size based on the pattern
        fn estimate_module_size(&self) -> f64 {
            let total_size: u32 = self.counts.iter().sum();
            total_size as f64 / 7.0
        }
    }

    /// Finder position structure
    #[derive(Debug, Clone)]
    struct FinderPosition {
        /// Center location of the finder pattern
        location: Point,
        /// Estimated module size
        module_size: f64,
    }
}

mod display {
    use crate::drivers::lcd::TFT;

    /// Display QR code data on the screen
    ///
    /// # Arguments
    /// * `lcd` - LCD display
    /// * `qr_content` - QR code content
    /// * `screen_width` - Screen width
    /// * `display_y` - Display Y position
    /// * `camera_height` - Camera height
    pub fn display_qr_data(lcd: &TFT, qr_content: &str, screen_width: i32, display_y: i32, camera_height: i32) {
        // Create a background rectangle for better visibility
        let bg_width = 400;
        let bg_height = 100;
        let bg_x = (screen_width - bg_width) / 2;
        let bg_y = display_y + camera_height as i32 + 10;

        // Draw a black background
        lcd.fill_rect(bg_x as i16, bg_y as i16, bg_width as i16, bg_height as i16, 0x0000);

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
        lcd.draw_string_center(
            title,
            title_x,
            title_y,
            2, // Larger font for title
            0xFFFF, // White text
            0x0000, // Black background
        );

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
        lcd.draw_string_center(
            &display_content,
            content_x,
            content_y,
            1, // Normal font for content
            0xFFFF, // White text
            0x0000, // Black background
        );

        // If it's a BIP21 URI, try to extract and display the amount
        if qr_content.starts_with("bitcoin:") {
            if let Some(amount_start) = qr_content.find("amount=") {
                let amount_str = &qr_content[amount_start + 7..];
                let amount_end = amount_str.find('&').unwrap_or(amount_str.len());
                let amount = &amount_str[..amount_end];

                let amount_text = format!("Amount: {} BTC", amount);
                let amount_y = content_y + 25; // Below the content

                lcd.draw_string_center(
                    &amount_text,
                    content_x,
                    amount_y,
                    1, // Normal font
                    0xFFFF, // White text
                    0x0000, // Black background
                );
            }
        }
    }
}

// Re-export the public API
pub use generation::{
    generate_qr_code, generate_bip21_qr_code,
    generate_bitcoin_logo, generate_bitcoin_logo_qr_code,
    watermark_qr_code, QrCodeResult
};
pub use detection::{
    Point, QrLocation, QrDetectResult,
    QrDetectionState, has_finder_patterns,
    has_finder_patterns_lightweight
};
pub use display::display_qr_data;