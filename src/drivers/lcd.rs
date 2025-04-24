use core::sync::atomic::{AtomicBool, Ordering};

use crate::drivers::fs::FS;
use crate::utils::colors::*;

extern "C" {
	// LCD functions
	fn setup_lcd();
	fn lcd_fill_screen(color: u32);
	fn lcd_draw_line(x0: i16, y0: i16, x1: i16, y1: i16, color: u32);
	fn lcd_set_text_color(color: u32);
	fn lcd_set_text_size(size: u32);
	fn lcd_set_cursor(x: u32, y: u32);
	pub fn lcd_print_text(text: *const u8);
	fn lcd_begin_transaction();
	fn lcd_end_transaction();
	fn lcd_draw_rgb_bitmap(x: i16, y: i16, bitmap: *const u16, w: i16, h: i16);
	fn lcd_draw_jpg(x: i16, y: i16, buffer: *const u8, size: u32);
	fn lcd_get_width() -> u32;
	fn lcd_get_height() -> u32;
	fn lcd_draw_rect(x: i16, y: i16, w: i16, h: i16, color: u32);
	fn lcd_fill_rect(x: i16, y: i16, w: i16, h: i16, color: u32);
	fn lcd_draw_circle(x: i16, y: i16, r: i16, color: u32);
	fn lcd_fill_circle(x: i16, y: i16, r: i16, color: u32);

	// Utilities
	fn delay_ms(ms: u32);
}

#[repr(C)]
pub struct ImageHeader {
	width: u16,
	height: u16,
}

static TFT_SETUP: AtomicBool = AtomicBool::new(false);

/// Safe wrapper for TFT functionality
#[derive(Clone)]
pub struct TFT;

impl Default for TFT {
	fn default() -> Self {
		Self::new()
	}
}

impl TFT {
	/// Creates a new TFT instance and initializes the display
	pub fn new() -> Self {
		// Only initialize once
		if !TFT_SETUP.load(Ordering::Relaxed) {
			unsafe {
				setup_lcd();
			}

			// Set TFT setup flag
			TFT_SETUP.store(true, Ordering::Relaxed);
		}

		TFT
	}

	pub fn color_test(&self) {
		unsafe {
			// Fill screen with black
			lcd_fill_screen(BLACK as u32);

			// Draw color blocks
			let block_width = lcd_get_width() as i16 / 3;
			let block_height = 50;

			// Row 1: Basic colors
			for i in 0..3 {
				let color = match i {
					0 => RED,
					1 => GREEN,
					_ => BLUE,
				};

				let x = (i * block_width) as i16;

				for j in 0..block_height {
					lcd_draw_line(x, j, x + block_width - 1, j, color as u32);
				}
			}

			// Row 2: More colors
			for i in 0..3 {
				let color = match i {
					0 => YELLOW,
					1 => CYAN,
					_ => MAGENTA,
				};

				let x = (i * block_width) as i16;

				for j in 0..block_height {
					lcd_draw_line(x, block_height + j, x + block_width - 1, block_height + j, color as u32);
				}
			}

			// Row 3: Black, White, BTC_ORANGE
			for i in 0..3 {
				let color = match i {
					0 => BLACK,
					1 => WHITE,
					_ => BTC_ORANGE,
				};

				let x = (i * block_width) as i16;

				for j in 0..block_height {
					lcd_draw_line(x, 2 * block_height + j, x + block_width - 1, 2 * block_height + j, color as u32);
				}
			}

			// Add labels
			lcd_set_text_color(WHITE as u32);
			lcd_set_text_size(1);

			// Row 1 labels
			lcd_set_cursor(
				(block_width / 2 - 10)
					.try_into()
					.unwrap(),
				(block_height - 10)
					.try_into()
					.unwrap(),
			);
			lcd_print_text(c"RED".as_ptr());

			lcd_set_cursor(
				(block_width + block_width / 2 - 20)
					.try_into()
					.unwrap(),
				(block_height - 10)
					.try_into()
					.unwrap(),
			);
			lcd_print_text(c"GREEN".as_ptr());

			lcd_set_cursor(
				(2 * block_width + block_width / 2 - 15)
					.try_into()
					.unwrap(),
				(block_height - 10)
					.try_into()
					.unwrap(),
			);
			lcd_print_text(c"BLUE".as_ptr());

			// Wait for a moment
			delay_ms(5000);
		}
	}

