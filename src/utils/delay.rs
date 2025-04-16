use alloc::time::Duration;

/// Sleep the current thread for the specified duration
pub fn sleep(duration: Duration) {
	#[cfg(feature = "std")]
	{
		std::thread::sleep(duration);
	}

	#[cfg(not(feature = "std"))]
	{
		// FreeRTOS implementation
		let ms = duration.as_millis() as u32;
		unsafe {
			esp_idf_sys::vTaskDelay(ms / portTICK_PERIOD_MS);
		}
	}
}
