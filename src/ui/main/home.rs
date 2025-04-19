use alloc::sync::Arc;

use slint::Image;

use crate::ui::utils::slint_buffer_to_image;
use crate::utils::mutex::Mutex;
use crate::utils::qr::generate_bitcoin_logo_qr_code;

/// Home screen manager for handling home screen functionality
pub struct HomeScreen {
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl HomeScreen {
	/// Create a new home screen manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Generate a QR code image from a Bitcoin address using BIP-21 format
	pub fn generate_qr_code(&self, address: &str) -> Image {
		let size: usize = 350;
		// Generate the QR code buffer using BIP-21 format
		let buffer = generate_bitcoin_logo_qr_code(address, Some(size)).expect("Failed to generate QR code");
		// Convert to Slint image
		let image = slint_buffer_to_image(&buffer, size);

		image
	}

	/// Get the current Bitcoin address
	pub fn get_address(&self, new: bool) -> String {
		// Get a mutable reference to the wallet
		let mut wallet_guard = self
			.wallet
			.lock()
			.expect("Failed to lock wallet mutex");
		let wallet = wallet_guard
			.as_mut()
			.expect("Wallet not initialized");

		let address = if wallet.get_external_index() == 0 || new {
			// If no addresses have been generated yet, generate a new one
			wallet.get_new_address()
		} else {
			// Otherwise, get the current address
			wallet.get_current_address()
		}
		.expect("Failed to get Bitcoin address");

		address
	}
}