	/// Runs a simplified boot animation on the TFT display
	pub fn boot_animation(&self) {
		let screen_x = unsafe { lcd_get_width() };
		let screen_y = unsafe { lcd_get_height() };

		// Clear screen to black
		unsafe {
			lcd_fill_screen(BLACK as u32);
		}

		// Calculate center position for the bitcoin logo
		let logo_width = 100;
		let logo_height = 100;
		let logo_x = (screen_x as u16 - logo_width) / 2;
		let logo_y = (screen_y as u16 - logo_height) / 3; // Position in upper third

		// Draw the bitcoin logo centered
		// Use the unified method to load from SPIFFS
		self.draw_image_from_file(logo_x, logo_y, "/images/bitcoin.raw");

		// Display welcome text below the logo
		unsafe {
			lcd_set_text_color(BTC_ORANGE as u32);
			lcd_set_text_size(3); // Slightly larger text

			// Calculate center position for text (assuming "Alloy Wallet" is about 12
			// chars)
			let text_width = 12 * 18; // Approximate width based on character count and size
			let text_x = (screen_x as u32 - text_width) / 2;
			let text_y = logo_y as u32 + logo_height as u32 + 40; // Position below logo with some spacing

			lcd_set_cursor(text_x, text_y);
			lcd_print_text(c"Alloy Wallet".as_ptr());

			// Center the text at the bottom of the screen
			lcd_set_text_color(WHITE as u32);
			lcd_set_text_size(2);

			// Calculate center position for text (assuming "Hello, world!" is about 13
			// chars)
			let text_width = 13 * 12; // Approximate width based on character count and size
			let x_pos = ((screen_x - text_width) / 2) as u32;
			let y_pos = (screen_y - 50) as u32; // Position near bottom of screen

			lcd_set_cursor(x_pos, y_pos);
			lcd_print_text(c"V0.1 ALPHA".as_ptr());
		}

		unsafe {
			delay_ms(3000);
		}
	}

	/// Fills the entire screen with the specified color
	pub fn fill_screen(&self, color: u16) {
		unsafe {
			lcd_fill_screen(color as u32);
		}
	}

	/// Sets the text color for subsequent text operations
	pub fn set_text_color(&self, color: u16) {
		unsafe {
			lcd_set_text_color(color as u32);
		}
	}

	/// Sets the text size (scale factor) for subsequent text operations
	pub fn set_text_size(&self, size: u8) {
		unsafe {
			lcd_set_text_size(size as u32);
		}
	}

	/// Sets the cursor position for text operations
	pub fn set_cursor(&self, x: u16, y: u16) {
		unsafe {
			lcd_set_cursor(x as u32, y as u32);
		}
	}

	/// Prints text at the current cursor position
	pub fn print_text(&self, text: &str) {
		let mut buffer = [0u8; 64];
		let bytes = text.as_bytes();
		let len = bytes
			.len()
			.min(buffer.len() - 1);

		buffer[..len].copy_from_slice(&bytes[..len]);
		buffer[len] = 0;

		unsafe {
			lcd_print_text(buffer.as_ptr());
		}
	}

	/// Draws a string at the specified coordinates
	pub fn draw_string(
		&self,
		text: &str,
		x: i16,
		y: i16,
		size: u32,
		color: u16,
		_bg_color: u16, // Background color (unused in current implementation)
	) {
		// Save current text settings
		self.set_text_color(color);
		self.set_text_size(size as u8);
		self.set_cursor(x as u16, y as u16);

		// Print the text
		self.print_text(text);
	}

	/// Gets the width of the display
	pub fn get_width(&self) -> u16 {
		unsafe { lcd_get_width() as u16 }
	}

	/// Gets the height of the display
	pub fn get_height(&self) -> u16 {
		unsafe { lcd_get_height() as u16 }
	}

	/// Draws a rectangle outline
	pub fn draw_rect(&self, x: i16, y: i16, w: i16, h: i16, color: u16) {
		unsafe {
			lcd_draw_rect(x, y, w, h, color as u32);
		}
	}

	/// Fills a rectangle with a color
	pub fn fill_rect(&self, x: i16, y: i16, w: i16, h: i16, color: u16) {
		unsafe {
			lcd_fill_rect(x, y, w, h, color as u32);
		}
	}

	/// Draws an RGB bitmap at the specified coordinates
	pub fn draw_rgb_bitmap(&self, x: i16, y: i16, bitmap: &[u16], width: i16, height: i16) {
		unsafe {
			lcd_draw_rgb_bitmap(x, y, bitmap.as_ptr(), width, height);
		}
	}

