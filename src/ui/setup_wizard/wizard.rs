//! Setup Wizard Orchestrator for Slint UI
//!
//! This module orchestrates the setup wizard process using Slint UI components.
//! Uses a state-based approach to handle screen transitions.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::time::Duration;

use secrecy::SecretBox;
use slint::{ComponentHandle, SharedString};

use crate::core::btc::bip::bip44::WalletConfig;
use crate::core::btc::wallet::BitcoinWallet;
use crate::core::export::{Bip39ExportData, ExportData};
use crate::core::utils::mnemonic;
use crate::ui::slint_backend::ESP32Backend;
use crate::ui::{ScreenType, SlintSetupWizard};
use crate::utils::mutex::Mutex;

/// Enum for word count options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WordCount {
	Twelve = 12,
	TwentyFour = 24,
}

impl TryFrom<u16> for WordCount {
	type Error = &'static str;

	fn try_from(value: u16) -> Result<Self, Self::Error> {
		match value {
			12 => Ok(WordCount::Twelve),
			24 => Ok(WordCount::TwentyFour),
			_ => Err("Invalid word count"),
		}
	}
}

impl From<WordCount> for u16 {
	fn from(count: WordCount) -> Self {
		count as u16
	}
}

pub struct SetupData {
	/// Encrypted seed
	export_data: ExportData,
	/// Wallet
	wallet: BitcoinWallet,
	/// XPUB
	xpub: String,
}

/// Result of the setup wizard
pub enum SetupResult {
	Complete(ExportData),
	Cancelled,
}

/// State for setup process
#[derive(Debug, Default)]
struct SetupState {
	// Word selection state
	word_count: Option<WordCount>,

	// Seed generation state
	mnemonic: Option<Vec<String>>,
	mnemonic_string: Option<String>,

	// Verification state
	word_verification: Option<BTreeMap<String, Option<bool>>>,
	current_word_idx: Option<usize>,
	current_options: Option<Vec<String>>,
	correct_option_idx: Option<usize>,
	is_verified: Option<bool>,
	wallet: Option<BitcoinWallet>,
	encrypted_seed: Option<ExportData>,
	pin: Option<String>,
}

impl SetupState {
	/// Reset state to initial values
	fn reset(&mut self) {
		*self = Self::default();
	}

	/// Generate a mnemonic based on selected word count
	fn generate_mnemonic(&mut self, word_count: u16) -> Result<Vec<String>, String> {
		// Generate mnemonic with selected word count
		let mnemonic_phrase = mnemonic::generate_mnemonic(word_count);
		let mnemonic_string = mnemonic_phrase.to_string();

		// Split into words
		let words: Vec<String> = mnemonic_string
			.split_whitespace()
			.map(|w| w.to_string())
			.collect();

		// Store both formats
		self.mnemonic = Some(words.clone());
		self.mnemonic_string = Some(mnemonic_string);

		// Initialize verification map
		let mut verification = BTreeMap::new();
		for word in &words {
			verification.insert(word.clone(), None);
		}

		self.word_count = Some(WordCount::try_from(word_count)?);
		self.word_verification = Some(verification);

		Ok(words)
	}

	/// Get a random unverified word
	fn get_next_verification_word(&mut self) -> Result<Option<usize>, String> {
		if let (Some(mnemonic), Some(verification)) = (&self.mnemonic, &self.word_verification) {
			// Find all unverified word indices
			let unverified_indices: Vec<usize> = mnemonic
				.iter()
				.enumerate()
				.filter(|(_, word)| {
					verification
						.get(*word)
						.is_none_or(|status| status.is_none())
				})
				.map(|(i, _)| i)
				.collect();

			if !unverified_indices.is_empty() {
				// Select a random unverified word
				let rnd_idx = crate::drivers::random::random_u32() as usize % unverified_indices.len();
				let word_idx = unverified_indices[rnd_idx];

				// Store the current word index
				self.current_word_idx = Some(word_idx);

				Ok(Some(word_idx))
			} else {
				Ok(None) // All words verified
			}
		} else {
			Err("No mnemonic or verification map".to_string())
		}
	}

