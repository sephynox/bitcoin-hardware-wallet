//! Setup Wizard Orchestrator for Slint UI
//!
//! This module orchestrates the setup wizard process using Slint UI components.
//! Uses a state-based approach to handle screen transitions.

use std::boxed::Box;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use slint::{ComponentHandle, SharedString};

use crate::core::btc::wallet::BitcoinWallet;
use crate::core::utils::mnemonic;
use crate::core::Wallet;
use crate::ui::{ScreenType, SlintSetupWizard};

/// Enum for tracking setup wizard steps
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SetupStep {
	WordSelection,    // User selects 12 or 24 words
	SeedDisplay,      // User views generated words
	SeedVerification, // User verifies knowledge of words
	PinCreation,      // User creates a PIN
	SetupComplete,    // Setup process completed
}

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

/// Result of the setup wizard
pub enum SetupResult {
	Complete(Box<dyn Wallet>),
	SetupComplete(String), // Bitcoin address
	Cancelled,
}

/// State for setup process
#[derive(Debug)]
struct SetupState {
	// Navigation state
	current_step: SetupStep,
	previous_step: Option<SetupStep>,

	// Word selection state
	word_count: Option<WordCount>,

	// Seed generation state
	mnemonic: Option<Vec<String>>,
	mnemonic_string: Option<String>,

	// Verification state
	word_verification: Option<HashMap<String, Option<bool>>>,
	current_word_idx: Option<usize>,
	current_options: Option<Vec<String>>,
	correct_option_idx: Option<usize>,
	is_verified: Option<bool>,
	wallet: Option<Box<dyn Wallet>>,
	pin: Option<String>,
}

impl SetupState {
	/// Reset state to initial values
	fn reset(&mut self) {
		*self = Self::default();
	}

	/// Set current step and store previous
	fn set_step(&mut self, step: SetupStep) {
		self.previous_step = Some(self.current_step);
		self.current_step = step;
	}

	/// Go back to previous step
	fn go_back(&mut self) -> bool {
		if let Some(previous) = self.previous_step {
			self.current_step = previous;
			self.previous_step = None;
			true
		} else {
			false
		}
	}

	/// Generate a mnemonic based on selected word count
	fn generate_mnemonic(
		&mut self,
		word_count: u16,
	) -> Result<Vec<String>, String> {
		// Generate mnemonic with selected word count
		let mnemonic_phrase = mnemonic::generate_mnemonic(word_count);
		let mnemonic_string = mnemonic_phrase.to_string();

		// Split into words
		let words: Vec<String> =
			mnemonic_string.split_whitespace().map(|w| w.to_string()).collect();

		// Store both formats
		self.mnemonic = Some(words.clone());
		self.mnemonic_string = Some(mnemonic_string);

		// Initialize verification map
		let mut verification = HashMap::new();
		for word in &words {
			verification.insert(word.clone(), None);
		}

		self.word_count = Some(WordCount::try_from(word_count)?);
		self.word_verification = Some(verification);

		Ok(words)
	}

