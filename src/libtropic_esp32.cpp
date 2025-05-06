#include "libtropic_esp32.h"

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

// Send a standard reboot command to the device using the libtropic SDK
bool libtropic_reset_device(void)
{
	debug_println(2, "Sending standard reset command via SDK...");

	// Use the SDK reboot function with standard reboot mode
	lt_ret_t result = lt_reboot(&global_handle, LT_L2_STARTUP_ID_REBOOT);
	if (result != LT_OK)
	{
		char debug_buffer[64];
		sprintf(debug_buffer, "Reset failed with error code: %d", result);
		debug_println(0, debug_buffer);
		return false;
	}

	// Wait for the device to stabilize after reset
	lt_port_delay(&global_handle, 1000); // 1 second delay

	debug_println(2, "Reset procedure completed");
	return true;
}

// Send a maintenance mode reset command to the device
bool libtropic_reset_device_maintenance(void)
{
	debug_println(2, "Sending maintenance mode reset command via SDK...");

	lt_init(&global_handle);

	// Use the SDK reboot function with maintenance mode
	lt_ret_t result = lt_reboot(&global_handle, LT_L2_STARTUP_ID_MAINTENANCE);
	if (result != LT_OK)
	{
		char debug_buffer[64];
		sprintf(debug_buffer, "Maintenance mode reset failed with error code: %d", result);
		debug_println(0, debug_buffer);
		return false;
	}

	// Wait longer for the device to stabilize in maintenance mode
	lt_port_delay(&global_handle, 2000); // 2 second delay

	debug_println(2, "Maintenance mode reset procedure completed");
	return true;
}

/**
 * @brief Attempt a factory initialization of the TROPIC chip
 *
 * This function attempts to initialize the chip with factory settings that
 * disable security sensors to prevent alarm mode. It's based on the hardware
 * wallet example's session_initial function.
 *
 * @return true if successful, false otherwise
 */
