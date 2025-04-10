//! Common UI constants for the setup wizard

use crate::utils::colors::{BLACK, GREEN, RED, WHITE};

// Colors
pub const COLOR_BACKGROUND: u16 = BLACK;
pub const COLOR_BUTTON: u16 = 0x18E3; // Dark grey
pub const COLOR_BUTTON_PRESSED: u16 = 0x3186; // Light grey
pub const COLOR_BUTTON_TEXT: u16 = WHITE;
pub const COLOR_SUCCESS: u16 = GREEN;
pub const COLOR_ERROR: u16 = RED;
pub const COLOR_TITLE: u16 = WHITE;

/// Skip the seed phrase verification step during wallet setup
pub const SKIP_VERIFICATION: bool = false;
