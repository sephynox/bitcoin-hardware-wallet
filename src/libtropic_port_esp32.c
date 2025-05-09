/**
 * @file libtropic_port_esp32.c
 * @brief Implementation of libtropic port functions for ESP32
 *
 * This implementation is closely aligned with the STM32 reference implementation
 * from https://github.com/tropicsquare/libtropic-stm32/blob/master/NUCLEO_L432KC/Src/main.c
 * It does not use the GPO pin, which matches the recommended approach.
 */

// Using extern "C" to ensure proper symbol visibility for the SDK
#ifdef __cplusplus
extern "C"
{
#endif

#include <stdint.h>
#include <string.h>
#include <Arduino.h>
#include "libtropic_hal.h"
#include "libtropic_port.h"
#include "libtropic_common.h"

	// Debug function to help diagnose if our port is being called
	void debug_println(uint8_t level, const char *msg);

// CS pin
#define LT_SPI_CS_PIN 2

// Device-specific constants
#define SPI_TIMEOUT_MS 1000		 // Timeout for SPI operations (milliseconds)
#define RESET_DELAY_MS 500		 // Delay after reset (milliseconds)
#define SPI_TRANSACTION_DELAY 10 // Delay between SPI transactions (microseconds)
#define CS_PRE_DELAY_US 10		 // Delay before CS transition (microseconds)
#define CS_POST_DELAY_US 20		 // Delay after CS transition (microseconds)

	/**
	 * @brief Platform defined init function. Init resources and set pins as needed.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise LT_FAIL.
	 */
	lt_ret_t lt_port_init(lt_handle_t *h)
	{
		if (h == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Initialize our HAL
		// Use -1 for GPO to indicate it's not used
		if (!lt_hal_init(LT_SPI_CS_PIN, -1))
		{
			lt_hal_log(0, "Failed to initialize HAL");
			return LT_FAIL;
		}

		return LT_OK;
	}

	lt_ret_t lt_port_deinit(lt_handle_t *h)
	{
		if (h == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Clean up our HAL
		lt_hal_cleanup();
		return LT_OK;
	}

	/**
	 * @brief Set chip select pin low, platform defined function.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_spi_csn_low(lt_handle_t *h)
	{
		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Set CS pin low via our HAL with slight delay before SPI
		lt_hal_cs_low();
		// Wait for the pin to actually go high
		while (lt_hal_read_pin(LT_SPI_CS_PIN) != LOW)
		{
			;
		}

		return LT_OK;
	}

	/**
	 * @brief Set chip select pin high, platform defined function.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_spi_csn_high(lt_handle_t *h)
	{
		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Set CS pin high via our HAL with slight delay after SPI
		lt_hal_cs_high();
		// Wait for the pin to actually go high
		while (lt_hal_read_pin(LT_SPI_CS_PIN) != HIGH)
		{
			;
		}

		return LT_OK;
	}

	/**
	 * @brief Do l1 transfer, platform defined function.
	 *
	 * @param h           Chip's handle
	 * @param tx_len      The length of data to be transferred
	 * @param offset      Offset in handle's internal buffer
	 * @param timeout     Timeout (not used in this implementation)
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_spi_transfer(lt_handle_t *h, uint8_t offset, uint16_t tx_len, uint32_t timeout)
	{
		if (offset + tx_len > LT_L1_LEN_MAX)
		{
			return LT_L1_DATA_LEN_ERROR;
		}

		// Use the same buffer for both TX and RX
		bool result = lt_hal_transfer_bytes(h->l2_buff + offset, h->l2_buff + offset, tx_len);
		if (!result)
		{
			return LT_FAIL;
		}

		return LT_OK;
	}

	/**
	 * @brief Platform defined function for delay, specifies what host platform
	 * should do when libtropic's functions need some delay
	 *
	 * @param h           Chip's handle
	 * @param ms          Time to wait in miliseconds
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_delay(lt_handle_t *h, uint32_t ms)
	{
		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Delay via our HAL
		lt_hal_delay_ms(ms);
		return LT_OK;
	}

	/**
	 * @brief Fill buffer with random bytes, platform defined function.
	 *
	 * @param buff        Buffer to be filled
	 * @param len         number of 32bit numbers
	 * @return lt_ret_t   S_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_random_bytes(uint32_t *buff, uint16_t len)
	{
		if (buff == NULL || len == 0)
		{
			return LT_PARAM_ERR;
		}

		// Generate random bytes via our HAL
		// The libtropic API expects 32-bit random values
		if (!lt_hal_random_bytes((uint8_t *)buff, len * sizeof(uint32_t)))
		{
			return LT_FAIL;
		}

		return LT_OK;
	}

	/**
	 * @brief Reset the TROPIC target device, platform defined function.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_reset_target(lt_handle_t *h)
	{
		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Call our HAL implementation of reset
		extern int lt_reset_target(void);
		if (lt_reset_target() != 0)
		{
			debug_println(0, "ESP32 PORT: Hardware reset failed");
			return LT_FAIL;
		}

		// Add a delay after reset to allow the chip to stabilize
		lt_hal_delay_ms(RESET_DELAY_MS);
		return LT_OK;
	}

#ifdef __cplusplus
}
#endif
