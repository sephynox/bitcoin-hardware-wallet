#define LGFX_USE_V1

#include <Arduino.h>
#include <Wire.h>
#include <SPI.h>
#include <SD.h>
#include <LovyanGFX.hpp>
#include <lgfx/v1/platforms/esp32s3/Panel_RGB.hpp>
#include <lgfx/v1/platforms/esp32s3/Bus_RGB.hpp>
#include <TCA9534.h>
#include <driver/i2c.h>
#include <esp_task_wdt.h>
#include "Arducam_Mega.h"
#include <TJpg_Decoder.h>
#include "stdint.h"

// Define pins
#define TFT_BL 2
#define SD_MOSI 6
#define SD_MISO 4
#define SD_SCK 5
#define SD_CS 0
#define I2S_DOUT 17
#define I2S_BCLK 42
#define I2S_LRC 18
#define FLASH_LED_PIN 44
#define CAM_SCK 19
#define CAM_MISO 20
#define CAM_MOSI 16
#define CAM_CS 15

#define LCD_CLK_SRC_DEFAULT 1

// Define screen dimensions
#define screenWidth 800
#define screenHeight 480

class LGFX : public lgfx::LGFX_Device
{
public:
	lgfx::Bus_RGB _bus_instance;
	lgfx::Panel_RGB _panel_instance;
	// lgfx::Light_PWM _light_instance;
	lgfx::Touch_GT911 _touch_instance;

	LGFX(void)
	{
		{
			auto cfg = _panel_instance.config();

			cfg.memory_width = screenWidth;
			cfg.memory_height = screenHeight;
			cfg.panel_width = screenWidth;
			cfg.panel_height = screenHeight;

			cfg.offset_x = 0;
			cfg.offset_y = 0;

			_panel_instance.config(cfg);
		}

		{
			auto cfg = _panel_instance.config_detail();

			cfg.use_psram = 1;

			_panel_instance.config_detail(cfg);
		}

		{
			auto cfg = _bus_instance.config();
			cfg.panel = &_panel_instance;

			cfg.pin_d0 = GPIO_NUM_21;  // B0
			cfg.pin_d1 = GPIO_NUM_47;  // B1
			cfg.pin_d2 = GPIO_NUM_48;  // B2
			cfg.pin_d3 = GPIO_NUM_45;  // B3
			cfg.pin_d4 = GPIO_NUM_38;  // B4
			cfg.pin_d5 = GPIO_NUM_9;   // G0
			cfg.pin_d6 = GPIO_NUM_10;  // G1
			cfg.pin_d7 = GPIO_NUM_11;  // G2
			cfg.pin_d8 = GPIO_NUM_12;  // G3
			cfg.pin_d9 = GPIO_NUM_13;  // G4
			cfg.pin_d10 = GPIO_NUM_14; // G5
			cfg.pin_d11 = GPIO_NUM_7;  // R0
			cfg.pin_d12 = GPIO_NUM_17; // R1
			cfg.pin_d13 = GPIO_NUM_18; // R2
			cfg.pin_d14 = GPIO_NUM_3;  // R3
			cfg.pin_d15 = GPIO_NUM_46; // R4

			cfg.pin_henable = GPIO_NUM_42;
			cfg.pin_vsync = GPIO_NUM_41;
			cfg.pin_hsync = GPIO_NUM_40;
			cfg.pin_pclk = GPIO_NUM_39;
			cfg.freq_write = 21000000;

			cfg.hsync_polarity = 0;
			cfg.hsync_front_porch = 8;
			cfg.hsync_pulse_width = 4;
			cfg.hsync_back_porch = 8;
			cfg.vsync_polarity = 0;
			cfg.vsync_front_porch = 8;
			cfg.vsync_pulse_width = 4;
			cfg.vsync_back_porch = 8;
			cfg.pclk_idle_high = 1;

			_bus_instance.config(cfg);
		}

		_panel_instance.setBus(&_bus_instance);

		// {
		// 	auto cfg = _light_instance.config();
		// 	cfg.pin_bl = GPIO_NUM_2;
		// 	_light_instance.config(cfg);
		// 	_panel_instance.light(&_light_instance);
		// }

		{
			auto cfg = _touch_instance.config();

			cfg.x_min = 0;
			cfg.x_max = 800;
			cfg.y_min = 0;
			cfg.y_max = 480;
			cfg.pin_int = -1;
			cfg.bus_shared = false;
			cfg.offset_rotation = 0;

			cfg.i2c_port = I2C_NUM_0;
			cfg.pin_sda = GPIO_NUM_15;
			cfg.pin_scl = GPIO_NUM_16;
			cfg.pin_rst = -1;
			cfg.freq = 400000;
			cfg.i2c_addr = 0x5D; // 0x5D , 0x14

			_touch_instance.config(cfg);
			_panel_instance.setTouch(&_touch_instance);
		}

		setPanel(&_panel_instance);
	}
};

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

