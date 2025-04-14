pub mod colors;
pub mod main;
pub mod setup_wizard;
pub mod slint_backend;
pub mod test;
pub mod utils;

// Include the Slint UI components
slint::include_modules!();
