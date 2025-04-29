use alloc::string::String;
use alloc::sync::Arc;
use core::convert::TryFrom;

use slint::{Image, SharedString};

use crate::core::export::{ExportFormat, SparrowExportData, StandardExportData};
use crate::core::WalletInfo;
use crate::services::qr::QrCode;
use crate::ui::utils::slint_buffer_to_image;
use crate::utils::mutex::Mutex;

/// Export manager for handling XPUB export functionality
pub struct ExportManager {
	/// The wallet reference
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl ExportManager {
	/// Create a new export manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Get the XPUB data in the current format
	pub fn get_xpub(&self) -> Result<String, String> {
		let wallet_ref = self
			.wallet
			.lock()
			.map_err(|e| format!("Failed to lock wallet mutex: {}", e))?;
		let wallet = wallet_ref
			.as_ref()
			.ok_or_else(|| "Wallet not initialized".to_string())?;

		wallet
			.get_xpub()
			.map_err(|e| format!("Failed to get XPUB: {}", e))
	}

	/// Set the export format
	pub fn set_export_format(&self, format: ExportFormat) -> Result<(), String> {
		let mut wallet_ref = self
			.wallet
			.lock()
			.map_err(|e| format!("Failed to lock wallet mutex: {}", e))?;
		let wallet = wallet_ref
			.as_mut()
			.ok_or_else(|| "Wallet not initialized".to_string())?;

		wallet
			.set_export_format(format)
			.map_err(|e| format!("Failed to set export format: {}", e))
	}

	/// Get the format description based on the selected format
	pub fn get_format_description(&self, format: &str) -> SharedString {
		match format {
			"Standard" => SharedString::from("Alloy export format"),
			"Sparrow" => SharedString::from("Format compatible with Sparrow Wallet"),
			_ => SharedString::from(""),
		}
	}

	/// Get the format details based on the selected format
	pub fn get_format_details(&self, format: &str) -> SharedString {
		// Get wallet info
		let wallet_ref = match self
			.wallet
			.lock()
		{
			Ok(guard) => guard,
			Err(e) => {
				log::error!("Failed to lock wallet mutex: {}", e);
				return SharedString::from("Error: Could not access wallet information");
			}
		};

		let wallet = match wallet_ref.as_ref() {
			Some(w) => w,
			None => return SharedString::from("Error: Wallet not initialized"),
		};

		let wallet_info = WalletInfo::from(wallet.as_ref());

		match format {
			"Standard" => {
				let details = format!(
					"Master fingerprint: {}\nPurpose: {}\nCoin type: {}\nExternal index: {}\nInternal index: {}",
					wallet_info.master_fingerprint,
					wallet_info.purpose,
					u32::from(wallet_info.coin_type),
					wallet_info.external_address_index,
					wallet_info.change_address_index
				);
				SharedString::from(details)
			}
			"Sparrow" => {
				let details = format!(
					"Master fingerprint: {}\nExternal index: {}\nInternal index: {}",
					wallet_info.master_fingerprint,
					wallet_info.external_address_index,
					wallet_info.change_address_index
				);
				SharedString::from(details)
			}
			_ => SharedString::from(""),
		}
	}

	/// Generate JSON data for QR code based on the selected format
	pub fn generate_qr_json(&self, format: &str) -> Result<String, String> {
		// Get wallet reference
		let wallet_ref = self
			.wallet
			.lock()
			.map_err(|e| format!("Failed to lock wallet mutex: {}", e))?;
		let wallet = wallet_ref
			.as_ref()
			.ok_or_else(|| "Wallet not initialized".to_string())?;

		// Generate JSON based on format
		match format {
			"Standard" => {
				// Convert wallet to StandardExportData
				let export_data = StandardExportData::try_from(wallet.as_ref())
					.map_err(|e| format!("Failed to create StandardExportData: {}", e))?;

				// Serialize to JSON
				serde_json::to_string(&export_data)
					.map_err(|e| format!("Failed to serialize StandardExportData to JSON: {}", e))
			}
			"Sparrow" => {
				// Convert wallet to SparrowExportData
				let export_data = SparrowExportData::try_from(wallet.as_ref())
					.map_err(|e| format!("Failed to create SparrowExportData: {}", e))?;

				// Serialize to JSON
				serde_json::to_string(&export_data)
					.map_err(|e| format!("Failed to serialize SparrowExportData to JSON: {}", e))
			}
			_ => Err(format!("Unsupported export format: {}", format)),
		}
	}

	/// Generate a QR code for the given data
	pub fn generate_qr_code(&self, data: &str, size: usize) -> Result<Image, String> {
		// Generate QR code
		let qr_code: QrCode = QrCode::new(data)
			.map_err(|e| format!("Failed to generate QR code: {}", e))?
			.build();

		// Convert to Slint image
		let image = slint_buffer_to_image(qr_code.as_ref(), size);
		Ok(image)
	}

	/// Convert string to ExportFormat
	pub fn string_to_export_format(&self, format: &str) -> ExportFormat {
		match format {
			"Standard" => ExportFormat::Standard,
			"Sparrow" => ExportFormat::Sparrow,
			_ => {
				log::warn!("Unknown export format: {}, defaulting to Standard", format);
				ExportFormat::Standard
			}
		}
	}
}
