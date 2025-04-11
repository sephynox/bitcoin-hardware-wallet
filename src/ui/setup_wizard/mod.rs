//! Setup Wizard Module
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.
//!
pub mod utils;

mod constants;
//mod pin_creation;
//mod seed_verification;
mod setup_wizard;

// Re-export the main screen and types
pub use constants::*;
pub use setup_wizard::SetupResult;
pub use setup_wizard::SetupWizardScreen;
