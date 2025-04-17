//! Setup Wizard Module
//!
//! This module provides a setup wizard for the Bitcoin Hardware Wallet.
pub mod utils;

mod constants;
mod errors;
mod wizard;

// Re-export the main screen and types
pub use constants::*;
pub use wizard::SetupData;
pub use wizard::SetupResult;
pub use wizard::SetupWizardWindow;
