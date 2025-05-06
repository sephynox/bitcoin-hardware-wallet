#ifndef __TROPIC_H
#define __TROPIC_H

#include <Arduino.h>
#include <stdio.h>
#include "driver/spi_master.h"
#include "driver/gpio.h"
#include "spi.h"
#include "delay.h"
#include "libtropic_esp32.h"
#include "libtropic_hal.h"

// Status codes
#define TROPIC_OK 0
#define TROPIC_ERROR 1

// SPI configuration
#define TROPIC_MAX_TRANSFER_SIZE 64

// Tropic command codes (based on TROPIC01 User API documentation)
// REQ_ID values
#define TROPIC_REQ_ID_GET_INFO 0x01		// Get_Info_Req
#define TROPIC_REQ_ID_GET_RESPONSE 0x02 // Get_Response
#define TROPIC_REQ_ID_RESET 0x03		// Reset_Req

// Object IDs for Get_Info_Req
#define TROPIC_OBJECT_ID_X509_CERTIFICATE 0x00 // X509_CERTIFICATE
#define TROPIC_OBJECT_ID_CHIP_ID 0x01		   // CHIP_ID
#define TROPIC_OBJECT_ID_RISCV_FW_VERSION 0x02 // RISCV_FW_VERSION
#define TROPIC_OBJECT_ID_SPECT_FW_VERSION 0x04 // SPECT_FW_VERSION
#define TROPIC_OBJECT_ID_FW_BANK 0xB0		   // FW_BANK

// Response format
// RSP_LEN: 0x01 - 0x80 (1-128 bytes)
// RSP_DATA: The actual data (1-128 bytes)
// RSP_CRC: 2 bytes CRC

// Maximum response data size
#define TROPIC_MAX_RESPONSE_DATA_SIZE 128
#define TROPIC_RESPONSE_OVERHEAD 3 // RSP_LEN (1 byte) + RSP_CRC (2 bytes)

#ifdef __cplusplus
extern "C"
{
#endif

	// Initialization functions
	bool secure_element_init(void);
	void secure_element_deinit(void);

	// Command handling functions (deprecated, use libtropic_esp32.h functions instead)
	// These functions are kept for backward compatibility but should not be used in new code
	// They will print a warning message when used
	bool secure_element_send_command(uint8_t *cmd, uint8_t cmd_len, uint8_t *resp_data, uint8_t *resp_len, uint16_t max_resp_len) __attribute__((deprecated));
	bool secure_element_get_response(uint8_t *resp_data, uint8_t *resp_len, uint16_t max_resp_len) __attribute__((deprecated));

	// Higher-level functions
	bool secure_element_ping(void);
	bool secure_element_is_attached(void);
	uint32_t secure_element_get_chip_id(void);
	uint32_t secure_element_get_fw_version(void);
	uint32_t secure_element_get_spect_fw_version(void);

	// Transaction support functions
	// These functions automatically handle device readiness and CS pin management
	bool secure_element_transaction_begin(void);
	void secure_element_transaction_end(void);

#ifdef __cplusplus
}
#endif

#endif // __TROPIC_H
