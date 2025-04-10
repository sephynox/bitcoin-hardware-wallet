//! Setup Wizard Screen
//!
//! This is the main screen for the setup wizard.

use std::sync::MutexGuard;

use crate::core::btc::wallet::BitcoinWallet;
use crate::core::Wallet;
use crate::drivers::lcd::TFT;
use crate::drivers::sd_card::SDCard;
use crate::drivers::touch::TouchScreen;
use crate::ui::components::loading_screen::LoadingScreen;

use super::pin_creation::PinCreationScreen;
use super::seed_phrase_display::{SeedPhraseDisplay, SetupResult};
use super::seed_verification::SeedPhraseVerification;
use super::word_count_selector::{MnemonicType, WordCountSelector};

/// Setup Wizard Screen
pub struct SetupWizardScreen<'a> {
	lcd: &'a MutexGuard<'a, TFT>,
	touch: &'a MutexGuard<'a, TouchScreen>,
}

impl<'a> SetupWizardScreen<'a> {
	/// Create a new setup wizard screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
	) -> Self {
		Self { lcd, touch }
	}

	/// Run the setup wizard
	pub fn run(&self) -> SetupResult {
		// First, show the word count selector
		let word_count_selector = WordCountSelector::new(self.lcd, self.touch);
		let mnemonic_type = word_count_selector.run();

		// If the user cancelled, return cancelled
		if mnemonic_type == MnemonicType::Cancel {
			return SetupResult::Cancelled;
		}

		// Generate a mnemonic phrase based on the selected word count
		let word_count = match mnemonic_type {
			MnemonicType::Words12 => 12,
			MnemonicType::Words24 => 24,
			_ => unreachable!(),
		};

		// Show the seed phrase display screen
		let seed_display =
			SeedPhraseDisplay::new(self.lcd, self.touch, word_count);
		let display_result = seed_display.run();

		// If the user cancelled or there was an error, return the result
		match display_result {
			SetupResult::Generated(mnemonic) => {
				// Check if we should skip verification
				let verification_result = if super::constants::SKIP_VERIFICATION
				{
					log::debug!("Skipping seed phrase verification due to SKIP_VERIFICATION=true");
					SetupResult::Verified
				} else {
					// Show the seed phrase verification screen
					let seed_verification = SeedPhraseVerification::new(
						self.lcd,
						self.touch,
						mnemonic.clone(),
					);
					seed_verification.run()
				};

				// If verification was successful, show the PIN creation screen
				match verification_result {
					SetupResult::Verified => {
						// Show the PIN creation screen
						let pin_creation = PinCreationScreen::new(
							self.lcd,
							self.touch,
							mnemonic.clone(),
						);
						let pin_result = pin_creation.run();

						// If PIN creation was successful, generate a Bitcoin address
						match pin_result {
							SetupResult::PinCreated(mnemonic, pin) => {
								// Show loading screen while we perform the final setup steps
								let mut loading_screen = LoadingScreen::new(
									self.lcd,
									"Generating Bitcoin wallet...",
								);
								loading_screen.display();

								// Animate the spinner for a few frames
								loading_screen.animate(8);

								// Update message and generate Bitcoin address
								loading_screen.update_message(
									"Generating Bitcoin address...",
								);
								loading_screen.animate(8);
								let bitcoin_address =
									self.generate_bitcoin_address(&mnemonic);

								// Update message and encrypt/store the mnemonic
								loading_screen.update_message(
									"Encrypting and storing seed phrase...",
								);
								loading_screen.animate(8);
								self.store_encrypted_mnemonic(&mnemonic, &pin);

								// Update message and mark setup as complete
								loading_screen
									.update_message("Finalizing setup...");
								loading_screen.animate(8);
								SDCard::mark_setup_complete();

								// Show completion message
								loading_screen
									.update_message("Setup complete!");
								loading_screen.animate(16);

								// Return the Bitcoin address
								SetupResult::SetupComplete(bitcoin_address)
							}
							_ => pin_result,
						}
					}
					_ => verification_result,
				}
			}
			_ => display_result,
		}
	}

	/// Generate a Bitcoin address from a mnemonic phrase
	fn generate_bitcoin_address(&self, mnemonic_str: &str) -> String {
		// In a real implementation, we would derive a Bitcoin address from the mnemonic
		// For now, we'll just return a placeholder address
		log::debug!("Generating Bitcoin address from mnemonic",);

		// Parse the mnemonic
		let mut wallet = BitcoinWallet::from_mnemonic(mnemonic_str);
		let address = wallet.get_new_address().unwrap();

		address.to_string()
	}

	/// Encrypt and store the mnemonic with the PIN
	fn store_encrypted_mnemonic(&self, mnemonic: &str, pin: &str) {
		// In a real implementation, we would encrypt the mnemonic with the PIN
		// For now, we'll just store the mnemonic in a file
		log::debug!("Storing mnemonic");
		log::debug!("PIN: {}", pin);

		// Encrypt the mnemonic with the PIN
		let encrypted_mnemonic =
			BitcoinWallet::from_mnemonic(mnemonic).encrypt(pin);

		// Store the mnemonic in a file
		SDCard::write_file("/.mnemonic", encrypted_mnemonic.as_bytes());
	}
}
