#[cfg(debug_assertions)]
pub const DEBUG_MODE: bool = true;
#[cfg(not(debug_assertions))]
pub const DEBUG_MODE: bool = false;

/// Size of the heap in bytes
pub(crate) const HEAP_SIZE: usize = 128 * 1024;
pub(crate) const UI_THREAD_STACK_SIZE: usize = 128 * 1024;

pub(crate) const RUN_DIAGNOSTICS: bool = false;

pub(crate) const SETUP_FILE: &str = "/.setup_completed";
pub(crate) const MNEMONIC_FILE: &str = "/.mnemonic";
