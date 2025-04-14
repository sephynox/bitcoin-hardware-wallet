use std::str;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use log::{debug, error, info};
use qrcode::{EcLevel, QrCode};
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedString, Timer};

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
    /// Generate a QR code image from a Bitcoin address using BIP-21 format
    fn generate_qr_code(address: &str) -> Option<Image> {
        // Format the address according to BIP-21
        // Format: bitcoin:<address>[?amount=<amount>][&label=<label>][&message=<message>]
        let bip21_uri = format!("bitcoin:{}", address);
        
        // Use the BIP-21 URI for the QR code data
        let data = bip21_uri.as_str();
        
        // Create a QR code with medium error correction
        let qr_code = match QrCode::with_error_correction_level(data, EcLevel::M) {
            Ok(qr) => qr,
            Err(e) => {
                error!("Failed to generate QR code: {}", e);
                return None;
            }
        };

        // Define the size of the QR code image
        let size: usize = 150;

        // Create a buffer for the image
        let mut buffer = vec![0u8; size * size * 4]; // RGBA format

        // Get the QR code dimensions
        let module_count = qr_code.width() as usize;
        let module_size = size / module_count;

        // Fill the buffer with transparent pixels
        for i in 0..buffer.len() {
            if i % 4 == 3 {
                // Alpha channel
                buffer[i] = 0; // Transparent
            } else {
                buffer[i] = 0; // Black
            }
        }

        // Convert QR code to boolean matrix
        let qr_data = qr_code.to_vec();
        
        // Draw the QR code modules
        for y in 0..module_count {
            for x in 0..module_count {
                // Check if the module is dark (true) or light (false)
                let idx = y * module_count + x;
                if idx < qr_data.len() && qr_data[idx] {
                    // Fill a square for each module
                    for dy in 0..module_size {
                        for dx in 0..module_size {
                            let px = x * module_size + dx;
                            let py = y * module_size + dy;
                            if px < size && py < size {
                                let idx = (py * size + px) * 4;
                                // White pixel (255, 255, 255, 255)
                                buffer[idx] = 255; // R
                                buffer[idx + 1] = 255; // G
                                buffer[idx + 2] = 255; // B
                                buffer[idx + 3] = 255; // A
                            }
                        }
                    }
                }
            }
        }

        // Create a Slint image from the buffer
        Some(Image::from_rgba8(
            slint::SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                &buffer,
                size as u32,
                size as u32,
            ),
        ))
    }
    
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

                    // Verify the PIN by attempting to decrypt the seed
                    match verify::verify_pin(&encrypted_seed_clone, &pin_clone2) {
                        Ok(mnemonic) => {
                            info!("PIN verified successfully");

                            // Clone for next step
                            let mnemonic_clone = mnemonic.clone();
                            let wallet_ref_clone3 = Arc::clone(&wallet_ref_clone2);
                            let ui_weak_clone3 = ui.as_weak();

                            // STEP 3: Create wallet and get address
                            Timer::single_shot(Duration::from_millis(100), move || {
                                let ui = ui_weak_clone3.unwrap();

                                // Update loading message
                                ui.invoke_show_loading(
                                    "Wallet Access".into(),
                                    "Creating wallet and getting address...".into(),
                                );

                                // Create a wallet from the mnemonic
                                let wallet_instance = BitcoinWallet::from(mnemonic_clone.as_str());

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
                                            if let Some(qr_image) = MainAppWindow::generate_qr_code(&address_str) {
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
                                ui.set_current_state(AppState::Main);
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
