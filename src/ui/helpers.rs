use slint::SharedString;

use crate::ui::SlintMainApp;

/// Helper methods for the SlintMainApp
pub trait SlintMainAppExt {
	/// Show an error message
	fn invoke_show_error(&self, message: SharedString);

	/// Show a confirmation dialog
	#[allow(clippy::too_many_arguments)]
	fn invoke_show_confirmation(
		&self,
		title: SharedString,
		message: SharedString,
		cancel_text: SharedString,
		confirm_text: SharedString,
		cancel_danger: bool,
		confirm_danger: bool,
		dialog_type: SharedString,
	);

	/// Show PIN verification screen
	fn invoke_show_pin_verification(&self);

	/// Show seed phrase screen
	fn invoke_show_seed_phrase(&self);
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
		dialog_type: SharedString,
	) {
		self.invoke_show_confirmation(
			title,
			message,
			cancel_text,
			confirm_text,
			cancel_danger,
			confirm_danger,
			dialog_type,
		);
	}

	fn invoke_show_pin_verification(&self) {
		self.invoke_show_pin_verification();
	}

	fn invoke_show_seed_phrase(&self) {
		self.invoke_show_seed_phrase();
	}
}
