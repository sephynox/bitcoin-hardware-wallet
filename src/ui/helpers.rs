use slint::SharedString;

use crate::ui::SlintMainApp;

/// Helper methods for the SlintMainApp
pub trait SlintMainAppExt {
	/// Show an error message
	fn invoke_show_error(&self, message: SharedString);

	/// Show a confirmation dialog
	fn invoke_show_confirmation(
		&self,
		title: SharedString,
		message: SharedString,
		cancel_text: SharedString,
		confirm_text: SharedString,
		cancel_danger: bool,
		confirm_danger: bool,
	);
}

impl SlintMainAppExt for SlintMainApp {
	fn invoke_show_error(&self, message: SharedString) {
		self.invoke_show_error(message);
	}

	fn invoke_show_confirmation(
		&self,
		title: SharedString,
		message: SharedString,
		cancel_text: SharedString,
		confirm_text: SharedString,
		cancel_danger: bool,
		confirm_danger: bool,
	) {
		self.invoke_show_confirmation(title, message, cancel_text, confirm_text, cancel_danger, confirm_danger);
	}
}
