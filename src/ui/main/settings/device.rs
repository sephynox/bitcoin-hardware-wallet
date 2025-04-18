use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use slint::SharedString;

use crate::constants::DEVICE_NAME;
use crate::core::WalletInfo;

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
	Storage,
	System,
}

impl fmt::Display for InfoSection {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			InfoSection::About => write!(f, "ABOUT"),
			InfoSection::KeyInfo => write!(f, "KEY INFORMATION"),
			InfoSection::Hardware => write!(f, "HARDWARE"),
			InfoSection::Memory => write!(f, "MEMORY"),
			InfoSection::Storage => write!(f, "STORAGE"),
			InfoSection::System => write!(f, "SYSTEM"),
		}
	}
}

/// A key-value pair for device information
#[derive(Debug, Clone)]
pub struct InfoItem {
	/// The section this item belongs to
	pub section: InfoSection,
	/// The label for this item
	pub label: String,
	/// The value for this item
	pub value: String,
}

impl InfoItem {
	/// Create a new info item
	pub fn new(section: InfoSection, label: &str, value: &str) -> Self {
		Self { section, label: label.to_string(), value: value.to_string() }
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

	/// Get an item's value
	pub fn get(&self, section: InfoSection, key: &str) -> Option<&String> {
		self.items
			.get(&section)
			.and_then(|section_map| section_map.get(key))
	}

	/// Get all items in a section
	pub fn get_section_items(&self, section: InfoSection) -> Vec<InfoItem> {
		let mut result = Vec::new();

		if let Some(section_map) = self
			.items
			.get(&section)
		{
			for (key, value) in section_map {
				result.push(InfoItem::new(section, key, value));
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

	/// Get all items across all sections
	pub fn get_all_items(&self) -> Vec<InfoItem> {
		let mut result = Vec::new();

		for section in self.get_sections() {
			result.extend(self.get_section_items(section));
		}

		result
	}

	/// Update with system information
	pub fn update_system_info(&mut self, wallet_info: WalletInfo) {
		// Update About section
		self.set(InfoSection::About, "Version", VERSION);
		self.set(InfoSection::About, "Build Date", get_build_date());

		// Update Key Information section
		self.set(
			InfoSection::KeyInfo,
			"External Addresses",
			&format!("{}", wallet_info.external_address_index),
		);
		self.set(
			InfoSection::KeyInfo,
			"Change Addresses",
			&format!("{}", wallet_info.change_address_index),
		);
		self.set(InfoSection::KeyInfo, "Current Address", &wallet_info.current_address);
		self.set(InfoSection::KeyInfo, "Master Fingerprint", &wallet_info.master_fingerprint);
		self.set(InfoSection::KeyInfo, "Path", &wallet_info.path);

		let purpose = wallet_info.purpose;
		let coin_type: u32 = wallet_info
			.coin_type
			.into();

		self.set(
			InfoSection::KeyInfo,
			"Current External Path",
			&format!("m/{purpose}'/{}'/0'/0/{}", coin_type, wallet_info.external_address_index),
		);
		self.set(
			InfoSection::KeyInfo,
			"Current Change Path",
			&format!("m/{purpose}'/{}'/0'/1/{}", coin_type, wallet_info.change_address_index),
		);

		// Add path information (truncated)
		if wallet_info
			.path
			.len() > 10
		{
			let truncated_path = format!(
				"{}.....{}",
				&wallet_info.path[0..8],
				&wallet_info.path[wallet_info
					.path
					.len() - 8..]
			);
			self.set(InfoSection::KeyInfo, "Descriptor", &truncated_path);
		} else if !wallet_info
			.path
			.is_empty()
		{
			self.set(InfoSection::KeyInfo, "Descriptor", &wallet_info.path);
		} else {
			self.set(InfoSection::KeyInfo, "Descriptor", "Not available");
		}

		// Update Hardware section
		self.set(InfoSection::Hardware, "Model", DEVICE_NAME);
		// TODO
		self.set(InfoSection::Hardware, "Serial Number", "BTCW0123456789");

		// TODO
		let total_mem = 8 * 1024 * 1024; // 8 MB
		let free_mem = 4 * 1024 * 1024; // 4 MB
		let used_mem = total_mem - free_mem;

		self.set(
			InfoSection::Memory,
			"Total",
			&format!("{:.1} MB", total_mem as f32 / 1024.0 / 1024.0),
		);
		self.set(
			InfoSection::Memory,
			"Used",
			&format!("{:.1} MB", used_mem as f32 / 1024.0 / 1024.0),
		);
		self.set(
			InfoSection::Memory,
			"Free",
			&format!("{:.1} MB", free_mem as f32 / 1024.0 / 1024.0),
		);

		// Update system information
		self.set(InfoSection::System, "OS", "AlloyOS");
	}
}
