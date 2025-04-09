//! Example modules demonstrating various features

pub mod backtrace_example;
pub mod logging_example;

// Export the main example functions for easy access
pub use backtrace_example::demonstrate_backtrace;
pub use logging_example::{backtrace_example, logging_example, trigger_panic};
