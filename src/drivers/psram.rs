// PSRAM driver module for ESP32-S3
// Provides utilities for working with external PSRAM memory

use core::sync::atomic::{AtomicBool, Ordering};

// External functions for PSRAM management
extern "C" {
	// ESP-IDF heap capabilities API
	pub fn heap_caps_free(ptr: *mut u8);
	pub fn heap_caps_get_free_size(caps: u32) -> usize;
	pub fn heap_caps_get_total_size(caps: u32) -> usize;

	// ESP-IDF SPIRAM functions
	pub fn esp_spiram_get_size() -> usize;
	pub fn esp_spiram_init() -> i32;

	// Arduino-style PSRAM functions
	pub fn ps_malloc(size: usize) -> *mut u8;
	pub fn ps_calloc(n: usize, size: usize) -> *mut u8;
	pub fn psramInit() -> bool;
	pub fn psramFound() -> bool;

	pub fn debug_println(level: u8, msg: *const u8);
}

// SPIRAM capability flag for external RAM
pub const MALLOC_CAP_SPIRAM: u32 = 1 << 4; // 0x10

// Track if PSRAM has been initialized
static PSRAM_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Main driver for PSRAM functionality
pub struct PSRAM;

impl Default for PSRAM {
	fn default() -> Self {
		Self::new()
	}
}

impl PSRAM {
	/// Create a new PSRAM driver instance and initialize PSRAM
	pub fn new() -> Self {
		// Only initialize once
		if !PSRAM_INITIALIZED.load(Ordering::Relaxed) {
			// Initialize PSRAM
			PSRAM::init();
		}

		PSRAM
	}

	/// Initialize PSRAM
	pub fn init() -> bool {
		if PSRAM_INITIALIZED.load(Ordering::Relaxed) {
			return true;
		}

		// Initialize PSRAM using ESP-IDF API
		// let result = unsafe { esp_spiram_init() == 0 };
		// Initialize PSRAM using Arduino API
		let result = unsafe { psramInit() };

		if result {
			PSRAM_INITIALIZED.store(true, Ordering::Relaxed);
			true
		} else {
			false
		}
	}

	/// Check if PSRAM is available and working
	pub fn is_available(&self) -> bool {
		// Try a small allocation to verify PSRAM works
		unsafe {
			let test_size = 1024; // 1KB test allocation
			let test_ptr = ps_malloc(test_size);
			let is_working = !test_ptr.is_null();

			// Free the test allocation if successful
			if is_working {
				heap_caps_free(test_ptr);
			}

			is_working
		}
	}

	/// Check if PSRAM is found using Arduino API
	pub fn is_found(&self) -> bool {
		unsafe { psramFound() }
	}

	/// Get total PSRAM size reported by ESP-IDF
	pub fn total_size(&self) -> usize {
		unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) }
	}

	/// Get available PSRAM size reported by ESP-IDF
	pub fn available_size(&self) -> usize {
		unsafe { heap_caps_get_free_size(MALLOC_CAP_SPIRAM) }
	}

	/// Allocate memory from PSRAM using ps_malloc
	pub fn allocate(&self, size: usize) -> *mut u8 {
		if size == 0 {
			return core::ptr::null_mut();
		}

		unsafe { ps_malloc(size) }
	}

	/// Allocate and zero-initialize memory from PSRAM using ps_calloc
	pub fn allocate_zeroed(&self, n: usize, size: usize) -> *mut u8 {
		if n == 0 || size == 0 {
			return core::ptr::null_mut();
		}

		unsafe { ps_calloc(n, size) }
	}

	/// Free PSRAM memory allocation
	///
	/// # Safety
	///
	/// This function is unsafe because it dereferences a raw pointer.
	/// The caller must ensure that the pointer is valid and was previously
	/// allocated by this PSRAM allocator.
	pub unsafe fn free(&self, ptr: *mut u8) {
		if !ptr.is_null() {
			heap_caps_free(ptr);
		}
	}

	/// Runs a comprehensive test of PSRAM functionality
	pub fn test_psram(&self) {
		log::info!("=== PSRAM TEST ===");

		// Initialize PSRAM explicitly for testing
		log::debug!("Initializing PSRAM...");
		let psram_init_result = PSRAM::init();

		if psram_init_result {
			log::debug!("PSRAM initialized successfully");
		} else {
			log::warn!("PSRAM initialization failed");
		}

		// Check ESP-IDF reported PSRAM
		let esp_idf_total = self.total_size();
		let esp_idf_available = self.available_size();

		if esp_idf_available > 0 {
			log::debug!(
				"ESP-IDF reports {}KB PSRAM ({}KB available)",
				esp_idf_total / 1024,
				esp_idf_available / 1024
			);
		} else {
			log::warn!("ESP-IDF reports no PSRAM available");
		}

		// Check if PSRAM is actually working (regardless of ESP-IDF reports)
		let is_available = self.is_available();
		if is_available {
			log::info!("PSRAM allocation test successful");
		} else {
			log::error!("❌ PSRAM allocation test failed");
			return;
		}

		// Test allocation with multiple sizes
		log::info!("Testing PSRAM allocations with different sizes...");

		// Allocation test sizes (in KB)
		let test_sizes = [1, 4, 16, 64, 256, 1024]; // 1KB to 1MB

		for &size_kb in &test_sizes {
			let size = size_kb * 1024;
			log::debug!("Testing {}KB allocation...", size_kb);

			// Allocate buffer
			let buffer = self.allocate(size);
			if buffer.is_null() {
				log::error!("❌ Failed to allocate {}KB from PSRAM", size_kb);
				continue;
			}

			log::debug!("✅ Successfully allocated {}KB", size_kb);

			// Test writing to the buffer
			unsafe {
				// Fill with a pattern: 0xAA, 0xBB, 0xCC, ...
				for i in 0..size {
					*buffer.add(i) = 0xAA + (i % 26) as u8;
				}

				// Verify the pattern
				let mut test_passed = true;
				for i in 0..size {
					if *buffer.add(i) != (0xAA + (i % 26) as u8) {
						test_passed = false;
						log::error!(
							"❌ Memory verification failed at offset {}",
							i
						);
						break;
					}
				}

				if test_passed {
					log::info!(
						"✅ Memory verification passed for {}KB",
						size_kb
					);
				}

				// Free the buffer
				self.free(buffer);
				log::debug!("Buffer freed");
			}
		}

		log::info!("PSRAM test completed");
	}
}

