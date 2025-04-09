//! Setup Wizard Module
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.

mod constants;
mod word_count_selector;
mod seed_phrase_display;
mod seed_verification;
mod setup_screen;

// Re-export the main screen and types
pub use constants::*;
pub use setup_screen::SetupWizardScreen;
pub use word_count_selector::MnemonicType;
pub use seed_phrase_display::SetupResult;
