pub mod colors;
pub mod components;
pub mod home;
pub mod pin_login;
pub mod settings;
pub mod setup_wizard;
pub mod slint_backend;
pub mod test;

// Include the Slint UI components
slint::include_modules!();