class ArducamLink
{
public:
	uint8_t uartCommandProcessing(Arducam_Mega *, uint8_t *);

public:
	ArducamLink();
	~ArducamLink();
	void arducamUartBegin(uint32_t);
	void reportCameraInfo(Arducam_Mega *);
	void reportVerInfo(Arducam_Mega *myCamera);
	void reportSdkVerInfo(Arducam_Mega *myCamera);
	void cameraGetPicture(Arducam_Mega *);
	void arducamFlush(void);
	void send_data_pack(char cmd_type, char *msg);

public:
	void printf(char *buff);
	void arducamUartWrite(uint8_t);
	void arducamUartWriteBuff(uint8_t *, uint16_t);
	uint32_t arducamUartAvailable(void);
	uint8_t arducamUartRead(void);
};

ArducamLink::ArducamLink() {}

ArducamLink::~ArducamLink() {}

void ArducamLink::arducamUartBegin(uint32_t baudRate)
{
	Serial.begin(baudRate);
}

void ArducamLink::reportVerInfo(Arducam_Mega *myCamera)
{
	ArducamCamera *cameraInstance = myCamera->getCameraInstance();
	uint8_t headAndtail[] = {0xff, 0xaa, 0x03, 0xff, 0xbb};

	uint32_t len = 6;
	arducamUartWriteBuff(&headAndtail[0], 3);
	arducamUartWriteBuff((uint8_t *)&len, 4);
	arducamUartWriteBuff(cameraInstance->verDateAndNumber, 4);
	printf("\r\n");
	arducamUartWriteBuff(&headAndtail[3], 2);
}

void ArducamLink::reportSdkVerInfo(Arducam_Mega *myCamera)
{
	ArducamCamera *cameraInstance = myCamera->getCameraInstance();
	uint8_t headAndtail[] = {0xff, 0xaa, 0x05, 0xff, 0xbb};

	uint32_t len = 6;
	arducamUartWriteBuff(&headAndtail[0], 3);
	arducamUartWriteBuff((uint8_t *)&len, 4);
	arducamUartWriteBuff((uint8_t *)&cameraInstance->currentSDK->sdkVersion, 4);
	printf("\r\n");
	arducamUartWriteBuff(&headAndtail[3], 2);
}

