#include <Arduino.h>
#include "spi.h"
#include "delay.h"

// SPI device handle
spi_device_handle_t spi; 

extern "C" {
    void debug_println(uint8_t level, const char *msg);
}

void spiBegin() {
    debug_println(2, "spiBegin called");
    spi_bus_config_t buscfg={
        .mosi_io_num = PIN_NUM_MOSI,
        .miso_io_num = PIN_NUM_MISO,
        .sclk_io_num = PIN_NUM_CLK,
        .quadwp_io_num = -1,
        .quadhd_io_num = -1,
        .max_transfer_sz = 32,
    };

    debug_println(2, "buscfg configured");
    debug_println(2, "devcfg configuring");

    spi_device_interface_config_t devcfg={
        .mode=0,
        .clock_speed_hz = CAMERA_SPI_CLK_FREQ,
        .spics_io_num=-1,
        .queue_size=256,
    };

    debug_println(2, "devcfg configured");

    debug_println(2, "spi_bus_initialize called");
    spi_bus_initialize((spi_host_device_t)CAMERA_HOST, &buscfg, SPI_DMA_DISABLED);
    debug_println(2, "spi_bus_initialize complete");

    debug_println(2, "spi_bus_add_device called");
    spi_bus_add_device((spi_host_device_t)CAMERA_HOST, &devcfg, &spi);
    debug_println(2, "spi_bus_add_device complete");

    debug_println(2, "spiBegin complete");
}

void spiCsOutputMode(int cs) {
    debug_println(2, "spiCsOutputMode called");
    gpio_config_t io_conf = {};
    uint64_t pinSel = 1ULL << cs;
    io_conf.intr_type = GPIO_INTR_DISABLE;
    io_conf.mode = GPIO_MODE_OUTPUT;
    io_conf.pin_bit_mask = pinSel;
    io_conf.pull_down_en = (gpio_pulldown_t)0;
    io_conf.pull_up_en = (gpio_pullup_t)0;
    gpio_config(&io_conf);
    debug_println(2, "spiCsOutputMode complete");
}

void spiCsLow(int cs) {
    debug_println(2, "spiCsLow called");
    gpio_set_level((gpio_num_t)cs, 0);
    debug_println(2, "spiCsLow complete");
}

void spiCsHigh(int cs) {
    debug_println(2, "spiCsHigh called");
    gpio_set_level((gpio_num_t)cs, 1);
    debug_println(2, "spiCsHigh complete");
}

uint8_t spiReadWriteByte(uint8_t val) {
    debug_println(2, "spiReadWriteByte called");

    uint8_t rt = 0;
    spi_transaction_t t;
    memset(&t, 0, sizeof(t));       //Zero out the transaction
    t.length=8;                     //Command is 8 bits
    t.tx_buffer=&val;               //The data is the cmd itself
    t.user=(void*)0;                //D/C needs to be set to 0
    t.rxlength = 8;
    t.flags = SPI_TRANS_USE_RXDATA;
    spi_device_polling_transmit(spi, &t);  //Transmit!
    rt = t.rx_data[0];

    debug_println(2, "spiReadWriteByte complete");
    return rt;
}

void arducamSpiBegin() {
    spiBegin();
}

void arducamSpiCsOutputMode(int cs) {
    spiCsOutputMode(cs);
}

void arducamSpiCsHigh(int cs) {
    spiCsHigh(cs);
}

void arducamSpiCsLow(int cs) {
    spiCsLow(cs);
}

uint8_t arducamSpiTransfer(uint8_t val) {
    return spiReadWriteByte(val);
}

void arducamSpiTransferBlock(uint8_t *buff,uint16_t len) {
    for(int i=0;i<len;i++){
        buff[i]=spiReadWriteByte(buff[i]);
    }
}