bool libtropic_factory_init(void)
{
	debug_println(2, "Attempting factory initialization to recover from alarm mode...");

	// Try to create session with factory default H0 keys
	debug_println(2, "Attempting to establish session with factory H0 keys...");

	// Define minimal configuration object to disable security sensors
	debug_println(2, "Preparing minimal configuration with disabled sensors...");
	struct lt_config_t config = {.obj = {
									 // CFG_START_UP: Enable maintenance mode, disable boot checks
									 (CONFIGURATION_OBJECTS_CFG_START_UP_MBIST_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_START_UP_RNGTEST_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_START_UP_MAINTENANCE_ENA_MASK |
									  CONFIGURATION_OBJECTS_CFG_START_UP_CPU_FW_VERIFY_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_START_UP_SPECT_FW_VERIFY_DIS_MASK),

									 // CFG_SLEEP_MODE: Enable sleep mode
									 (CONFIGURATION_OBJECTS_CFG_SLEEP_MODE_SLEEP_MODE_EN_MASK),

									 // CFG_SENSORS: DISABLE ALL SENSORS to prevent alarm mode
									 (CONFIGURATION_OBJECTS_CFG_SENSORS_PTRNG0_TEST_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_PTRNG1_TEST_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_OSCILLATOR_MON_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_SHIELD_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_VOLTAGE_MON_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_GLITCH_DET_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_TEMP_SENS_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_LASER_DET_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_EM_PULSE_DET_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_CPU_ALERT_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_PIN_VERIF_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_SCB_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_CPB_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_ECC_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_R_MEM_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_EKDB_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_I_MEM_BIT_FLIP_DIS_MASK |
									  CONFIGURATION_OBJECTS_CFG_SENSORS_PLATFORM_BIT_FLIP_DIS_MASK),
								 }};

	// First try to do a hardware-level reset to get the chip into a clean state
	debug_println(2, "Performing initial hardware reset before session attempt...");
	lt_port_reset_target(&global_handle);
	lt_port_delay(&global_handle, 1000); // 1 second delay after reset

	// Try to establish a session with factory default keys
	lt_ret_t ret = verify_chip_and_start_secure_session(&global_handle, (uint8_t *)HOST_PRIVATE_KEY, (uint8_t *)HOST_PUBLIC_KEY, 0);
	if (ret != LT_OK)
	{
		debug_println(0, "Could not establish secure session with factory keys");
		lt_deinit(&global_handle);
		return false;
	}

	debug_println(2, "Secure session established, attempting to write configuration...");

	// Attempt to write the configuration objects individually
	debug_println(2, "Writing CFG_START_UP object (index 0)...");
	ret = lt_r_config_write(&global_handle, (CONFIGURATION_OBJECTS_REGS)0, config.obj[0]); // Index 0 = CFG_START_UP
	if (ret != LT_OK)
	{
		debug_println(0, "Failed to write CFG_START_UP configuration object");
		lt_session_abort(&global_handle);
		lt_deinit(&global_handle);
		return false;
	}

	debug_println(2, "Writing CFG_SLEEP_MODE object (index 1)...");
	ret = lt_r_config_write(&global_handle, (CONFIGURATION_OBJECTS_REGS)1, config.obj[1]); // Index 1 = CFG_SLEEP_MODE
	if (ret != LT_OK)
	{
		debug_println(0, "Failed to write CFG_SLEEP_MODE configuration object");
		lt_session_abort(&global_handle);
		lt_deinit(&global_handle);
		return false;
	}

	debug_println(2, "Writing CFG_SENSORS object (index 2)...");
	ret = lt_r_config_write(&global_handle, (CONFIGURATION_OBJECTS_REGS)2, config.obj[2]); // Index 2 = CFG_SENSORS
	if (ret != LT_OK)
	{
		debug_println(0, "Failed to write CFG_SENSORS configuration object");
		lt_session_abort(&global_handle);
		lt_deinit(&global_handle);
		return false;
	}

	debug_println(2, "Configuration written successfully");

	// Reboot the device to apply the new configuration
	debug_println(2, "Rebooting TROPIC to apply configuration...");
	ret = lt_reboot(&global_handle, LT_L2_STARTUP_ID_REBOOT);
	if (ret != LT_OK)
	{
		debug_println(0, "Failed to reboot device after configuration");
		lt_session_abort(&global_handle);
		lt_deinit(&global_handle);
		return false;
	}

	// Wait for the device to stabilize
	lt_port_delay(&global_handle, 2000); // 2 second delay

	// Clean up
	lt_deinit(&global_handle);

	debug_println(2, "Factory initialization completed successfully");
	return true;
}
uint32_t libtropic_get_chip_id(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	debug_println(1, "Getting chip ID using direct SPI approach...");

	// First, check if the device is attached using the direct SPI test
	if (!libtropic_is_attached())
	{
		debug_println(0, "Tropic device not attached");
		return 0;
	}

	debug_println(1, "Tropic device is attached, proceeding with chip ID retrieval");

	// Use our dedicated function to get the chip ID directly via SPI
	uint8_t chip_id[LT_L2_GET_INFO_CHIP_ID_SIZE];
	lt_ret_t result = lt_get_info_chip_id(&global_handle, chip_id, LT_L2_GET_INFO_CHIP_ID_SIZE);

	// Convert first 4 bytes to uint32_t
	uint32_t id_value = 0;
	if (result == LT_OK)
	{
		// Combine first 4 bytes into a uint32_t
		id_value = (uint32_t)chip_id[0] << 24 |
				   (uint32_t)chip_id[1] << 16 |
				   (uint32_t)chip_id[2] << 8 |
				   (uint32_t)chip_id[3];

		char debug_buffer[64];
		sprintf(debug_buffer, "Tropic chip ID: 0x%08X", id_value);
		debug_println(1, debug_buffer);
	}
	else
	{
		debug_println(0, "Failed to get valid chip ID");
	}

	return id_value;
}

/**
 * @brief Get the RISCV firmware version from the Tropic secure element
 *
 * This function retrieves the RISCV firmware version from the Tropic secure element
 * using direct SPI commands.
 *
 * @return uint32_t The RISCV firmware version, or 0 if the operation failed
 */
uint32_t libtropic_get_riscv_fw_version(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	debug_println(1, "Getting RISCV firmware version using direct SPI approach...");

	// First, check if the device is attached
	if (!libtropic_is_attached())
	{
		debug_println(0, "Tropic device not attached");
		return 0;
	}

	debug_println(1, "Tropic device is attached, proceeding with RISCV firmware version retrieval");

	uint8_t fw_version[LT_L2_GET_INFO_RISCV_FW_SIZE];
	// Use our dedicated function to get the RISCV firmware version directly via SPI
	lt_ret_t result = lt_get_info_riscv_fw_ver(&global_handle, fw_version, LT_L2_GET_INFO_RISCV_FW_SIZE);

	uint32_t version_value = 0;
	if (result == LT_OK)
	{
		// Convert the 4 bytes to a uint32_t
		version_value = (uint32_t)fw_version[0] << 24 |
						(uint32_t)fw_version[1] << 16 |
						(uint32_t)fw_version[2] << 8 |
						(uint32_t)fw_version[3];

		char debug_buffer[64];
		sprintf(debug_buffer, "Tropic RISCV firmware version: 0x%08X", version_value);
		debug_println(1, debug_buffer);
	}
	else
	{
		debug_println(0, "Failed to get valid RISCV firmware version");
	}

	return version_value;
}

/**
 * @brief Get the SPECT firmware version from the Tropic secure element
 *
 * This function retrieves the SPECT firmware version from the Tropic secure element
 * using direct SPI commands.
 *
 * @return uint32_t The SPECT firmware version, or 0 if the operation failed
 */