void ArducamLink::reportCameraInfo(Arducam_Mega *myCamera)
{
	ArducamCamera *cameraInstance = myCamera->getCameraInstance();
	uint8_t headAndtail[] = {0xff, 0xaa, 0x02, 0xff, 0xbb};

	uint32_t len = 0;
	char buff[400];
	arducamUartWriteBuff(&headAndtail[0], 3);
	sprintf(buff,
			"ReportCameraInfo\r\nCamera Type:%s\r\nCamera Support Resolution:%d\r\nCamera Support "
			"specialeffects:%d\r\nCamera Support Focus:%d\r\nCamera Exposure Value Max:%ld\r\nCamera Exposure Value "
			"Min:%d\r\nCamera Gain Value Max:%d\r\nCamera Gain Value Min:%d\r\nCamera Support Sharpness:%d\r\n",
			cameraInstance->myCameraInfo.cameraId, cameraInstance->myCameraInfo.supportResolution,
			cameraInstance->myCameraInfo.supportSpecialEffects, cameraInstance->myCameraInfo.supportFocus,
			cameraInstance->myCameraInfo.exposureValueMax, cameraInstance->myCameraInfo.exposureValueMin,
			cameraInstance->myCameraInfo.gainValueMax, cameraInstance->myCameraInfo.gainValueMin,
			cameraInstance->myCameraInfo.supportSharpness);
	len = strlen(buff);
	arducamUartWriteBuff((uint8_t *)&len, 4);
	printf(buff);
	arducamUartWriteBuff(&headAndtail[3], 2);
}

void ArducamLink::cameraGetPicture(Arducam_Mega *myCamera)
{
	ArducamCamera *cameraInstance = myCamera->getCameraInstance();
	uint8_t headAndtail[] = {0xff, 0xaa, 0x01, 0xff, 0xbb};
	uint8_t buff[READ_IMAGE_LENGTH] = {0};

	uint8_t rtLength = 0;
	uint32_t len = myCamera->getTotalLength();
	arducamUartWriteBuff(&headAndtail[0], 3);
	arducamUartWriteBuff((uint8_t *)(&len), 4);
	arducamUartWrite(((cameraInstance->currentPictureMode & 0x0f) << 4) | 0x01);
	while (myCamera->getReceivedLength())
	{
		rtLength = readBuff(cameraInstance, buff, READ_IMAGE_LENGTH);
		arducamUartWriteBuff(buff, rtLength);
	}
	arducamUartWriteBuff(&headAndtail[3], 2);
}

void ArducamLink::send_data_pack(char cmd_type, char *msg)
{
	uint8_t headAndtail[] = {0xff, 0xaa, 0x07, 0xff, 0xbb};
	headAndtail[2] = cmd_type;
	uint32_t len = strlen(msg) + 2;
	arducamUartWriteBuff(&headAndtail[0], 3);
	arducamUartWriteBuff((uint8_t *)&len, 4);
	printf(msg);
	printf("\r\n");
	arducamUartWriteBuff(&headAndtail[3], 2);
}

