pub mod device;
pub mod export;

use alloc::sync::Arc;
use alloc::time::Duration;
use secrecy::ExposeSecret;
use slint::{ComponentHandle, ModelRc, SharedString, Timer};

use self::device::DeviceInfoManager;
use self::export::ExportManager;
use crate::ui::SlintMainApp;
use crate::utils::mutex::Mutex;

/// Settings manager for handling settings screen functionality
pub struct SettingsManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
	/// Reference to the UI
	ui: slint::Weak<SlintMainApp>,
}

impl SettingsManager {
	/// Create a new settings manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet, ui: slint::Weak::default() }
	}

	/// Set up all the handlers for the settings screen
	pub fn setup(&mut self, ui: &SlintMainApp) {
		// Store a weak reference to the UI
		self.ui = ui.as_weak();

		// Initialize all handlers
		self.setup_device_info_handler(ui);
		self.setup_export_xpub_handler(ui);
		self.setup_reset_device_handler(ui);
		self.setup_view_seed_phrase_handler(ui);
	}

	/// Set up device info handler
	fn setup_device_info_handler(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);

		ui.on_device_info_clicked(move || {
			let ui = ui_weak.unwrap();
			let device_info_manager = DeviceInfoManager::new(Arc::clone(&wallet_ref));
			let sections = device_info_manager.get_device_info();
			// Convert to the expected type using our helper function
			let slint_sections = device::convert_to_slint_section(sections);
			ui.set_device_info_sections(slint_sections);
		});
	}

	/// Set up export XPUB handler
	fn setup_export_xpub_handler(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);

		// Handle export XPUB screen initialization
		ui.on_export_xpub_clicked(move || {
			let ui = ui_weak.unwrap();
			let export_manager = ExportManager::new(Arc::clone(&wallet_ref));

			// Get the XPUB data in Standard format
			let xpub = match export_manager.get_xpub() {
				Ok(xpub) => xpub,
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to get XPUB".into());
					return;
				}
			};

			// Set the XPUB data
			ui.set_xpub_data(SharedString::from(xpub.clone()));

			// Set format description and details for Standard format
			ui.set_format_description(export_manager.get_format_description("Standard"));
			ui.set_format_details(export_manager.get_format_details("Standard"));

			// Generate JSON for QR code
			let json_data = match export_manager.generate_qr_json("Standard") {
				Ok(json) => json,
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to generate QR code data".into());
					return;
				}
			};

			// Generate QR code from JSON
			let qr_size = 250;
			match export_manager.generate_qr_code(&json_data, qr_size) {
				Ok(image) => ui.set_qr_code_export(image),
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to generate QR code".into());
				}
			}
		});

		// Handle export format selection
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);
		ui.on_export_format_selected(move |format| {
			let ui = ui_weak.unwrap();

			// Create an export manager
			let export_manager = ExportManager::new(Arc::clone(&wallet_ref));

			// Convert string to ExportFormat and set it
			let export_format = export_manager.string_to_export_format(&format);
			if let Err(e) = export_manager.set_export_format(export_format) {
				log::error!("{}", e);
				ui.invoke_show_error("Failed to set export format".into());
				return;
			}

			// Get the XPUB data in the selected format
			let xpub = match export_manager.get_xpub() {
				Ok(xpub) => xpub,
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to get XPUB".into());
					return;
				}
			};

			// Set the XPUB data
			ui.set_xpub_data(SharedString::from(xpub.clone()));

			// Set format-specific descriptions and details
			ui.set_format_description(export_manager.get_format_description(&format));
			ui.set_format_details(export_manager.get_format_details(&format));

			// Generate JSON for QR code
			let json_data = match export_manager.generate_qr_json(&format) {
				Ok(json) => json,
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to generate QR code data".into());
					return;
				}
			};

			// Generate QR code from JSON
			let qr_size = 250;
			match export_manager.generate_qr_code(&json_data, qr_size) {
				Ok(image) => ui.set_qr_code_export(image),
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to generate QR code".into());
				}
			}
		});

		// Handle QR code generation
		let ui_weak = ui.as_weak();
		let wallet_ref = Arc::clone(&self.wallet);
		ui.on_generate_qr_code(move |data| {
			let ui = ui_weak.unwrap();

			// Create an export manager
			let export_manager = ExportManager::new(Arc::clone(&wallet_ref));

			// Generate QR code
			let qr_size = 250;
			match export_manager.generate_qr_code(&data, qr_size) {
				Ok(image) => ui.set_qr_code_export(image),
				Err(e) => {
					log::error!("{}", e);
					ui.invoke_show_error("Failed to generate QR code".into());
				}
			}
		});
	}

	/// Set up reset device handler
	fn setup_reset_device_handler(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();

		ui.on_reset_device_clicked(move || {
			let ui = ui_weak.unwrap();

			// Show confirmation dialog
			ui.invoke_show_confirmation(
				"Reset Device".into(),
				"Are you sure you want to reset the device? This will erase all data and cannot be undone.".into(),
				"Cancel".into(),
				"Reset".into(),
				false,
				true,
				"reset-device".into(),
			);
		});

		// Handle confirmation
		let ui_weak = ui.as_weak();
		ui.on_reset_device_confirmed(move || {
			log::debug!("Reset device confirmed");

			let ui = ui_weak.unwrap();
			// Show loading screen
			ui.invoke_show_loading("Resetting Device".into(), "Please wait...".into());

			Timer::single_shot(Duration::from_millis(100), move || {
				// Reset the device
				if let Err(e) = crate::helpers::reset_device() {
					log::error!("Failed to reset device: {}", e);
					ui.invoke_show_error("Failed to reset device".into());
				} else {
					log::info!("Device reset successfully. Rebooting...");
					// Restart the device
					crate::reboot_device();
				}
			});
		});
	}

	/// Set up view seed phrase handler
	fn setup_view_seed_phrase_handler(&self, ui: &SlintMainApp) {
		// Set up the view seed phrase clicked handler
		let ui_weak = ui.as_weak();
		ui.on_view_seed_phrase_clicked(move || {
			let ui = ui_weak.unwrap();

			// Show confirmation dialog with warning
			ui.invoke_show_confirmation(
				"Security Warning".into(),
				"You are about to view your seed phrase. Make sure no one is watching your screen. Continue?".into(),
				"Cancel".into(),
				"Continue".into(),
				false,
				true,
				"view-seed-phrase".into(),
			);
		});

		// Set up PIN verification handler
		let ui_weak = ui.as_weak();
		ui.on_verify_pin(move |pin| {
			let ui = ui_weak.unwrap();
			let pin_box = secrecy::SecretBox::new(Box::new(pin.to_string()));

			// Show loading screen
			ui.invoke_show_loading("Verifying PIN".into(), "Please wait...".into());

			let ui_weak = ui.as_weak();

			Timer::single_shot(Duration::from_millis(100), move || {
				// Verify PIN by attempting to decrypt the seed phrase
				match crate::core::export::Bip39ExportData::load_mnemonic_from_file(
					crate::constants::ENCRYPTED_SEED_FILE,
					pin_box,
				) {
					Ok(mnemonic) => {
						// PIN is correct, get the mnemonic
						let mnemonic_str = mnemonic
							.expose_secret()
							.clone();

						// Split the mnemonic into words
						let words: Vec<SharedString> = mnemonic_str
							.split_whitespace()
							.map(SharedString::from)
							.collect();

						let ui = ui_weak.unwrap();

						// Set the seed phrase words
						ui.set_seed_phrase_words(ModelRc::from(words.as_slice()));
						ui.set_seed_phrase_word_count(words.len() as i32);

						// Hide loading screen
						ui.invoke_hide_loading();

						// Show the seed phrase screen using the Slint function
						ui.invoke_show_seed_phrase();
					}
					Err(e) => {
						log::error!("Failed to verify PIN: {}", e);
						ui.invoke_hide_loading();
						ui.invoke_show_error("Invalid PIN. Please try again.".into());
					}
				}
			});
		});
	}
}
