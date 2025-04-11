//! Seed Phrase Display Screen using Slint
//!
//! This screen displays the generated seed phrase to the user.

use lazy_static::lazy_static;
use slint::ComponentHandle;
use std::sync::Mutex;

use crate::drivers::random;
use bdk_wallet::keys::bip39::Mnemonic;

use crate::ui::SlintSeedPhraseDisplay;

/// Result of the setup wizard
#[derive(Debug, Clone, PartialEq)]
pub enum SetupResult {
	Generated(String),
	Verified,
	PinCreated(String, String), // (mnemonic, pin)
	SetupComplete(String),      // Bitcoin address
	Cancelled,
}

// Store the user's selection in a global
lazy_static! {
	static ref DISPLAY_RESULT: Mutex<Option<SetupResult>> = Mutex::new(None);
}

/// Seed Phrase Display Screen using Slint
pub struct SlintSeedDisplay {
	ui: SlintSeedPhraseDisplay,
	mnemonic: String,
	word_count: u16,
}

impl SlintSeedDisplay {
	/// Creates a new seed phrase display screen
	pub fn new(word_count: u16) -> Result<Self, slint::PlatformError> {
		// Reset the result
		if let Ok(mut result) = DISPLAY_RESULT.lock() {
			*result = None;
		}

		// Generate a new mnemonic
		let mnemonic = Self::generate_mnemonic(word_count);
		let mnemonic_string = mnemonic.to_string();

		// Split the mnemonic into words for the UI
		let words: Vec<String> =
			mnemonic_string.split_whitespace().map(|w| w.to_string()).collect();

		// Create the UI - Slint components don't take constructor parameters
		// We need to instantiate the UI and then set properties
		let ui = SlintSeedPhraseDisplay::new()?;

		// Set the words and word count properties
		let shared_words: Vec<slint::SharedString> =
			words.into_iter().map(|w| w.into()).collect();
		ui.set_words(slint::ModelRc::from(shared_words.as_slice()));
		ui.set_word_count(word_count as i32);

		// Set up callbacks
		ui.on_continue_clicked({
			let mnemonic = mnemonic_string.clone();
			move || {
				log::debug!("Continue button clicked");
				if let Ok(mut result) = DISPLAY_RESULT.lock() {
					*result = Some(SetupResult::Generated(mnemonic.clone()));
				}
			}
		});

		ui.on_back_clicked(|| {
			log::debug!("Back button clicked");
			if let Ok(mut result) = DISPLAY_RESULT.lock() {
				*result = Some(SetupResult::Cancelled);
			}
		});

		Ok(Self {
			ui,
			mnemonic: mnemonic_string,
			word_count,
		})
	}

	/// Run the display UI and return the user's selection
	pub fn run(&self) -> Result<SetupResult, slint::PlatformError> {
		// Show and run the UI
		self.ui.run()?;

		// Return the selected value or default to Cancelled
		let result = if let Ok(result) = DISPLAY_RESULT.lock() {
			result.clone().unwrap_or(SetupResult::Cancelled)
		} else {
			log::error!("Failed to lock result mutex");
			SetupResult::Cancelled
		};

		Ok(result)
	}

	/// Generates a new mnemonic with the specified word count
	fn generate_mnemonic(word_count: u16) -> Mnemonic {
		// Determine the entropy size based on word count
		// 16 bytes (128 bits) for 12 words
		// 32 bytes (256 bits) for 24 words
		let entropy_size = match word_count {
			12 => 16,
			24 => 32,
			_ => 32, // Default to 24 words
		};

		// Generate random entropy
		let mut entropy = [0u8; 32]; // Max size
		let entropy_slice = &mut entropy[0..entropy_size];

		// Fill with random data
		for byte in entropy_slice.iter_mut() {
			*byte = random::random_u32() as u8;
		}

		// Log the entropy size to verify
		log::debug!(
			"Using entropy_slice of size {} for {}-word mnemonic",
			entropy_slice.len(),
			word_count
		);

		// Use a separate scope to limit the lifetime of temporary objects
		let mnemonic_result = { Mnemonic::from_entropy(entropy_slice) };

		match mnemonic_result {
			Ok(mnemonic) => {
				// Log the first few words of the mnemonic for debugging
				let mnemonic_str = mnemonic.to_string();
				let words: Vec<&str> =
					mnemonic_str.split_whitespace().collect();
				log::info!(
					"Generated {} word mnemonic (actual words: {})",
					word_count,
					words.len()
				);

				// Log the first few words to verify
				if !words.is_empty() {
					let preview = if words.len() > 3 {
						format!(
							"{}... (and {} more)",
							words[0..3].join(" "),
							words.len() - 3
						)
					} else {
						words.join(" ")
					};
					log::debug!("Mnemonic preview: {}", preview);
				}

				mnemonic
			}
			Err(e) => {
				log::error!("Failed to generate mnemonic: {}", e);
				// Fallback to a default mnemonic (should never happen)
				Mnemonic::from_entropy(&[0; 32]).unwrap()
			}
		}
	}
}

/// The traditional API for compatibility with existing code
pub struct SeedPhraseDisplay {
	word_count: u16,
}

impl SeedPhraseDisplay {
	/// Creates a new seed phrase display screen
	/// This maintains API compatibility with the old implementation
	pub fn new(word_count: u16) -> Self {
		Self { word_count }
	}

	/// Runs the seed phrase display screen
	/// This launches the Slint UI and returns the user's selection
	pub fn run(&self) -> SetupResult {
		match SlintSeedDisplay::new(self.word_count) {
			Ok(display) => match display.run() {
				Ok(result) => result,
				Err(e) => {
					log::error!("Error running seed phrase display: {}", e);
					SetupResult::Cancelled
				}
			},
			Err(e) => {
				log::error!("Failed to create SlintSeedDisplay: {}", e);
				SetupResult::Cancelled
			}
		}
	}
}