	/// Get a random unverified word
	fn get_next_verification_word(&mut self) -> Result<Option<usize>, String> {
		if let (Some(mnemonic), Some(verification)) =
			(&self.mnemonic, &self.word_verification)
		{
			// Find all unverified word indices
			let unverified_indices: Vec<usize> = mnemonic
				.iter()
				.enumerate()
				.filter(|(_, word)| {
					verification
						.get(*word)
						.map_or(true, |status| status.is_none())
				})
				.map(|(i, _)| i)
				.collect();

			if !unverified_indices.is_empty() {
				// Select a random unverified word
				let rnd_idx = crate::drivers::random::random_u32() as usize
					% unverified_indices.len();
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
	fn generate_verification_options(
		&mut self,
		word_idx: usize,
	) -> Option<(Vec<String>, usize)> {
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
			let mut options = vec![
				correct_word.clone(),
				other_words[0].clone(),
				other_words[1].clone(),
			];

			// Shuffle all options
			for i in (1..options.len()).rev() {
				let j = crate::drivers::random::random_u32() as usize % (i + 1);
				options.swap(i, j);
			}

			// Find correct position
			let correct_idx =
				options.iter().position(|w| w == &correct_word).unwrap_or(0);

			// Store current verification state
			self.current_options = Some(options.clone());
			self.correct_option_idx = Some(correct_idx);

			Some((options, correct_idx))
		} else {
			None
		}
	}

	/// Check if a verification is complete (all words verified correctly)
	fn is_verification_complete(&self) -> bool {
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
	fn set_wallet(&mut self, wallet: Box<dyn Wallet>) {
		self.wallet = Some(wallet);
	}
}

impl Default for SetupState {
	fn default() -> Self {
		Self {
			current_step: SetupStep::WordSelection,
			previous_step: None,
			word_count: None,
			wallet: None,
			mnemonic: None,
			mnemonic_string: None,
			word_verification: None,
			current_word_idx: None,
			current_options: None,
			correct_option_idx: None,
			is_verified: None,
			pin: None,
		}
	}
}

pub struct SetupWizardWindow {
	state: Arc<Mutex<SetupState>>,
}

impl SetupWizardWindow {
	pub fn new() -> Self {
		Self {
			state: Arc::new(Mutex::new(SetupState::default())),
		}
	}

	pub fn run(&mut self) -> SetupResult {
		// Create the Slint UI
		match SlintSetupWizard::new() {
			Ok(ui) => {
				// Check if setup is already complete
				let setup_complete = super::utils::is_setup_complete();
				ui.set_setup_complete(setup_complete);

				// Set up callbacks for word count selection
				let ui_weak = ui.as_weak();
				let state_ptr = Arc::clone(&self.state);
				ui.on_word_count_selected(move |count| {
					if let Some(ui) = ui_weak.upgrade() {
						let mut mutex_guard =
							state_ptr.try_lock().expect("Failed to lock mutex");

						// Show loading screen during mnemonic generation
						ui.invoke_show_loading_screen(
							"Please wait...".into(),
							"Generating mnemonic...".into(),
						);

						// TEST only - add a delay to see the loading screen
						unsafe {
							crate::delay_ms(2000);
						}

						if let Ok(words) =
							mutex_guard.generate_mnemonic(count as u16)
						{
							// Convert words to slint SharedString for UI
							let shared_words: Vec<SharedString> = words
								.iter()
								.map(|w| w.clone().into())
								.collect();

							// Set the words property on the UI
							ui.set_words(slint::ModelRc::from(
								shared_words.as_slice(),
							));
							// Set the current screen to seed display
							ui.set_current_screen(ScreenType::SeedDisplay);
						}

						// Hide loading screen
						ui.invoke_hide_loading_screen();

						// Set the current step
						mutex_guard.set_step(SetupStep::SeedDisplay);
					}
				});

				// Add seed generated callback
				let state_ptr = Arc::clone(&self.state);
				let ui_weak = ui.as_weak();
				ui.on_seed_generated(move || {
					if let Some(ui) = ui_weak.upgrade() {
						log::info!("Seed generated, moving to verification");

						let mut mutex_guard =
							state_ptr.lock().expect("Failed to lock mutex");

						// Set the current step
						mutex_guard.set_step(SetupStep::SeedVerification);

						// Get the next word to verify
						// Use match statement for cleaner code flow
						match mutex_guard.get_next_verification_word() {
							Ok(Some(word_idx)) => {
								// Generate options for this word
								if let Some((options, correct_idx)) =
									mutex_guard
										.generate_verification_options(word_idx)
								{
									// Convert options to SharedString for UI
									let option_strings: Vec<SharedString> =
										options
											.iter()
											.map(|o| o.clone().into())
											.collect();

									// Log the options for verification
									log::info!(
											"Setting verification options: {:?}, correct: {}",
											options,
											correct_idx
										);

									// Initialize verification arrays
									let (verified, incorrect) =
										Self::create_verification_arrays(
											&mutex_guard,
										);
									let (verified_model, incorrect_model) =
										Self::bool_arrays_to_slint_models(
											&verified, &incorrect,
										);

									// Set properties directly on SlintSetupWizard
									ui.set_current_word_index(word_idx as i32);
									ui.set_verification_options(
										slint::ModelRc::from(
											option_strings.as_slice(),
										),
									);
									ui.set_verified_words(verified_model);
									ui.set_incorrect_words(incorrect_model);
								} else {
									panic!("Failed to generate verification options");
								}
							}
							Ok(None) => {
								log::info!("All words have been verified");
							}
							Err(e) => {
								panic!(
									"Error getting next verification word: {}",
									e
								);
							}
						}

						drop(mutex_guard);

						// Set the current screen to verification
						ui.set_current_screen(ScreenType::SeedVerification);
					}
				});

				// Add option selected callback
				let state_ptr = Arc::clone(&self.state);
				let ui_weak = ui.as_weak();
				ui.on_option_selected(move |option_index| {
					if let Some(ui) = ui_weak.upgrade() {
						let mut mutex_guard =
							state_ptr.lock().expect("Failed to lock mutex");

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
						if let Some(verification) =
							&mut mutex_guard.word_verification
						{
							verification
								.insert(current_word.clone(), Some(is_correct));

							// Update UI with verification status
							let (verified, incorrect) =
								Self::create_verification_arrays(&mutex_guard);
							let (verified_model, incorrect_model) =
								Self::bool_arrays_to_slint_models(
									&verified, &incorrect,
								);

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
									note of the word number being verified.".into(),
									true,
								);

								// User will tap to dismiss error message
								// The touch area in the overlay will set show-message to false
							} else {
								// Check if verification is complete
								if mutex_guard.is_verification_complete() {
									// Show loading screen during wallet generation
									ui.invoke_show_loading_screen(
										"Please wait...".into(),
										"Generating extending key from mnemonic...".into()
									);

									// All words verified, mark as complete
									mutex_guard.set_verification_complete(true);

									if let Some(mnemonic_string) =
										&mutex_guard.mnemonic_string
									{
										// Create a wallet from the mnemonic
										let mut wallet = BitcoinWallet::from(
											mnemonic_string.as_str(),
										);

										// Get a bitcoin address
										if let Ok(_address) =
											wallet.get_new_address()
										{
											// Create wallet and get address
											mutex_guard
												.set_wallet(Box::new(wallet));

											// Move to PIN creation instead of Complete
											mutex_guard.set_step(
												SetupStep::PinCreation,
											);

											// Go to PIN creation screen
											ui.set_current_screen(
												ScreenType::PinCreation,
											);
										}

										drop(mutex_guard);

										// Hide loading screen
										ui.invoke_hide_loading_screen();

										return;
									}
								} else {
									// Get next word to verify
									if let Ok(Some(next_word_idx)) =
										mutex_guard.get_next_verification_word()
									{
										// Generate options for next word
										if let Some((
											next_options,
											_next_correct_idx,
										)) = mutex_guard
											.generate_verification_options(
												next_word_idx,
											) {
											// Convert options to SharedString for UI
											let option_strings: Vec<
												SharedString,
											> = next_options
												.iter()
												.map(|o| o.clone().into())
												.collect();

											// Reset highlight state before moving to next word
											ui.set_verification_selected_option(-1);

											// Set new word index and options in UI directly
											drop(mutex_guard);

											// Update for the next word
											ui.set_current_word_index(
												next_word_idx as i32,
											);
											ui.set_verification_options(
												slint::ModelRc::from(
													option_strings.as_slice(),
												),
											);

											return;
										}
									}
								}
							}
						}
					}
				});

				// Add pin created callback
				let state_ptr = Arc::clone(&self.state);
				let ui_weak = ui.as_weak();
				ui.on_pin_created(move |pin| {
					if let Some(ui) = ui_weak.upgrade() {
						log::info!("PIN created successfully");

						let mut mutex_guard =
							state_ptr.lock().expect("Failed to lock mutex");

						// Store the PIN in state
						mutex_guard.pin = Some(pin.to_string());

						// Set the current step
						mutex_guard.set_step(SetupStep::SetupComplete);

						drop(mutex_guard);

						// Set completed and return to home
						ui.set_current_screen(ScreenType::Complete);
					}
				});

				// Cancelled callback
				let state_ptr = Arc::clone(&self.state);
				let ui_weak = ui.as_weak();
				ui.on_cancelled(move || {
					if let Some(ui) = ui_weak.upgrade() {
						log::info!("Setup cancelled by user");

						let mut mutex_guard =
							state_ptr.lock().expect("Failed to lock mutex");

						// Reset the state completely
						mutex_guard.reset();

						drop(mutex_guard);

						// Return to word selection screen
						ui.set_current_screen(ScreenType::WordSelector);
					}
				});

				// Create a result channel to communicate the final result
				let (sender, receiver) =
					std::sync::mpsc::channel::<SetupResult>();

				// Add a handler for when setup is completed
				let sender_clone = sender.clone();
				let state_ptr = Arc::clone(&self.state);
				ui.on_setup_completed(move || {
					let mutex_guard =
						state_ptr.lock().expect("Failed to lock mutex");

					// Get the PIN from state
					if let Some(pin) = &mutex_guard.pin {
						// Send the completed result
						let _ = sender_clone
							.send(SetupResult::SetupComplete(pin.clone()));
					}
				});

				// Add a handler for when setup is cancelled
				let sender_clone = sender.clone();
				ui.on_cancelled(move || {
					// Send the cancelled result
					let _ = sender_clone.send(SetupResult::Cancelled);
				});

				// Run the UI (this will block until the UI is closed)
				match ui.run() {
					Ok(_) => {
						// Try to get the result from the channel
						match receiver.try_recv() {
							Ok(result) => result,
							_ => {
								// Default to cancelled if no result was sent
								log::info!("No explicit result received, defaulting to Cancelled");
								SetupResult::Cancelled
							}
						}
					}
					Err(e) => {
						log::error!("Error running UI: {:?}", e);
						SetupResult::Cancelled
					}
				}
			}
			Err(e) => {
				log::error!("Error creating UI: {:?}", e);
				SetupResult::Cancelled
			}
		}
	}

	/// Create verification tracking arrays for UI
	fn create_verification_arrays(
		state: &SetupState,
	) -> (Vec<bool>, Vec<bool>) {
		if let (Some(mnemonic), Some(verification)) =
			(&state.mnemonic, &state.word_verification)
		{
			// Create arrays for verified and incorrect words
			let mut verified = vec![false; mnemonic.len()];
			let mut incorrect = vec![false; mnemonic.len()];

			// Fill arrays based on verification status
			for (idx, word) in mnemonic.iter().enumerate() {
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
		(
			slint::ModelRc::from(verified),
			slint::ModelRc::from(incorrect),
		)
	}
}
