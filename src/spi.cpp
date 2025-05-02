#include <Arduino.h>
#include "spi.h"
#include "delay.h"

// SPI device handle
spi_device_handle_t spi;
// Mutex for SPI access
SemaphoreHandle_t spi_mutex = NULL;
// Semaphore for DMA transfer completion
SemaphoreHandle_t spi_trans_done = NULL;
// Flag to indicate if the DMA transfer is complete
volatile bool spi_dma_done = false;
// Flag to indicate if SPI is in use by TROPIC operations
volatile bool spi_for_tropic = false;

// Set or clear the TROPIC mode flag
void spiSetTropicMode(bool enable)
{
	spi_for_tropic = enable;
}

// Get the current state of the TROPIC mode flag
bool spiGetTropicMode(void)
{
	return spi_for_tropic;
}

extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

// SPI transaction completion callback
static void IRAM_ATTR spi_transaction_complete(spi_transaction_t *trans)
{
	// Signal that the transaction is complete
	spi_dma_done = true;

	// Release the semaphore if it exists
	if (spi_trans_done != NULL)
	{
		BaseType_t xHigherPriorityTaskWoken = pdFALSE;
		xSemaphoreGiveFromISR(spi_trans_done, &xHigherPriorityTaskWoken);
		if (xHigherPriorityTaskWoken)
		{
			portYIELD_FROM_ISR();
		}
	}
}

void spiBegin()
{
	spi_bus_config_t buscfg = {
		.mosi_io_num = PIN_NUM_MOSI,
		.miso_io_num = PIN_NUM_MISO,
		.sclk_io_num = PIN_NUM_CLK,
		.quadwp_io_num = -1,
		.quadhd_io_num = -1,
		.max_transfer_sz = 4096, // Increased for DMA transfers
		.flags = SPICOMMON_BUSFLAG_MASTER,
	};

	// Initialize the SPI device configuration struct in declaration order
	spi_device_interface_config_t devcfg;
	memset(&devcfg, 0, sizeof(devcfg));
	devcfg.command_bits = 0;
	devcfg.address_bits = 0;
	devcfg.dummy_bits = 0;
	devcfg.mode = 0; // SPI mode 0
	devcfg.duty_cycle_pos = 0;
	devcfg.flags = SPI_DEVICE_NO_DUMMY; // No dummy bits
	devcfg.cs_ena_pretrans = 0;
	devcfg.cs_ena_posttrans = 0;
	devcfg.clock_speed_hz = CAMERA_SPI_CLK_FREQ;
	devcfg.input_delay_ns = 0;
	devcfg.spics_io_num = -1;				   // CS pin handled manually
	devcfg.queue_size = 7;					   // Queue 7 transactions at a time (like STM32 ref)
	devcfg.pre_cb = NULL;					   // No pre-transfer callback
	devcfg.post_cb = spi_transaction_complete; // Transaction done callback

	// Initialize the SPI bus with DMA
	esp_err_t ret = spi_bus_initialize((spi_host_device_t)CAMERA_HOST, &buscfg, SPI_DMA_CH_AUTO);
	if (ret != ESP_OK)
	{
		debug_println(0, "Failed to initialize SPI bus");
		return;
	}

	// Add the SPI device
	ret = spi_bus_add_device((spi_host_device_t)CAMERA_HOST, &devcfg, &spi);
	if (ret != ESP_OK)
	{
		debug_println(0, "Failed to add SPI device");
		return;
	}

	// Create mutex if it doesn't exist
	if (spi_mutex == NULL)
	{
		spi_mutex = xSemaphoreCreateMutex();
	}

	// Create semaphore for DMA transfer completion
	if (spi_trans_done == NULL)
	{
		spi_trans_done = xSemaphoreCreateBinary();
	}

	debug_println(2, "SPI initialized with DMA support.");
}

void spiCsOutputMode(int cs)
{
	gpio_config_t io_conf = {};
	uint64_t pinSel = 1ULL << cs;

	io_conf.intr_type = GPIO_INTR_DISABLE;
	io_conf.mode = GPIO_MODE_OUTPUT;
	io_conf.pin_bit_mask = pinSel;
	io_conf.pull_down_en = (gpio_pulldown_t)0;
	io_conf.pull_up_en = (gpio_pullup_t)0;

	gpio_config(&io_conf);

	// Start with CS high (inactive)
	gpio_set_level((gpio_num_t)cs, 1);

	debug_println(2, "SPI CS output mode set.");
}

