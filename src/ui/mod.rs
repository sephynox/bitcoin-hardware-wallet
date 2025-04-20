pub mod colors;
pub mod helpers;
pub mod main;
pub mod setup_wizard;
pub mod slint_backend;
pub mod utils;

pub use helpers::SlintMainAppExt;

// Include the Slint UI components
slint::include_modules!();
