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

/// Touch debounce time in milliseconds
const TOUCH_DEBOUNCE_MS: u64 = 10;

/// Display refresh rate settings
const DISPLAY_FPS_TARGET: u64 = 10; // Target frames per second
/// Time per frame in milliseconds
const FRAME_TIME_MS: u64 = 1000 / DISPLAY_FPS_TARGET;

/// Atomic flag to signal the event loop to quit
///
/// Note: This is done because `MinimalSoftwareWindow` is not Send/Sync
static SHOULD_QUIT: AtomicBool = AtomicBool::new(false);

/// Types of touch events
#[derive(Debug, Clone, Copy, PartialEq)]
enum TouchEventType {
	Press,
	Move,
	Release,
}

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
		log::debug!("Starting Slint event loop...");

		// Track touch state
		let mut last_position = slint::LogicalPosition::default();
		let mut touch_down = false;

		// Allocate PSRAM buffer for framebuffer and drawing buffer
		log::info!("Allocating PSRAM buffers");

		// Create the PSRAM buffer for the Slint framebuffer
		let mut psram_frame_buffer = PsramBuffer::new(DISPLAY_PIXEL_COUNT)
			.ok_or_else(|| {
				PlatformError::Other(
					"PSRAM allocation for framebuffer failed".into(),
				)
			})?;

		// Create the PSRAM buffer for the drawing buffer
		let mut psram_draw_buffer = PsramBuffer::new(DISPLAY_PIXEL_COUNT)
			.ok_or_else(|| {
				PlatformError::Other(
					"PSRAM allocation for drawing buffer failed".into(),
				)
			})?;

		// Create the PSRAM buffer for the region buffer
		let mut psram_region_buffer = PsramBuffer::new(DISPLAY_PIXEL_COUNT)
			.ok_or_else(|| {
				PlatformError::Other(
					"PSRAM allocation for region buffer failed".into(),
				)
			})?;

		// Get framebuffer slice with proper type
		let frame_buffer: &mut [Rgb565Pixel] =
			psram_frame_buffer.as_slice_mut();
		// Get drawing buffer with u16 type for LCD
		let drawing_buffer_slice: &mut [u16] = psram_draw_buffer.as_slice_mut();
		// Get region buffer with u16 type for LCD
		let region_buffer: &mut [u16] = psram_region_buffer.as_slice_mut();

		// Initialize framebuffer to black
		for i in 0..DISPLAY_PIXEL_COUNT {
			frame_buffer[i] = Rgb565Pixel(0);
			drawing_buffer_slice[i] = 0; // Also initialize drawing buffer
		}

		let lcd_guard = LCD.lock().unwrap();
		let touch_guard = TOUCH.lock().unwrap();
		// Track time since last frame
		let mut time_since_last_frame: u64 = 0;
		// Track time since last touch event
		let mut last_touch_time: u64 = 0;

		// Clear the screen to black
		lcd_guard.fill_screen(0x0000);

		// Main event loop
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

			// Handle touch events with debouncing. Debouncing should reduce
			// unnecessary redraws, lowering the frequency of full-screen draws.
			let current_time =
				(unsafe { esp_idf_sys::esp_timer_get_time() } / 1000) as u64;
			if current_time - last_touch_time >= TOUCH_DEBOUNCE_MS {
				if touch_guard.touched(&mut x, &mut y) {
					// Convert touch coordinates to Slint position
					let position = slint::PhysicalPosition::new(x as _, y as _)
						.to_logical(self.window.scale_factor());

					// Get current time for debouncing
					let current_time = unsafe { millis() as u64 };

					if !touch_down {
						// Initial press - always process
						dispatch_touch_event(
							&self.window,
							TouchEventType::Press,
							position,
						);

						touch_down = true;
						last_position = position;
					} else if current_time - last_touch_time
						>= TOUCH_DEBOUNCE_MS
					{
						// Move event - debounced
						dispatch_touch_event(
							&self.window,
							TouchEventType::Move,
							position,
						);

						last_position = position;
					}
				} else if touch_down {
					// Release event - always process
					dispatch_touch_event(
						&self.window,
						TouchEventType::Release,
						last_position,
					);

					touch_down = false;
				}

				last_touch_time = current_time;
			}

			time_since_last_frame += 1;
			if time_since_last_frame < FRAME_TIME_MS {
				unsafe {
					esp_idf_sys::vTaskDelay(1);
				}
				continue;
			}

			time_since_last_frame = 0;

			self.window.draw_if_needed(|renderer| {
				let regions = renderer.render(frame_buffer, DISPLAY_WIDTH);
				let region_count = regions.iter().count();

				if region_count == 0 {
					return;
				}

				// Merge regions
				let (merged_x, merged_y, merged_x_end, merged_y_end) = regions
					.iter()
					.filter_map(|(pos, size)| {
						let x = pos.x as i16;
						let y = pos.y as i16;
						let width = size.width as i16;
						let height = size.height as i16;
						if width <= 0 || height <= 0 || x < 0 || y < 0 {
							None
						} else {
							Some((x, y, x + width, y + height))
						}
					})
					.fold(
						(i16::MAX, i16::MAX, i16::MIN, i16::MIN),
						|(min_x, min_y, max_x_end, max_y_end),
						 (x, y, x_end, y_end)| {
							(
								min_x.min(x),
								min_y.min(y),
								max_x_end.max(x_end),
								max_y_end.max(y_end),
							)
						},
					);

				let merged_width = merged_x_end - merged_x;
				let merged_height = merged_y_end - merged_y;
				let x = merged_x.max(0);
				let y = merged_y.max(0);
				let width = (x + merged_width).min(DISPLAY_WIDTH as i16) - x;
				let height = (y + merged_height).min(DISPLAY_HEIGHT as i16) - y;

				if width <= 0 || height <= 0 {
					return;
				}

				let region_size = (width as usize) * (height as usize);
				// Threshold for "large" regions
				let is_large_region = region_size > 100000;
				unsafe {
					if is_large_region {
						for (src, dst) in frame_buffer
							.iter()
							.zip(drawing_buffer_slice.iter_mut())
						{
							let rgb565 = src.0;
							*dst = ((rgb565 & 0xff) << 8)
								| ((rgb565 & 0xff00) >> 8);
						}
					} else {
						// For smaller regions, use a region buffer
						let framebuffer_ptr =
							frame_buffer.as_ptr() as *const u16;
						let region_buffer_ptr = region_buffer.as_mut_ptr();

						// Bulk copy
						for row in 0..height as usize {
							let src_row_start =
								(y as usize + row) * DISPLAY_WIDTH + x as usize;
							let dst_row_start = row * width as usize;

							std::ptr::copy_nonoverlapping(
								framebuffer_ptr.add(src_row_start),
								region_buffer_ptr.add(dst_row_start),
								width as usize,
							);
						}

						// Swap bytes using the optimized function
						swap_bytes_region(&mut region_buffer[..region_size]);
					}
				}

				crate::drivers::lcd::TFT::draw_transaction(|| {
					if is_large_region {
						lcd_guard.draw_rgb_bitmap(
							0,
							0,
							drawing_buffer_slice,
							DISPLAY_WIDTH as i16,
							DISPLAY_HEIGHT as i16,
						);
					} else {
						lcd_guard.draw_rgb_bitmap(
							x,
							y,
							&region_buffer[..region_size],
							width,
							height,
						);
					}
				});
			});

			unsafe {
				esp_idf_sys::vTaskDelay(1);
			}
		}
	}
}