void spiCsLow(int cs)
{
	gpio_set_level((gpio_num_t)cs, 0);
}

void spiCsHigh(int cs)
{
	gpio_set_level((gpio_num_t)cs, 1);
}

// Polling-based transfer for single byte (fallback)
uint8_t spiReadWriteByte(uint8_t val)
{
	uint8_t rt = 0;

	// Take mutex with timeout
	if (spi_mutex != NULL && xSemaphoreTake(spi_mutex, pdMS_TO_TICKS(100)) == pdTRUE)
	{
		spi_transaction_t t;

		memset(&t, 0, sizeof(t)); // Zero out the transaction

		t.length = 8;		// Command is 8 bits
		t.tx_buffer = &val; // The data is the cmd itself
		t.user = (void *)0; // D/C needs to be set to 0
		t.rxlength = 8;

		t.flags = SPI_TRANS_USE_RXDATA;

		esp_err_t ret = spi_device_polling_transmit(spi, &t);
		if (ret == ESP_OK)
		{
			rt = t.rx_data[0];
		}

		// Release mutex
		xSemaphoreGive(spi_mutex);
	}

	return rt;
}

// DMA-based transfer for multiple bytes
bool spiDmaTransferBytes(const uint8_t *tx_data, uint8_t *rx_data, uint16_t len)
{
	// Flag that SPI is being used for TROPIC
	spi_for_tropic = true;

	// Reset DMA done flag
	spi_dma_done = false;

	// Take mutex with timeout
	if (spi_mutex != NULL && xSemaphoreTake(spi_mutex, pdMS_TO_TICKS(100)) == pdTRUE)
	{
		spi_transaction_t t;

		memset(&t, 0, sizeof(t)); // Zero out the transaction

		t.length = len * 8;	   // Length in bits
		t.tx_buffer = tx_data; // TX data
		t.rx_buffer = rx_data; // RX data

		// Start the transaction
		esp_err_t ret = spi_device_queue_trans(spi, &t, pdMS_TO_TICKS(100));
		if (ret != ESP_OK)
		{
			debug_println(0, "Failed to queue SPI transaction");
			xSemaphoreGive(spi_mutex);
			spi_for_tropic = false;
			return false;
		}

		// Wait for the transaction to complete
		if (spi_trans_done != NULL)
		{
			if (xSemaphoreTake(spi_trans_done, pdMS_TO_TICKS(100)) != pdTRUE)
			{
				debug_println(0, "Timeout waiting for SPI transaction");
				xSemaphoreGive(spi_mutex);
				spi_for_tropic = false;
				return false;
			}
		}
		else
		{
			// Fall back to polling if semaphore doesn't exist
			spi_transaction_t *rtrans;
			ret = spi_device_get_trans_result(spi, &rtrans, pdMS_TO_TICKS(100));
			if (ret != ESP_OK)
			{
				debug_println(0, "Failed to get SPI transaction result");
				xSemaphoreGive(spi_mutex);
				spi_for_tropic = false;
				return false;
			}
		}

		// Release mutex
		xSemaphoreGive(spi_mutex);
		spi_for_tropic = false;
		return true;
	}

	spi_for_tropic = false;
	return false;
}

void arducamSpiBegin()
{
	spiBegin();
}

void arducamSpiCsOutputMode(int cs)
{
	spiCsOutputMode(cs);
}

void arducamSpiCsHigh(int cs)
{
	spiCsHigh(cs);
}

void arducamSpiCsLow(int cs)
{
	spiCsLow(cs);
}

uint8_t arducamSpiTransfer(uint8_t val)
{
	return spiReadWriteByte(val);
}

void arducamSpiTransferBlock(uint8_t *buff, uint16_t len)
{
	// For compatibility with existing code, we use polling for non-TROPIC operations
	if (spi_for_tropic)
	{
		// Use DMA for TROPIC operations
		uint8_t *rx_buff = buff; // Use same buffer for rx
		spiDmaTransferBytes(buff, rx_buff, len);
	}
	else
	{
		// Use polling for other operations
		for (int i = 0; i < len; i++)
		{
			buff[i] = spiReadWriteByte(buff[i]);
		}
	}
}
