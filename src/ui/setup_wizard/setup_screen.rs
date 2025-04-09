//! Setup Wizard Screen
//!
//! This is the main screen for the setup wizard.

use std::sync::MutexGuard;

use crate::drivers::lcd::TFT;
use crate::drivers::touch::TouchScreen;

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
	/// Creates a new setup wizard screen
	pub fn new(
		lcd: &'a MutexGuard<'a, TFT>,
		touch: &'a MutexGuard<'a, TouchScreen>,
	) -> Self {
		Self { lcd, touch }
	}

	/// Runs the setup wizard
	pub fn run(&self) -> SetupResult {
		// Show the word count selector screen
		let word_count_selector = WordCountSelector::new(self.lcd, self.touch);
		let mnemonic_type = word_count_selector.run();

		// Convert the mnemonic type to a word count
		let word_count = match mnemonic_type {
			MnemonicType::Words24 => 24,
			MnemonicType::Words12 => 12,
		};

		// Show the seed phrase display screen
		let seed_display =
			SeedPhraseDisplay::new(self.lcd, self.touch, word_count);
		let seed_result = seed_display.run();

		// Handle the result from the seed phrase display
		match seed_result {
			SetupResult::Generated(mnemonic) => {
				// Show the seed phrase verification screen
				let seed_verification = SeedPhraseVerification::new(
					self.lcd,
					self.touch,
					mnemonic.clone(),
				);
				let verification_result = seed_verification.run();

				// If verification was successful, show the PIN creation screen
				match verification_result {
					SetupResult::Verified => {
						// Show the PIN creation screen
						let pin_creation = PinCreationScreen::new(
							self.lcd, self.touch, mnemonic,
						);
						pin_creation.run()
					}
					_ => verification_result,
				}
			}
			_ => seed_result,
		}
	}
}