	/// Displays a JPEG image at the specified coordinates
	///
	/// # Safety
	/// This function is unsafe because it dereferences a raw pointer. Ensure
	/// the pointer is valid and the buffer is not modified while the function
	/// is running.
	pub unsafe fn display_jpeg(&self, buffer: *const u8, size: u32, x: i16, y: i16) {
		unsafe {
			lcd_draw_jpg(x, y, buffer, size);
		}
	}

	/// Draws a line from (x0,y0) to (x1,y1)
	pub fn draw_line(&self, x0: i16, y0: i16, x1: i16, y1: i16, color: u16) {
		unsafe {
			lcd_draw_line(x0, y0, x1, y1, color as u32);
		}
	}

	/// Draws a pixel at the specified coordinates
	pub fn draw_pixel(&self, x: i16, y: i16, color: u16) {
		unsafe {
			// Draw a single pixel using a line of length 1
			lcd_draw_line(x, y, x, y, color as u32);
		}
	}

	/// Draws a string centered at the specified coordinates
	pub fn draw_string_center(&self, text: &str, x: i16, y: i16, size: u32, color: u16, bg_color: u16) {
		// Calculate the width of the text
		let char_width = 6 * size; // Approximate width of each character
		let text_width = text.len() as i16 * char_width as i16;

		// Calculate the starting x position to center the text
		let start_x = x - (text_width / 2);

		// Draw the text
		self.draw_string(text, start_x, y, size, color, bg_color);
	}

	/// Run a display test to verify the LCD is working correctly
	pub fn test_display(&self) {
		log::debug!("Starting display test...");

		// Use a transaction for all drawing operations
		Self::draw_transaction(|| {
			// Test 1: Basic pixel operations
			log::debug!("Test 1: Basic pixel operations");
			for i in 0..100 {
				self.draw_pixel(i, 10, WHITE);
				self.draw_pixel(i, 11, RED);
				self.draw_pixel(i, 12, GREEN);
				unsafe {
					delay_ms(10);
				}
			}

			// Test 2: Screen fills
			log::debug!("Test 2: Screen fills");
			self.fill_screen(BLACK);
			unsafe {
				delay_ms(500);
			}
			self.fill_screen(NAVY);
			unsafe {
				delay_ms(500);
			}
			self.fill_screen(GREEN);
			unsafe {
				delay_ms(500);
			}
			self.fill_screen(BLUE);
			unsafe {
				delay_ms(500);
			}
			self.fill_screen(BLACK);

			// Test 3: Basic shapes
			log::debug!("Test 3: Basic shapes");
			self.draw_rect(10, 10, 50, 50, WHITE);
			self.fill_rect(70, 10, 50, 50, RED);
			self.draw_circle(160, 35, 25, GREEN);
			self.fill_circle(220, 35, 25, BLUE);
			unsafe {
				delay_ms(1000);
			}

			// Test 4: Text rendering
			log::debug!("Test 4: Text rendering");
			self.set_text_size(2);
			self.set_text_color(WHITE);
			self.set_cursor(10, 80);
			self.print_text("Hello TFT!");
			self.set_text_color(YELLOW);
			self.set_cursor(10, 110);
			self.print_text("Display Test");
			unsafe {
				delay_ms(1000);
			}

			// Test 5: Lines and rectangles
			log::debug!("Test 5: Lines and rectangles");
			self.fill_screen(BLACK);
			for i in 0..10 {
				let color = match i % 5 {
					0 => RED,
					1 => GREEN,
					2 => BLUE,
					3 => YELLOW,
					_ => MAGENTA,
				};
				self.draw_line(0, i * 20, 240, i * 20 + 10, color);
				self.draw_rect(10 + i * 20, 150, 30, 30, color);
			}
			unsafe {
				delay_ms(1000);
			}

			// Test 6: Circles
			log::debug!("Test 6: Circles");
			self.fill_screen(BLACK);
			for i in 0..5 {
				let color = match i {
					0 => RED,
					1 => GREEN,
					2 => BLUE,
					3 => YELLOW,
					_ => MAGENTA,
				};
				self.draw_circle(120, 120, 20 + i * 15, color);
				self.fill_circle(240, 120, 10 + i * 10, color);
			}
			unsafe {
				delay_ms(1000);
			}

			// Final screen
			self.fill_screen(BLACK);
			self.set_text_size(3);
			self.set_text_color(GREEN);
			self.set_cursor(50, 100);
			self.print_text("Test Complete");
			unsafe {
				delay_ms(1000);
			}
		});

		log::debug!("Display test completed successfully");
	}