uint8_t ArducamLink::uartCommandProcessing(Arducam_Mega *myCAM, uint8_t *commandBuff)
{
	ArducamCamera *cameraInstance = myCAM->getCameraInstance();
	CamStatus state;
	uint16_t gainValue = 0;
	uint32_t exposureValue = 0;
	uint32_t exposureLen1 = 0;
	uint32_t exposureLen2 = 0;
	uint32_t exposureLen3 = 0;

	uint8_t cameraResolution = cameraInstance->currentPictureMode;
	uint8_t cameraFarmat = cameraInstance->currentPixelFormat;
	switch (commandBuff[0])
	{
	case SET_PICTURE_RESOLUTION: // Set Camera Resolution
		cameraResolution = commandBuff[1] & 0x0f;
		cameraFarmat = (commandBuff[1] & 0x70) >> 4;
		myCAM->takePicture((CAM_IMAGE_MODE)cameraResolution, (CAM_IMAGE_PIX_FMT)cameraFarmat);
		break;
	case SET_VIDEO_RESOLUTION: // Set Video Resolution
		cameraResolution = commandBuff[1] & 0x0f;
		state = myCAM->startPreview((CAM_VIDEO_MODE)cameraResolution);
		if (state == CAM_ERR_NO_CALLBACK)
		{
			printf("callback function is not registered\n");
		}
		break;
	case SET_BRIGHTNESS: // Set brightness
		myCAM->setBrightness((CAM_BRIGHTNESS_LEVEL)commandBuff[1]);
		break;
	case SET_CONTRAST: // Set Contrast
		myCAM->setContrast((CAM_CONTRAST_LEVEL)commandBuff[1]);
		break;
	case SET_SATURATION: // Set saturation
		myCAM->setSaturation((CAM_STAURATION_LEVEL)commandBuff[1]);
		break;
	case SET_EV: // Set EV
		myCAM->setEV((CAM_EV_LEVEL)commandBuff[1]);
		break;
	case SET_WHITEBALANCE: // Set White balance
		myCAM->setAutoWhiteBalanceMode((CAM_WHITE_BALANCE)commandBuff[1]);
		break;
	case SET_SPECIAL_EFFECTS: // Set Special effects
		myCAM->setColorEffect((CAM_COLOR_FX)commandBuff[1]);
		break;
	case SET_FOCUS_CONTROL: // Focus Control
		myCAM->setAutoFocus(commandBuff[1]);
		if (commandBuff[1] == 0)
		{
			myCAM->setAutoFocus(0x02);
		}
		break;
	case SET_EXPOSUREANDGAIN_CONTROL: // exposure and  Gain control
		myCAM->setAutoExposure(commandBuff[1] & 0x01);
		myCAM->setAutoISOSensitive(commandBuff[1] & 0x01);
		break;
	case SET_WHILEBALANCE_CONTROL: // while balance control
		myCAM->setAutoWhiteBalance(commandBuff[1] & 0x01);
		break;
	case SET_SHARPNESS:
		myCAM->setSharpness((CAM_SHARPNESS_LEVEL)commandBuff[1]);
		break;
	case SET_MANUAL_GAIN: // manual gain control
		gainValue = (commandBuff[1] << 8) | commandBuff[2];
		myCAM->setISOSensitivity(gainValue);
		break;
	case SET_MANUAL_EXPOSURE: // manual exposure control
		exposureLen1 = commandBuff[1];
		exposureLen2 = commandBuff[2];
		exposureLen3 = commandBuff[3];
		exposureValue = (exposureLen1 << 16) | (exposureLen2 << 8) | exposureLen3;
		myCAM->setAbsoluteExposure(exposureValue);
		break;
	case GET_CAMERA_INFO: // Get Camera info
		reportCameraInfo(myCAM);
		break;
	case TAKE_PICTURE:
		myCAM->takePicture((CAM_IMAGE_MODE)cameraResolution, (CAM_IMAGE_PIX_FMT)cameraFarmat);
		cameraGetPicture(myCAM);
		break;
	case DEBUG_WRITE_REGISTER:
		myCAM->debugWriteRegister(commandBuff + 1);
		break;
	case STOP_STREAM:
		myCAM->stopPreview();
		break;
	case GET_FRM_VER_INFO: // Get Firmware version info
		reportVerInfo(myCAM);
		break;
	case GET_SDK_VER_INFO: // Get sdk version info
		reportSdkVerInfo(myCAM);
		break;
	case RESET_CAMERA:
		myCAM->reset();
	case SET_IMAGE_QUALITY:
		myCAM->setImageQuality((IMAGE_QUALITY)commandBuff[1]);
	default:
		break;
	}
	return CAM_ERR_SUCCESS;
}

void ArducamLink::arducamUartWrite(uint8_t data)
{
	Serial.write(data);
	delay(12);
}

void ArducamLink::arducamUartWriteBuff(uint8_t *buff, uint16_t length)
{
	// SerialWriteBuff(buff, length);
	// delayUs(12);
	for (uint16_t i = 0; i < length; i++)
		arducamUartWrite(buff[i]);
}

void ArducamLink::printf(char *buff)
{
	uint16_t len = strlen(buff);
	// SerialPrintf(buff);
	// delayUs(12);
	arducamUartWriteBuff((uint8_t *)buff, len);
}

uint32_t ArducamLink::arducamUartAvailable(void)
{
	return Serial.available();
}

uint8_t ArducamLink::arducamUartRead(void)
{
	return Serial.read();
}

