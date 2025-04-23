#ifndef CAMERA_H
#define CAMERA_H

#include <stdio.h>
#include "spi.h"
#include "delay.h"
#include "uart.h"
#include "Arducam/ArduinoHal.h"
#include "Arducam/esp32Hal.h"
#include "Arducam_Mega.h"
#include "ArducamLink.h"
#include "driver/spi_master.h"
#include "driver/gpio.h"

// Initialize camera
bool init_camera();
// Camera task function
void camera_task(void* parameter);
// Stream camera to display for specified duration
bool camera_stream_to_display(uint32_t duration_ms);
// Take a photo and save to buffer
bool take_photo(uint8_t* buffer, size_t* size, size_t max_size);
// Set camera resolution
bool set_camera_resolution(uint8_t resolution);
// Close camera and release resources
void close_camera();
// Debug function to print camera status
void print_camera_status();

#endif // CAMERA_H