#include "tropic.h"

// Debug function
extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

// Local variables
static bool secure_element_initialized = false;

// Timeout configuration
#define READY_WAIT_TIMEOUT_MS 10000 // Increased timeout to 10 seconds
#define READY_WAIT_NO_TIMEOUT 0		// Special value to indicate no timeout

/**
 * Ensures the device is ready before executing an operation
 *
 * @param bypass_ready_check Not used in STM32 reference implementation (kept for API compatibility)
 * @return Always returns true (device is considered ready)
 */
static bool ensure_device_ready(bool bypass_ready_check)
{
	if (!secure_element_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	// TODO Ensure transaction is not already in progress

	// Always return true (device is considered ready)
	return true;
}

/**
 * Original ensure_device_ready function for backward compatibility
 */
static bool ensure_device_ready(void)
{
	return ensure_device_ready(false);
}

// Initialize the Tropic secure element
bool secure_element_init(void)
{
	if (secure_element_initialized)
	{
		debug_println(1, "Tropic already initialized");
		return true;
	}

	// Initialize the libtropic ESP32 wrapper
	if (!libtropic_init())
	{
		debug_println(0, "Failed to initialize libtropic ESP32 wrapper");
		return false;
	}

	secure_element_initialized = true;
	return true;
}

// Deinitialize the Tropic secure element
void secure_element_deinit(void)
{
	if (!secure_element_initialized)
	{
		return;
	}

	// Clean up the libtropic ESP32 wrapper
	libtropic_cleanup();

	secure_element_initialized = false;
	debug_println(2, "Tropic deinitialized");
}

// Send ping command to check if Tropic is responsive
bool secure_element_ping(void)
{
	if (!secure_element_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_ping();
}

// Get the chip ID of the Tropic secure element
uint32_t secure_element_get_chip_id(void)
{
	if (!secure_element_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_get_chip_id();
}

// Get the RISCV firmware version of the Tropic secure element
uint32_t secure_element_get_fw_version(void)
{
	if (!secure_element_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_get_riscv_fw_version();
}

// Check if the Tropic secure element is attached
bool secure_element_is_attached(void)
{
	// If not initialized, try to initialize
	if (!secure_element_initialized)
	{
		if (!secure_element_init())
		{
			debug_println(0, "Failed to initialize Tropic");
			return false;
		}
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_is_attached();
}

// Begin a transaction with the Tropic secure element
// This implements the approach from the hello_world example
bool secure_element_transaction_begin(void)
{
	if (!secure_element_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	debug_println(2, "Beginning transaction with secure session...");

	// First start a secure session following the hello_world example
	if (!libtropic_secure_session_start())
	{
		debug_println(0, "Failed to start secure session for transaction");
		return false;
	}

	return true;
}

// End a transaction with the Tropic secure element
// This ends the secure session
void secure_element_transaction_end(void)
{
	if (!secure_element_initialized)
	{
		return;
	}

	debug_println(2, "Ending transaction and secure session...");

	// End the secure session
	libtropic_secure_session_end();

	// Short delay after transaction to ensure device has time to process
	delayMs(1);
}