	/// Draws a circle outline
	pub fn draw_circle(&self, x: i16, y: i16, r: i16, color: u16) {
		unsafe {
			lcd_draw_circle(x, y, r, color as u32);
		}
	}

	/// Fills a circle with a color
	pub fn fill_circle(&self, x: i16, y: i16, r: i16, color: u16) {
		unsafe {
			lcd_fill_circle(x, y, r, color as u32);
		}
	}

	/// Draws an image from any filesystem at the specified coordinates.
	///
	/// # Parameters
	/// * `x` - X coordinate to draw the image
	/// * `y` - Y coordinate to draw the image
	/// * `filename` - Path to the image file
	///
	/// # Returns
	/// * `bool` - True if successful, false otherwise
	pub fn draw_image_from_file(&self, x: u16, y: u16, filename: &str) -> bool {
		// Use a smaller buffer size to prevent stack overflow
		const SAFE_CHUNK_SIZE: usize = 512;

		// Create a new FS instance
		let fs = FS::new();

		// Read the entire file from the filesystem
		let file_data = match fs.read_file(filename) {
			Ok(data) => data,
			Err(e) => {
				log::error!("Failed to read image file {}: {}", filename, e);
				return false;
			}
		};

		// Check if file is large enough to contain a header
		if file_data.len() < core::mem::size_of::<ImageHeader>() {
			log::error!("Image file too small to contain header");
			return false;
		}

		// Parse the header from the first bytes
		let mut header = ImageHeader { width: 0, height: 0 };
		unsafe {
			core::ptr::copy_nonoverlapping(
				file_data.as_ptr(),
				&mut header as *mut _ as *mut u8,
				core::mem::size_of::<ImageHeader>(),
			);
		}

		// Verify header dimensions are reasonable
		if header.width == 0 || header.height == 0 || header.width > 320 || header.height > 240 {
			log::error!("Invalid image dimensions: {}x{}", header.width, header.height);
			return false;
		}

		// Skip the header in the file data
		let image_data = &file_data[core::mem::size_of::<ImageHeader>()..];
		let pixels_per_row = header.width as usize;
		let total_rows = header.height as usize;
		let mut current_y = y;
		let mut rows_remaining = total_rows;

		// Calculate max rows we can fit in our buffer
		let max_rows_per_chunk = SAFE_CHUNK_SIZE / pixels_per_row;

		if max_rows_per_chunk == 0 {
			log::error!("Image too wide for buffer");
			return false;
		}

		// Temporary buffer for pixel data
		let mut buffer = [0u16; SAFE_CHUNK_SIZE];

		// Process the image data in chunks
		let mut data_offset = 0;
		while rows_remaining > 0 {
			// Read complete rows only
			let rows_in_chunk = core::cmp::min(max_rows_per_chunk, rows_remaining);
			let pixels_in_chunk = rows_in_chunk * pixels_per_row;
			let bytes_in_chunk = pixels_in_chunk * 2; // multiply by 2 because each pixel is 2 bytes

			// Check if we have enough data left
			if data_offset + bytes_in_chunk > image_data.len() {
				log::error!("Unexpected end of image data");
				break;
			}

			// Copy pixel data to buffer
			unsafe {
				core::ptr::copy_nonoverlapping(
					image_data[data_offset..].as_ptr(),
					buffer.as_mut_ptr() as *mut u8,
					bytes_in_chunk,
				);

				// Draw the chunk
				lcd_draw_rgb_bitmap(
					x as i16,
					current_y as i16,
					buffer.as_ptr(),
					header.width as i16,
					rows_in_chunk as i16,
				);
			}

			current_y += rows_in_chunk as u16;
			rows_remaining -= rows_in_chunk;
			data_offset += bytes_in_chunk;
		}

		true
	}

	/// Execute a drawing operation with proper LCD state management
	/// Uses the LGFX beginTransaction and endTransaction methods
	/// Uses a static transaction to prevent concurrent access
	pub fn draw_transaction<F>(callback: F)
	where
		F: FnOnce(),
	{
		// Use a static variable to track if a transaction is in progress
		static mut TRANSACTION_IN_PROGRESS: bool = false;

		unsafe {
			// If a transaction is already in progress, just return
			if TRANSACTION_IN_PROGRESS {
				return;
			}

			// Set the transaction flag
			TRANSACTION_IN_PROGRESS = true;

			// Start a transaction using beginTransaction
			lcd_begin_transaction();

			// Execute the drawing code
			callback();

			// End the transaction using endTransaction
			lcd_end_transaction();

			// Clear the transaction flag
			TRANSACTION_IN_PROGRESS = false;
		}
	}
}
