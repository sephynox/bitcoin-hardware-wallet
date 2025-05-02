/**
 * @file libtropic_port_esp32.c
 * @brief Implementation of libtropic port functions for ESP32
 */

#include "libtropic_port.h"
#include "libtropic_hal.h"
#include "tropic.h"
#include <string.h>

// Structure to hold ESP32-specific device data
typedef struct
{
	int cs_pin;
	int gpo_pin;
	bool initialized;
	bool last_gpo_state;   // Track last known GPO state
	bool waiting_for_high; // Are we waiting for GPO to go HIGH?
} lt_device_esp32_t;

// Static instance of our device data
static lt_device_esp32_t esp32_device = {
	.cs_pin = TROPIC_CS_PIN,
	.gpo_pin = TROPIC_GPO_PIN,
	.initialized = false,
	.last_gpo_state = false,
	.waiting_for_high = false};

/**
 * @brief Wait for the GPO pin to indicate device is ready
 *
 * @param h Chip's handle
 * @param timeout_ms Timeout in milliseconds (0 for infinite)
 * @return lt_ret_t LT_OK if device is ready, LT_L1_CHIP_BUSY if timeout
 */
static lt_ret_t lt_port_wait_for_ready(lt_handle_t *h, uint32_t timeout_ms)
{
	if (h == NULL || h->device == NULL)
	{
		return LT_PARAM_ERR;
	}

	lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
	if (!dev->initialized)
	{
		return LT_FAIL;
	}

	// Get current GPO state
	bool gpo_state = lt_hal_read_gpo();

	// For TROPIC device, HIGH means ready
	if (gpo_state)
	{
		// Device already in ready state
		dev->last_gpo_state = true;
		dev->waiting_for_high = false;
		return LT_OK;
	}

	// Wait for GPO to go HIGH (using interrupts)
	dev->waiting_for_high = true;
	if (lt_hal_wait_for_gpo_change(timeout_ms))
	{
		// GPO changed state, check if it's now HIGH
		gpo_state = lt_hal_read_gpo();
		dev->last_gpo_state = gpo_state;

		if (gpo_state)
		{
			// It went HIGH, device is ready
			dev->waiting_for_high = false;
			return LT_OK;
		}
	}

	// Timeout occurred or GPO went LOW instead of HIGH
	dev->waiting_for_high = false;
	return LT_L1_CHIP_BUSY;
}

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

	// Store our device structure in the handle
	h->device = &esp32_device;

	// Initialize our HAL with interrupt-based GPO
	if (!lt_hal_init(esp32_device.cs_pin, esp32_device.gpo_pin))
	{
		return LT_FAIL;
	}

	// Get initial GPO state
	esp32_device.last_gpo_state = lt_hal_read_gpo();
	esp32_device.initialized = true;

	// Wait for device to become ready on initialization
	// Use a short timeout (100ms) not to block initialization too long
	lt_ret_t ret = lt_port_wait_for_ready(h, 100);
	if (ret != LT_OK)
	{
		// Not ready yet, but continue with initialization
		lt_hal_log(1, "Device not ready after initialization, continuing anyway");
	}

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
	if (h == NULL || h->device == NULL)
	{
		return LT_PARAM_ERR;
	}

	lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
	if (!dev->initialized)
	{
		return LT_FAIL;
	}

	// Clean up our HAL (this will also clean up the GPIO interrupt)
	lt_hal_cleanup();
	dev->initialized = false;
	dev->last_gpo_state = false;
	dev->waiting_for_high = false;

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

	lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
	if (!dev->initialized)
	{
		return LT_FAIL;
	}

	// Wait for device to be ready before setting CS low
	lt_ret_t ret = lt_port_wait_for_ready(h, 100); // 100ms timeout
	if (ret != LT_OK)
	{
		// Device not ready, but we'll continue with the CS operation
		lt_hal_log(1, "Setting CS low while device not ready");
	}

	// Set CS pin low via our HAL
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
	if (h == NULL || h->device == NULL)
	{
		return LT_PARAM_ERR;
	}

	lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
	if (!dev->initialized)
	{
		return LT_FAIL;
	}

	// Set CS pin high via our HAL
	lt_hal_cs_high();

	// Small delay after CS high to let device process
	lt_hal_delay_us(10);

	return LT_OK;
}

/**
 * @brief Do l1 transfer, platform defined function.
 *
 * @param h           Chip's handle
 * @param tx_len      The length of data to be transferred
 * @param offset      Offset in handle's internal buffer where incomming bytes should be stored into
 * @param timeout     Timeout
 * @return            LT_OK if success, otherwise returns other error code.
 */
lt_ret_t lt_port_spi_transfer(lt_handle_t *h, uint8_t offset, uint16_t tx_len, uint32_t timeout)
{
	if (h == NULL || h->device == NULL)
	{
		return LT_PARAM_ERR;
	}

	lt_device_esp32_t *dev = (lt_device_esp32_t *)h->device;
	if (!dev->initialized)
	{
		return LT_FAIL;
	}

	// For longer transfers, wait for device to be ready before transferring
	if (tx_len > 1)
	{
		lt_ret_t ret = lt_port_wait_for_ready(h, timeout);
		if (ret != LT_OK)
		{
			// Device not ready, but we'll continue with the transfer
			lt_hal_log(1, "Starting transfer while device not ready");
		}
	}

	// The library stores the TX buffer in h->l2_buff
	// The RX data should be stored starting at h->l2_buff + offset
	if (!lt_hal_transfer_bytes(h->l2_buff, h->l2_buff + offset, tx_len))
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
