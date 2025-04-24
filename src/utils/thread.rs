// Conditional Thread implementation that uses std::thread when the std
// feature is enabled and FreeRTOS tasks when it's not.

#[cfg(feature = "std")]
use std::thread as std_thread;

// Re-export JoinHandle based on which implementation we're using
#[cfg(feature = "std")]
pub use std::thread::JoinHandle;

#[cfg(not(feature = "std"))]
pub struct JoinHandle<T> {
	task_handle: esp_idf_sys::TaskHandle_t,
	_phantom: core::marker::PhantomData<T>,
}

/// Thread builder for creating and configuring threads
pub struct Builder {
	name: Option<String>,
	stack_size: Option<usize>,
}

impl Default for Builder {
	fn default() -> Self {
		Self::new()
	}
}

impl Builder {
	/// Create a new thread builder with default configuration
	pub fn new() -> Self {
		Builder { name: None, stack_size: None }
	}

	/// Set the name of the thread
	pub fn name(mut self, name: String) -> Self {
		self.name = Some(name);
		self
	}

	/// Set the stack size of the thread
	pub fn stack_size(mut self, stack_size: usize) -> Self {
		self.stack_size = Some(stack_size);
		self
	}

	/// Spawn a new thread with the given function
	pub fn spawn<F, T>(self, f: F) -> Result<JoinHandle<T>, ThreadError>
	where
		F: FnOnce() -> T,
		F: Send + 'static,
		T: Send + 'static,
	{
		#[cfg(feature = "std")]
		{
			let mut builder = std_thread::Builder::new();

			if let Some(name) = self.name {
				builder = builder.name(name);
			}

			if let Some(stack_size) = self.stack_size {
				builder = builder.stack_size(stack_size);
			}

			builder
				.spawn(f)
				.map_err(|e| ThreadError::SpawnError(e.to_string()))
		}

		#[cfg(not(feature = "std"))]
		{
			// FreeRTOS implementation
			use alloc::boxed::Box;
			use esp_idf_sys::{xTaskCreate, TaskHandle_t};

			// Default stack size if not specified
			let stack_size = self
				.stack_size
				.unwrap_or(4096);

			// Default name if not specified
			let name = self
				.name
				.unwrap_or_else(|| "task".to_string());
			let name_cstr =
				alloc::ffi::CString::new(name).map_err(|_| ThreadError::SpawnError("Invalid task name".to_string()))?;

			// Box the closure and its return value
			let task_data = Box::new(TaskData { function: Box::new(f), result: None });

			// Convert the Box to a raw pointer
			let task_data_ptr = Box::into_raw(task_data) as *mut core::ffi::c_void;

			// Create the task handle
			let mut task_handle: TaskHandle_t = core::ptr::null_mut();

			// Create the task
			let result = unsafe {
				xTaskCreate(
					Some(task_trampoline::<F, T>),
					name_cstr.as_ptr(),
					stack_size as u32,
					task_data_ptr,
					5, // Priority (1-24, higher number = higher priority)
					&mut task_handle as *mut TaskHandle_t,
				)
			};

			if result != 0 {
				Ok(JoinHandle { task_handle, _phantom: core::marker::PhantomData })
			} else {
				// Clean up the boxed data if task creation failed
				unsafe {
					let _ = Box::from_raw(task_data_ptr as *mut TaskData<F, T>);
				}
				Err(ThreadError::SpawnError("Failed to create task".to_string()))
			}
		}
	}
}

#[cfg(not(feature = "std"))]
struct TaskData<F, T> {
	function: Box<F>,
	result: Option<T>,
}

#[cfg(not(feature = "std"))]
extern "C" fn task_trampoline<F, T>(arg: *mut core::ffi::c_void)
where
	F: FnOnce() -> T,
{
	unsafe {
		let task_data = arg as *mut TaskData<F, T>;
		let function = &mut (*task_data).function;
		let result = function();
		(*task_data).result = Some(result);

		// Task is complete, can delete itself
		esp_idf_sys::vTaskDelete(core::ptr::null_mut());
	}
}

#[cfg(not(feature = "std"))]
impl<T> JoinHandle<T> {
	/// Wait for the thread to finish and return its result
	pub fn join(self) -> Result<T, ThreadError> {
		// In FreeRTOS, we would need to implement a way to wait for the task to
		// complete and retrieve its result. This is a simplified implementation.
		Err(ThreadError::JoinError("Join not fully implemented for FreeRTOS".to_string()))
	}
}

/// Get the current thread
pub fn current() -> Thread {
	#[cfg(feature = "std")]
	{
		Thread { inner: std_thread::current() }
	}

	#[cfg(not(feature = "std"))]
	{
		Thread { handle: unsafe { esp_idf_sys::xTaskGetCurrentTaskHandle() } }
	}
}

/// Thread struct representing a thread
#[cfg(feature = "std")]
pub struct Thread {
	inner: std_thread::Thread,
}

#[cfg(not(feature = "std"))]
pub struct Thread {
	handle: esp_idf_sys::TaskHandle_t,
}

impl Thread {
	/// Get the thread ID
	pub fn id(&self) -> ThreadId {
		#[cfg(feature = "std")]
		{
			ThreadId {
				inner: self
					.inner
					.id(),
			}
		}

		#[cfg(not(feature = "std"))]
		{
			ThreadId { handle: self.handle }
		}
	}

	/// Get the thread name
	pub fn name(&self) -> Option<&str> {
		#[cfg(feature = "std")]
		{
			self.inner
				.name()
		}

		#[cfg(not(feature = "std"))]
		{
			// FreeRTOS implementation - would need to store names separately
			None
		}
	}
}

/// Thread ID struct
#[cfg(feature = "std")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThreadId {
	inner: std_thread::ThreadId,
}

#[cfg(not(feature = "std"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThreadId {
	handle: esp_idf_sys::TaskHandle_t,
}

/// Thread error enum
#[derive(Debug)]
pub enum ThreadError {
	SpawnError(String),
	JoinError(String),
}

impl core::fmt::Display for ThreadError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			ThreadError::SpawnError(msg) => {
				write!(f, "Thread spawn error: {}", msg)
			}
			ThreadError::JoinError(msg) => {
				write!(f, "Thread join error: {}", msg)
			}
		}
	}
}

#[cfg(feature = "std")]
impl std::error::Error for ThreadError {}

// FreeRTOS constants
#[cfg(not(feature = "std"))]
const portTICK_PERIOD_MS: u32 = 10;

/// Spawn a new thread with the given name and function
///
/// This is a convenience function that creates a thread with a default stack
/// size and the specified name.
///
/// # Arguments
///
/// * `name` - The name of the thread
/// * `f` - The function to run in the thread
///
/// # Returns
///
/// A `JoinHandle` that can be used to wait for the thread to finish
pub fn spawn<F, T>(name: &str, f: F) -> Result<JoinHandle<T>, ThreadError>
where
	F: FnOnce() -> T,
	F: Send + 'static,
	T: Send + 'static,
{
	Builder::new()
		.name(name.to_string())
		.spawn(f)
}
