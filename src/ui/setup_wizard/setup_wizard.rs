//! Setup Wizard Orchestrator for Slint UI
//!
//! This module orchestrates the setup wizard process using Slint UI components.
//! Uses a state-based approach to handle screen transitions.

use std::sync::Mutex;

use lazy_static::lazy_static;
use slint::ComponentHandle;

use crate::core::btc::wallet::BitcoinWallet;
use crate::core::utils::mnemonic;
use crate::core::Wallet;
use crate::drivers::sd_card::SDCard;
use crate::ui::SlintSetupWizard;

// Store the wizard result in a global
lazy_static! {
	static ref WIZARD_RESULT: Mutex<Option<SetupResult>> = Mutex::new(None);
}

/// Result of the setup wizard
#[derive(Debug, Clone, PartialEq)]
pub enum SetupResult {
	Generated(String),
	Verified,
	PinCreated(String, String), // (mnemonic, pin)
	SetupComplete(String),      // Bitcoin address
	Cancelled,
}

/// Slint Setup Wizard Orchestrator
pub struct SetupWizardScreen {}

impl SetupWizardScreen {
	/// Create a new setup wizard screen
	pub fn new() -> Self {
		Self {}
	}

	/// Run the setup wizard
	pub fn run(&self) -> SetupResult {
		// Reset the result
		if let Ok(mut result) = WIZARD_RESULT.lock() {
			*result = None;
		}

		// Create the UI
		match SlintSetupWizard::new() {
			Ok(ui) => {
				// Set up properties
				let setup_complete = super::utils::is_setup_complete();
				ui.set_setup_complete(setup_complete);

				// Set up callbacks
				let ui_weak = ui.as_weak();

				// Word count selected callback
				ui.on_word_count_selected(move |word_count| {
					if let Some(ui) = ui_weak.upgrade() {
						// Generate a mnemonic
						let mnemonic =
							mnemonic::generate_mnemonic(word_count as u16);
						let mnemonic_string = mnemonic.to_string();

						// Split the mnemonic into words for the UI
						let words: Vec<String> = mnemonic_string
							.split_whitespace()
							.map(|w| w.to_string())
							.collect();

						// Set the words property
						let shared_words: Vec<slint::SharedString> =
							words.into_iter().map(|w| w.into()).collect();
						ui.set_words(slint::ModelRc::from(
							shared_words.as_slice(),
						));

						// Store the mnemonic for later use
						if let Ok(mut result) = WIZARD_RESULT.lock() {
							*result =
								Some(SetupResult::Generated(mnemonic_string));
						}
					}
				});

				// Seed generated callback
				ui.on_seed_generated(move |_| {
					if let Ok(result) = WIZARD_RESULT.lock() {
						if let Some(SetupResult::Generated(mnemonic)) =
							result.clone()
						{
							// Generate a Bitcoin address
							let mut wallet =
								BitcoinWallet::from_mnemonic(&mnemonic);
							let address = wallet.get_new_address().unwrap();

							// Mark setup as complete
							SDCard::mark_setup_complete();

							// Store the result
							if let Ok(mut result) = WIZARD_RESULT.lock() {
								*result = Some(SetupResult::SetupComplete(
									address.to_string(),
								));
							}
						}
					}
				});

				// Cancelled callback
				ui.on_cancelled(move || {
					if let Ok(mut result) = WIZARD_RESULT.lock() {
						*result = Some(SetupResult::Cancelled);
					}
				});

				// Run the UI
				match ui.run() {
					Ok(_) => {
						// Return the result
						if let Ok(result) = WIZARD_RESULT.lock() {
							match result.clone() {
								Some(SetupResult::SetupComplete(address)) => {
									SetupResult::SetupComplete(address)
								}
								Some(SetupResult::Cancelled) => {
									SetupResult::Cancelled
								}
								_ => {
									log::error!(
										"No valid result from setup wizard"
									);
									SetupResult::Cancelled
								}
							}
						} else {
							log::error!("Failed to lock result mutex");
							SetupResult::Cancelled
						}
					}
					Err(e) => {
						log::error!(
							"Error running Slint setup wizard: {:?}",
							e
						);
						SetupResult::Cancelled
					}
				}
			}
			Err(e) => {
				log::error!("Error creating Slint setup wizard: {:?}", e);
				SetupResult::Cancelled
			}
		}
	}
}
