use std::sync::Mutex;

use lazy_static::lazy_static;
use slint::ComponentHandle;

use super::TestApp;
use crate::ui::slint_backend::ESP32Backend;

lazy_static! {
	static ref SLINT_UI: Mutex<Option<slint::Weak<TestApp>>> = Mutex::new(None);
}

/// Our App struct that holds the UI, following the working example pattern
pub struct SlintApp {
	ui: TestApp,
}

impl SlintApp {
	/// Create a new App struct that holds the UI and platform.
	pub fn new() -> Result<Self, slint::PlatformError> {
		// Create the platform directly
		log::debug!("Setting global Slint platform");
		// Manually handle the error instead of using ? to avoid type conversion issues
		if let Err(e) =
			slint::platform::set_platform(Box::new(ESP32Backend::new()))
		{
			return Err(slint::PlatformError::Other(format!(
				"Failed to set platform: {}",
				e
			)));
		}

		// Create the UI instance
		log::debug!("Creating TestApp UI instance");
		let ui = TestApp::new()?;

		// Store a weak reference to the UI
		let ui_ref = ui.as_weak();
		if let Ok(mut slint_ui) = SLINT_UI.lock() {
			log::debug!("Storing weak reference to Slint UI");
			*slint_ui = Some(ui_ref);
			log::info!("✅ TestApp reference successfully stored in SLINT_UI");
		}

		Ok(Self { ui })
	}

	/// Run the app
	pub fn run(&self) -> Result<(), slint::PlatformError> {
		// Run the UI (blocking call)
		log::info!("Running TestApp UI");
		self.ui.run()
	}
}
