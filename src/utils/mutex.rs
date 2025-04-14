// Conditional Mutex implementation that uses std::sync::Mutex when the std feature is enabled
// and spin::Mutex when it's not.

#[cfg(feature = "std")]
pub use std::sync::Mutex;

#[cfg(not(feature = "std"))]
pub use spin::Mutex;

// Re-export MutexGuard based on which implementation we're using
#[cfg(feature = "std")]
pub use std::sync::MutexGuard;

#[cfg(not(feature = "std"))]
pub use spin::MutexGuard;
