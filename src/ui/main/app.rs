use alloc::rc::Rc;
use alloc::sync::Arc;

use slint::ComponentHandle;

use crate::ui::main::home::HomeManager;
use crate::ui::main::login::LoginManager;
use crate::ui::main::receive::ReceiveManager;
use crate::ui::main::settings::SettingsManager;
use crate::ui::main::sign::SignManager;
use crate::ui::{AppState, SlintMainApp};
use crate::{CAMERA, FLASH_LED, LCD, TOUCH, WALLET};

/// Main application window manager
pub struct MainAppWindow {
	/// Non-thread-safe reference to the UI
	ui: Rc<SlintMainApp>,
	home_manager: Arc<HomeManager>,
	login_manager: Arc<LoginManager>,
	settings_manager: SettingsManager,
	receive_manager: Arc<ReceiveManager>,
	sign_manager: Arc<SignManager>,
}

impl MainAppWindow {
	/// Create a new main application window
	pub fn new() -> Result<Self, slint::PlatformError> {
		let ui = Rc::new(SlintMainApp::new().unwrap());
		let wallet = Arc::clone(&WALLET);
		let camera = Arc::clone(&CAMERA);
		let flash = Arc::clone(&FLASH_LED);
		let lcd = Arc::clone(&LCD);
		let touch = Arc::clone(&TOUCH);

		// Create managers
		let login_manager = Arc::new(LoginManager::new(wallet.clone()));
		let home_manager = Arc::new(HomeManager::new(wallet.clone()));
		let receive_manager = Arc::new(ReceiveManager::new(wallet.clone()));
		let sign_manager = Arc::new(SignManager::new(wallet.clone(), camera, flash, lcd, touch));
		let settings_manager = SettingsManager::new(wallet);

		Ok(Self { ui, home_manager, login_manager, settings_manager, receive_manager, sign_manager })
	}

	/// Initialize the window and set up event handlers
	pub fn init(&mut self) {
		// Set up PIN verification handler
		self.login_manager
			.setup_pin_handler(&self.ui);

		// Set up settings button handler
		let ui_weak = self
			.ui
			.as_weak();

		// Set up settings navigation - entering settings screen
		self.ui
			.on_settings_clicked(move || {
				// Switch to settings state
				let ui = ui_weak.unwrap();
				ui.set_current_state(AppState::Settings);
			});

		// Set up settings navigation - returning from settings screen
		let ui_weak = self
			.ui
			.as_weak();
		self.ui
			.on_settings_back_clicked(move || {
				// Switch back to home state
				let ui = ui_weak.unwrap();
				ui.set_current_state(AppState::Home);
			});

		// Note: Send button handler is set up in the sign_manager
		// Note: Receive button handler is set up in the receive_manager

		// Set up all screen handlers
		self.home_manager
			.setup(&self.ui);
		self.settings_manager
			.setup(&self.ui);
		self.receive_manager
			.setup(&self.ui);
		self.sign_manager
			.setup(&self.ui);

		// Check wallet existence and set appropriate state
		self.login_manager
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
