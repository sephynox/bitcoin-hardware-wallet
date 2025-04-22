#ifndef CAMERA_H
#define CAMERA_H

#include <Arduino.h>
#include <SPI.h>
#include "Arducam_Mega.h"
#include <TJpg_Decoder.h>

// Define pins
#define CAM_MOSI 20
#define CAM_MISO 19
#define CAM_SCK 43
#define CAM_CS 44

// Camera command constants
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
// #define SET_GAIN_CONTROL         0X0B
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

#define READ_IMAGE_LENGTH 255

// Function declarations
void setup_jpeg_decoder();
bool init_camera();
bool start_camera_stream();
bool camera_stream_to_display(uint32_t duration_ms);
void test_camera_pins();
bool test_spi_hardware(); // Extended hardware test
bool test_spi_communication(); // Basic SPI test
bool test_all_spi_modes(); // Test all SPI modes and frequencies 
bool test_camera_detailed();
bool test_camera();
bool test_camera_uart(); // New UART test based on ArduCAM example
void stop_camera_stream();
bool capture_and_save_image(const char *filename);

// Advanced diagnostic functions
bool run_full_diagnostic(); // Run complete camera diagnostic suite
void diagnose_camera_problem(); // Specific diagnostic for camera issues

// Hardware connectivity check functions
bool check_pin_connection(int pin); // Check if device is connected to a specific pin
bool check_camera_connected(); // Test if camera is physically connected to SPI pins
void report_pin_states(); // Read and report all pin states with pullup/pulldown tests

// Callback functions
uint8_t process_image_data(uint8_t *imagebuf, uint8_t length);
bool tft_output(int16_t x, int16_t y, uint16_t w, uint16_t h, uint16_t *bitmap);
uint8_t readBuffer(uint8_t* imagebuf, uint8_t length);
void stop_preview();

// External declarations
extern Arducam_Mega myCAM;
extern SPIClass CAM_SPI;
extern TJpg_Decoder jpgDecoder;
extern bool camera_initialized;
extern bool camera_spi_initialized;
extern bool jpeg_decoder_initialized;
extern bool any_spi_initialized;

#endif // CAMERA_H
