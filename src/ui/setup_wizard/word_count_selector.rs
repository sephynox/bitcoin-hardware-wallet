//! Word Count Selector Screen using Slint
//!
//! This screen allows the user to select the number of words for their seed phrase.

use lazy_static::lazy_static;
use slint::ComponentHandle;
use std::sync::Mutex;

use super::utils::is_setup_complete;

use crate::ui::SlintWordCountSelector;

/// Result of the setup wizard
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MnemonicType {
	Words24,
	Words12,
	Cancel,
}

// Store the user's selection in a global
lazy_static! {
	static ref SELECTOR_RESULT: Mutex<Option<MnemonicType>> = Mutex::new(None);
}

/// Word Count Selector Screen using Slint
pub struct SlintWordSelector {
	ui: SlintWordCountSelector,
}

impl SlintWordSelector {
	/// Creates a new word count selector screen
	pub fn new() -> Result<Self, slint::PlatformError> {
		// Reset the result
		if let Ok(mut result) = SELECTOR_RESULT.lock() {
			*result = None;
		}

		// Create the UI
		let ui = SlintWordCountSelector::new()?;

		// Set up properties
		let setup_complete = is_setup_complete();
		ui.set_setup_complete(setup_complete);

		// Set up callbacks
		ui.on_select_words_24(|| {
			log::debug!("24-word button clicked");
			if let Ok(mut result) = SELECTOR_RESULT.lock() {
				*result = Some(MnemonicType::Words24);
			}
		});

		ui.on_select_words_12(|| {
			log::debug!("12-word button clicked");
			if let Ok(mut result) = SELECTOR_RESULT.lock() {
				*result = Some(MnemonicType::Words12);
			}
		});

		ui.on_cancel(|| {
			log::debug!("Cancel button clicked");
			if let Ok(mut result) = SELECTOR_RESULT.lock() {
				*result = Some(MnemonicType::Cancel);
			}
		});

		Ok(Self { ui })
	}

	/// Run the selector UI and return the user's selection
	pub fn run(&self) -> Result<MnemonicType, slint::PlatformError> {
		// Show and run the UI
		self.ui.run()?;

		// Return the selected value or default to Cancel
		let result = if let Ok(result) = SELECTOR_RESULT.lock() {
			result.unwrap_or(MnemonicType::Cancel)
		} else {
			log::error!("Failed to lock result mutex");
			MnemonicType::Cancel
		};

		Ok(result)
	}
}

/// The traditional API for compatibility with existing code
pub struct WordCountSelector {}

impl WordCountSelector {
	/// Creates a new word count selector screen
	/// This maintains API compatibility with the old implementation
	pub fn new() -> Self {
		Self {}
	}

	/// Runs the word count selector screen
	/// This launches the Slint UI and returns the user's selection
	pub fn run(&self) -> MnemonicType {
		match SlintWordSelector::new() {
			Ok(selector) => match selector.run() {
				Ok(result) => result,
				Err(e) => {
					log::error!("Error running word count selector: {}", e);
					MnemonicType::Cancel
				}
			},
			Err(e) => {
				log::error!("Failed to create SlintWordSelector: {}", e);
				MnemonicType::Cancel
			}
		}
	}
}
