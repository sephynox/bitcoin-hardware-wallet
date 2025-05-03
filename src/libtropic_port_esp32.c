/**
 * @file libtropic_port_esp32.c
 * @brief Implementation of libtropic port functions for ESP32
 *
 * This implementation is closely aligned with the STM32 reference implementation
 * from https://github.com/tropicsquare/libtropic-stm32/blob/master/NUCLEO_L432KC/Src/main.c
 * It does not use GPO pins, which matches the recommended approach.
 */

// Using extern "C" to ensure proper symbol visibility for the SDK
#ifdef __cplusplus
extern "C"
{
#endif

#include "libtropic_port.h"
#include "libtropic_hal.h"
#include "tropic.h"
#include <string.h>
#include <Arduino.h>

	// Debug function to help diagnose if our port is being called
	void debug_println(uint8_t level, const char *msg);

// Device-specific constants
#define SPI_TIMEOUT_MS 1000		 // Timeout for SPI operations (milliseconds)
#define RESET_DELAY_MS 500		 // Delay after reset (milliseconds)
#define SPI_TRANSACTION_DELAY 10 // Delay between SPI transactions (microseconds) - increased for stability
#define CS_PRE_DELAY_US 10		 // Delay before CS transition (microseconds)
#define CS_POST_DELAY_US 20		 // Delay after CS transition (microseconds)

	// Simple structure to track initialization state and device info
	typedef struct
	{
		bool initialized;
		uint32_t chip_id;	 // Store chip ID for verification
		uint16_t fw_version; // Store firmware version
		uint8_t debug_level; // Debug level for logging
	} lt_device_esp32_t;

	// Static instance of our device data
	static lt_device_esp32_t esp32_device = {
		.initialized = false,
		.chip_id = 0,
		.fw_version = 0,
		.debug_level = 2}; // Default to info level logging

	/**
	 * @brief Platform defined init function. Init resources and set pins as needed.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise LT_FAIL.
	 */
	lt_ret_t lt_port_init(lt_handle_t *h)
	{
		// Very explicit debug print to verify this function is being called
		debug_println(0, "ESP32 PORT: lt_port_init called!");

		if (h == NULL)
		{
			return LT_PARAM_ERR;
		}

		// Store our device structure in the handle
		h->device = &esp32_device;

		// Initialize our HAL with matching STM32 reference setup
		// Use -1 for GPO to indicate it's not used (matches STM32 reference)
		if (!lt_hal_init(TROPIC_CS_PIN, -1))
		{
			return LT_FAIL;
		}

		// Per STM32 reference, perform a hardware reset cycle after init
		lt_hal_cs_high();	 // Ensure CS is high initially
		lt_hal_delay_ms(20); // Longer delay for stability

		// Hardware reset sequence (CS toggle with specific timing)
		lt_hal_cs_low();				 // CS low
		lt_hal_delay_ms(10);			 // Hold low longer for better reset
		lt_hal_cs_high();				 // CS high
		lt_hal_delay_ms(RESET_DELAY_MS); // Long delay after reset

		// Try to read chip ID multiple times if needed
		uint8_t retry_count = 3; // Try up to 3 times
		bool chip_id_success = false;

		while (retry_count > 0 && !chip_id_success)
		{
			// Read chip ID (matches STM32 reference implementation)
			// The command is 0x01 (Get_Info_Req) followed by 0x00 (OBJECT_ID for chip ID)
			uint8_t tx_buffer[4] = {0x01, 0x00, 0x01, 0x00}; // Get chip ID command
			uint8_t rx_buffer[4] = {0};

			// Add a small delay before starting the transaction
			lt_hal_delay_ms(10);

			lt_hal_cs_low();
			lt_hal_delay_us(SPI_TRANSACTION_DELAY);
			lt_hal_transfer_bytes(tx_buffer, rx_buffer, sizeof(tx_buffer));
			lt_hal_delay_us(SPI_TRANSACTION_DELAY);
			lt_hal_cs_high();

			// Store chip ID for later verification
			esp32_device.chip_id = (rx_buffer[0] << 24) | (rx_buffer[1] << 16) |
								   (rx_buffer[2] << 8) | rx_buffer[3];

			char debug_buffer[64];
			sprintf(debug_buffer, "Chip ID attempt %d: 0x%08lX", 4 - retry_count, esp32_device.chip_id);
			lt_hal_log(1, debug_buffer);

			// Verify chip responded properly
			if (esp32_device.chip_id != 0 && esp32_device.chip_id != 0xFFFFFFFF)
			{
				chip_id_success = true;
				break;
			}

			// If we failed, try again after a delay
			lt_hal_delay_ms(100);
			retry_count--;
		}

		if (!chip_id_success)
		{
			lt_hal_log(0, "Failed to read chip ID during initialization after multiple attempts");
			lt_hal_cleanup();
			return LT_FAIL;
		}

		// Log success with chip ID
		char debug_buffer[64];
		sprintf(debug_buffer, "Successfully read chip ID: 0x%08lX", esp32_device.chip_id);
		lt_hal_log(1, debug_buffer);

		esp32_device.initialized = true;
		lt_hal_log(1, "ESP32 port initialized successfully with chip ID");

		return LT_OK;
	}

	/**
	 * @brief Platform defined deinit function. Deinit resources and clear pins as needed.
	 *
	 * @param h           Chip's handle
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_deinit(lt_handle_t *h)
	{
		// Very explicit debug print to verify this function is being called
		debug_println(0, "ESP32 PORT: lt_port_deinit called!");

		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
		if (!dev->initialized)
		{
			return LT_FAIL;
		}

		// Clean up our HAL
		lt_hal_cleanup();
		dev->initialized = false;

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
		// Debug print at lower level - this might be called frequently
		debug_println(2, "ESP32 PORT: lt_port_spi_csn_low called");

		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
		if (!dev->initialized)
		{
			return LT_FAIL;
		}

		// Set CS pin low via our HAL with slight delay before SPI (STM32 approach)
		lt_hal_cs_low();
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
		// Debug print at lower level - this might be called frequently
		debug_println(2, "ESP32 PORT: lt_port_spi_csn_high called");

		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
		if (!dev->initialized)
		{
			return LT_FAIL;
		}

		// Set CS pin high via our HAL with slight delay after SPI (STM32 approach)
		lt_hal_cs_high();
		return LT_OK;
	}

	/**
	 * @brief Do l1 transfer, platform defined function.
	 *
	 * @param h           Chip's handle
	 * @param tx_len      The length of data to be transferred
	 * @param offset      Offset in handle's internal buffer where incoming bytes should be stored into
	 * @param timeout     Timeout (not used in this implementation)
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_spi_transfer(lt_handle_t *h, uint8_t offset, uint16_t tx_len, uint32_t timeout)
	{
		// This is the key function for communication
		debug_println(2, "ESP32 PORT: lt_port_spi_transfer called");

		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
		if (!dev->initialized)
		{
			return LT_FAIL;
		}

		// Verify we don't exceed buffer size
		if ((offset + tx_len) > L2_MAX_FRAME_SIZE)
		{
			return LT_PARAM_ERR;
		}

		// Simplified implementation that matches the STM32 reference
		// The same buffer is used for both TX and RX
		bool transfer_success = lt_hal_transfer_bytes(h->l2_buff + offset, h->l2_buff + offset, tx_len);

		if (!transfer_success)
		{
			return LT_L1_SPI_ERROR;
		}

		return LT_OK;
	}

	/**
	 * @brief Platform defined function for delay, specifies what host platform should do when libtropic's functions need some delay
	 *
	 * @param h           Chip's handle
	 * @param ms          Time to wait in miliseconds
	 * @return            LT_OK if success, otherwise returns other error code.
	 */
	lt_ret_t lt_port_delay(lt_handle_t *h, uint32_t ms)
	{
		// Debug at lower level - called often
		debug_println(2, "ESP32 PORT: lt_port_delay called");

		if (h == NULL || h->device == NULL)
		{
			return LT_PARAM_ERR;
		}

		lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
		if (!dev->initialized)
		{
			return LT_FAIL;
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
		// Important security function - debug it
		debug_println(1, "ESP32 PORT: lt_port_random_bytes called!");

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

#ifdef __cplusplus
}
#endif
