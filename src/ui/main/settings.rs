use log::{debug, info, error};
use slint::ComponentHandle;

use crate::utils::helpers;
use crate::ui::AppState;

/// Initialize settings screen handlers
pub fn init_settings(ui: &crate::ui::SlintMainApp) {
    // Handle back button click
    let ui_weak = ui.as_weak();
    ui.on_back_clicked(move || {
        debug!("Settings back button clicked");
        let ui = ui_weak.unwrap();
        
        // Switch back to the main screen
        ui.set_current_state(AppState::Home); // Home state
    });
    
    // Handle reset device button click
    let ui_weak = ui.as_weak();
    ui.on_reset_device_clicked(move || {
        debug!("Reset device button clicked");
        let ui = ui_weak.unwrap();
        
        // Show confirmation dialog
        ui.invoke_show_confirmation(
            "Reset Device".into(),
            "This will delete all wallet data and reset the device to factory settings. This action cannot be undone.".into(),
            "Cancel".into(),
            "Reset Device".into(),
            false.into(), // Not dangerous
            true.into(),  // Is dangerous
        );
    });
    
    // Handle confirmation button click
    let ui_weak = ui.as_weak();
    ui.on_confirm_clicked(move || {
        debug!("Reset device confirmed");
        let ui = ui_weak.unwrap();
        
        // Reset the device
        if let Err(e) = helpers::reset_device() {
            error!("Failed to reset device: {}", e);
            ui.invoke_show_error("Failed to reset device".into());
        } else {
            info!("Device reset successfully");
            // Restart
            crate::reboot_device();
        }
    });
}
