#include "libtropic_esp32.h"
#include "libtropic_hal.h"
#include "tropic.h"
#include "spi.h"
#include <Arduino.h>

// Include the libtropic library
extern "C"
{
#include "libtropic.h"
}

// Default factory keys - same as in the example code
// These would normally be stored securely, but for development
// we're using the default factory test keys from the example
static const uint8_t HOST_PRIVATE_KEY[32] = {
	0xd0, 0x99, 0x92, 0xb1, 0xf1, 0x7a, 0xbc, 0x4d,
	0xb9, 0x37, 0x17, 0x68, 0xa2, 0x7d, 0xa0, 0x5b,
	0x18, 0xfa, 0xb8, 0x56, 0x13, 0xa7, 0x84, 0x2c,
	0xa6, 0x4c, 0x79, 0x10, 0xf2, 0x2e, 0x71, 0x6b};
static const uint8_t HOST_PUBLIC_KEY[32] = {
	0xe7, 0xf7, 0x35, 0xba, 0x19, 0xa3, 0x3f, 0xd6,
	0x73, 0x23, 0xab, 0x37, 0x26, 0x2d, 0xe5, 0x36,
	0x08, 0xca, 0x57, 0x85, 0x76, 0x53, 0x43, 0x52,
	0xe1, 0x8f, 0x64, 0xe6, 0x13, 0xd3, 0x8d, 0x54};

// Local variables
static bool libtropic_initialized = false;
static lt_handle_t global_handle = {0};	   // Persistent handle for all operations
static bool secure_session_active = false; // Track if we have an active secure session

// Configuration constants
#define RESET_DELAY_MS 100		 // Delay after hardware reset
#define TROPIC_REQ_ID_RESET 0x03 // Reset_Req command ID

extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

// Send a hardware reset command to the device using the libtropic SDK
static bool reset_device(void)
{
	// No need to create a temporary handle, we use the global handle
	// which should be initialized in libtropic_init before calling this

	debug_println(2, "Sending reset command via SDK...");

	// Use the SDK reboot function - this is the clean SDK way
	// to reset the device rather than using direct SPI
	lt_ret_t result = lt_reboot(&global_handle, 0); // Boot bank 0

	if (result != LT_OK)
	{
		debug_println(0, "Reset failed");
		return false;
	}

	// Wait for device to complete reset
	debug_println(2, "Waiting for device to complete reset...");
	lt_hal_delay_ms(RESET_DELAY_MS * 5);

	debug_println(2, "Reset procedure completed");
	return true;
}

uint32_t libtropic_get_chip_id(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	debug_println(1, "Getting chip ID using libtropic API...");

	// First, check if the device is attached using the direct SPI test
	if (!libtropic_is_attached())
	{
		debug_println(0, "Tropic device not attached");
		return 0;
	}

	debug_println(1, "Tropic device is attached, proceeding with chip ID retrieval");

	// Simplified implementation following the STM32 reference
	uint32_t chip_id = 0;
	lt_ret_t result;
	uint8_t chip_id_buffer[LT_L2_GET_INFO_CHIP_ID_SIZE] = {0};

	// Get the chip ID directly
	result = lt_get_info_chip_id(&global_handle, chip_id_buffer, sizeof(chip_id_buffer));

	if (result == LT_OK)
	{
		// Convert the first 4 bytes to a uint32_t
		chip_id = (chip_id_buffer[0] << 24) | (chip_id_buffer[1] << 16) |
				  (chip_id_buffer[2] << 8) | chip_id_buffer[3];

		char debug_buffer[64];
		sprintf(debug_buffer, "Tropic chip ID: 0x%08X", chip_id);
		debug_println(1, debug_buffer);
	}
	else
	{
		char debug_buffer[64];
		sprintf(debug_buffer, "Failed to get chip ID, error code: %d", result);
		debug_println(0, debug_buffer);
	}

	return chip_id;
}

bool libtropic_ping(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	debug_println(2, "Pinging TROPIC device using libtropic API...");

	bool success = false;

	// NOTE: This function requires an active session
	// Session management should be handled by the Rust driver
	// before calling this function

	// Create ping message
	uint8_t out_message[43] = "This is a test ping message from TROPIC01";
	uint8_t in_message[43] = {0};

	// Ping the device using global handle
	lt_ret_t result = lt_ping(&global_handle, out_message, in_message, sizeof(out_message));
	if (result == LT_OK)
	{
		debug_println(2, "Ping successful - device responded properly");
		success = true;

		// Check if ping echo matched our message
		bool message_matches = true;
		for (int i = 0; i < sizeof(out_message); i++)
		{
			if (in_message[i] != out_message[i])
			{
				message_matches = false;
				break;
			}
		}

		if (message_matches)
		{
			debug_println(2, "Ping echo matched our message exactly");
		}
		else
		{
			debug_println(1, "Ping response received but didn't match our message");
		}
	}
	else
	{
		debug_println(0, "Ping failed");
		success = false;
	}

	return success;
}

