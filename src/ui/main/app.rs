use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::sync::Arc;
use alloc::time::Duration;
use core::str;

use secrecy::SecretBox;
use slint::{ComponentHandle, Image, SharedString, Timer};

// TODO Abstract
use crate::core::btc::bip::bip44::WalletConfig;
use crate::core::btc::wallet::BitcoinWallet;
use crate::core::btc::DerivationPath;

use crate::constants;
use crate::core::export::{Bip39ExportData, ExportDataManager, StandardExportData};
use crate::core::Wallet;
use crate::ui::main::settings::SettingsManager;
use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::qr::generate_bitcoin_logo_qr_code;

lazy_static::lazy_static! {
	static ref WALLET: Arc<Mutex<Option<Box<dyn Wallet>>>> = Arc::new(Mutex::new(None));
}

/// Main application window manager
pub struct MainAppWindow {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintMainApp>,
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
		if WALLET
			.lock()
			.unwrap()
			.is_some()
		{
			// Set logged in state
			ui.set_is_logged_in(true);
		}

		Ok(Self { ui })
	}

	/// Initialize the window and set up event handlers
	/// TODO Refactor
	pub fn init(&self) {
		// Set up PIN verification handler
		let wallet_ref = Arc::clone(&WALLET);
		let ui_weak = self
			.ui
			.as_weak();

		self.ui
			.on_pin_entered(move |pin| {
				// Immediately move pin to SecretBox
				let pin_clone = SecretBox::new(Box::new(pin.to_string()));
				let pin = SecretBox::new(Box::new(pin.to_string()));

				log::debug!("PIN entered, verifying...");
				let ui = ui_weak.unwrap();

				let wallet_ref_clone = Arc::clone(&wallet_ref);
				let ui_weak_clone = ui.as_weak();

				// Show initial loading screen
				ui.invoke_show_loading("Verifying PIN".into(), "Initializing verification...".into());

				// STEP 1: Check and load wallet file
				Timer::single_shot(Duration::from_millis(100), move || {
					let ui = ui_weak_clone.unwrap();

					// Update loading message
					ui.invoke_show_loading("Loading Wallet".into(), "Loading wallet file...".into());

					// STEP 2: Check if wallet file exists
					Timer::single_shot(Duration::from_millis(100), move || {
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

						// Check if XPUB file exists
						let xpub_exists = {
							let fs = crate::FS
								.lock()
								.expect("Failed to lock FS driver");

							fs.file_exists(constants::XPUB_FILE)
						};

						// This should never happen
						if !xpub_exists {
							log::error!("XPUB file not found - CRITICAL ERROR");
							ui.invoke_hide_loading();
							ui.invoke_show_error("XPUB file not found. Please set up a wallet first.".into());
							return;
						}

						// Clone for next step
						let wallet_ref_clone2 = Arc::clone(&wallet_ref_clone);
						let ui_weak_clone2 = ui.as_weak();

						// STEP 3: Verify PIN and decrypt wallet
						Timer::single_shot(Duration::from_millis(100), move || {
							let ui = ui_weak_clone2.unwrap();

							// Update loading message
							ui.invoke_show_loading("Verifying PIN".into(), "Decrypting wallet...".into());

							// Verify the PIN by attempting to decrypt the seed and create the wallet
							match Bip39ExportData::load_mnemonic_from_file(constants::ENCRYPTED_SEED_FILE, pin) {
								Ok(mnemonic) => {
									log::info!("PIN verified successfully and wallet created");

									// Clone for next step
									let wallet_ref_clone3 = Arc::clone(&wallet_ref_clone2);
									let ui_weak_clone3 = ui.as_weak();

									// Update loading message
									ui.invoke_show_loading("Configuring".into(), "Setting up wallet...".into());

									// STEP 3: Store wallet and get address
									Timer::single_shot(Duration::from_millis(100), move || {
										let ui = ui_weak_clone3.unwrap();

										// Update loading message
										ui.invoke_show_loading(
											"Wallet Access".into(),
											"Getting Bitcoin address...".into(),
										);

										// Get the XPUB file
										let standard_export = StandardExportData::load_from_file(constants::XPUB_FILE)
											.expect("Failed to load XPUB file");
										let derivation_scheme = DerivationPath::try_from(
											standard_export
												.policy
												.as_str(),
										)
										.expect("Failed to parse derivation scheme");

										let network = match standard_export.network {
											crate::core::CoinType::Bitcoin => bitcoin::Network::Bitcoin,
											crate::core::CoinType::TestNet => bitcoin::Network::Testnet,
										};
										let mut wallet_config =
											WalletConfig::new(mnemonic, pin_clone).expect("Failed to create config");

										// Set configuration from export data
										wallet_config.set_scheme(derivation_scheme);
										wallet_config.set_network(network);
										wallet_config.set_coin_type(standard_export.network);
										wallet_config.set_internal_index(standard_export.last_internal_index);
										wallet_config.set_external_index(standard_export.last_external_index);

										let wallet_instance =
											BitcoinWallet::try_from(wallet_config).expect("Failed to create wallet");

										// Store the wallet
										*wallet_ref_clone3
											.lock()
											.unwrap() = Some(Box::new(wallet_instance));

										// Get a Bitcoin address
										if let Some(wallet_instance) = &mut *wallet_ref_clone3
											.lock()
											.unwrap()
										{
											let address = if wallet_instance.get_external_index() == 0 {
												// If no addresses have been generated yet, generate a new one
												wallet_instance.get_new_address()
											} else {
												// Otherwise, get the current address
												wallet_instance.get_current_address()
											}
											.expect("Failed to get Bitcoin address");

											// Slint cannot calculate string length
											let address_chars = address.len() as i32;
											// Generate QR code for the address
											let qr_image = MainAppWindow::generate_qr_code(&address)
												.expect("Failed to generate QR code");

											ui.set_qr_code_image(qr_image);
											ui.invoke_update_bitcoin_address(address.into(), address_chars);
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
			});

		// Set up main screen button handlers
		let wallet_ref = Arc::clone(&WALLET);
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_settings_clicked(move || {
				log::debug!("Settings button clicked");
				// Initialize settings manager
				let wallet_ref = Arc::clone(&wallet_ref);
				let settings_manager = SettingsManager::new(wallet_ref);

				// Initialize settings screen handlers
				settings_manager.init();
				// Switch to settings app
				settings_manager.run();

				// Explicitly set the state back to Home after Settings app
				let ui = ui_weak.unwrap();
				ui.set_current_state(AppState::Home);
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
		let wallet_ref = Arc::clone(&WALLET);
		self.ui
			.on_next_receive_address(move || {
				log::debug!("Next address button clicked");
				let ui = ui_weak.unwrap();

				// Show loading screen
				ui.invoke_show_loading("Generating Address".into(), "Creating new Bitcoin address...".into());

				// Clone references for the timer closure
				let wallet_ref_clone = Arc::clone(&wallet_ref);
				let ui_weak = ui.as_weak();

				// Use a timer to allow the loading screen to render
				Timer::single_shot(Duration::from_millis(100), move || {
					let ui = ui_weak.unwrap();

					// Get a new address from the wallet
					if let Some(wallet_instance) = &mut *wallet_ref_clone
						.lock()
						.unwrap()
					{
						match wallet_instance.get_new_address() {
							Ok(address) => {
								// Set the Bitcoin address
								let address_str = address.to_string();
								ui.set_bitcoin_address(SharedString::from(address_str.clone()));

								// Generate QR code for the address
								let qr_image =
									MainAppWindow::generate_qr_code(&address_str).expect("Failed to generate QR code");

								// Update the QR code image
								ui.set_qr_code_image(qr_image);

								log::debug!("Generated new address: {}", address_str);
								log::debug!("Updating XPUB file...");

								// Save the updated wallet state to file
								let standard_export = StandardExportData::try_from(wallet_instance)
									.expect("Failed to create standard export data");

								// Save the updated export data
								standard_export
									.save_to_file(constants::XPUB_FILE)
									.expect("Failed to save XPUB file");

								log::debug!("Updated XPUB file successfully.");
							}
							Err(e) => {
								log::error!("Failed to get new Bitcoin address: {}", e);
								ui.invoke_show_error("Failed to generate new address".into());
							}
						}
					} else {
						log::error!("Wallet not initialized");
						ui.invoke_show_error("Wallet not initialized. Please restart the application.".into());
					}

					// Hide loading screen
					ui.invoke_hide_loading();
				});
			});
	}

	/// Run the main application window
	pub fn run(self) -> Result<(), slint::PlatformError> {
		self.ui
			.run()
	}
}
