use crate::drivers::psram::{PsramBuffer, PSRAM};
use crate::{LCD, TOUCH};
use slint::platform::software_renderer::{MinimalSoftwareWindow, Rgb565Pixel};
use slint::platform::{Platform, PlatformError, WindowEvent};

use std::rc::Rc;
use std::time::Duration;

extern "C" {
	fn delay_ms(ms: u32);
	fn millis() -> u32;
	fn esp_twdt_reset();
}

// Buffer dimensions for ESP32 display
const DISPLAY_WIDTH: usize = 480;
const DISPLAY_HEIGHT: usize = 800;
const DISPLAY_PIXEL_COUNT: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;

/// A simple backend adapter for Slint to work with our ESP32 display
/// Complete rewrite to match the working ESP32 example
#[derive(Clone)]
pub struct ESP32Backend {
	window: Rc<MinimalSoftwareWindow>,
	start_time_ms: u64,
}

impl ESP32Backend {
	pub fn new() -> Self {
		// Get the LCD dimensions
		let lcd = LCD.lock().unwrap();
		let width = lcd.get_width() as u32;
		let height = lcd.get_height() as u32;

		log::debug!("LCD dimensions: {}x{}", width, height);

		// Create the window directly, following the ESP32 example approach
		let window = MinimalSoftwareWindow::new(Default::default());
		window.set_size(slint::PhysicalSize::new(width, height));
		log::debug!("Created window with dimensions: {}x{}", width, height);

		// Get current time in milliseconds from the ESP32
		let current_time = unsafe { millis() as u64 };

		Self {
			window: window,
			start_time_ms: current_time,
		}
	}
}

impl Platform for ESP32Backend {
	fn create_window_adapter(
		&self,
	) -> Result<Rc<dyn slint::platform::WindowAdapter>, PlatformError> {
		log::debug!("Creating window adapter for Slint");

		// Simply return the window we already have, matching the ESP32 example
		log::debug!("Reusing existing window as adapter");

		Ok(self.window.clone())
	}

	fn duration_since_start(&self) -> Duration {
		// Get current time in milliseconds
		let current_time = unsafe { millis() as u64 };

		// Calculate elapsed time
		let elapsed_ms = current_time.saturating_sub(self.start_time_ms);

		// Convert to Duration
		Duration::from_millis(elapsed_ms)
	}

