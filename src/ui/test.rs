use std::sync::Mutex;

use lazy_static::lazy_static;
use slint::ComponentHandle;

use crate::ui::TestApp;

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
		// Create the UI instance
		log::debug!("Creating TestApp UI instance");
		let ui = TestApp::new()?;

		// Store a weak reference to the UI with better error handling
		let ui_ref = ui.as_weak();
		if let Ok(mut slint_ui) = SLINT_UI.lock() {
			log::debug!("Storing weak reference to Slint UI");
			*slint_ui = Some(ui_ref);
			log::info!("✅ TestApp reference successfully stored in SLINT_UI");
		} else {
			log::error!("Failed to lock SLINT_UI mutex");
			// Continue without storing the reference
			// This is better than crashing with unwrap()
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
