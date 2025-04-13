use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use slint::platform::software_renderer::{
	MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel,
};
use slint::platform::{Platform, PlatformError, WindowEvent};

use crate::drivers::psram::PsramBuffer;
use crate::{LCD, TOUCH};

extern "C" {
	fn millis() -> u32;
}

// Buffer dimensions for ESP32 display
const DISPLAY_WIDTH: usize = 480;
const DISPLAY_HEIGHT: usize = 800;
const DISPLAY_PIXEL_COUNT: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;

// Display refresh rate settings
// const DISPLAY_FPS_TARGET: u32 = 10; // Target frames per second
// const FRAME_TIME_MS: u32 = 1000 / DISPLAY_FPS_TARGET; // Time per frame in milliseconds

/// Atomic flag to signal the event loop to quit
///
/// Note: This is done because `MinimalSoftwareWindow` is not Send/Sync
static SHOULD_QUIT: AtomicBool = AtomicBool::new(false);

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

		// Create the window with a reused buffer
		let window =
			MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);

		// Set the window size to match the LCD
		window.set_size(slint::PhysicalSize::new(width, height));

		log::debug!("Created window with dimensions: {}x{}", width, height);

		// Get current time in milliseconds from the ESP32
		let current_time = unsafe { millis() as u64 };

		Self {
			window,
			start_time_ms: current_time,
		}
	}

	/// Signal the event loop to quit
	pub fn signal_quit_event_loop() {
		log::debug!("Received exit signal, setting quit flag");
		SHOULD_QUIT.store(true, Ordering::Relaxed);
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
		log::debug!("Starting Slint event loop with infinite loop pattern");

		// Track touch state
		let mut last_position = slint::LogicalPosition::default();
		let mut touch_down = false;

		// Allocate PSRAM buffer for framebuffer and drawing buffer
		log::info!("Allocating PSRAM buffers");

		// Create the PSRAM buffer for the Slint framebuffer
		let mut psram_buffer = match PsramBuffer::new(DISPLAY_PIXEL_COUNT) {
			Some(buffer) => buffer,
			None => {
				log::error!("Failed to allocate PSRAM for Slint framebuffer!");
				return Err(PlatformError::Other(
					"PSRAM allocation for framebuffer failed".into(),
				));
			}
		};

		// OPTIMIZATION: Allocate the drawing buffer ONCE and reuse it
		// This prevents allocating/deallocating large buffers on every frame
		let mut drawing_buffer = match PsramBuffer::new(DISPLAY_PIXEL_COUNT) {
			Some(buffer) => buffer,
			None => {
				log::error!("Failed to allocate PSRAM for drawing buffer!");
				return Err(PlatformError::Other(
					"PSRAM allocation for drawing buffer failed".into(),
				));
			}
		};

		// Get framebuffer slice with proper type
		let framebuffer: &mut [Rgb565Pixel] = psram_buffer.as_slice_mut();

		// Get drawing buffer with u16 type for LCD
		let drawing_buffer_slice: &mut [u16] = drawing_buffer.as_slice_mut();

		// Initialize framebuffer to black
		for i in 0..DISPLAY_PIXEL_COUNT {
			framebuffer[i] = Rgb565Pixel(0);
			drawing_buffer_slice[i] = 0; // Also initialize drawing buffer
		}

		let lcd_guard = LCD.lock().unwrap();
		let touch_guard = TOUCH.lock().unwrap();

		// Clear the screen to black
		lcd_guard.fill_screen(0x0000);

		// Main event loop - infinite loop matching the ESP32 example
		loop {
			if SHOULD_QUIT.load(Ordering::Relaxed) {
				// Reset the flag
				SHOULD_QUIT.store(false, Ordering::Relaxed);
				return Ok(());
			}

			// Process touch events every loop iteration
			let mut x = 0;
			let mut y = 0;

			// Update Slint animations at the target frame rate
			slint::platform::update_timers_and_animations();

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

			self.window.draw_if_needed(|renderer| {
				let start_time = unsafe { esp_idf_sys::esp_timer_get_time() };

				let regions = renderer.render(framebuffer, DISPLAY_WIDTH);
				let region_count = regions.iter().count();
				log::debug!("Dirty regions: {}", region_count);

				if region_count == 0 {
					log::debug!("No regions: skipping draw");
					return;
				}

				// Merge regions to reduce fragmentation
				let mut merged_x = i16::MAX;
				let mut merged_y = i16::MAX;
				let mut merged_x_end = i16::MIN;
				let mut merged_y_end = i16::MIN;

				for region in regions.iter() {
					let (pos, size) = region;
					let x = pos.x as i16;
					let y = pos.y as i16;
					let width = size.width as i16;
					let height = size.height as i16;

					if width <= 0 || height <= 0 || x < 0 || y < 0 {
						continue;
					}
					merged_x = merged_x.min(x);
					merged_y = merged_y.min(y);
					merged_x_end = merged_x_end.max(x + width);
					merged_y_end = merged_y_end.max(y + height);
				}

				let merged_width = merged_x_end - merged_x;
				let merged_height = merged_y_end - merged_y;
				let x = merged_x.max(0);
				let y = merged_y.max(0);
				let width = (x + merged_width).min(DISPLAY_WIDTH as i16) - x;
				let height = (y + merged_height).min(DISPLAY_HEIGHT as i16) - y;

				if width <= 0 || height <= 0 {
					return;
				}

				// Create a temporary buffer for the region we're updating
				let region_size = (width as usize) * (height as usize);
				log::debug!(
					"Region size: {} pixels ({}x{})",
					region_size,
					width,
					height
				);

				// Allocate a temporary buffer for the region
				let mut region_buffer = vec![0u16; region_size];
				// Copy and byte-swap only the pixels in the region
				let copy_start = unsafe { esp_idf_sys::esp_timer_get_time() };

				for row in 0..height as usize {
					for col in 0..width as usize {
						let src_idx = (y as usize + row) * DISPLAY_WIDTH
							+ (x as usize + col);
						let dst_idx = row * width as usize + col;

						if src_idx < framebuffer.len()
							&& dst_idx < region_buffer.len()
						{
							let rgb565 = framebuffer[src_idx].0;
							region_buffer[dst_idx] = ((rgb565 & 0xff) << 8)
								| ((rgb565 & 0xff00) >> 8);
						}
					}
				}

				let copy_time =
					unsafe { esp_idf_sys::esp_timer_get_time() } - copy_start;

				let spi_start = unsafe { esp_idf_sys::esp_timer_get_time() };
				crate::drivers::lcd::TFT::draw_transaction(|| {
					log::debug!(
						"Drawing: x={}, y={}, w={}, h={}, pixels={}",
						x,
						y,
						width,
						height,
						region_size
					);

					// Draw the region buffer directly
					lcd_guard.draw_rgb_bitmap(
						x,
						y,
						&region_buffer,
						width,
						height,
					);
				});
				let spi_time =
					unsafe { esp_idf_sys::esp_timer_get_time() } - spi_start;

				log::debug!("Copy: {}µs, SPI: {}µs", copy_time, spi_time);
				log::debug!(
					"Frame time: {}µs",
					unsafe { esp_idf_sys::esp_timer_get_time() } - start_time
				);
			});
		}
	}
}
