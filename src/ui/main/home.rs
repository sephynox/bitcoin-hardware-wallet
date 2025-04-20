use alloc::sync::Arc;
use alloc::time::Duration;

use slint::{ComponentHandle, Image, SharedString, Timer};

use crate::ui::utils::slint_buffer_to_image;
use crate::ui::{AppState, SlintMainApp};
use crate::utils::mutex::Mutex;
use crate::utils::qr::generate_bitcoin_logo_qr_code;

/// Home screen manager for handling home screen functionality
pub struct HomeManager {
	/// Thread-safe reference to the wallet
	wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>,
}

impl HomeManager {
	/// Create a new home screen manager
	pub fn new(wallet: Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>) -> Self {
		Self { wallet }
	}

	/// Set up home screen handlers
	pub fn setup(&self, ui: &SlintMainApp) {
		self.setup_next_receive_address(ui);
		self.setup_init_homescreen(ui);
	}

	/// Set up the next receive address button handler
	fn setup_next_receive_address(&self, ui: &SlintMainApp) {
		let ui_weak = ui.as_weak();
		ui.on_next_receive_address(move || {
			log::debug!("Next address button clicked");
			let ui = ui_weak.unwrap();

			// Show loading screen
			ui.invoke_show_loading("Generating Address".into(), "Creating new Bitcoin address...".into());

			// Use a timer to allow the loading screen to render
			let ui_weak = ui.as_weak();
			Timer::single_shot(Duration::from_millis(500), move || {
				let ui = ui_weak.unwrap();
				// Refresh the home screen with a new address
				ui.invoke_refresh_homescreen(true);
				// Hide the loading screen
				ui.invoke_hide_loading();
			});
		});
	}

	/// Set up the init homescreen handler
	fn setup_init_homescreen(&self, ui: &SlintMainApp) {
		let wallet_ref = Arc::clone(&self.wallet);
		let ui_weak = ui.as_weak();

		ui.on_init_homescreen(move |new_address| {
			log::debug!("Initializing home screen");
			let ui = ui_weak.unwrap();

			// Get the home screen details
			let address = Self::get_address(&wallet_ref, new_address);
			let image = Self::generate_qr_code(&address);

			// Update the UI
			ui.set_bitcoin_address(SharedString::from(address));
			ui.set_qr_code_address(image);
		});
	}

	/// Generate a QR code image from a Bitcoin address using BIP-21 format
	fn generate_qr_code(address: &str) -> Image {
		let size: usize = 350;
		// Generate the QR code buffer using BIP-21 format
		let buffer = generate_bitcoin_logo_qr_code(address, Some(size)).expect("Failed to generate QR code");

		// Convert to Slint image
		slint_buffer_to_image(&buffer, size)
	}

	/// Get the current Bitcoin address
	fn get_address(wallet_ref: &Arc<Mutex<Option<Box<dyn crate::core::Wallet>>>>, new: bool) -> String {
		// Get a mutable reference to the wallet
		let mut wallet_guard = wallet_ref
			.lock()
			.expect("Failed to lock wallet mutex");

		let wallet = wallet_guard
			.as_mut()
			.expect("Wallet not initialized");

		if wallet.get_external_index() == 0 || new {
			// If no addresses have been generated yet, generate a new one
			wallet.get_new_address()
		} else {
			// Otherwise, get the current address
			wallet.get_current_address()
		}
		.expect("Failed to get Bitcoin address")
	}

	/// Check wallet exists and init home screen
	pub fn init_home_screen(&self, ui: &SlintMainApp) {
		let wallet_exists = self
			.wallet
			.lock()
			.unwrap()
			.is_some();

		if wallet_exists {
			ui.set_current_state(AppState::Home);
			ui.invoke_refresh_homescreen(false);
		}
	}
}
