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
		let mut buffer = vec![Rgb565Pixel(0); buffer_size];
		log::info!("Buffer allocated successfully");

		let mut last_position = slint::LogicalPosition::default();
		let mut touch_down = false;

		loop {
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

			// Draw the scene if something needs to be drawn
			log::debug!("Checking if redraw is needed");
			self.window.draw_if_needed(|renderer| {
				log::debug!("Redraw needed, starting rendering");

				// Get the actual display dimensions
				let width = self.lcd.get_width() as usize;
				let height = self.lcd.get_height() as usize;
				log::debug!("Rendering with dimensions: {}x{}", width, height);

				// Render the scene to the buffer
				log::debug!("Calling renderer.render()");
				let _regions = renderer.render(&mut buffer, width);
				log::debug!("Rendering completed successfully");

				// Convert the buffer to RGB565 format for the LCD
				log::debug!("Converting buffer to RGB565 format");
				let buffer_u16: Vec<u16> = buffer
					.iter()
					.map(|pixel| {
						// Convert to big endian for the display
						let pixel = pixel.0;
						((pixel & 0xff) << 8) | ((pixel & 0xff00) >> 8)
					})
					.collect();
				log::debug!("Buffer conversion completed");

				// Draw the buffer to the LCD
				log::debug!("Drawing buffer to LCD");
				self.lcd.draw_rgb_bitmap(
					0,
					0,
					&buffer_u16,
					width as i16,
					chunk_height as i16, // Only draw the chunk_height rows
				);
				log::debug!("Drawing completed");
			});

			// Yield to the scheduler
			std::thread::sleep(Duration::from_millis(10));
		}
	}

	fn duration_since_start(&self) -> Duration {
		self.start_time.elapsed()
	}
}
