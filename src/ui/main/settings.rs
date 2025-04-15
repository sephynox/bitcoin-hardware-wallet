use alloc::rc::Rc;

use log::{debug, error, info};
use slint::ComponentHandle;

use crate::ui::{AppState, SlintMainApp};
use crate::utils::helpers;

/// Settings manager for handling settings screen functionality
pub struct SettingsManager {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintMainApp>,
}

impl SettingsManager {
	/// Create a new settings manager
	pub fn new(ui: Rc<SlintMainApp>) -> Self {
		Self { ui }
	}

	/// Initialize settings screen handlers
	pub fn init(&self) {
		self.setup_back_button();
		self.setup_reset_device();
		self.setup_confirmation_handler();
	}

	/// Set up the back button handler
	fn setup_back_button(&self) {
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_back_clicked(move || {
				debug!("Settings back button clicked");
				let ui = ui_weak.unwrap();

				// Switch back to the main screen
				ui.set_current_state(AppState::Home);
			});
	}

	/// Set up the reset device button handler
	fn setup_reset_device(&self) {
		let ui_weak = self
			.ui
			.as_weak();
		self.ui.on_reset_device_clicked(move || {
            debug!("Reset device button clicked");
            let ui = ui_weak.unwrap();

            // Show confirmation dialog
            ui.invoke_show_confirmation(
                "Reset Device".into(),
                "This will delete all wallet data and reset the device to factory settings. This action cannot be undone.".into(),
                "Cancel".into(),
                "Reset Device".into(),
                false, // Not dangerous
                true,  // Is dangerous
            );
        });
	}

	/// Set up the confirmation dialog handler
	fn setup_confirmation_handler(&self) {
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_confirm_clicked(move || {
				debug!("Reset device confirmed");
				let ui = ui_weak.unwrap();

				// Reset the device
				if let Err(e) = helpers::reset_device() {
					error!("Failed to reset device: {}", e);
					ui.invoke_show_error("Failed to reset device".into());
				} else {
					info!("Device reset successfully. Rebooting...");
					// Restart the device
					crate::reboot_device();
				}
			});
	}
}

/// Initialize settings screen handlers (compatibility function)
pub fn init_settings(_ui: &SlintMainApp) {
	// This function is kept for backward compatibility
	// It's not used in the current implementation
	// The SettingsManager is created directly in main.rs
	debug!("init_settings called - this is deprecated");
}
