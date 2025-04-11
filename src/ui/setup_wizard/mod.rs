//! Setup Wizard Module
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.
//!
pub mod utils;

mod constants;
mod pin_creation;
mod seed_phrase_display;
mod seed_verification;
mod setup_screen;
mod setup_wizard;
mod word_count_selector;

// Re-export the main screen and types
pub use constants::*;
pub use seed_phrase_display::SetupResult;
pub use setup_screen::SetupWizardScreen;
pub use setup_wizard::SlintSetupWizard;
pub use word_count_selector::MnemonicType;
