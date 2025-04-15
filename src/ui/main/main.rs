use alloc::sync::Arc;
use alloc::time::Duration;
use core::str;

use log::{debug, error, info};
use slint::{ComponentHandle, Image, SharedString, Timer};

use crate::constants;
use crate::core::btc::wallet::BitcoinWallet;
use crate::core::Wallet;
use crate::drivers::sd_card::SDCard;
use crate::ui::main::settings::SettingsManager;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::qr::{generate_bitcoin_logo_qr_code, QrCodeError};

/// Main application window manager
pub struct MainAppWindow {
	ui: Arc<SlintMainApp>,
	wallet: Arc<Mutex<Option<BitcoinWallet>>>,
}

impl MainAppWindow {
	/// Generate a QR code image from a Bitcoin address using BIP-21 format
	fn generate_qr_code(address: &str) -> Result<Image, QrCodeError> {
		let size: usize = 350;
		// Generate the QR code buffer using BIP-21 format
		let buffer = generate_bitcoin_logo_qr_code(address, Some(size))?;

		// Convert to Slint image
		Ok(slint_buffer_to_image(&buffer, size))
	}

	/// Create a new main application window
	pub fn new() -> Result<Self, slint::PlatformError> {
		// We're using Arc here because we need to share the UI across multiple callbacks
		// even though SlintMainApp is not Send+Sync. This is safe because we're only
		// accessing it from the main thread.
		#[allow(clippy::arc_with_non_send_sync)]
		let ui = Arc::new(SlintMainApp::new().unwrap());

		// Initialize the window
		Ok(Self {
			ui,
			wallet: Arc::new(Mutex::new(None)),
		})
	}

	/// Initialize the window and set up event handlers
	pub fn init(&self) {
		// Initialize settings manager
		let settings_manager = SettingsManager::new(Arc::clone(&self.ui));
		settings_manager.init();

		// Set up PIN verification handler
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = self.ui.as_weak();

		self.ui.on_pin_entered(move |pin| {
            debug!("PIN entered, verifying...");
            let ui = ui_weak.unwrap();

            // Show initial loading screen
            ui.invoke_show_loading(
                "Verifying PIN".into(),
                "Initializing verification...".into(),
            );

            // Clone the PIN and wallet reference for the timer callbacks
            let pin_clone = pin.clone();
            let wallet_ref_clone = Arc::clone(&wallet_ref);
            let ui_weak_clone = ui.as_weak();

            // STEP 1: Check and load wallet file
            Timer::single_shot(Duration::from_millis(100), move || {
                let ui = ui_weak_clone.unwrap();

                // Update loading message
                ui.invoke_show_loading(
                    "Verifying PIN".into(),
                    "Loading wallet file...".into(),
                );

                // Check if wallet file exists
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

                // Get the file size and prepare buffer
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

                // Clone for next step
                let encrypted_seed_clone = encrypted_seed.to_string();
                let pin_clone2 = pin_clone.clone();
                let wallet_ref_clone2 = Arc::clone(&wallet_ref_clone);
                let ui_weak_clone2 = ui.as_weak();

                // STEP 2: Verify PIN and decrypt wallet
                Timer::single_shot(Duration::from_millis(100), move || {
                    let ui = ui_weak_clone2.unwrap();

                    // Update loading message
                    ui.invoke_show_loading(
                        "Verifying PIN".into(),
                        "Decrypting wallet...".into(),
                    );

                    // Verify the PIN by attempting to decrypt the seed and create the wallet
                    match <BitcoinWallet as Wallet>::from_encrypted_seed(&encrypted_seed_clone, &pin_clone2) {
                        Ok(wallet_instance) => {
                            info!("PIN verified successfully and wallet created");

                            // Clone for next step
                            let wallet_ref_clone3 = Arc::clone(&wallet_ref_clone2);
                            let ui_weak_clone3 = ui.as_weak();

                            // STEP 3: Store wallet and get address
                            Timer::single_shot(Duration::from_millis(100), move || {
                                let ui = ui_weak_clone3.unwrap();

                                // Update loading message
                                ui.invoke_show_loading(
                                    "Wallet Access".into(),
                                    "Getting Bitcoin address...".into(),
                                );

                                // Store the wallet
                                *wallet_ref_clone3.lock().unwrap() = Some(wallet_instance);

                                // Get a Bitcoin address
                                if let Some(wallet_instance) = &mut *wallet_ref_clone3.lock().unwrap() {
                                    match wallet_instance.get_new_address() {
                                        Ok(address) => {
                                            // Set the Bitcoin address
                                            let address_str = address.to_string();
                                            ui.set_bitcoin_address(SharedString::from(
                                                address_str.clone(),
                                            ));

                                            // Generate QR code for the address
                                            if let Ok(qr_image) = MainAppWindow::generate_qr_code(&address_str) {
                                                ui.set_qr_code_image(qr_image);
                                            }
                                        }
                                        Err(e) => {
                                            error!("Failed to get Bitcoin address: {}", e);
                                            ui.set_bitcoin_address(SharedString::from(
                                                "Error loading address",
                                            ));
                                        }
                                    }
                                }

                                // Finally, hide loading screen and show main screen
                                ui.invoke_hide_loading();
                                // Set to Home state
                                ui.set_current_state(AppState::Home); // Home state
                            });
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
        });

		// Set up main screen button handlers
		let ui_weak = self.ui.as_weak();
		self.ui.on_settings_clicked(move || {
			debug!("Settings button clicked");
			let ui = ui_weak.unwrap();

			// Switch to settings screen
			ui.set_current_state(AppState::Settings);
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
		self.ui.on_next_receive_address(move || {
			debug!("Flashlight button clicked");
			let _ui = ui_weak.unwrap();
			// TODO: Get the next receive address
		});
	}

	/// Run the main application window
	pub fn run(self) {
		self.ui.run().unwrap();
	}
}
