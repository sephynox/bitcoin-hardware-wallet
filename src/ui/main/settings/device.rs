use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use slint::SharedString;

use crate::constants::DEVICE_NAME;
use crate::core::WalletInfo;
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

impl fmt::Display for InfoSection {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
			.or_insert_with(BTreeMap::new);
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