/// A buffer allocated in PSRAM for optimal memory usage
pub struct PsramBuffer<T> {
	ptr: *mut T,
	len: usize,
}

impl<T> PsramBuffer<T> {
	/// Create a new buffer allocated in PSRAM
	/// Returns None if allocation fails
	pub fn new(size: usize) -> Option<Self> {
		let type_size = core::mem::size_of::<T>();
		let bytes_needed = size * type_size;

		if bytes_needed == 0 {
			return None;
		}

		log::info!("Allocating {}KB PSRAM buffer", bytes_needed / 1024);

		// Initialize PSRAM if needed
		PSRAM::init();

		// Allocate from PSRAM using ps_calloc (already zeros memory)
		unsafe {
			let buffer_ptr = ps_calloc(size, type_size) as *mut T;

			if buffer_ptr.is_null() {
				log::error!("❌ ps_calloc failed! Cannot allocate buffer");
				return None;
			}

			Some(Self {
				ptr: buffer_ptr,
				len: size,
			})
		}
	}

	/// Get a mutable slice to the buffer contents
	pub fn as_slice_mut(&mut self) -> &mut [T] {
		unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
	}

	/// Get an immutable slice to the buffer contents
	pub fn as_slice(&self) -> &[T] {
		unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
	}

	/// Get the size of the buffer in elements
	pub fn len(&self) -> usize {
		self.len
	}

	/// Check if the buffer is empty
	pub fn is_empty(&self) -> bool {
		self.len == 0
	}
}

impl<T> Drop for PsramBuffer<T> {
	fn drop(&mut self) {
		if !self.ptr.is_null() {
			unsafe {
				heap_caps_free(self.ptr as *mut u8);
			}
		}
	}
}

/// Utility functions for working with PSRAM
pub struct PsramUtils;

impl PsramUtils {
	/// Initialize PSRAM
	pub fn init() -> bool {
		PSRAM::init()
	}

	/// Check if PSRAM is available
	pub fn is_available() -> bool {
		unsafe { psramFound() }
	}

	/// Get total PSRAM size
	pub fn total_size() -> usize {
		// First try using the heap capabilities API
		let size = unsafe { esp_spiram_get_size() };

		// If that returns 0, use a fallback method
		if size == 0 && Self::is_available() {
			log::warn!("esp_spiram_get_size returned 0, using fallback");

			// For ESP32-S3, we can assume 8MB if PSRAM is available
			// This is a fallback and might not be accurate for all configurations
			return 8 * 1024 * 1024; // 8MB
		}

		size
	}

	/// Get available PSRAM size
	pub fn available_size() -> usize {
		let free_size = unsafe { heap_caps_get_free_size(MALLOC_CAP_SPIRAM) };

		// If that returns 0 but PSRAM is available, use a fallback
		if free_size == 0 && Self::is_available() {
			log::warn!("heap_caps_get_free_size returned 0, using fallback");

			// This is a very rough estimate - we assume most of the PSRAM is free
			// minus what we've allocated for the heap
			let total = Self::total_size();
			if total > crate::constants::HEAP_SIZE {
				return total - crate::constants::HEAP_SIZE;
			}
		}

		free_size
	}
}

// Safety: Send is safe because we manage the raw pointer ourselves and ensure exclusive access
unsafe impl<T> Send for PsramBuffer<T> {}

// Safety: Sync is safe because we ensure exclusive access to the buffer through &mut self in as_slice_mut
unsafe impl<T> Sync for PsramBuffer<T> {}
