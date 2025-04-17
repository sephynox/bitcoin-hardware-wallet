use alloc::rc::Rc;
use alloc::sync::Arc;
use alloc::time::Duration;
use core::str;

use slint::{ComponentHandle, Image, SharedString, Timer};

use crate::constants;
use crate::core::btc::bip::bip44::WalletConfig;
use crate::core::btc::wallet::BitcoinWallet;
use crate::core::export::Bip39ExportData;
use crate::ui::main::settings::SettingsManager;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::qr::generate_bitcoin_logo_qr_code;

/// Main application window manager
pub struct MainAppWindow {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintMainApp>,
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<BitcoinWallet>>>,
}

impl MainAppWindow {
	/// Generate a QR code image from a Bitcoin address using BIP-21 format
	fn generate_qr_code(address: &str) -> Result<Image, Box<dyn std::error::Error>> {
		let size: usize = 350;
		// Generate the QR code buffer using BIP-21 format
		let buffer = generate_bitcoin_logo_qr_code(address, Some(size))?;

		// Convert to Slint image
		Ok(slint_buffer_to_image(&buffer, size))
	}

	/// Create a new main application window
	pub fn new() -> Result<Self, slint::PlatformError> {
		let ui = Rc::new(SlintMainApp::new().unwrap());
		let wallet = Arc::new(Mutex::new(None));

		// Initialize the window
		Ok(Self { ui, wallet })
	}

	/// Initialize the window and set up event handlers
	pub fn init(&self) {
		// Initialize settings manager
		let settings_manager = SettingsManager::new(Rc::clone(&self.ui));
		settings_manager.init();

		// Set up PIN verification handler
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = self
			.ui
			.as_weak();

		self.ui
			.on_pin_entered(move |pin| {
				log::debug!("PIN entered, verifying...");
				let ui = ui_weak.unwrap();

				// Show initial loading screen
				ui.invoke_show_loading("Verifying PIN".into(), "Initializing verification...".into());

				// Clone the PIN and wallet reference for the timer callbacks
				let pin_clone = pin.clone();
				let wallet_ref_clone = Arc::clone(&wallet_ref);
				let ui_weak_clone = ui.as_weak();

				// STEP 1: Check and load wallet file
				Timer::single_shot(Duration::from_millis(100), move || {
					let ui = ui_weak_clone.unwrap();

					// Update loading message
					ui.invoke_show_loading("Verifying PIN".into(), "Loading wallet file...".into());

					// Check if wallet file exists
					let file_exists = {
						let fs = crate::FS
							.lock()
							.expect("Failed to lock FS driver");

						fs.file_exists(constants::ENCRYPTED_SEED_FILE)
					};

					if !file_exists {
						log::error!("Encrypted seed file not found");
						ui.invoke_hide_loading();
						ui.invoke_show_error("Wallet not found. Please set up a wallet first.".into());
						return;
					}

					// Clone for next step
					let wallet_ref_clone2 = Arc::clone(&wallet_ref_clone);
					let ui_weak_clone2 = ui.as_weak();

					// STEP 2: Verify PIN and decrypt wallet
					Timer::single_shot(Duration::from_millis(100), move || {
						let ui = ui_weak_clone2.unwrap();

						// Update loading message
						ui.invoke_show_loading("Verifying PIN".into(), "Decrypting wallet...".into());

						// Verify the PIN by attempting to decrypt the seed and create the wallet
						match Bip39ExportData::load_mnemonic_from_file(
							constants::ENCRYPTED_SEED_FILE,
							pin_clone.to_string(),
						) {
							Ok(mnemonic) => {
								log::info!("PIN verified successfully and wallet created");

								// Clone for next step
								let wallet_ref_clone3 = Arc::clone(&wallet_ref_clone2);
								let ui_weak_clone3 = ui.as_weak();

								// STEP 3: Store wallet and get address
								Timer::single_shot(Duration::from_millis(100), move || {
									let ui = ui_weak_clone3.unwrap();

									// Update loading message
									ui.invoke_show_loading("Wallet Access".into(), "Getting Bitcoin address...".into());

									// TODO We need the XPUB
									let wallet_config = WalletConfig::new(mnemonic, pin_clone.to_string())
										.expect("Failed to create config");
									let wallet_instance =
										BitcoinWallet::try_from(wallet_config).expect("Failed to create wallet");

									// Store the wallet
									*wallet_ref_clone3
										.lock()
										.unwrap() = Some(wallet_instance);

									// Get a Bitcoin address
									if let Some(wallet_instance) = &mut *wallet_ref_clone3
										.lock()
										.unwrap()
									{
										match wallet_instance.get_new_address() {
											Ok(address) => {
												// Set the Bitcoin address
												let address_str = address.to_string();
												ui.set_bitcoin_address(SharedString::from(address_str.clone()));

												// Generate QR code for the address
												if let Ok(qr_image) = MainAppWindow::generate_qr_code(&address_str) {
													ui.set_qr_code_image(qr_image);
												}
											}
											Err(e) => {
												log::error!("Failed to get Bitcoin address: {}", e);
												ui.set_bitcoin_address(SharedString::from("Error loading address"));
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
								log::error!("Failed to verify PIN: {}", e);
								ui.invoke_hide_loading();
								// Reset the PIN and show error
								ui.invoke_show_error("Invalid PIN. Please try again.".into());
							}
						}
					});
				});
			});

		// Set up main screen button handlers
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_settings_clicked(move || {
				log::debug!("Settings button clicked");
				let ui = ui_weak.unwrap();

				// Switch to settings screen
				ui.set_current_state(AppState::Settings);
			});

		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_send_clicked(move || {
				log::debug!("Send button clicked");
				let _ui = ui_weak.unwrap();
				// TODO: Implement send screen
			});

		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_receive_clicked(move || {
				log::debug!("Receive button clicked");
				let _ui = ui_weak.unwrap();
				// TODO: Implement receive screen
			});

		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_next_receive_address(move || {
				log::debug!("Flashlight button clicked");
				let _ui = ui_weak.unwrap();
				// TODO: Get the next receive address
			});
	}

	/// Run the main application window
	pub fn run(self) {
		self.ui
			.run()
			.unwrap();
	}
}
