#ifndef LIBTROPIC_ESP32_H
#define LIBTROPIC_ESP32_H

#include <stdint.h>
#include <stdbool.h>
#include <Arduino.h>
#include "spi.h"

extern "C"
{
#include "libtropic.h"
#include "libtropic_common.h"
#include "libtropic_port.h"
}

#ifdef __cplusplus
extern "C"
{
#endif

	/**
	 * @brief Initialize the libtropic library for ESP32
	 *
	 * @param cs_pin The GPIO pin to use for chip select
	 * @param gpo_pin The GPIO pin to use for GPO (General Purpose Output)
	 * @return true if initialization was successful, false otherwise
	 */
	bool libtropic_init(void);

	/**
	 * @brief Check if the Tropic secure element is attached
	 *
	 * @return true if the Tropic secure element is attached, false otherwise
	 */
	bool libtropic_is_attached(void);

	/**
	 * @brief Send a ping command to the Tropic secure element
	 *
	 * @return true if the ping was successful, false otherwise
	 */
	bool libtropic_ping(void);

	/**
	 * @brief Get the chip ID of the Tropic secure element
	 *
	 * @return The chip ID, or 0 if the chip ID could not be read
	 */
	uint32_t libtropic_get_chip_id(void);

	/**
	 * @brief Get the RISCV firmware version of the Tropic secure element
	 *
	 * @return The RISCV firmware version, or 0 if the version could not be read
	 */
	uint32_t libtropic_get_riscv_fw_version(void);

	/**
	 * @brief Get the SPECT firmware version of the Tropic secure element
	 *
	 * @return The SPECT firmware version, or 0 if the version could not be read
	 */
	uint32_t libtropic_get_spect_fw_version(void);

	/**
	 * @brief Get random bytes from the Tropic secure element
	 *
	 * @param buffer Buffer to store the random bytes
	 * @param length Number of random bytes to get
	 * @return true if the random bytes were successfully generated, false otherwise
	 */
	bool libtropic_get_random(uint8_t *buffer, uint32_t length);

	/**
	 * @brief Start a secure session with the Tropic secure element
	 *
	 * Implements the verify_chip_and_start_secure_session approach from
	 * the libtropic hello_world example. This verifies the chip identity
	 * and establishes a secure session using factory keys.
	 *
	 * @return true if the session was started successfully, false otherwise
	 */
	bool libtropic_secure_session_start(void);

	/**
	 * @brief End an active secure session with the Tropic secure element
	 *
	 * This will abort any active session and clean up associated resources.
	 * It's safe to call even if no session is active.
	 */
	void libtropic_secure_session_end(void);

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
	bool libtropic_get_cert(uint8_t *cert_buffer, uint16_t buffer_size);

	/**
	 * @brief Start a secure session with the Tropic secure element using direct SPI commands
	 *
	 * This function establishes a secure channel with the Tropic secure element
	 * using direct SPI commands instead of the libtropic API.
	 *
	 * @param host_pub_key The host's ephemeral X25519 public key (32 bytes)
	 * @param key_slot The pairing key slot to use (0-3)
	 * @param device_pub_key Buffer to store the device's ephemeral public key (32 bytes)
	 * @param auth_tag Buffer to store the authentication tag (16 bytes)
	 * @return true if successful, false otherwise
	 */
	bool libtropic_direct_session_start(const uint8_t *host_pub_key, uint8_t key_slot, uint8_t *device_pub_key, uint8_t *auth_tag);

	/**
	 * @brief Reset the Tropic secure element using standard reboot mode
	 *
	 * This function sends a reset command to the device using the libtropic SDK.
	 * It's used to recover from error states, particularly alarm mode.
	 *
	 * @return true if the reset was successful, false otherwise
	 */
	bool libtropic_reset_device(void);

	/**
	 * @brief Reset the Tropic secure element using maintenance mode
	 *
	 * This function sends a reset command in maintenance mode, which may help
	 * recover from more severe error states when standard reset fails.
	 *
	 * @return true if the maintenance mode reset was successful, false otherwise
	 */
	bool libtropic_reset_device_maintenance(void);

	/**
	 * @brief Clean up resources used by the libtropic library
	 */
	void libtropic_cleanup(void);

	/**
	 * @brief Hardware reset function for TROPIC chip recovery
	 *
	 * This function performs a hardware-level reset of the TROPIC device
	 * using the port layer implementation. It's used as a fallback when
	 * software reset methods fail during alarm mode recovery.
	 *
	 * @param h Chip's handle
	 * @return LT_OK if reset was successful, otherwise error code
	 */
	lt_ret_t lt_port_reset_target(lt_handle_t *h);

#ifdef __cplusplus
}
#endif

#endif /* LIBTROPIC_ESP32_H */