	fn run_event_loop(&self) -> Result<(), PlatformError> {
		log::info!("Starting Slint event loop with infinite loop pattern");

		// Initialize the LCD
		let lcd = LCD.lock().unwrap();
		log::debug!("LCD initialized, now running event loop");

		// Clear the screen to black
		lcd.fill_screen(0x0000);

		// Drop the LCD lock for now - we'll reacquire it when needed
		drop(lcd);

		// Track touch state
		let mut last_position = slint::LogicalPosition::default();
		let mut touch_down = false;
		let mut frame_count = 0;

		// Allocate PSRAM buffer for framebuffer
		log::info!("Allocating PSRAM framebuffer");
		let psram = PSRAM::new();
		let psram_found = psram.is_found();
		let esp_idf_available = psram.available_size();

		log::info!(
			"PSRAM: Found={}, ESP-IDF={}KB",
			psram_found,
			esp_idf_available / 1024
		);

		// Log framebuffer size requirements
		let framebuffer_bytes =
			DISPLAY_PIXEL_COUNT * std::mem::size_of::<Rgb565Pixel>();
		log::info!("Framebuffer requires {}KB PSRAM", framebuffer_bytes / 1024);

		// Create the PSRAM buffer for the framebuffer
		let mut psram_buffer = match PsramBuffer::new(DISPLAY_PIXEL_COUNT) {
			Some(buffer) => buffer,
			None => {
				log::error!("Failed to allocate PSRAM buffer!");
				return Err(PlatformError::Other(
					"PSRAM allocation failed".into(),
				));
			}
		};

		// Get framebuffer slice with proper type
		let framebuffer: &mut [Rgb565Pixel] = psram_buffer.as_slice_mut();

		// Initialize framebuffer to black
		for i in 0..DISPLAY_PIXEL_COUNT {
			framebuffer[i] = Rgb565Pixel(0);
		}

		log::info!("Starting main event loop");

		// Main event loop - infinite loop matching the ESP32 example
		loop {
			// Reset the watchdog timer
			unsafe {
				esp_twdt_reset();
			}

			// Update timers and animations - critical for Slint
			slint::platform::update_timers_and_animations();

			// Process touch events - similar to ESP32 example
			let mut touch_guard = TOUCH.lock().unwrap();
			let mut x = 0;
			let mut y = 0;

			if touch_guard.touched(&mut x, &mut y) {
				// Convert touch coordinates to Slint position
				let position = slint::PhysicalPosition::new(x as _, y as _)
					.to_logical(self.window.scale_factor());

				last_position = position;

				// Handle pointer movement
				self.window
					.dispatch_event(WindowEvent::PointerMoved { position });

				// Handle initial press if needed
				if !touch_down {
					self.window.dispatch_event(WindowEvent::PointerPressed {
						position,
						button: slint::platform::PointerEventButton::Left,
					});
					touch_down = true;
				}
			} else if touch_down {
				// Handle touch release
				self.window.dispatch_event(WindowEvent::PointerReleased {
					position: last_position,
					button: slint::platform::PointerEventButton::Left,
				});

				// Handle pointer exit
				self.window.dispatch_event(WindowEvent::PointerExited);
				touch_down = false;
			}

			// Don't need the touch guard anymore
			drop(touch_guard);

			// Draw the scene if needed - matching ESP32 example approach
			self.window.draw_if_needed(|renderer| {
				// Render the scene directly to framebuffer
				let regions = renderer.render(framebuffer, DISPLAY_WIDTH);

				// Count regions for diagnostics
				let region_count = regions.iter().count();

				// Only log every 10 frames to reduce noise
				if frame_count % 10 == 0 {
					log::info!(
						"Frame {}: {} regions to update",
						frame_count,
						region_count
					);
				}

				// If no regions, we're done
				if region_count == 0 {
					return;
				}

				// Get LCD for drawing
				let lcd_guard = LCD.lock().unwrap();

				// Process each region that needs updating
				for (origin, size) in regions.iter() {
					// Extract region coordinates
					let x_start = origin.x.max(0) as usize;
					let y_start = origin.y.max(0) as usize;
					let width = size.width as usize;
					let height = size.height as usize;

					// Skip invalid regions
					if x_start >= DISPLAY_WIDTH || y_start >= DISPLAY_HEIGHT {
						continue;
					}

					// Adjust width and height to stay within bounds
					let width = width.min(DISPLAY_WIDTH - x_start);
					let height = height.min(DISPLAY_HEIGHT - y_start);

					// Process the region line by line - matching example but using our draw method
					for y_offset in 0..height {
						let y = y_start + y_offset;

						// Create a line buffer for this segment
						let mut line_buffer = vec![0u16; width];

						// Fill line buffer with pixel data
						for x_offset in 0..width {
							let x = x_start + x_offset;
							let buffer_index = y * DISPLAY_WIDTH + x;

							// Get pixel from framebuffer
							let rgb565 = framebuffer[buffer_index].0;

							// Convert to big-endian for ESP32 LCD
							let pixel_be = ((rgb565 & 0xff) << 8)
								| ((rgb565 & 0xff00) >> 8);
							line_buffer[x_offset] = pixel_be;
						}

						// Draw this line to the LCD
						lcd_guard.draw_rgb_bitmap(
							x_start as i16,
							y as i16,
							&line_buffer,
							width as i16,
							1,
						);
					}
				}
			});

			// Increment frame counter
			frame_count += 1;

			// Simple frame rate control to avoid thrashing the CPU
			if !self.window.has_active_animations() {
				unsafe {
					delay_ms(10); // Small delay when no animations
				}
			}
		}
	}

	fn debug_log(&self, arguments: std::fmt::Arguments) {
		log::debug!("{}", arguments);
	}
}