void ArducamLink::arducamFlush(void)
{
	while (arducamUartAvailable())
	{
		arducamUartRead();
	}
}

// Create LGFX instance
LGFX lcd;

// Create TCA9534 instance
TCA9534 ioex;

// Declare file handle globally
File imageFile;

// SD
SPIClass SD_SPI = SPIClass(HSPI);

// Camera
Arducam_Mega myCAM(CAM_CS);
ArducamLink myUart;
SPIClass CAM_SPI = SPIClass(SPI2_HOST);
TJpg_Decoder jpgDecoder;

extern "C"
{
	void serial_println(const char *msg)
	{
		Serial.println(msg);
	}

	void debug_println(uint8_t level, const char *msg)
	{
		const char *level_str;

		switch (level)
		{
		case 0:
			level_str = "ERROR";
			break;
		case 1:
			level_str = "WARN";
			break;
		case 2:
			level_str = "INFO";
			break;
		case 3:
			level_str = "DEBUG";
			break;
		case 4:
			level_str = "TRACE";
			break;
		default:
			level_str = "UNKNOWN";
			break;
		}

		Serial.print("[");
		Serial.print(level_str);
		Serial.print("] ");
		Serial.println(msg);
	}

	void setup_serial()
	{
		// Initialize serial first for debugging
		Serial.begin(115200);
		delay(100); // Give serial time to initialize
	}

	void delay_ms(uint32_t ms)
	{
		delay(ms);
	}

	void esp_twdt_reset()
	{
		esp_task_wdt_reset();
	}

	void setup_TFT_eSPI()
	{
		debug_println(2, "Starting display initialization with LGFX...");
		// debug_println(2, "Initializing backlight pin...");

		// // Initialize backlight pin with proper sequence
		// pinMode(TFT_BL, OUTPUT);
		// digitalWrite(TFT_BL, LOW); // Start with backlight off

		// debug_println(2, "Backlight pin initialized successfully");
		// debug_println(2, "Initializing GPIO pins...");

		// // Initialize IO pins
		// pinMode(38, OUTPUT);
		// digitalWrite(38, LOW);
		// pinMode(17, OUTPUT);
		// digitalWrite(17, LOW);
		// pinMode(18, OUTPUT);
		// digitalWrite(18, LOW);
		// pinMode(42, OUTPUT);
		// digitalWrite(42, LOW);

		// debug_println(2, "GPIO pins initialized successfully");
		debug_println(2, "Initializing display...");

		// Initialize with more detailed error checking
		if (!lcd.begin())
		{
			debug_println(0, "Display initialization FAILED!");

			// Try a direct low-level approach with specific timing
			debug_println(2, "Attempting recovery...");
			delay(200);
			lcd.startWrite();
			delay(50);
			lcd.endWrite();

			while (1)
				delay(100); // Halt
		}

		lcd.init();
		lcd.initDMA();
		lcd.startWrite();

		delay(500);

		Wire.begin(15, 16);

		delay(50);

		ioex.attach(Wire);
		ioex.setDeviceAddress(0x18);
		ioex.config(1, TCA9534::Config::OUT);
		/* Turn on backlight */
		ioex.output(1, TCA9534::Level::H);

		// Set rotation to vertical
		lcd.setRotation(1);

		// Try a very simple test pattern - alternating black and white pixels
		for (int y = 0; y < lcd.height(); y++)
		{
			for (int x = 0; x < lcd.width(); x++)
			{
				lcd.drawPixel(x, y, (x + y) % 2 ? TFT_BLACK : TFT_WHITE);
			}
		}

		// Turn on backlight after drawing
		digitalWrite(TFT_BL, HIGH);

		delay(1000);

		debug_println(3, "Display initialized successfully");
		debug_println(3, "Setting display rotation..");

		// Set rotation to vertical
		// lcd.setRotation(0);

		debug_println(3, "Display rotation set");
		debug_println(3, "Clearing screen...");

		lcd.fillScreen(TFT_BLACK);

		delay(100); // Short delay before turning on backlight

		debug_println(3, "Screen cleared successfully");
		debug_println(3, "Turning on backlight...");

		// Turn on backlight AFTER display is initialized
		digitalWrite(TFT_BL, HIGH);

		debug_println(2, "Display initialized successfully");
		debug_println(3, "Starting display tests...");
		debug_println(3, "Test 1: Screen fills");

		// Add diagnostic code before drawing shapes
		debug_println(3, "Testing basic pixel operations...");

		// Try the most basic operation - setting individual pixels
		for (int i = 0; i < 100; i++)
		{
			lcd.drawPixel(i, 10, TFT_WHITE);
			lcd.drawPixel(i, 11, TFT_RED);
			lcd.drawPixel(i, 12, TFT_GREEN);
			delay(10);
		}

		// Test 1: Basic screen fills
		lcd.fillScreen(TFT_BLACK);
		delay(500);
		lcd.fillScreen(6);
		delay(500);
		lcd.fillScreen(TFT_GREEN);
		delay(500);
		lcd.fillScreen(TFT_BLUE);
		delay(500);
		lcd.fillScreen(TFT_BLACK);

		debug_println(3, "Test 1: Screen fills completed successfully");
		debug_println(3, "Test 2: Basic shapes");

		// Test 2: Draw some basic shapes
		lcd.drawRect(10, 10, 50, 50, TFT_WHITE);
		lcd.fillRect(70, 10, 50, 50, TFT_RED);
		lcd.drawCircle(160, 35, 25, TFT_GREEN);
		lcd.fillCircle(220, 35, 25, TFT_BLUE);
		delay(1000);

		debug_println(3, "Test 2: Basic shapes completed successfully");
		debug_println(3, "Test 3: Text");

		// Test 3: Text rendering
		lcd.setTextSize(2);
		lcd.setTextColor(TFT_WHITE);
		lcd.setCursor(10, 80);
		lcd.println("Hello LGFX!");
		lcd.setTextColor(TFT_YELLOW);
		lcd.setCursor(10, 110);
		lcd.println("Display Test");
		delay(1000);

		debug_println(3, "Test 3: Text completed successfully");
		debug_println(3, "Display tests completed successfully");

		esp_twdt_reset();
	}

	// Function to initialize the SD card
	bool init_sd_card()
	{
		debug_println(2, "Initializing SD card...");

		// Initialize both SPI instances
		SPI.begin(SD_SCK, SD_MISO, SD_MOSI, SD_CS);
		SD_SPI.begin(SD_SCK, SD_MISO, SD_MOSI);

		// Try to mount the SD card with high speed (80MHz)
		if (!SD.begin(SD_CS, SD_SPI, 80000000))
		{
			debug_println(0, "ERROR: SD card mount failed!");
			return false;
		}

		debug_println(2, "Card Mount Succeeded");

		// Get card info
		uint64_t cardSize = SD.cardSize() / (1024 * 1024);

		char sizeMsg[64];

		snprintf(sizeMsg, sizeof(sizeMsg), "SD Size: %lluMB", cardSize);

		debug_println(2, sizeMsg);
		debug_println(2, "SD Card initialization complete");

		return true;
	}

	// Function to initialize the flash LED
	void init_flash_led()
	{
		// Configure the pin as output
		pinMode(FLASH_LED_PIN, OUTPUT);

		// Initialize with LED off
		digitalWrite(FLASH_LED_PIN, LOW);

		debug_println(2, "Flash LED initialized");
	}

	// Initialize camera with callback
	bool init_camera()
	{
		debug_println(2, "Initializing camera...");

		// Set CS pin as OUTPUT
		pinMode(CAM_CS, OUTPUT);
		digitalWrite(CAM_CS, HIGH);

		// Initialize SPI for camera
		myUart.arducamUartBegin(921600);
		CAM_SPI.begin(CAM_SCK, CAM_MISO, CAM_MOSI, CAM_CS);
		CAM_SPI.setFrequency(8000000); // 8MHz is typically stable

		// Reset the camera
		myCAM.begin();
		delay(100);

		// Check if the camera is detected
		uint8_t vid = 0, pid = 0;
		// Replace direct register access with proper Arducam_Mega methods
		ArducamCamera *cameraInstance = myCAM.getCameraInstance();

		if ((vid != 0x56) || (pid != 0x42))
		{
			debug_println(0, "Camera not detected or wrong model");
			return false;
		}

		debug_println(2, "OV5642 camera detected");

		// Set camera resolution and format
		myCAM.takePicture(CAM_IMAGE_MODE_QVGA, CAM_IMAGE_PIX_FMT_JPG);

		// Set JPEG quality
		myCAM.setImageQuality(DEFAULT_QUALITY);

		// Register callback for image processing
		// Parameters: callback function, buffer size, stop preview function
		myCAM.registerCallBack(processImageData, 512, stopPreview);

		debug_println(2, "Camera initialized successfully with callback");
		return true;
	}

	// Convert color values to the format expected by the display
	uint16_t convert_color(uint32_t color)
	{
		// Extract the 16-bit color value from the 32-bit parameter
		uint16_t color16 = (uint16_t)color;

// Check if we need to swap bytes for the display
#if defined(LV_COLOR_16_SWAP) && LV_COLOR_16_SWAP == 1
		return ((color16 & 0xFF) << 8) | ((color16 >> 8) & 0xFF);
#else
		return color16;
#endif
	}

	// Implement the rest of your C functions to use LGFX instead of TFT_eSPI
	void tft_fill_screen(uint32_t color)
	{
		lcd.fillScreen(convert_color(color));
	}

	void tft_draw_line(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint32_t color)
	{
		lcd.drawLine(x0, y0, x1, y1, convert_color(color));
	}

	void tft_set_text_color(uint32_t color)
	{
		lcd.setTextColor(convert_color(color));
	}

	void tft_set_text_size(uint32_t size)
	{
		lcd.setTextSize(size);
	}

	void tft_set_cursor(int16_t x, int16_t y)
	{
		lcd.setCursor(x, y);
	}

	void tft_print_text(const uint8_t *text)
	{
		lcd.print((const char *)text);
	}

	void tft_draw_rgb_bitmap(int16_t x, int16_t y, const uint16_t *bitmap, int16_t w, int16_t h)
	{
		debug_println(3, "Drawing RGB bitmap");

		// Check if bitmap pointer is valid
		if (!bitmap)
		{
			debug_println(0, "Bitmap pointer is null");
			return;
		}

		// Check if dimensions are valid
		if (w <= 0 || h <= 0)
		{
			debug_println(0, "Invalid bitmap dimensions");
			return;
		}

		// Draw the bitmap
		lcd.pushImage(x, y, w, h, bitmap);

		debug_println(3, "Bitmap drawn successfully");
	}

	bool sd_open_file(const uint8_t *filename, uint8_t len)
	{
		char fname[256];
		memcpy(fname, filename, len);
		fname[len] = '\0';

		debug_println(3, "Opening file from SD card");
		imageFile = SD.open(fname, FILE_READ);

		if (!imageFile)
		{
			debug_println(0, "Failed to open file");
			return false;
		}

		debug_println(3, "File opened successfully");
		return true;
	}

	bool sd_read_bytes(uint8_t *buffer, size_t len)
	{
		if (!imageFile)
		{
			debug_println(0, "No file open");
			return false;
		}

		size_t bytesRead = imageFile.read(buffer, len);

		// If this is a header read (typically small), print the dimensions
		if (len == sizeof(uint16_t) * 2)
		{
			uint16_t width = *((uint16_t *)buffer);
			uint16_t height = *((uint16_t *)(buffer + sizeof(uint16_t)));
			char msg[64];
			snprintf(msg, sizeof(msg), "Image dimensions: %dx%d", width, height);
			debug_println(2, msg);
		}

		if (bytesRead != len)
		{
			debug_println(0, "Failed to read bytes");
			return false;
		}

		return true;
	}

	void sd_close_file()
	{
		if (imageFile)
		{
			imageFile.close();
			debug_println(3, "File closed");
		}
	}

	// Function to turn the flash LED on
	void flash_led_on()
	{
		digitalWrite(FLASH_LED_PIN, HIGH);
	}

	// Function to turn the flash LED off
	void flash_led_off()
	{
		digitalWrite(FLASH_LED_PIN, LOW);
	}

	// Function to pulse the flash LED
	void flash_led_pulse(uint32_t duration_ms)
	{
		flash_led_on();
		delay(duration_ms);
		flash_led_off();
	}

	// Function to output decoded JPEG blocks to the screen
	bool tft_output(int16_t x, int16_t y, uint16_t w, uint16_t h, uint16_t *bitmap)
	{
		// Stop drawing if it goes off screen
		if (y >= lcd.height())
			return false;

		// Draw the decoded JPEG block to the screen
		lcd.pushImage(x, y, w, h, bitmap);

		// Return true to decode the next block
		return true;
	}

	// Initialize the JPEG decoder
	void setup_jpeg_decoder()
	{
		// Initialize the decoder
		jpgDecoder.setJpgScale(1); // 1 = no scaling, 2 = half size, 4 = quarter size
		jpgDecoder.setCallback(tft_output);
	}

	// Callback function to process camera data
	uint8_t processImageData(uint8_t *imagebuf, uint8_t length)
	{
		static bool jpegHeadFound = false;
		static uint32_t readImageLength = 0;

		// Check for JPEG header
		if (imagebuf[0] == 0xFF && imagebuf[1] == 0xD8)
		{
			jpegHeadFound = true;
			readImageLength = 0;
			debug_println(2, "JPEG header found");

			// Clear the screen before displaying new image
			lcd.fillScreen(TFT_BLACK);
		}

		// Process data if we've found the JPEG header
		if (jpegHeadFound)
		{
			readImageLength += length;

			// Use the JPEG decoder to process this chunk
			jpgDecoder.drawJpg(0, 0, imagebuf, length);

			// Check if we've reached the end of the image
			if (readImageLength >= myCAM.getTotalLength())
			{
				jpegHeadFound = false;
				debug_println(2, "JPEG image complete");
			}
		}

		return true; // Continue processing
	}

	// Function to stop preview
	void stopPreview()
	{
		debug_println(2, "Camera preview stopped");
		// Any cleanup needed when stopping the preview
	}

	// Function to start camera streaming
	bool start_camera_stream()
	{
		debug_println(2, "Starting camera stream...");

		// Start preview mode with appropriate resolution
		CamStatus status = myCAM.startPreview(CAM_VIDEO_MODE_1);
		if (status != CAM_ERR_SUCCESS)
		{
			debug_println(0, "Failed to start camera preview");
			return false;
		}

		debug_println(2, "Camera stream started");
		return true;
	}

	// Function to stop camera streaming
	void stop_camera_stream()
	{
		debug_println(2, "Stopping camera stream...");
		myCAM.stopPreview();
		debug_println(2, "Camera stream stopped");
	}

	// Main camera streaming function
	bool camera_stream_to_display(uint32_t duration_ms)
	{
		debug_println(2, "Streaming camera to display...");

		if (!start_camera_stream())
		{
			return false;
		}

		uint32_t start_time = millis();

		// Keep the stream running for the specified duration
		while (millis() - start_time < duration_ms)
		{
			// Reset watchdog
			esp_task_wdt_reset();

			// The actual image processing happens in the callback
			// Just need to call captureThread regularly
			myCAM.captureThread();

			// Small delay to prevent CPU hogging
			delay(10);
		}

		// Stop streaming
		stop_camera_stream();

		debug_println(2, "Camera stream completed");
		return true;
	}
}