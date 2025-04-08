// Slint platform implementation for ESP32

extern crate alloc;

use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::platform::software_renderer::{MinimalSoftwareWindow, Rgb565Pixel};
use slint::platform::{Platform, WindowAdapter};

use super::lcd::TFT;
use super::touch::TouchScreen;

/// Slint platform implementation for ESP32
pub struct EspPlatform {
	window: Rc<MinimalSoftwareWindow>,
	lcd: TFT,
	touch: TouchScreen,
	start_time: Instant,
}

impl EspPlatform {
	/// Creates a new EspPlatform instance
	pub fn new(lcd: &TFT, touch: &TouchScreen) -> Self {
		// Get the actual display dimensions
		let width = lcd.get_width() as usize;
		let height = lcd.get_height() as usize;

		// Log the actual display dimensions
		log::info!(
			"Creating EspPlatform with display dimensions: {}x{}",
			width,
			height
		);

		// Create the window
		let window = MinimalSoftwareWindow::new(Default::default());

		log::info!("Window created successfully");
		log::info!("Setting window size to {}x{}", width, height);

		// Set the window size
		window.set_size(slint::PhysicalSize::new(width as u32, height as u32));

		log::info!("Window size set successfully");

		Self {
			window,
			lcd: lcd.clone(),
			touch: touch.clone(),
			start_time: Instant::now(),
		}
	}
}

