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

#define AUTOFOCUS_MODE_OPEN 0
#define AUTOFOCUS_MODE_SINGLE 1
#define AUTOFOCUS_MODE_PERSISTENT 2
#define AUTOFOCUS_MODE_STOP 3

// Initialize camera
bool init_camera();
// Camera task function
void camera_task(void *parameter);
// Start camera streaming
bool camera_start_stream(uint8_t resolution);
// End camera streaming
bool camera_end_stream();
// Set autofocus mode
bool camera_set_autofocus(uint8_t mode);
// Get current camera frame
bool camera_get_current_frame(uint8_t **buffer, uint32_t *size);
// Take a photo and save to buffer
bool take_photo(uint8_t *buffer, size_t *size, size_t max_size);
// Set camera resolution
bool set_camera_resolution(uint8_t resolution);
// Send a command to the camera task via the shared buffer
bool send_camera_command(uint8_t *command_data, uint8_t length);
// Close camera and release resources
void close_camera();

#endif // CAMERA_H