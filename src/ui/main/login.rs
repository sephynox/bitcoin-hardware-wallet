use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::time::Duration;

use secrecy::SecretBox;
use slint::{ComponentHandle, Timer};

use crate::constants;
use crate::core::btc::bip::bip44::WalletConfig;
use crate::core::btc::wallet::BitcoinWallet;
use crate::core::btc::DerivationPath;
use crate::core::export::{Bip39ExportData, ExportDataManager, StandardExportData};
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;

/// PIN verification manager
pub struct LoginManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl LoginManager {
	/// Create a new PIN manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Set up PIN verification handler
	pub fn setup_pin_handler(&self, ui: &SlintMainApp) {
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = ui.as_weak();

		ui.on_pin_entered(move |pin| {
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
					if !Self::wallet_files_exist(&ui) {
						return;
					}

					// Clone for next step
					let wallet_ref_clone2 = Arc::clone(&wallet_ref_clone);
					let ui_weak_clone2 = ui.as_weak();

					// STEP 3: Verify PIN and decrypt wallet
					Timer::single_shot(Duration::from_millis(100), move || {
						Self::verify_pin_and_setup_wallet(ui_weak_clone2, wallet_ref_clone2, pin, pin_clone);
					});
				});
			});
		});
	}

	/// Check if wallet files exist
	fn wallet_files_exist(ui: &SlintMainApp) -> bool {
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
			return false;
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
			return false;
		}

		true
	}

	/// Verify PIN by decrypting wallet and setting up wallet instance
	fn verify_pin_and_setup_wallet(
		ui_weak: slint::Weak<SlintMainApp>,
		wallet_ref: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
		pin: SecretBox<String>,
		pin_clone: SecretBox<String>,
	) {
		let ui = ui_weak.unwrap();

		// Update loading message
		ui.invoke_show_loading("Verifying PIN".into(), "Decrypting wallet...".into());

		// Verify the PIN by attempting to decrypt the seed and create the wallet
		match Bip39ExportData::load_mnemonic_from_file(constants::ENCRYPTED_SEED_FILE, pin) {
			Ok(mnemonic) => {
				log::info!("PIN verified successfully and wallet created");

				// Clone for next step
				let wallet_ref_clone3 = Arc::clone(&wallet_ref);
				let ui_weak_clone3 = ui.as_weak();

				// Update loading message
				ui.invoke_show_loading("Configuring".into(), "Setting up wallet...".into());

				// STEP 3: Store wallet and get address
				Timer::single_shot(Duration::from_millis(100), move || {
					Self::setup_wallet_instance(ui_weak_clone3, wallet_ref_clone3, mnemonic, pin_clone);
				});
			}
			Err(e) => {
				log::error!("Failed to verify PIN: {}", e);
				ui.invoke_hide_loading();
				// Reset the PIN and show error
				ui.invoke_show_error("Invalid PIN. Please try again.".into());
			}
		}
	}

	/// Set up wallet instance and configure it
	fn setup_wallet_instance(
		ui_weak: slint::Weak<SlintMainApp>,
		wallet_ref: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
		mnemonic: SecretBox<String>,
		pin: SecretBox<String>,
	) {
		let ui = ui_weak.unwrap();

		// Update loading message
		ui.invoke_show_loading("Wallet Access".into(), "Getting Bitcoin address...".into());

		// Get the XPUB file
		let standard_export =
			StandardExportData::load_from_file(constants::XPUB_FILE).expect("Failed to load XPUB file");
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
		let mut wallet_config = WalletConfig::new(mnemonic, pin).expect("Failed to create config");

		// Set configuration from export data
		wallet_config.set_scheme(derivation_scheme);
		wallet_config.set_network(network);
		wallet_config.set_coin_type(standard_export.network);
		wallet_config.set_internal_index(standard_export.last_internal_index);
		wallet_config.set_external_index(standard_export.last_external_index);

		let wallet_instance = BitcoinWallet::try_from(wallet_config).expect("Failed to create wallet");

		// Store the wallet
		*wallet_ref
			.lock()
			.unwrap() = Some(Box::new(wallet_instance));

		// Initialize home screen
		ui.invoke_refresh_homescreen(false);
		// Set to Home state
		ui.set_current_state(AppState::Home);
		// Finally, hide loading screen and show main screen
		ui.invoke_hide_loading();
	}

	/// Check if wallet exists and set appropriate state
	pub fn check_wallet_existence(&self, ui: &SlintMainApp) {
		let wallet_exists = self
			.wallet
			.lock()
			.unwrap()
			.is_some();

		log::debug!("Wallet exists: {}", wallet_exists);

		// If wallet exists, set state to Home
		if wallet_exists {
			log::debug!("Wallet exists, setting state to Home");

			ui.set_current_state(AppState::Home);
			ui.invoke_refresh_homescreen(false);
		} else {
			log::debug!("Wallet does not exist, setting state to PinLogin");
			ui.set_current_state(AppState::PinLogin);
		}
	}
}