	/// Generate verification options for a word
	fn generate_verification_options(&mut self, word_idx: usize) -> Option<(Vec<String>, usize)> {
		if let Some(mnemonic) = &self.mnemonic {
			if word_idx >= mnemonic.len() {
				return None;
			}

			// Get correct word
			let correct_word = mnemonic[word_idx].clone();

			// Get random incorrect words (all words except the current one)
			let mut other_words: Vec<String> = mnemonic
				.iter()
				.enumerate()
				.filter(|(i, _)| *i != word_idx)
				.map(|(_, w)| w.clone())
				.collect();

			// Shuffle incorrect words
			for i in (1..other_words.len()).rev() {
				let j = crate::drivers::random::random_u32() as usize % (i + 1);
				other_words.swap(i, j);
			}

			// Take first two incorrect options
			let mut options = vec![correct_word.clone(), other_words[0].clone(), other_words[1].clone()];

			// Shuffle all options
			for i in (1..options.len()).rev() {
				let j = crate::drivers::random::random_u32() as usize % (i + 1);
				options.swap(i, j);
			}

			// Find correct position
			let correct_idx = options
				.iter()
				.position(|w| w == &correct_word)
				.unwrap_or(0);

			// Store current verification state
			self.current_options = Some(options.clone());
			self.correct_option_idx = Some(correct_idx);

			// Log the options for verification
			log::info!("Setting verification options: {:?}, correct: {}", options, correct_idx);

			Some((options, correct_idx))
		} else {
			None
		}
	}

	/// Check if a verification is complete (all words verified correctly)
	fn is_verification_complete(&self) -> bool {
		if super::constants::SKIP_VERIFICATION {
			return true;
		}

		if let Some(verification) = &self.word_verification {
			// Check if all words have been verified correctly
			let all_verified = verification
				.values()
				.all(|status| status.map_or(false, |verified| verified));

			all_verified
		} else {
			false
		}
	}

	/// Set verification complete state
	fn set_verification_complete(&mut self, complete: bool) {
		self.is_verified = Some(complete);
	}

	/// Set the wallet
	fn set_wallet(&mut self, wallet: BitcoinWallet) {
		self.wallet = Some(wallet);
	}

	/// Set the PIN
	fn set_pin(&mut self, pin: String) {
		self.pin = Some(pin);
	}
}

pub struct SetupWizardWindow {
	state: Arc<Mutex<SetupState>>,
}

impl Default for SetupWizardWindow {
	fn default() -> Self {
		Self::new()
	}
}

impl SetupWizardWindow {
	pub fn new() -> Self {
		Self { state: Arc::new(Mutex::new(SetupState::default())) }
	}

	/// Quit the event loop
	pub fn quit() {
		log::debug!("Closing window...");

		// Signal the event loop to quit
		ESP32Backend::signal_quit_event_loop();
	}

