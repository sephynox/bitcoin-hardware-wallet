use alloc::rc::Rc;
use alloc::sync::Arc;

use slint::ComponentHandle;

use crate::ui::main::home::HomeManager;
use crate::ui::main::login::LoginManager;
use crate::ui::main::settings::SettingsManager;
use crate::ui::{AppState, SlintMainApp, SlintSettings};
use crate::WALLET;

/// Main application window manager
pub struct MainAppWindow {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintMainApp>,
	home_manager: HomeManager,
	pin_manager: LoginManager,
}

impl MainAppWindow {
	/// Create a new main application window
	pub fn new() -> Result<Self, slint::PlatformError> {
		let ui = Rc::new(SlintMainApp::new().unwrap());
		let wallet = Arc::clone(&WALLET);
		let home_manager = HomeManager::new(wallet.clone());
		let pin_manager = LoginManager::new(wallet);

		Ok(Self { ui, home_manager, pin_manager })
	}

	/// Initialize the window and set up event handlers
	pub fn init(&self) {
		// Set up PIN verification handler
		self.pin_manager
			.setup_pin_handler(&self.ui);

		// Set up main screen button handlers
		let wallet_ref = Arc::clone(&WALLET);
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_settings_clicked(move || {
				// Initialize settings manager
				let wallet_ref = Arc::clone(&wallet_ref);
				let settings_manager = SettingsManager::new(wallet_ref);

				// Create UI component
				let settings_ui = SlintSettings::new().unwrap();

				// Initialize settings screen handlers
				settings_manager.setup(&settings_ui);

				// Switch to settings app
				if let Err(e) = settings_manager.run(&settings_ui) {
					log::error!("Error running settings app: {}", e);
				}

				// Explicitly set the state back to Home after settings app is closed
				let ui = ui_weak.unwrap();
				ui.set_current_state(AppState::Home);
			});

		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_send_clicked(move || {
				log::debug!("Send button clicked");
				let _ui = ui_weak.unwrap();
				// TODO: Implement send screen
			});

		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_receive_clicked(move || {
				log::debug!("Receive button clicked");
				let _ui = ui_weak.unwrap();
				// TODO: Implement receive screen
			});

		// Set up home screen handlers
		self.home_manager
			.setup(&self.ui);

		// Check wallet existence and set appropriate state
		self.pin_manager
			.check_wallet_existence(&self.ui);
		self.home_manager
			.init_home_screen(&self.ui);
	}

	/// Run the main application window
	pub fn run(self) -> Result<(), slint::PlatformError> {
		self.ui
			.run()
	}
}
