#include <Arduino.h>
#include "tropic.h"
#include "libtropic_esp32.h"
#include "libtropic_hal.h"

// Debug function
extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

// Local variables
static bool tropic_initialized = false;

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
	if (!tropic_initialized)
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
bool tropic_init(void)
{
	if (tropic_initialized)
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

	tropic_initialized = true;
	return true;
}

// Deinitialize the Tropic secure element
void tropic_deinit(void)
{
	if (!tropic_initialized)
	{
		return;
	}

	// Clean up the libtropic ESP32 wrapper
	libtropic_cleanup();

	tropic_initialized = false;
	debug_println(2, "Tropic deinitialized");
}

// Send ping command to check if Tropic is responsive
bool tropic_ping(void)
{
	if (!tropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_ping();
}

// Get the chip ID of the Tropic secure element
uint32_t tropic_get_chip_id(void)
{
	if (!tropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	// This function is now just a wrapper around the libtropic ESP32 wrapper
	return libtropic_get_chip_id();
}

// Check if the Tropic secure element is attached
bool tropic_is_attached(void)
{
	// If not initialized, try to initialize
	if (!tropic_initialized)
	{
		if (!tropic_init())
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
bool tropic_transaction_begin(void)
{
	if (!tropic_initialized)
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
void tropic_transaction_end(void)
{
	if (!tropic_initialized)
	{
		return;
	}

	debug_println(2, "Ending transaction and secure session...");

	// End the secure session
	libtropic_secure_session_end();

	// Short delay after transaction to ensure device has time to process
	delayMs(1);
}

// Helper function to log data in a consistent format
void tropic_log_data(const char *prefix, uint8_t *data, uint8_t len)
{
	if (!data || len == 0)
	{
		return;
	}

	char debug_msg[100];
	sprintf(debug_msg, "%s", prefix);

	// Log up to the first 8 bytes (or less if len < 8)
	uint8_t display_len = len > 8 ? 8 : len;

	for (int i = 0; i < display_len; i++)
	{
		char byte_str[8];
		sprintf(byte_str, "%02X ", data[i]);
		strcat(debug_msg, byte_str);
	}

	if (len > display_len)
	{
		strcat(debug_msg, "...");
	}

	debug_println(2, debug_msg);
}