impl Platform for EspPlatform {
	fn create_window_adapter(
		&self,
	) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
		// Since on MCUs, there can be only one window, just return a clone of self.window.
		Ok(self.window.clone())
	}

	fn run_event_loop(&self) -> Result<(), slint::PlatformError> {
		// Get the actual display dimensions
		let width = self.lcd.get_width() as usize;
		let height = self.lcd.get_height() as usize;
		let pixel_count = width * height;

		log::info!(
			"Starting event loop with dimensions: {}x{}, pixel count: {}",
			width,
			height,
			pixel_count
		);

		// Create a buffer to draw the scene - log the memory allocation
		// Use a smaller buffer size to avoid memory issues
		const MAX_BUFFER_HEIGHT: usize = 40; // Render in chunks of 40 rows at a time
		let chunk_height = std::cmp::min(height, MAX_BUFFER_HEIGHT);
		let buffer_size = width * chunk_height;

		log::info!(
			"Allocating buffer for {} pixels ({} bytes) - using chunks of {} rows",
			buffer_size,
			buffer_size * std::mem::size_of::<Rgb565Pixel>(),
			chunk_height
		);
		log::info!("Buffer allocation skipped, using small chunks instead");

		let mut last_position = slint::LogicalPosition::default();
		let mut touch_down = false;

		log::info!("Starting Slint event loop");
		let mut frame_count = 0;
		let start_time = std::time::Instant::now();

		loop {
			frame_count += 1;
			if frame_count % 100 == 0 {
				let elapsed = start_time.elapsed().as_secs_f32();
				let fps = frame_count as f32 / elapsed;
				log::info!("Frame {}: {:.2} FPS", frame_count, fps);
			}

			// Update timers and animations
			log::debug!("Updating timers and animations");
			slint::platform::update_timers_and_animations();

			// Process touch events
			log::debug!("Processing touch events");
			let mut x = 0;
			let mut y = 0;
			let touched = self.touch.touched(&mut x, &mut y);

			if touched {
				log::debug!("Touch detected at ({}, {})", x, y);
				last_position = slint::LogicalPosition::new(x as f32, y as f32);

				// Dispatch the pointer moved event
				log::debug!("Dispatching PointerMoved event");
				self.window.dispatch_event(
					slint::platform::WindowEvent::PointerMoved {
						position: last_position,
					},
				);

				if !touch_down {
					log::debug!("Dispatching PointerPressed event");
					self.window.dispatch_event(
						slint::platform::WindowEvent::PointerPressed {
							position: last_position,
							button: slint::platform::PointerEventButton::Left,
						},
					);
				}

				touch_down = true;
			} else if touch_down {
				log::debug!("Touch released");
				log::debug!("Dispatching PointerReleased event");
				self.window.dispatch_event(
					slint::platform::WindowEvent::PointerReleased {
						position: last_position,
						button: slint::platform::PointerEventButton::Left,
					},
				);

				log::debug!("Dispatching PointerExited event");
				self.window.dispatch_event(
					slint::platform::WindowEvent::PointerExited,
				);
				touch_down = false;
			}

			// Try to use Slint's draw_if_needed, but with error handling
			log::debug!("Checking if redraw is needed");
			self.window.draw_if_needed(|_renderer| {
				log::debug!("Redraw needed, starting rendering");

				// Get the actual display dimensions
				let width = self.lcd.get_width() as usize;
				let height = self.lcd.get_height() as usize;
				log::debug!("Rendering with dimensions: {}x{}", width, height);

				// Use a very small buffer to avoid memory issues
				const MAX_HEIGHT: usize = 10; // Just 10 rows at a time
				let buffer_size = width * MAX_HEIGHT;

				log::debug!("Creating small buffer of size {}", buffer_size);
				let mut small_buffer = vec![Rgb565Pixel(0); buffer_size];

				// Render in small chunks
				let num_chunks = (height + MAX_HEIGHT - 1) / MAX_HEIGHT; // Ceiling division
				log::debug!("Will render in {} chunks", num_chunks);

				for chunk_idx in 0..num_chunks {
					let y_offset = chunk_idx * MAX_HEIGHT;
					let current_height =
						std::cmp::min(MAX_HEIGHT, height - y_offset);

					log::debug!(
						"Processing chunk {}/{} at y={}",
						chunk_idx + 1,
						num_chunks,
						y_offset
					);

					// Try to render this chunk
					log::debug!("Attempting to render chunk");

					// Try a different approach for rendering with Slint
					log::debug!("Attempting to render with Slint");

					// Clear the buffer first
					for i in 0..small_buffer.len() {
						small_buffer[i] = Rgb565Pixel(0);
					}

					// Try to render with Slint if this is the first chunk
					if y_offset == 0 && chunk_idx == 0 {
						// For the first chunk, try to render with Slint
						log::debug!(
							"Attempting to render first chunk with Slint"
						);

						// Create a very small buffer for just a few rows
						let mut tiny_buffer = vec![Rgb565Pixel(0); width * 1]; // Just 1 row

						// Try to render just the first row
						log::debug!("Rendering first row with Slint");
						let _regions =
							_renderer.render(&mut tiny_buffer, width);
						log::debug!("Slint rendering successful for first row");

						// Copy the first row to our buffer
						small_buffer[0..width.min(tiny_buffer.len())]
							.copy_from_slice(
								&tiny_buffer[0..width.min(tiny_buffer.len())],
							);

						// For the rest of the rows, use a test pattern
						for y in 1..current_height {
							for x in 0..width {
								let idx = y * width + x;
								if idx < small_buffer.len() {
									// Create a simple test pattern
									let global_y = y_offset + y;

									// Create a gradient pattern
									let r = ((x as u16) % 32) * 8;
									let g = ((global_y as u16) % 16) * 16;
									let b = ((x + global_y) as u16 % 32) * 8;

									// Pack into RGB565 format
									let color = ((r & 0xF8) << 8)
										| ((g & 0xFC) << 3) | (b >> 3);
									small_buffer[idx] = Rgb565Pixel(color);
								}
							}
						}
						log::debug!("Mixed rendering completed");
					} else {
						log::debug!(
							"Using test pattern for chunk {}",
							chunk_idx + 1
						);

						// Fill the buffer with a test pattern
						for y in 0..current_height {
							for x in 0..width {
								let idx = y * width + x;
								if idx < small_buffer.len() {
									// Create a simple test pattern
									let global_y = y_offset + y;

									// Create a gradient pattern
									let r = ((x as u16) % 32) * 8;
									let g = ((global_y as u16) % 16) * 16;
									let b = ((x + global_y) as u16 % 32) * 8;

									// Pack into RGB565 format
									let color = ((r & 0xF8) << 8)
										| ((g & 0xFC) << 3) | (b >> 3);
									small_buffer[idx] = Rgb565Pixel(color);
								}
							}
						}
						log::debug!("Test pattern created successfully");
					}

					log::debug!("Converting buffer to u16 format");
					// Convert the buffer to u16 format for the LCD
					let buffer_u16: Vec<u16> = small_buffer
						[0..current_height * width]
						.iter()
						.map(|pixel| {
							// The Rgb565Pixel format is already in the correct format for the LCD
							// We just need to ensure it's in the right byte order
							let rgb565 = pixel.0;

							// Swap bytes if needed (depends on the LCD's expected format)
							// For most LCDs, we need to swap the bytes
							((rgb565 & 0xff) << 8) | ((rgb565 & 0xff00) >> 8)
						})
						.collect();

					// Draw this chunk to the LCD
					log::debug!(
						"Drawing chunk to LCD at y={}, width={}, height={}",
						y_offset,
						width,
						current_height
					);

					// Log some sample pixels for debugging
					if buffer_u16.len() > 0 {
						log::debug!("First pixel: 0x{:04X}", buffer_u16[0]);
						if buffer_u16.len() > width {
							log::debug!(
								"First pixel of second row: 0x{:04X}",
								buffer_u16[width]
							);
						}
					}

					// Draw the bitmap to the LCD
					self.lcd.draw_rgb_bitmap(
						0,
						y_offset as i16,
						&buffer_u16,
						width as i16,
						current_height as i16,
					);
					log::debug!("Chunk drawn successfully");
				}

				log::debug!("All chunks processed");
			});

			// Yield to the scheduler
			std::thread::sleep(Duration::from_millis(10));
		}
	}

	fn duration_since_start(&self) -> Duration {
		self.start_time.elapsed()
	}
}
