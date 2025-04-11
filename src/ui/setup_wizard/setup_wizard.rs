//! Setup Wizard Orchestrator for Slint UI
//!
//! This module orchestrates the setup wizard process using Slint UI components.

use crate::core::btc::wallet::BitcoinWallet;
use crate::core::Wallet;
use crate::drivers::sd_card::SDCard;

use super::seed_phrase_display::{SetupResult, SlintSeedDisplay};
use super::word_count_selector::{MnemonicType, SlintWordSelector};

/// Slint Setup Wizard Orchestrator
pub struct SlintSetupWizard {
	// We don't need LCD or touch references for Slint
}

impl SlintSetupWizard {
	/// Create a new Slint setup wizard orchestrator
	pub fn new() -> Self {
		Self {}
	}

	/// Run the setup wizard process
	pub fn run(&self) -> Result<SetupResult, slint::PlatformError> {
		// First, ensure the Slint platform is initialized
		log::debug!("Starting setup wizard flow");

		// Now create the word count selector
		let word_selector = SlintWordSelector::new()?;
		let mnemonic_type = word_selector.run()?;

		// If the user cancelled, return cancelled
		if mnemonic_type == MnemonicType::Cancel {
			log::info!("Setup cancelled at word count selection");
			return Ok(SetupResult::Cancelled);
		}

		// Generate a mnemonic phrase based on the selected word count
		let word_count = match mnemonic_type {
			MnemonicType::Words12 => 12,
			MnemonicType::Words24 => 24,
			_ => {
				log::warn!("Unexpected mnemonic type, defaulting to 24 words");
				24
			}
		};

		log::info!("Word count selected: {}", word_count);

		// Show the seed phrase display screen
		let seed_display = SlintSeedDisplay::new(word_count)?;
		let display_result = seed_display.run()?;

		// If the user cancelled or there was an error, return the result
		match display_result {
			SetupResult::Generated(mnemonic) => {
				log::info!("Seed phrase generated successfully");

				// In a complete implementation, we would continue with:
				// 1. Seed phrase verification
				// 2. PIN creation
				// 3. Bitcoin address generation
				// 4. Storage of encrypted mnemonic

				// For now, just generate a Bitcoin address
				let bitcoin_address = self.generate_bitcoin_address(&mnemonic);

				// Mark setup as complete
				SDCard::mark_setup_complete();

				Ok(SetupResult::SetupComplete(bitcoin_address))
			}
			_ => Ok(display_result),
		}
	}

	/// Generate a Bitcoin address from a mnemonic phrase
	fn generate_bitcoin_address(&self, mnemonic_str: &str) -> String {
		log::debug!("Generating Bitcoin address from mnemonic");

		// Parse the mnemonic
		let mut wallet = BitcoinWallet::from_mnemonic(mnemonic_str);
		let address = wallet.get_new_address().unwrap();

		address.to_string()
	}
}

/// Traditional API for compatibility with existing code
pub struct SetupWizardScreen {}

impl SetupWizardScreen {
	/// Create a new setup wizard screen
	/// This maintains API compatibility with the old implementation
	pub fn new() -> Self {
		Self {}
	}

	/// Run the setup wizard
	/// This launches the Slint UI and returns the result
	pub fn run(&self) -> SetupResult {
		let wizard = SlintSetupWizard::new();

		match wizard.run() {
			Ok(result) => result,
			Err(e) => {
				log::error!("Error running Slint setup wizard: {:?}", e);
				SetupResult::Cancelled
			}
		}
	}
}