/// Helper function to swap bytes in a buffer (unrolled for performance)
///
/// We use a 8-byte unrolled loop to improve performance processing 8 pixels
/// at a time to reduce memory access and improve cache performance.
#[inline(always)]
unsafe fn swap_bytes_region(buffer: &mut [u16]) {
	let buffer_ptr = buffer.as_mut_ptr();
	let buffer_size = buffer.len();

	let mut i = 0;
	while i + 8 <= buffer_size {
		let p0 = *buffer_ptr.add(i);
		let p1 = *buffer_ptr.add(i + 1);
		let p2 = *buffer_ptr.add(i + 2);
		let p3 = *buffer_ptr.add(i + 3);
		let p4 = *buffer_ptr.add(i + 4);
		let p5 = *buffer_ptr.add(i + 5);
		let p6 = *buffer_ptr.add(i + 6);
		let p7 = *buffer_ptr.add(i + 7);
		*buffer_ptr.add(i) = ((p0 & 0xff) << 8) | ((p0 & 0xff00) >> 8);
		*buffer_ptr.add(i + 1) = ((p1 & 0xff) << 8) | ((p1 & 0xff00) >> 8);
		*buffer_ptr.add(i + 2) = ((p2 & 0xff) << 8) | ((p2 & 0xff00) >> 8);
		*buffer_ptr.add(i + 3) = ((p3 & 0xff) << 8) | ((p3 & 0xff00) >> 8);
		*buffer_ptr.add(i + 4) = ((p4 & 0xff) << 8) | ((p4 & 0xff00) >> 8);
		*buffer_ptr.add(i + 5) = ((p5 & 0xff) << 8) | ((p5 & 0xff00) >> 8);
		*buffer_ptr.add(i + 6) = ((p6 & 0xff) << 8) | ((p6 & 0xff00) >> 8);
		*buffer_ptr.add(i + 7) = ((p7 & 0xff) << 8) | ((p7 & 0xff00) >> 8);
		i += 8;
	}

	while i < buffer_size {
		let pixel = *buffer_ptr.add(i);
		*buffer_ptr.add(i) = ((pixel & 0xff) << 8) | ((pixel & 0xff00) >> 8);
		i += 1;
	}
}

/// Helper function to dispatch touch events
#[inline(always)]
fn dispatch_touch_event(
	window: &Rc<MinimalSoftwareWindow>,
	event_type: TouchEventType,
	position: slint::LogicalPosition,
) {
	match event_type {
		TouchEventType::Press => {
			window.dispatch_event(WindowEvent::PointerPressed {
				position,
				button: slint::platform::PointerEventButton::Left,
			});
		}
		TouchEventType::Move => {
			window.dispatch_event(WindowEvent::PointerMoved { position });
		}
		TouchEventType::Release => {
			window.dispatch_event(WindowEvent::PointerReleased {
				position,
				button: slint::platform::PointerEventButton::Left,
			});
			window.dispatch_event(WindowEvent::PointerExited);
		}
	}
}
