use std::str;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use log::{debug, error, info};
use slint::{ComponentHandle, SharedString, Timer};

use crate::constants;
use crate::core::btc::verify;
use crate::core::btc::wallet::BitcoinWallet;
use crate::drivers::sd_card::SDCard;
use crate::ui::{AppState, SlintMainApp};

/// Main application window manager
pub struct MainAppWindow {
    ui: Arc<SlintMainApp>,
    wallet: Arc<Mutex<Option<BitcoinWallet>>>,
}

impl MainAppWindow {
    /// Create a new main application window
    pub fn new() -> Result<Self, slint::PlatformError> {
        let ui = Arc::new(SlintMainApp::new().unwrap());

        // Initialize the window
        Ok(Self {
            ui,
            wallet: Arc::new(Mutex::new(None)),
        })
    }

    /// Initialize the window and set up event handlers
    pub fn init(&self) {
        // Set up PIN verification handler
        let wallet_ref = Arc::clone(&self.wallet);
        let ui_weak = self.ui.as_weak();

        self.ui.on_pin_entered(move |pin| {
            debug!("PIN entered, verifying...");
            let ui = ui_weak.unwrap();

            // Show loading screen while verifying PIN
            ui.invoke_show_loading(
                "Verifying PIN".into(),
                "Please wait...".into(),
            );

            // Clone the PIN and wallet reference for the timer callback
            let pin_clone = pin.clone();
            let wallet_ref_clone = Arc::clone(&wallet_ref);
            let ui_weak_clone = ui.as_weak();

            // Use a timer to allow the loading screen to render
            Timer::single_shot(Duration::from_millis(100), move || {
                let ui = ui_weak_clone.unwrap();

                // Load the encrypted seed from file
                if !SDCard::file_exists(constants::ENCRYPTED_SEED_FILE) {
                    error!("Encrypted seed file not found");
                    ui.invoke_hide_loading();
                    ui.invoke_show_error(
                        "Wallet not found. Please set up a wallet first.".into(),
                    );
                    return;
                }

                // Open the file
                if !SDCard::open_file(constants::ENCRYPTED_SEED_FILE) {
                    error!("Failed to open encrypted seed file");
                    ui.invoke_hide_loading();
                    ui.invoke_show_error(
                        "Failed to open wallet file. Please try again.".into(),
                    );
                    return;
                }

                // Get the file size
                let file_size = SDCard::get_file_size() as usize;
                let mut buffer = vec![0u8; file_size];

                // Read the file contents
                if !SDCard::read_bytes(&mut buffer) {
                    error!("Failed to read encrypted seed file");
                    SDCard::close_file();
                    ui.invoke_hide_loading();
                    ui.invoke_show_error(
                        "Failed to read wallet file. Please try again.".into(),
                    );
                    return;
                }

                // Close the file
                SDCard::close_file();

                // Convert to string
                let encrypted_seed = match str::from_utf8(&buffer) {
                    Ok(content) => content.trim(),
                    Err(e) => {
                        error!("Failed to convert file content to string: {}", e);
                        ui.invoke_hide_loading();
                        ui.invoke_show_error(
                            "Wallet file is corrupted. Please set up a new wallet."
                                .into(),
                        );
                        return;
                    }
                };

                // Verify the PIN by attempting to decrypt the seed
                match verify::verify_pin(encrypted_seed, &pin_clone) {
                    Ok(mnemonic) => {
                        info!("PIN verified successfully");

                        // Create a wallet from the mnemonic
                        let wallet_instance =
                            BitcoinWallet::from(mnemonic.as_str());

                        // Store the wallet
                        *wallet_ref_clone.lock().unwrap() = Some(wallet_instance);

                        // Hide loading screen and show main screen
                        ui.invoke_hide_loading();
                        ui.set_current_state(AppState::Main);

                        // Get a Bitcoin address
                        if let Some(wallet_instance) =
                            &mut *wallet_ref_clone.lock().unwrap()
                        {
                            match wallet_instance.get_new_address() {
                                Ok(address) => {
                                    ui.set_bitcoin_address(SharedString::from(
                                        address.to_string(),
                                    ));
                                }
                                Err(e) => {
                                    error!("Failed to get Bitcoin address: {}", e);
                                    ui.set_bitcoin_address(SharedString::from(
                                        "Error loading address",
                                    ));
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to verify PIN: {}", e);
                        ui.invoke_hide_loading();
                        // Reset the PIN and show error
                        ui.invoke_show_error(
                            "Invalid PIN. Please try again.".into(),
                        );
                    }
                }
            });
        });

        // Set up main screen button handlers
        let ui_weak = self.ui.as_weak();
        self.ui.on_settings_clicked(move || {
            debug!("Settings button clicked");
            let _ui = ui_weak.unwrap();
            // TODO: Implement settings screen
        });

        let ui_weak = self.ui.as_weak();
        self.ui.on_send_clicked(move || {
            debug!("Send button clicked");
            let _ui = ui_weak.unwrap();
            // TODO: Implement send screen
        });

        let ui_weak = self.ui.as_weak();
        self.ui.on_receive_clicked(move || {
            debug!("Receive button clicked");
            let _ui = ui_weak.unwrap();
            // TODO: Implement receive screen
        });

        let ui_weak = self.ui.as_weak();
        self.ui.on_history_clicked(move || {
            debug!("History button clicked");
            let _ui = ui_weak.unwrap();
            // TODO: Implement history screen
        });
    }

    /// Run the main application window
    pub fn run(self) {
        self.ui.run().unwrap();
    }
}