	pub fn run(&mut self) -> SetupResult {
		// Create the Slint Setup Wizard UI
		let ui = SlintSetupWizard::new().expect("Failed to create UI");

		// Set up callbacks for word count selection
		let ui_weak = ui.as_weak();
		let state_ptr = Arc::clone(&self.state);
		ui.on_word_count_selected(move |count| {
			log::debug!("Generate mnemonic..");

			let ui = ui_weak
				.upgrade()
				.expect("Failed to upgrade UI");

			// Show loading screen during mnemonic generation
			ui.invoke_show_loading_screen("Please wait...".into(), "Generating mnemonic...".into());

			let state_ptr = Arc::clone(&state_ptr);
			slint::Timer::single_shot(
				// Small delay to allow UI to update
				Duration::from_millis(1000),
				move || {
					let mut mutex_guard = state_ptr
						.try_lock()
						.expect("Failed to lock mutex");
					let words = mutex_guard
						.generate_mnemonic(count as u16)
						.expect("Failed to generate mnemonic");
					// Convert words to slint SharedString for UI
					let shared_words: Vec<SharedString> = words
						.iter()
						.map(|w| {
							w.clone()
								.into()
						})
						.collect();

					log::debug!("Mnemonic generated: {:?}", shared_words.len());

					drop(mutex_guard);

					// Set the words property on the UI
					ui.set_words(slint::ModelRc::from(shared_words.as_slice()));
					// Set the current screen to seed display
					ui.set_current_screen(ScreenType::SeedDisplay);
					// Hide loading screen
					ui.invoke_hide_loading_screen();
				},
			);
		});

		// Add seed generated callback
		let state_ptr = Arc::clone(&self.state);
		let ui_weak = ui.as_weak();
		ui.on_seed_generated(move || {
			log::info!("Seed generated, moving to verification");

			let ui = ui_weak
				.upgrade()
				.expect("Failed to upgrade UI");
			let mut mutex_guard = state_ptr
				.lock()
				.expect("Failed to lock mutex");

			// Get the next word to verify
			// Use match statement for cleaner code flow
			match mutex_guard.get_next_verification_word() {
				Ok(Some(word_idx)) => {
					// Generate options for this word
					let (options, _) = mutex_guard
						.generate_verification_options(word_idx)
						.expect("Failed to generate verification options");
					// Convert options to SharedString for UI
					let option_strings: Vec<SharedString> = options
						.iter()
						.map(|o| {
							o.clone()
								.into()
						})
						.collect();

					// Initialize verification arrays
					let (verified, incorrect) = Self::create_verification_arrays(&mutex_guard);
					let (verified_model, incorrect_model) = Self::bool_arrays_to_slint_models(&verified, &incorrect);

					// Set properties directly on SlintSetupWizard
					ui.set_current_word_index(word_idx as i32);
					ui.set_verification_options(slint::ModelRc::from(option_strings.as_slice()));
					ui.set_verified_words(verified_model);
					ui.set_incorrect_words(incorrect_model);
				}
				Ok(None) => {
					log::info!("All words have been verified");
				}
				Err(e) => {
					panic!("Error getting next verification word: {}", e);
				}
			}

			drop(mutex_guard);

			// Set the current screen to verification
			ui.set_current_screen(ScreenType::SeedVerification);
		});

		// Add option selected callback
		let state_ptr = Arc::clone(&self.state);
		let ui_weak = ui.as_weak();
		ui.on_option_selected(move |option_index| {
			let ui = ui_weak
				.upgrade()
				.expect("Failed to upgrade UI");
			let mut mutex_guard = state_ptr
				.lock()
				.expect("Failed to lock mutex");

			// Extract immutable values first
			let word_idx = match mutex_guard.current_word_idx {
				Some(idx) => idx,
				None => return,
			};

			let mnemonic = match &mutex_guard.mnemonic {
				Some(m) => m.clone(),
				None => return,
			};

			let correct_idx = match mutex_guard.correct_option_idx {
				Some(idx) => idx,
				None => return,
			};

			// Get the current word and check if answer is correct
			let current_word = mnemonic[word_idx].clone();
			let is_correct = option_index as usize == correct_idx;

			// Now update the verification status
			let verification = &mut mutex_guard
				.word_verification
				.as_mut()
				.expect("Verification map not initialized");

			verification.insert(current_word.clone(), Some(is_correct));

			// Update UI with verification status
			let (verified, incorrect) = Self::create_verification_arrays(&mutex_guard);
			let (verified_model, incorrect_model) = Self::bool_arrays_to_slint_models(&verified, &incorrect);

			// Update verification status in UI directly
			ui.set_verified_words(verified_model);
			ui.set_incorrect_words(incorrect_model);

			// Only show error message for incorrect answers
			if !is_correct {
				log::debug!("Incorrect selection");

				ui.invoke_show_popup(
					"Incorrect Selection!".into(),
					"Tip: You must select the correct word in the correct order. \
					The word verification is conducted in a random order. Take \
					note of the word number being verified."
						.into(),
					true,
				);

				// User will tap to dismiss error message
			} else {
				// Check if verification is complete
				if mutex_guard.is_verification_complete() {
					// All words verified, mark as complete
					mutex_guard.set_verification_complete(true);

					drop(mutex_guard);

					// Go to PIN creation screen
					ui.set_current_screen(ScreenType::PinCreation);
				} else {
					// Get next word to verify
					if let Ok(Some(next_word_idx)) = mutex_guard.get_next_verification_word() {
						// Generate options for next word
						let (next_options, _next_correct_idx) = mutex_guard
							.generate_verification_options(next_word_idx)
							.expect("Failed to generate verification options");

						drop(mutex_guard);

						// Convert options to SharedString for UI
						let option_strings: Vec<SharedString> = next_options
							.iter()
							.map(|o| {
								o.clone()
									.into()
							})
							.collect();

						// Reset highlight state before moving to next word
						ui.set_verification_selected_option(-1);
						// Update for the next word
						ui.set_current_word_index(next_word_idx as i32);
						// Update options
						ui.set_verification_options(slint::ModelRc::from(option_strings.as_slice()));
					}
				}
			}
		});

		// Add pin created callback
		let state_ptr = Arc::clone(&self.state);
		let ui_weak = ui.as_weak();
		ui.on_pin_created(move |pin| {
			log::debug!("PIN created successfully: {}", pin);

			let ui = ui_weak
				.upgrade()
				.expect("Failed to upgrade UI");

			// Show loading screen during wallet generation
			ui.invoke_show_loading_screen("Please wait...".into(), "Generating extending key from mnemonic...".into());

			let state_ptr = Arc::clone(&state_ptr);
			slint::Timer::single_shot(
				// Small delay to allow UI to update
				Duration::from_millis(500),
				move || {
					let mut mutex_guard = state_ptr
						.lock()
						.expect("Failed to lock mutex");

					let mnemonic = SecretBox::new(Box::new(
						mutex_guard
							.mnemonic_string
							.as_ref()
							.expect("Mnemonic string not initialized")
							.clone(),
					));

					// Create a wallet
					let config = WalletConfig::new(mnemonic, pin.to_string()).expect("Failed to create config");
					let wallet = BitcoinWallet::try_from(config).expect("Failed to create wallet");

					// Store the wallet in state
					mutex_guard.set_wallet(wallet);
					// Store the PIN in state
					mutex_guard.set_pin(pin.to_string());

					drop(mutex_guard);

					// Set completed and return to home
					ui.set_current_screen(ScreenType::Complete);
					// Hide loading screen
					ui.invoke_hide_loading_screen();
					// Explicitly call setup_completed callback
					ui.invoke_setup_completed();
				},
			);
		});

		// Cancelled callback
		let state_ptr = Arc::clone(&self.state);
		let ui_weak = ui.as_weak();
		ui.on_cancelled(move || {
			log::info!("Setup cancelled by user");

			let ui = ui_weak
				.upgrade()
				.expect("Failed to upgrade UI");
			let mut mutex_guard = state_ptr
				.lock()
				.expect("Failed to lock mutex");

			// Reset the state completely
			mutex_guard.reset();

			drop(mutex_guard);

			// Return to word selection screen
			ui.set_current_screen(ScreenType::WordSelector);
		});

		// Add a handler for when setup is completed
		let state_ptr = Arc::clone(&self.state);
		ui.on_setup_completed(move || {
			log::info!("Setup completed successfully");
			log::debug!("Encrypting seed with PIN...");

			let mut mutex_guard = state_ptr
				.lock()
				.expect("Failed to lock");
			let pin = mutex_guard
				.pin
				.take()
				.expect("PIN not set");
			let mnemonic = mutex_guard
				.mnemonic_string
				.take()
				.expect("Mnemonic not set");
			let encrypted_seed =
				Bip39ExportData::encrypt_mnemonic(mnemonic, pin.as_str()).expect("Failed to encrypt seed");

			// Save encrypted seed to state
			mutex_guard.encrypted_seed = Some(encrypted_seed);

			log::debug!("Seed encrypted successfully!");

			// Small delay for a better experience
			slint::Timer::single_shot(Duration::from_millis(2000), move || {
				// Close the window
				SetupWizardWindow::quit();
			});
		});

		// Add a handler for when setup is cancelled
		let state_ptr = Arc::clone(&self.state);
		ui.on_cancelled(move || {
			// Reset and return to word selection screen
			log::info!("Setup cancelled by user");

			let mut mutex_guard = state_ptr
				.lock()
				.expect("Failed to lock");

			// Reset the state completely
			mutex_guard.reset();

			drop(mutex_guard);

			SetupWizardWindow::quit();
		});

		// Show the UI
		ui.run()
			.expect("Failed to run Setup Wizard UI");

		let mut mutex_guard = self
			.state
			.lock()
			.expect("Failed to lock");
		let encrypted_seed = mutex_guard
			.encrypted_seed
			.take();

		drop(mutex_guard);

		if let Some(encrypted_seed) = encrypted_seed {
			log::info!("Setup complete, returning encrypted seed");
			SetupResult::Complete(encrypted_seed)
		} else {
			log::info!("Setup cancelled, returning cancelled result");
			SetupResult::Cancelled
		}
	}

	/// Create verification tracking arrays for UI
	fn create_verification_arrays(state: &SetupState) -> (Vec<bool>, Vec<bool>) {
		if let (Some(mnemonic), Some(verification)) = (&state.mnemonic, &state.word_verification) {
			// Create arrays for verified and incorrect words
			let mut verified = vec![false; mnemonic.len()];
			let mut incorrect = vec![false; mnemonic.len()];

			// Fill arrays based on verification status
			for (idx, word) in mnemonic
				.iter()
				.enumerate()
			{
				if let Some(Some(status)) = verification.get(word) {
					if *status {
						verified[idx] = true;
					} else {
						incorrect[idx] = true;
					}
				}
			}

			(verified, incorrect)
		} else {
			(Vec::new(), Vec::new())
		}
	}

	/// Convert boolean arrays to Slint UI format
	fn bool_arrays_to_slint_models(
		verified: &[bool],
		incorrect: &[bool],
	) -> (slint::ModelRc<bool>, slint::ModelRc<bool>) {
		// Convert directly to ModelRc<bool> without string conversion
		(slint::ModelRc::from(verified), slint::ModelRc::from(incorrect))
	}
}
