#ifndef LT_HAL_ESP32_H
#define LT_HAL_ESP32_H

/**
 * @file lt_hal_esp32.h
 * @brief ESP32-specific hardware abstraction layer for libtropic
 * @author Tropic Square s.r.o.
 */

#include <stdint.h>
#include <stdbool.h>
#include <spi.h>
#include <delay.h>

#ifdef __cplusplus
extern "C"
{
#endif

	/**
	 * @brief Reset the TROPIC chip using special SPI sequence
	 *
	 * This implementation attempts to reset the TROPIC chip through
	 * a special SPI sequence since we don't have direct access to a reset pin.
	 * It follows the pattern of the STM32 reference but adapts to our setup.
	 *
	 * It performs these steps:
	 * 1. Toggle CS with specific timing to trigger reset condition
	 * 2. Send a specific SPI sequence that might reset the device
	 * 3. Apply appropriate delays for device to stabilize
	 *
	 * @return int 0 if successful
	 */
	int lt_reset_target(void);

	/**
	 * @brief Initialize the HAL for the Tropic secure element
	 *
	 * @param cs_pin The GPIO pin to use for chip select
	 * @param gpo_pin The GPIO pin to use for GPO (General Purpose Output)
	 * @return true if initialization was successful, false otherwise
	 */
	bool lt_hal_init(int cs_pin, int gpo_pin);

	/**
	 * @brief Clean up resources used by the HAL
	 */
	void lt_hal_cleanup(void);

	/**
	 * @brief Read the state of a pin
	 *
	 * @param pin Pin to read
	 * @return true if high, false if low
	 */
	bool lt_hal_read_pin(int pin);

	/**
	 * @brief Set the CS pin low (active)
	 */
	void lt_hal_cs_low(void);

	/**
	 * @brief Set the CS pin high (inactive)
	 */
	void lt_hal_cs_high(void);

	/**
	 * @brief Read the GPO pin
	 *
	 * @return true if the GPO pin is high, false otherwise
	 */
	bool lt_hal_read_gpo(void);

	/**
	 * @brief Transfer bytes over SPI
	 *
	 * @param tx_data Data to send (can be NULL for receive-only)
	 * @param rx_data Buffer to store received data
	 * @param length Number of bytes to transfer
	 * @return true if the transfer was successful, false otherwise
	 */
	bool lt_hal_transfer_bytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t length);

	/**
	 * @brief Delay for a specified number of milliseconds
	 *
	 * @param ms Number of milliseconds to delay
	 */
	void lt_hal_delay_ms(uint32_t ms);

	/**
	 * @brief Delay for a specified number of microseconds
	 *
	 * @param us Number of microseconds to delay
	 */
	void lt_hal_delay_us(uint32_t us);

	/**
	 * @brief Generate random bytes
	 *
	 * @param buffer Buffer to store the random bytes
	 * @param length Number of random bytes to generate
	 * @return true if the random bytes were successfully generated, false otherwise
	 */
	bool lt_hal_random_bytes(uint8_t *buffer, uint32_t length);

	/**
	 * @brief Log a message
	 *
	 * @param level Log level (0: error, 1: warning, 2: info, 3: debug)
	 * @param msg Message to log
	 */
	void lt_hal_log(uint8_t level, const char *msg);

#ifdef __cplusplus
}
#endif

#endif /* LT_HAL_ESP32_H */
