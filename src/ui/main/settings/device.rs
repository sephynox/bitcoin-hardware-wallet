use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;

use slint::{Model, ModelRc, SharedString, VecModel};

use crate::constants::DEVICE_NAME;
use crate::core::WalletInfo;
use crate::ui::slint_generatedSlintSetupWizard;
use crate::utils::mutex::Mutex;
use crate::utils::string::truncate_str;

// Cargo package information
const VERSION: &str = env!("CARGO_PKG_VERSION", "0.1.0");

// We cannot use unwrap_or in constants directly, so use a regular function
fn get_build_date() -> &'static str {
	match option_env!("CARGO_PKG_VERSION_PRE") {
		Some(date) => date,
		None => {
			match option_env!("CARGO_PKG_VERSION_DATE") {
				Some(date) => date,
				None => "Unknown",
			}
		}
	}
}

/// Section type for organizing device information
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InfoSection {
	About,
	KeyInfo,
	Hardware,
	Memory,
	System,
}

impl core::fmt::Display for InfoSection {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			InfoSection::About => write!(f, "ABOUT"),
			InfoSection::KeyInfo => write!(f, "KEY INFORMATION"),
			InfoSection::Hardware => write!(f, "HARDWARE"),
			InfoSection::Memory => write!(f, "MEMORY"),
			InfoSection::System => write!(f, "SYSTEM"),
		}
	}
}

/// A key-value pair for device information
#[derive(Debug, Clone)]
pub struct InfoItem {
	/// The label for this item
	pub label: String,
	/// The value for this item
	pub value: String,
}

/// Section struct for Slint UI
#[derive(Debug, Clone)]
pub struct Section {
	/// The title of the section
	pub title: SharedString,
	/// The items in the section
	pub items: slint::ModelRc<slint::ModelRc<SharedString>>,
}

/// Helper function to convert our Section type to the Slint-generated Section
/// type
pub fn convert_to_slint_section(sections: Vec<Section>) -> slint::ModelRc<slint_generatedSlintSetupWizard::Section> {
	// Create a vector to hold the converted sections
	let mut slint_sections = Vec::new();

	// Convert each section
	for section in sections {
		// Create a vector to hold the converted items
		let mut slint_items = Vec::new();

		// Get the items from our section
		let items_model = section.items;
		let items_count = items_model.row_count();

		// Convert each item
		for i in 0..items_count {
			if let Some(item_model) = items_model.row_data(i) {
				if item_model.row_count() >= 2 {
					let label = if let Some(label_data) = item_model.row_data(0) {
						label_data.to_string()
					} else {
						"Unknown".to_string()
					};

					let value = if let Some(value_data) = item_model.row_data(1) {
						value_data.to_string()
					} else {
						"Unknown".to_string()
					};

					// Create a Slint InfoItem
					let info_item = slint_generatedSlintSetupWizard::InfoItem {
						label: SharedString::from(label),
						value: SharedString::from(value),
					};

					slint_items.push(info_item);
				}
			}
		}

		// Create a Slint Section
		let slint_section = slint_generatedSlintSetupWizard::Section {
			name: section.title,
			items: ModelRc::new(VecModel::from(slint_items)),
		};

		slint_sections.push(slint_section);
	}

	// Return the converted sections as a ModelRc
	ModelRc::new(VecModel::from(slint_sections))
}

impl InfoItem {
	/// Create a new info item
	pub fn new(label: &str, value: &str) -> Self {
		Self { label: label.to_string(), value: value.to_string() }
	}

	/// Convert to Slint SharedString for the label
	pub fn label_shared(&self) -> SharedString {
		SharedString::from(
			self.label
				.clone(),
		)
	}

	/// Convert to Slint SharedString for the value
	pub fn value_shared(&self) -> SharedString {
		SharedString::from(
			self.value
				.clone(),
		)
	}
}

/// Device information manager
#[derive(Debug, Default)]
pub struct DeviceInfo {
	/// Store information items by section and key
	items: BTreeMap<InfoSection, BTreeMap<String, String>>,
}

impl DeviceInfo {
	/// Create a new device information manager
	pub fn new() -> Self {
		Self { items: BTreeMap::new() }
	}

	/// Add or update an item
	pub fn set(&mut self, section: InfoSection, key: &str, value: &str) {
		let section_map = self
			.items
			.entry(section)
			.or_default();
		section_map.insert(key.to_string(), value.to_string());
	}

