pub mod colors;
pub mod components;
pub mod home;
pub mod pin_login;
pub mod settings;
pub mod setup_wizard;
pub mod slint_backend;

pub trait Screen<T> {
	/// Display the screen UI
	fn display(&mut self);

	/// Run the screen logic and return the result
	fn run(&mut self) -> Option<T>;
}