uint32_t libtropic_get_spect_fw_version(void)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return 0;
	}

	debug_println(1, "Getting SPECT firmware version using direct SPI approach...");

	// First, check if the device is attached
	if (!libtropic_is_attached())
	{
		debug_println(0, "Tropic device not attached");
		return 0;
	}

	debug_println(1, "Tropic device is attached, proceeding with SPECT firmware version retrieval");

	// Use our dedicated function to get the SPECT firmware version directly via SPI
	uint8_t fw_version[LT_L2_GET_INFO_SPECT_FW_SIZE];
	lt_ret_t result = lt_get_info_spect_fw_ver(&global_handle, fw_version, LT_L2_GET_INFO_SPECT_FW_SIZE);

	uint32_t version_value = 0;
	if (result == LT_OK)
	{
		// Convert the 4 bytes to a uint32_t
		version_value = (uint32_t)fw_version[0] << 24 |
						(uint32_t)fw_version[1] << 16 |
						(uint32_t)fw_version[2] << 8 |
						(uint32_t)fw_version[3];

		char debug_buffer[64];
		sprintf(debug_buffer, "Tropic SPECT firmware version: 0x%08X", version_value);
		debug_println(1, debug_buffer);
	}
	else
	{
		debug_println(0, "Failed to get valid SPECT firmware version");
	}

	return version_value;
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
	// Perform a basic SPI test - try to get the chip ID
	uint8_t chip_id[LT_L2_GET_INFO_CHIP_ID_SIZE];

	lt_ret_t result = lt_get_info_chip_id(&global_handle, chip_id, LT_L2_GET_INFO_CHIP_ID_SIZE);
	if (result != LT_OK || chip_id[0] == 0 || chip_id[0] == 0xFF)
	{
		char debug_buffer[64];
		sprintf(debug_buffer, "Failed to get chip ID: %s", lt_ret_verbose(result));
		debug_println(1, debug_buffer);

		sprintf(debug_buffer, "Chip ID: 0x%02X", chip_id[0]);
		debug_println(1, debug_buffer);

		debug_println(1, "Tropic device not attached");
		return false;
	}
	else
	{
		debug_println(1, "Tropic device attached and responding");
		return true;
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

	// Initialize the persistent global handle
	debug_println(1, "Initializing libtropic handle...");

	lt_ret_t result = lt_init(&global_handle);
	if (result != LT_OK)
	{
		debug_println(0, "Failed to initialize libtropic handle");
		return false;
	}

	debug_println(1, "Tropic initialized successfully");

	// Mark as initialized
	libtropic_initialized = true;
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

	debug_println(2, "Starting secure session...");

	// Try to parse the certificate to get the device public key
	lt_ret_t result = verify_chip_and_start_secure_session(&global_handle, (uint8_t *)HOST_PRIVATE_KEY, (uint8_t *)HOST_PUBLIC_KEY, 0);
	if (result != LT_OK)
	{
		char debug_buffer[64];
		sprintf(debug_buffer, "Failed to start secure session: %s", lt_ret_verbose(result));
		debug_println(0, debug_buffer);
		return false;
	}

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

		// Clear the session active flag
		secure_session_active = false;
	}
}

/**
 * @brief Get the X.509 certificate from the Tropic secure element
 *
 * This function retrieves the X.509 certificate from the Tropic secure element
 * using direct SPI commands. The certificate is stored in the provided buffer.
 *
 * @param cert_buffer Buffer to store the certificate
 * @param buffer_size Size of the buffer
 * @return true if successful, false otherwise
 */
bool libtropic_get_cert(uint8_t *cert_buffer, uint16_t buffer_size)
{
	if (!libtropic_initialized)
	{
		debug_println(0, "Tropic not initialized");
		return false;
	}

	if (cert_buffer == NULL || buffer_size < 128)
	{
		debug_println(0, "Invalid buffer or buffer too small");
		return false;
	}

	debug_println(1, "Getting X.509 certificate using direct SPI approach...");

	// First, check if the device is attached
	if (!libtropic_is_attached())
	{
		debug_println(0, "Tropic device not attached");
		return false;
	}

	debug_println(1, "Tropic device is attached, proceeding with certificate retrieval");

	// Use our dedicated function to get the certificate directly via SPI
	lt_ret_t result = lt_get_info_cert(&global_handle, cert_buffer, buffer_size);
	bool success = (result == LT_OK);

	if (!success)
	{
		debug_println(0, "Failed to get X.509 certificate");
	}
	else
	{
		debug_println(1, "Successfully retrieved X.509 certificate");
	}

	return success;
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

	libtropic_initialized = false;
	debug_println(2, "Tropic cleaned up");
}
