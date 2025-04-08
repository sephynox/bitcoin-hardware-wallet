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

			// Only draw the test pattern once at startup
			static PATTERN_DRAWN: std::sync::atomic::AtomicBool =
				std::sync::atomic::AtomicBool::new(false);

			// Check if we need to draw the pattern
			if !PATTERN_DRAWN.load(std::sync::atomic::Ordering::Relaxed) {
				log::debug!("Drawing test pattern for the first time");

				// Get the actual display dimensions
				let width = self.lcd.get_width() as usize;
				let height = self.lcd.get_height() as usize;
				log::debug!("Display dimensions: {}x{}", width, height);

				// Draw the test pattern directly to the LCD
				use crate::drivers::lcd::TFT;
				TFT::draw_transaction(|| {
					// Clear the screen first
					self.lcd.fill_screen(0x0000); // Black

					// Draw a simple test pattern
					self.lcd.fill_rect(0, 0, width as i16, 100, 0xF800); // Red
					self.lcd.fill_rect(0, 100, width as i16, 100, 0x07E0); // Green
					self.lcd.fill_rect(0, 200, width as i16, 100, 0x001F); // Blue
					self.lcd.fill_rect(0, 300, width as i16, 100, 0xFFFF); // White

					// Draw some text
					self.lcd.set_text_color(0xFFFF); // White
					self.lcd.set_text_size(3);
					self.lcd.set_cursor(20, 40);
					self.lcd.print_text("TEST PATTERN");

					self.lcd.set_text_color(0x0000); // Black
					self.lcd.set_text_size(2);
					self.lcd.set_cursor(20, 140);
					self.lcd.print_text("GREEN SECTION");

					self.lcd.set_text_color(0xFFFF); // White
					self.lcd.set_cursor(20, 240);
					self.lcd.print_text("BLUE SECTION");

					self.lcd.set_text_color(0x0000); // Black
					self.lcd.set_cursor(20, 340);
					self.lcd.print_text("WHITE SECTION");
				});

				log::debug!("Test pattern drawn successfully");

				// Mark the pattern as drawn
				PATTERN_DRAWN.store(true, std::sync::atomic::Ordering::Relaxed);
			} else {
				// Pattern already drawn, just check for touch events
				if touch_down {
					log::debug!(
						"Touch detected at ({}, {})",
						last_position.x,
						last_position.y
					);
				}
			}

			// Yield to the scheduler
			std::thread::sleep(Duration::from_millis(10));
		}
	}

	fn duration_since_start(&self) -> Duration {
		self.start_time.elapsed()
	}
}
