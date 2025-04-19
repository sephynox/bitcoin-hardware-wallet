mod device;
mod export;

use alloc::rc::Rc;
use alloc::sync::Arc;
use alloc::vec::Vec;

use slint::{ComponentHandle, SharedString};

use crate::core::WalletInfo;
use crate::ui::main::settings::device::DeviceInfo;
use crate::ui::main::settings::export::ExportManager;
use crate::ui::{InfoItem, Section, SlintSettings};
use crate::utils::helpers;
use crate::utils::mutex::Mutex;

/// Settings manager for handling settings screen functionality
pub struct SettingsManager {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintSettings>,
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl SettingsManager {
	/// Create a new settings manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		let ui = Rc::new(SlintSettings::new().unwrap());
		Self { ui, wallet }
	}

	/// Initialize settings screen handlers
	pub fn init(&self) {
		self.setup_back_button();
		self.setup_reset_device();
		self.setup_device_info();
		self.setup_export_xpub();
		self.setup_confirmation_handler();
	}

	pub fn run(&self) {
		self.ui
			.show()
			.unwrap();
	}

	fn process_device_info(&self) -> impl Fn() -> Vec<Section> {
		let wallet_ref = Arc::clone(&self.wallet);
		let mut device_info = DeviceInfo::new();
		let wallet_ref = wallet_ref
			.lock()
			.expect("Failed to lock wallet mutex");
		let wallet = wallet_ref
			.as_ref()
			.expect("Wallet not initialized");
		let wallet_info = WalletInfo::from(wallet);

		// Update with system information
		device_info.update_system_info(wallet_info);

		// Process each section
		let sections = device_info.get_sections();
		let mut slint_sections = Vec::new();
		for section_type in sections {
			// Get items for this section
			let items = device_info.get_section_items(section_type);
			if !items.is_empty() {
				// Convert items to Slint InfoItem structs
				let slint_items: Vec<InfoItem> = items
					.iter()
					.map(|item| InfoItem { label: item.label_shared(), value: item.value_shared() })
					.collect();

				// Create a Section struct
				let section = Section {
					name: slint::SharedString::from(section_type.to_string()),
					items: slint::ModelRc::new(slint::VecModel::from(slint_items)),
				};

				// Add the section to the vector
				slint_sections.push(section);
			}
		}

		move || slint_sections.clone()
	}

	/// Set up the back button handler
	fn setup_back_button(&self) {
		self.ui
			.on_back_clicked(move || {
				// Quit settings app
				crate::ui::slint_backend::ESP32Backend::signal_quit_event_loop();
			});
	}

	/// Set up the reset device button handler
	fn setup_reset_device(&self) {
		let ui_weak = self
			.ui
			.as_weak();
		self.ui.on_reset_device_clicked(move || {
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

	/// Set up the device info button handler
	fn setup_device_info(&self) {
		// Only load sections JIT
		let sections = self.process_device_info();
		let ui_weak = self
			.ui
			.as_weak();

		self.ui
			.on_device_info_clicked(move || {
				let ui = ui_weak.unwrap();
				let sections = slint::VecModel::from(sections());

				// Set the sections directly on the settings screen
				ui.set_device_info_sections(slint::ModelRc::new(sections));
			});
	}

	/// Set up the Export XPUB functionality
	fn setup_export_xpub(&self) {
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = self
			.ui
			.as_weak();

		// Handle export XPUB button click
		self.ui
			.on_export_xpub_clicked(move || {
				let ui = ui_weak.unwrap();

				// Create an export manager
				let export_manager = ExportManager::new(Arc::clone(&wallet_ref));

				// Get the XPUB data in the default format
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
					Ok(image) => ui.set_qr_code_image(image),
					Err(e) => {
						log::error!("{}", e);
						ui.invoke_show_error("Failed to generate QR code".into());
						return;
					}
				};
			});

		// Handle export format selection
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_export_format_selected(move |format| {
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
					Ok(image) => ui.set_qr_code_image(image),
					Err(e) => {
						log::error!("{}", e);
						ui.invoke_show_error("Failed to generate QR code".into());
						return;
					}
				};
			});

		// Handle QR code generation
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_generate_qr_code(move |data| {
				let ui = ui_weak.unwrap();

				// Create an export manager
				let export_manager = ExportManager::new(Arc::clone(&wallet_ref));

				// Generate QR code
				let qr_size = 250;
				match export_manager.generate_qr_code(&data, qr_size) {
					Ok(image) => ui.set_qr_code_image(image),
					Err(e) => {
						log::error!("{}", e);
						ui.invoke_show_error("Failed to generate QR code".into());
						return;
					}
				};
			});
	}

	/// Set up the confirmation dialog handler
	fn setup_confirmation_handler(&self) {
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_confirm_clicked(move || {
				log::debug!("Reset device confirmed");
				let ui = ui_weak.unwrap();

				// Reset the device
				if let Err(e) = helpers::reset_device() {
					log::error!("Failed to reset device: {}", e);
					ui.invoke_show_error("Failed to reset device".into());
				} else {
					log::info!("Device reset successfully. Rebooting...");
					// Restart the device
					crate::reboot_device();
				}
			});
	}
}
