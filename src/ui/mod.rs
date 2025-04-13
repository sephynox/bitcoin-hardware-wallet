pub mod colors;
pub mod main;
pub mod settings;
pub mod setup_wizard;
pub mod slint_backend;
pub mod test;

// Include the Slint UI components
slint::include_modules!();
