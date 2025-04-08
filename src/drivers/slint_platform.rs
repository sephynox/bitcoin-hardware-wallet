use core::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::platform::WindowEvent;

use crate::drivers::lcd::TFT;

pub struct EspBackend {
	window: RefCell<
		Option<Rc<slint::platform::software_renderer::MinimalSoftwareWindow>>,
	>,
	start_time: Instant,
}

impl Default for EspBackend {
	fn default() -> Self {
		Self {
			window: RefCell::new(None),
			start_time: Instant::now(),
		}
	}
}

impl slint::platform::Platform for EspBackend {
	fn create_window_adapter(
		&self,
	) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
		let window = slint::platform::software_renderer::MinimalSoftwareWindow::new(
            slint::platform::software_renderer::RepaintBufferType::ReusedBuffer,
        );
		self.window.replace(Some(window.clone()));
		Ok(window)
	}

	fn duration_since_start(&self) -> Duration {
		self.start_time.elapsed()
	}

	fn run_event_loop(&self) -> Result<(), slint::PlatformError> {
		// Skip hardware initialization since we're using TFT directly
		let lcd = TFT::new();

		// Get the display dimensions
		let width = lcd.get_width() as u32;
		let height = lcd.get_height() as u32;
		let size = slint::PhysicalSize::new(width, height);

		self.window.borrow().as_ref().unwrap().set_size(size);

		let mut buffer_provider = DrawBuffer {
			lcd,
			buffer: &mut [slint::platform::software_renderer::Rgb565Pixel(0);
				320],
		};

		loop {
			slint::platform::update_timers_and_animations();

			if let Some(window) = self.window.borrow().clone() {
				// Simplified touch handling - just simulate a touch event

				// Simulate a touch at the center of the screen every 2 seconds
				let now = Instant::now();
				static mut LAST_TOUCH: Option<Instant> = None;

				let should_touch = unsafe {
					if let Some(last) = LAST_TOUCH {
						if now.duration_since(last).as_secs() >= 2 {
							LAST_TOUCH = Some(now);
							true
						} else {
							false
						}
					} else {
						LAST_TOUCH = Some(now);
						true
					}
				};

				if should_touch {
					// Simulate a touch at the center of the screen
					let position = slint::PhysicalPosition::new(
						size.width as i32 / 2,
						size.height as i32 / 2,
					)
					.to_logical(window.scale_factor());

					let button = slint::platform::PointerEventButton::Left;

					// Press and release
					window.dispatch_event(WindowEvent::PointerPressed {
						position,
						button,
					});
					window.dispatch_event(WindowEvent::PointerReleased {
						position,
						button,
					});
				}

				window.draw_if_needed(|renderer| {
					renderer.render_by_line(&mut buffer_provider);
				});
				if window.has_active_animations() {
					continue;
				}
			}
		}
	}

	fn debug_log(&self, arguments: core::fmt::Arguments) {
		log::debug!("{}", arguments);
	}
}

struct DrawBuffer<'a> {
	lcd: TFT,
	buffer: &'a mut [slint::platform::software_renderer::Rgb565Pixel],
}

impl slint::platform::software_renderer::LineBufferProvider
	for &mut DrawBuffer<'_>
{
	type TargetPixel = slint::platform::software_renderer::Rgb565Pixel;

	fn process_line(
		&mut self,
		line: usize,
		range: core::ops::Range<usize>,
		render_fn: impl FnOnce(
			&mut [slint::platform::software_renderer::Rgb565Pixel],
		),
	) {
		let buffer = &mut self.buffer[range.clone()];

		render_fn(buffer);

		// Draw the buffer to the LCD
		let buffer_u16: Vec<u16> = buffer.iter().map(|p| p.0).collect();
		self.lcd.draw_rgb_bitmap(
			range.start as i16,
			line as i16,
			&buffer_u16,
			(range.end - range.start) as i16,
			1,
		);
	}
}
