use std::rc::Rc;
use std::time::Duration;

use slint::platform::software_renderer::{MinimalSoftwareWindow, Rgb565Pixel};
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
const DISPLAY_FPS_TARGET: u32 = 18; // Target frames per second
const FRAME_TIME_MS: u32 = 1000 / DISPLAY_FPS_TARGET; // Time per frame in milliseconds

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

		// For frame timing - single variable for both animations and drawing
		let mut last_frame_time = unsafe { millis() };

		// Main event loop - infinite loop matching the ESP32 example
		loop {
			// Process touch events every loop iteration
			let mut x = 0;
			let mut y = 0;

			// OPTIMIZATION: Add frame throttling using configured FPS target
			let current_time = unsafe { millis() };
			let time_since_last_frame =
				current_time.wrapping_sub(last_frame_time);

			if time_since_last_frame >= FRAME_TIME_MS {
				// Update Slint animations at the target frame rate
				slint::platform::update_timers_and_animations();
			}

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

			// Throttle drawing to the target FPS
			if time_since_last_frame >= FRAME_TIME_MS {
				// Draw the scene if needed with MAXIMUM speed
				self.window.draw_if_needed(|renderer| {
					// Render the scene directly to framebuffer
					let regions = renderer.render(framebuffer, DISPLAY_WIDTH);

					// If there's any content to draw (regions > 0), proceed with full-screen drawing
					if regions.iter().count() > 0 {
						for i in (0..DISPLAY_PIXEL_COUNT).step_by(4) {
							// Handle remaining pixels at the end (in case PIXEL_COUNT isn't divisible by 4)
							let end = (i + 4).min(DISPLAY_PIXEL_COUNT);

							// Process each pixel in this block
							for j in i..end {
								let rgb565 = framebuffer[j].0;
								drawing_buffer_slice[j] =
									((rgb565 & 0xff) << 8)
										| ((rgb565 & 0xff00) >> 8);
							}
						}

						// Protect display drawing with transaction
						crate::drivers::lcd::TFT::draw_transaction(|| {
							// Draw the ENTIRE screen at once with a single operation
							lcd_guard.draw_rgb_bitmap(
								0,
								0,
								&drawing_buffer_slice,
								DISPLAY_WIDTH as i16,
								DISPLAY_HEIGHT as i16,
							);
						});
					}
				});

				// Update last frame time
				last_frame_time = current_time;
			}
		}
	}
}
