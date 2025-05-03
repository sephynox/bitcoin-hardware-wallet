#ifndef LIBTROPIC_ESP32_H
#define LIBTROPIC_ESP32_H

#include <stdint.h>
#include <stdbool.h>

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
	 * @brief Clean up resources used by the libtropic library
	 */
	void libtropic_cleanup(void);

#ifdef __cplusplus
}
#endif

#endif /* LIBTROPIC_ESP32_H */