bool libtropic_get_random(uint8_t *buffer, uint32_t length)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	if (buffer == NULL || length == 0)
	{
		debug_println(0, "Invalid buffer or length");
		return false;
	}

	debug_println(2, "Getting random data using libtropic API...");

	bool success = false;

	// NOTE: This function requires an active session
	// Session management should be handled by the Rust driver
	// before calling this function

	// The libtropic library has a limit on the number of random bytes that can be requested at once
	// Split large requests into chunks
	uint32_t remaining = length;
	uint32_t offset = 0;
	bool all_chunks_succeeded = true;
	lt_ret_t result;

	while (remaining > 0)
	{
		uint16_t chunk_size = (remaining > RANDOM_VALUE_GET_LEN_MAX) ? RANDOM_VALUE_GET_LEN_MAX : remaining;

		result = lt_random_get(&global_handle, buffer + offset, chunk_size);
		if (result != LT_OK)
		{
			debug_println(0, "Failed to get random data (chunk)");
			all_chunks_succeeded = false;
			break;
		}

		remaining -= chunk_size;
		offset += chunk_size;
	}

	success = all_chunks_succeeded;

	// No fallback to HAL - use only the SDK functionality
	if (!success)
	{
		debug_println(1, "Failed to get random data from TROPIC device");
	}
	else
	{
		debug_println(2, "Successfully generated random data using libtropic API");
	}

	return success;
}

bool libtropic_is_attached(void)
{
	// Perform a basic SPI test - send a dummy command and see if we get a response
	// For TROPIC, sending all FFs typically returns something other than FF if the device is present
	uint8_t tx_test[4] = {0xFF, 0xFF, 0xFF, 0xFF};
	uint8_t rx_test[4] = {0};

	lt_hal_cs_low();
	lt_hal_delay_us(100);

	// Send the test bytes
	lt_hal_transfer_bytes(tx_test, rx_test, sizeof(tx_test));

	lt_hal_delay_us(100);
	lt_hal_cs_high();

	// Check if we got a non-FF response on any byte
	// This indicates that a device responded on the SPI bus
	bool device_present = false;
	for (int i = 0; i < sizeof(rx_test); i++)
	{
		if (rx_test[i] != 0xFF)
		{
			device_present = true;
			break;
		}
	}

	if (device_present)
	{
		return true;
	}
	else
	{
		debug_println(1, "No device detected on SPI bus");

		// Mark as not initialized
		libtropic_initialized = false;
		return false;
	}
}

// Implementation with pin parameters
bool libtropic_init()
{
	// Check if already initialized
	if (libtropic_initialized)
	{
		debug_println(1, "Tropic already initialized");
		return true;
	}

	// Initialize the HAL
	if (!lt_hal_init(TROPIC_CS_PIN, TROPIC_GPO_PIN))
	{
		debug_println(0, "Failed to initialize HAL");
		return false;
	}

	// Initialize the persistent global handle that will be used for all operations
	// This is the proper usage of the libtropic API - initialize once and reuse
	lt_ret_t result = lt_init(&global_handle);
	if (result != LT_OK)
	{
		debug_println(0, "Failed to initialize libtropic handle");
		lt_hal_cleanup();
		return false;
	}

	// Mark as initialized
	libtropic_initialized = true;
	debug_println(2, "Tropic initialized successfully");

	return true;
}

/**
 * @brief Starts a secure session with the TROPIC device
 *
 * This function implements a robust session start with proper error handling.
 *
 * @return true if the session was successfully started, false otherwise
 */
bool libtropic_secure_session_start(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	// Don't start a new session if one is already active
	if (secure_session_active)
	{
		debug_println(2, "Secure session already active");
		return true;
	}

	lt_ret_t result;

	uint8_t X509_cert[LT_L2_GET_INFO_REQ_CERT_SIZE] = {0};
	result = lt_get_info_cert(&global_handle, X509_cert, LT_L2_GET_INFO_REQ_CERT_SIZE);
	if (result != LT_OK)
	{
		debug_println(0, "Failed to get device certificate");
		return false;
	}

	uint8_t stpub[32] = {0};
	result = lt_cert_verify_and_parse(X509_cert, LT_L2_GET_INFO_REQ_CERT_SIZE, stpub);
	if (result != LT_OK)
	{
		debug_println(0, "Failed to verify and parse device certificate");
		return false;
	}

	debug_println(2, "Starting secure session...");

	// Start a secure session using the factory keys
	// We pass NULL for STPUB (device public key) to use factory keys
	result = lt_session_start(&global_handle, stpub, (pkey_index_t)0, HOST_PRIVATE_KEY, HOST_PUBLIC_KEY);
	if (result != LT_OK)
	{
		debug_println(0, "Failed to start secure session");
		// Ensure session is marked as inactive
		secure_session_active = false;
		return false;
	}

	// Short delay after starting session to ensure stability
	lt_hal_delay_ms(10);

	debug_println(2, "Secure session started successfully");

	secure_session_active = true;
	return true;
}

/**
 * @brief Ends an active secure session with the TROPIC device
 */
void libtropic_secure_session_end(void)
{
	if (!libtropic_initialized)
	{
		return;
	}

	// Only abort if a session is active
	if (secure_session_active)
	{
		debug_println(2, "Ending secure session...");
		// Abort the session
		lt_session_abort(&global_handle);

		// Short delay after session abort to ensure stability
		lt_hal_delay_ms(10);

		// Clear the session active flag
		secure_session_active = false;
	}
}

void libtropic_cleanup(void)
{
	if (!libtropic_initialized)
	{
		return;
	}

	// Abort any active session first
	if (secure_session_active)
	{
		libtropic_secure_session_end();
	}

	// Clean up the global handle
	lt_deinit(&global_handle);

	// Clean up the HAL
	lt_hal_cleanup();

	libtropic_initialized = false;
	debug_println(2, "Tropic cleaned up");
}
