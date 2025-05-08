#ifndef CAMERA_H
#define CAMERA_H

#include <stdio.h>
#include "spi.h"
#include "delay.h"
#include "uart.h"
#include "Arducam/ArduinoHal.h"
#include "Arducam/esp32Hal.h"
#include "Arducam_Mega.h"
#include "driver/spi_master.h"
#include "driver/gpio.h"

// Camera pin definitions
#define CAMERA_PIN_CS 0

// Camera command constants
#define CMD_RESET_CAMERA 0xFF
#define CMD_SET_PICTURE_RESOLUTION 0x01
#define CMD_SET_VIDEO_RESOLUTION 0x02
#define CMD_SET_BRIGHTNESS 0x03
#define CMD_SET_CONTRAST 0x04
#define CMD_SET_SATURATION 0x05
#define CMD_SET_EV 0x06
#define CMD_SET_WHITEBALANCE 0x07
#define CMD_SET_SPECIAL_EFFECTS 0x08
#define CMD_SET_FOCUS_CONTROL 0x09
#define CMD_SET_EXPOSUREANDGAIN_CONTROL 0x0A
#define CMD_SET_WHILEBALANCE_CONTROL 0x0C
#define CMD_SET_MANUAL_GAIN 0x0D
#define CMD_SET_MANUAL_EXPOSURE 0x0E
#define CMD_GET_CAMERA_INFO 0x0F
#define CMD_TAKE_PICTURE 0x10
#define CMD_SET_SHARPNESS 0x11
#define CMD_DEBUG_WRITE_REGISTER 0x12
#define CMD_STOP_STREAM 0x21
#define CMD_GET_FRM_VER_INFO 0x30
#define CMD_GET_SDK_VER_INFO 0x40
#define CMD_SET_IMAGE_QUALITY 0x50

// Command definitions
#define RESET_CAMERA 0XFF
#define SET_PICTURE_RESOLUTION 0X01
#define SET_VIDEO_RESOLUTION 0X02
#define SET_BRIGHTNESS 0X03
#define SET_CONTRAST 0X04
#define SET_SATURATION 0X05
#define SET_EV 0X06
#define SET_WHITEBALANCE 0X07
#define SET_SPECIAL_EFFECTS 0X08
#define SET_FOCUS_CONTROL 0X09
#define SET_EXPOSUREANDGAIN_CONTROL 0X0A
#define SET_WHILEBALANCE_CONTROL 0X0C
#define SET_MANUAL_GAIN 0X0D
#define SET_MANUAL_EXPOSURE 0X0E
#define GET_CAMERA_INFO 0X0F
#define TAKE_PICTURE 0X10
#define SET_SHARPNESS 0X11
#define DEBUG_WRITE_REGISTER 0X12
#define STOP_STREAM 0X21
#define GET_FRM_VER_INFO 0X30
#define GET_SDK_VER_INFO 0X40
#define SET_IMAGE_QUALITY 0X50

// Autofocus modes
#define AUTOFOCUS_MODE_OPEN 0
#define AUTOFOCUS_MODE_SINGLE 1
#define AUTOFOCUS_MODE_PERSISTENT 2
#define AUTOFOCUS_MODE_STOP 3

// Image read buffer size
#define READ_IMAGE_LENGTH 255

// Initialize camera hardware
bool init_camera();

// Camera command functions (C++ layer)
// Process a camera command
uint8_t process_camera_command(ArducamCamera *camera, uint8_t *commandBuff);

// Camera functions exposed to Rust via FFI
extern "C"
{
	// Setup the camera for use
	bool setup_camera();
	// Send a command to the camera
	bool send_camera_command(uint8_t *command_data, uint8_t length);
	// Start camera streaming
	bool camera_start_streaming(uint8_t resolution);
	// Stop camera streaming
	bool camera_stop_streaming();
	// Set autofocus mode
	bool camera_set_autofocus_mode(uint8_t mode);
	// Get current camera frame
	bool camera_get_frame(uint8_t **buffer, uint32_t *size);
	// Set picture resolution and format
	bool camera_set_picture_resolution(uint8_t resolution, uint8_t format);
	// Set camera brightness
	bool camera_set_brightness(uint8_t brightness);
	// Set camera contrast
	bool camera_set_contrast(uint8_t contrast);
	// Set camera white balance mode
	bool camera_set_white_balance(uint8_t mode);
	// Set camera saturation
	bool camera_set_saturation(uint8_t saturation);
	// Set camera exposure value
	bool camera_set_exposure_value(uint8_t value);
	// Set camera sharpness
	bool camera_set_sharpness(uint8_t sharpness);
	// Take a picture
	bool camera_take_picture();
	// Reset the camera
	bool camera_reset();
	// Close camera and release resources
	bool camera_close();
}

#endif // CAMERA_H
