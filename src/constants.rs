#[cfg(debug_assertions)]
pub const DEBUG_MODE: bool = true;
#[cfg(not(debug_assertions))]
pub const DEBUG_MODE: bool = false;

/// Device name
pub(crate) const DEVICE_NAME: &str = "Alloy-PROTO";
/// Enable SD card support
pub(crate) const SD_CARD_ENABLED: bool = cfg!(feature = "sd_card");
/// Size of the heap in bytes
pub(crate) const HEAP_SIZE: usize = 3 * 1024 * 1024;
/// Stack size for the UI thread in bytes
pub(crate) const UI_THREAD_STACK_SIZE: usize = 256 * 1024;
/// Run diagnostics on startup
pub(crate) const RUN_DIAGNOSTICS: bool = false;
/// Setup completion marker file
pub(crate) const SETUP_FILE: &str = "/.setup_completed";
/// Encrypted seed file
pub(crate) const ENCRYPTED_SEED_FILE: &str = "/.encrypted_seed";
/// XPUB file
pub(crate) const XPUB_FILE: &str = "/.xpub";
/// Reset device on boot for testing
pub(crate) const RESET_DEVICE_ON_BOOT: bool = false;