	/// Get all items in a section
	pub fn get_section_items(&self, section: InfoSection) -> Vec<InfoItem> {
		let mut result = Vec::new();

		if let Some(section_map) = self
			.items
			.get(&section)
		{
			for (key, value) in section_map {
				result.push(InfoItem::new(key, value));
			}
		}

		result
	}

	/// Get all sections
	pub fn get_sections(&self) -> Vec<InfoSection> {
		self.items
			.keys()
			.copied()
			.collect()
	}

	/// Update with system information
	pub fn update_system_info(&mut self, wallet_info: WalletInfo) {
		// Process system information
		let purpose = wallet_info.purpose;
		let coin_type: u32 = wallet_info
			.coin_type
			.into();
		let truncated_address = truncate_str(&wallet_info.current_address, 10, 5);
		let truncated_path = truncate_str(&wallet_info.path, 10, 5);
		let current_external_path = format!("m/{purpose}'/{}'/0'/0/{}", coin_type, wallet_info.external_address_index);
		let current_external_path = truncate_str(&current_external_path, 10, 5);
		let current_change_path = format!("m/{purpose}'/{}'/0'/1/{}", coin_type, wallet_info.change_address_index);
		let current_change_path = truncate_str(&current_change_path, 10, 5);
		let extern_address_index = wallet_info.external_address_index;
		let change_address_index = wallet_info.change_address_index;

		// Update About section
		self.set(InfoSection::About, "Version", VERSION);
		self.set(InfoSection::About, "Build Date", get_build_date());
		// Update Key Information section
		self.set(InfoSection::KeyInfo, "External Addresses", &format!("{}", extern_address_index));
		self.set(InfoSection::KeyInfo, "Change Addresses", &format!("{}", change_address_index));
		self.set(InfoSection::KeyInfo, "Current Address", &truncated_address);
		self.set(InfoSection::KeyInfo, "Master Fingerprint", &wallet_info.master_fingerprint);
		self.set(InfoSection::KeyInfo, "Path", &truncated_path);
		self.set(InfoSection::KeyInfo, "Current External Path", &current_external_path);
		self.set(InfoSection::KeyInfo, "Current Change Path", &current_change_path);

		// Update Hardware section
		self.set(InfoSection::Hardware, "Model", DEVICE_NAME);
		// TODO
		self.set(InfoSection::Hardware, "Serial Number", "BTCW0123456789");

		// Update system information
		self.set(InfoSection::System, "OS", "AlloyOS");
		self.set(InfoSection::System, "Version", VERSION);

		// TODO
		let total_mem = 8; // 8 MB
		let free_mem = 4; // 4 MB
		let used_mem = total_mem - free_mem;

		self.set(InfoSection::Memory, "Total", &format!("{:.1} MB", total_mem));
		self.set(InfoSection::Memory, "Used", &format!("{:.1} MB", used_mem));
		self.set(InfoSection::Memory, "Free", &format!("{:.1} MB", free_mem));
	}
}

/// Device info manager for handling device information
pub struct DeviceInfoManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl DeviceInfoManager {
	/// Create a new device info manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Get device information as a vector of sections
	pub fn get_device_info(&self) -> Vec<Section> {
		let mut device_info = DeviceInfo::new();

		// Get wallet info
		let wallet_ref = match self
			.wallet
			.lock()
		{
			Ok(guard) => guard,
			Err(e) => {
				log::error!("Failed to lock wallet mutex: {}", e);
				return Vec::new();
			}
		};

		let wallet = match wallet_ref.as_ref() {
			Some(w) => w,
			None => {
				log::error!("Wallet not initialized");
				return Vec::new();
			}
		};

		let wallet_info = WalletInfo::from(wallet.as_ref());

		// Update device info with wallet info
		device_info.update_system_info(wallet_info);

		// Convert to Slint sections
		let mut sections = Vec::new();

		for section_type in device_info.get_sections() {
			let items = device_info.get_section_items(section_type);
			let mut slint_items = Vec::new();

			for item in items {
				slint_items.push(slint::ModelRc::new(slint::VecModel::from(vec![
					item.label_shared(),
					item.value_shared(),
				])));
			}

			let section = Section {
				title: SharedString::from(section_type.to_string()),
				items: slint::ModelRc::new(slint::VecModel::from(slint_items)),
			};

			sections.push(section);
		}

		sections
	}
}
