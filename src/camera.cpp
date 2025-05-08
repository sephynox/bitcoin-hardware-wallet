#include <Arduino.h>
#include <SPI.h>
#include "camera.h"
#include <string.h>
#include "Arducam_Mega.h"

// External function declarations
extern "C"
{
	void debug_println(uint8_t level, const char *msg);
}

// Command data structure for queue
typedef struct
{
	uint8_t data[32]; // Command data
	uint8_t length;	  // Length of command data
} CommandData;

// Global queue handle
static QueueHandle_t command_queue = NULL;

// Global variables
bool camera_initialized = false;
bool camera_exists = false;
bool any_spi_initialized = false;

// Camera operations
uint8_t sendFlag = TRUE;
uint32_t readImageLength = 0;
uint8_t jpegHeadFlag = 0;

// Camera
ArducamCamera myCAM;

// Buffer for camera operations
bool new_frame_available = false;
uint8_t *frame_buffer = NULL;
uint32_t frame_buffer_length = 0;
uint32_t frame_buffer_capacity = 0;

// Process a camera command - Consolidated from ArducamLink.cpp
uint8_t process_camera_command(ArducamCamera *camera, uint8_t *commandBuff)
{
	CamStatus state;
	uint16_t gainValue = 0;
	uint32_t exposureValue = 0;
	uint32_t exposureLen1 = 0;
	uint32_t exposureLen2 = 0;
	uint32_t exposureLen3 = 0;

	uint8_t cameraResolution = camera->currentPictureMode;
	uint8_t cameraFormat = camera->currentPixelFormat;

	switch (commandBuff[0])
	{
	case SET_PICTURE_RESOLUTION: // Set Camera Resolution
		cameraResolution = commandBuff[1] & 0x0f;
		cameraFormat = (commandBuff[1] & 0x70) >> 4;
		takePicture(camera, (CAM_IMAGE_MODE)cameraResolution, (CAM_IMAGE_PIX_FMT)cameraFormat);
		break;
	case SET_VIDEO_RESOLUTION: // Set Video Resolution
		cameraResolution = commandBuff[1] & 0x0f;
		state = startPreview(camera, (CAM_VIDEO_MODE)cameraResolution);
		if (state == CAM_ERR_NO_CALLBACK)
		{
			debug_println(0, "Callback function is not registered");
		}
		break;
	case SET_BRIGHTNESS: // Set brightness
		setBrightness(camera, (CAM_BRIGHTNESS_LEVEL)commandBuff[1]);
		break;
	case SET_CONTRAST: // Set Contrast
		setContrast(camera, (CAM_CONTRAST_LEVEL)commandBuff[1]);
		break;
	case SET_SATURATION: // Set saturation
		setSaturation(camera, (CAM_STAURATION_LEVEL)commandBuff[1]);
		break;
	case SET_EV: // Set EV
		setEV(camera, (CAM_EV_LEVEL)commandBuff[1]);
		break;
	case SET_WHITEBALANCE: // Set White balance
		setAutoWhiteBalanceMode(camera, (CAM_WHITE_BALANCE)commandBuff[1]);
		break;
	case SET_SPECIAL_EFFECTS: // Set Special effects
		setColorEffect(camera, (CAM_COLOR_FX)commandBuff[1]);
		break;
	case SET_FOCUS_CONTROL: // Focus Control
		// Note: Open MUST be sent prior to any other mode
		setAutoFocus(camera, commandBuff[1]);
		if (commandBuff[1] == 0)
		{
			// If open mode, set to persistent mode
			setAutoFocus(camera, 0x02);
		}
		break;
	case SET_EXPOSUREANDGAIN_CONTROL: // exposure and Gain control
		setAutoExposure(camera, commandBuff[1] & 0x01);
		setAutoISOSensitive(camera, commandBuff[1] & 0x01);
		break;
	case SET_WHILEBALANCE_CONTROL: // white balance control
		setAutoWhiteBalance(camera, commandBuff[1] & 0x01);
		break;
	case SET_SHARPNESS:
		setSharpness(camera, (CAM_SHARPNESS_LEVEL)commandBuff[1]);
		break;
	case SET_MANUAL_GAIN: // manual gain control
		gainValue = (commandBuff[1] << 8) | commandBuff[2];
		setISOSensitivity(camera, gainValue);
		break;
	case SET_MANUAL_EXPOSURE: // manual exposure control
		exposureLen1 = commandBuff[1];
		exposureLen2 = commandBuff[2];
		exposureLen3 = commandBuff[3];
		exposureValue = (exposureLen1 << 16) | (exposureLen2 << 8) | exposureLen3;
		setAbsoluteExposure(camera, exposureValue);
		break;
	case GET_CAMERA_INFO: // Get Camera info
		debug_println(2, "Camera info requested");
		break;
	case TAKE_PICTURE:
		takePicture(camera, (CAM_IMAGE_MODE)cameraResolution, (CAM_IMAGE_PIX_FMT)cameraFormat);
		break;
	case DEBUG_WRITE_REGISTER:
		debugWriteRegister(camera, commandBuff + 1);
		break;
	case STOP_STREAM:
		stopPreview(camera);
		break;
	case GET_FRM_VER_INFO: // Get Firmware version info
		debug_println(2, "Firmware version requested");
		break;
	case GET_SDK_VER_INFO: // Get sdk version info
		debug_println(2, "SDK version requested");
		break;
	case RESET_CAMERA:
		reset(camera);
		break;
	case SET_IMAGE_QUALITY:
		setImageQuality(camera, (IMAGE_QUALITY)commandBuff[1]);
		break;
	}
	return CAM_ERR_SUCCESS;
}

// Clear buffer callback for camera
void clearBuffer()
{
	// Clean up frame buffer
	if (frame_buffer != NULL)
	{
		free(frame_buffer);

		frame_buffer = NULL;
		frame_buffer_length = 0;
		frame_buffer_capacity = 0;
	}
}

// Read buffer callback for camera
uint8_t readBuffer(uint8_t *imagebuf, uint8_t length)
{
	static uint32_t accumulatedLength = 0;
	static uint32_t frameCount = 0;

	if (imagebuf[0] == 0xff && imagebuf[1] == 0xd8)
	{
		// Start of a new JPEG frame
		jpegHeadFlag = 1;
		readImageLength = 0;
		accumulatedLength = 0;
		frameCount++;

		// Reset frame buffer
		if (frame_buffer != NULL)
		{
			clearBuffer();
		}

		// Allocate buffer based on expected image size
		frame_buffer_capacity = myCAM.totalLength;
		frame_buffer = (uint8_t *)malloc(frame_buffer_capacity);
		if (frame_buffer == NULL)
		{
			debug_println(0, "Failed to allocate frame buffer");
			return sendFlag;
		}

		// Copy data to frame buffer
		memcpy(frame_buffer, imagebuf, length);
		frame_buffer_length = length;
		accumulatedLength = length;
	}
	else if (jpegHeadFlag == 1)
	{
		// Continue receiving frame data
		readImageLength += length;
		accumulatedLength += length;

		// Append to frame buffer if there's space
		if (frame_buffer != NULL && frame_buffer_length + length <= frame_buffer_capacity)
		{
			memcpy(frame_buffer + frame_buffer_length, imagebuf, length);
			frame_buffer_length += length;
		}
		else if (frame_buffer != NULL)
		{
			debug_println(0, "Frame buffer overflow - chunk discarded");
		}

		// Check if we've received the complete frame or close to it (within 100 bytes)
		if (accumulatedLength >= myCAM.totalLength ||
			(myCAM.totalLength - accumulatedLength < 100 && accumulatedLength >= myCAM.totalLength * 0.95))
		{
			// Frame complete or close enough
			jpegHeadFlag = 0;
			// Signal that a new frame is available for display
			new_frame_available = true;
		}
	}

	return sendFlag;
}

// Stop Callback
void stop_callback()
{
	reset(&myCAM);
}

//
// Extern "C" functions for Rust FFI interface
//

extern "C"
{
	// Setup the camera for use
	bool setup_camera()
	{
		if (camera_initialized)
		{
			debug_println(1, "Camera already initialized");
			return true;
		}

		if (!camera_exists)
		{
			debug_println(3, "Initializing Camera...");
			// Create camera with CS pin
			myCAM = createArducamCamera(CAMERA_PIN_CS);

			camera_exists = true;
		}

		// Initialize camera
		int result = begin(&myCAM);
		if (result != 0)
		{
			debug_println(0, "Camera initialization failed");
			return false;
		}

		// Initialize the command queue
		if (command_queue == NULL)
		{
			command_queue = xQueueCreate(50, sizeof(CommandData));
			if (command_queue == NULL)
			{
				debug_println(0, "Failed to create command queue");
				return false;
			}
		}

		// Register callbacks - this is critical for frame processing
		registerCallback(&myCAM, readBuffer, 200, stop_callback);

		// NOTE: This is required to get auto focus to work
		setAutoFocus(&myCAM, 0);

		camera_initialized = true;
		any_spi_initialized = true;

		return true;
	}

	// Set camera autofocus mode
	bool camera_set_autofocus_mode(uint8_t mode)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set autofocus");
			return false;
		}

		// Create command buffer for SET_FOCUS_CONTROL
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_FOCUS_CONTROL; // Command ID
		cmd_buffer[1] = mode;			   // Mode parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set autofocus command");
			return false;
		}

		return true;
	}

	// Set camera brightness
	bool camera_set_brightness(uint8_t brightness)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set brightness");
			return false;
		}

		// Create command buffer for SET_BRIGHTNESS
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_BRIGHTNESS; // Command ID
		cmd_buffer[1] = brightness;		// Brightness parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set brightness command");
			return false;
		}

		return true;
	}

	// Set camera contrast
	bool camera_set_contrast(uint8_t contrast)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set contrast");
			return false;
		}

		// Create command buffer for SET_CONTRAST
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_CONTRAST; // Command ID
		cmd_buffer[1] = contrast;	  // Contrast parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set contrast command");
			return false;
		}

		return true;
	}

	// Set camera saturation
	bool camera_set_saturation(uint8_t saturation)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set saturation");
			return false;
		}

		// Create command buffer for SET_SATURATION
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_SATURATION; // Command ID
		cmd_buffer[1] = saturation;		// Saturation parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set saturation command");
			return false;
		}

		return true;
	}

	// Set camera white balance
	bool camera_set_white_balance(uint8_t mode)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set white balance");
			return false;
		}

		// Create command buffer for SET_WHITEBALANCE
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_WHITEBALANCE; // Command ID
		cmd_buffer[1] = mode;			  // White balance mode

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set white balance command");
			return false;
		}

		return true;
	}

	// Set camera exposure value
	bool camera_set_exposure_value(uint8_t value)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set exposure value");
			return false;
		}

		// Create command buffer for SET_EXPOSUREANDGAIN_CONTROL
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_EXPOSUREANDGAIN_CONTROL; // Command ID
		cmd_buffer[1] = value;						 // Exposure value

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set exposure value command");
			return false;
		}

		return true;
	}

	// Set camera sharpness
	bool camera_set_sharpness(uint8_t sharpness)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot set sharpness");
			return false;
		}

		// Create command buffer for SET_SHARPNESS
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_SHARPNESS; // Command ID
		cmd_buffer[1] = sharpness;	   // Sharpness parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send set sharpness command");
			return false;
		}

		return true;
	}

	// Get current camera frame
	bool camera_get_frame(uint8_t **buffer, uint32_t *size)
	{
		static uint32_t frame_request_count = 0;
		static uint32_t frame_success_count = 0;
		frame_request_count++;

		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized when requesting frame");
			return false;
		}

		// Check if a new frame is available
		if (!new_frame_available)
		{
			return false;
		}

		if (frame_buffer == NULL)
		{
			debug_println(0, "Frame buffer is NULL despite new_frame_available=true");
			new_frame_available = false; // Reset the flag since we can't return this frame
			return false;
		}

		// Return the current frame
		*buffer = frame_buffer;
		*size = frame_buffer_length;
		// Reset flag so we don't return the same frame multiple times
		new_frame_available = false;

		// Increment success counter and log
		frame_success_count++;
		return true;
	}

	// Send a command to the camera task via the queue
	bool send_camera_command(uint8_t *command_data, uint8_t length)
	{
		if (command_queue == NULL)
		{
			debug_println(0, "Command queue not initialized");
			return false;
		}

		if (length > sizeof(CommandData::data))
		{
			debug_println(0, "Command too long for queue");
			return false;
		}

		// Create command data structure
		CommandData cmd_data;
		memcpy(cmd_data.data, command_data, length);
		cmd_data.length = length;

		// Send to queue with timeout
		if (xQueueSend(command_queue, &cmd_data, pdMS_TO_TICKS(100)) != pdTRUE)
		{
			debug_println(0, "Failed to send command to queue (queue might be full)");
			return false;
		}

		return true;
	}

	// Set picture resolution and format
	bool camera_set_picture_resolution(uint8_t resolution, uint8_t format)
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized");
			return false;
		}

		// Format is in bits 6:4, resolution is in bits 3:0
		uint8_t format_value = (format << 4);
		uint8_t resolution_value = resolution & 0x0F;
		uint8_t combined = format_value | resolution_value;

		// Create command data
		uint8_t cmd[2] = {SET_PICTURE_RESOLUTION, combined};

		// Send the command
		return send_camera_command(cmd, 2);
	}

	// Start camera streaming with specified resolution
	bool camera_start_streaming(uint8_t resolution)
	{
		if (!camera_initialized)
		{
			// Initialize camera if not already initialized
			if (!setup_camera())
			{
				debug_println(0, "Failed to initialize camera");
				return false;
			}
		}

		debug_println(3, "Starting camera stream...");

		// Map resolution value to camera mode
		CAM_VIDEO_MODE mode;

		switch (resolution)
		{
		case 0:
			mode = CAM_VIDEO_MODE_0; // QVGA
			break;
		case 1:
			mode = CAM_VIDEO_MODE_1; // QVGA
			break;
		default:
			mode = CAM_VIDEO_MODE_0; // Default to QVGA
			break;
		}

		// Create command buffer for SET_VIDEO_RESOLUTION
		uint8_t cmd_buffer[2] = {0};
		cmd_buffer[0] = SET_VIDEO_RESOLUTION; // Command ID
		cmd_buffer[1] = (uint8_t)mode;		  // Mode parameter

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 2))
		{
			debug_println(0, "Failed to send start stream command");
			return false;
		}

		// Enable auto focus by default
		camera_set_autofocus_mode(AUTOFOCUS_MODE_PERSISTENT);

		// Reset frame flags
		new_frame_available = false;

		return true;
	}

	// Stop camera streaming
	bool camera_stop_streaming()
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized");
			return false;
		}

		// Clean up frame buffer
		clearBuffer();

		// Create command buffer for STOP_STREAM
		uint8_t cmd_buffer[1] = {0};
		cmd_buffer[0] = STOP_STREAM; // Command ID

		// Send the command to the buffer
		if (!send_camera_command(cmd_buffer, 1))
		{
			debug_println(0, "Failed to send stop stream command");
			return false;
		}

		return true;
	}

	// Take a picture
	bool camera_take_picture()
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized");
			return false;
		}

		// Create command data
		uint8_t cmd[1] = {TAKE_PICTURE};

		// Send the command
		return send_camera_command(cmd, 1);
	}

	// Reset the camera
	bool camera_reset()
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized");
			return false;
		}

		// Create command data
		uint8_t cmd[1] = {RESET_CAMERA};

		// Send the command
		return send_camera_command(cmd, 1);
	}

	// Process camera frames - can be called from Rust
	void tick_camera_process(void *camera_ptr)
	{
		// If camera_ptr is NULL, use the global myCAM instance
		ArducamCamera *camera = (camera_ptr == NULL) ? &myCAM : (ArducamCamera *)camera_ptr;

		// Check if there are any commands in the queue
		if (command_queue != NULL)
		{
			CommandData received_cmd;
			if (xQueueReceive(command_queue, &received_cmd, 0) == pdTRUE)
			{
				process_camera_command(camera, received_cmd.data);
			}
		}

		// Capture a frame if the camera is initialized
		if (camera_initialized)
		{
			// This will trigger the readBuffer callback when data is available
			// Call the Arducam library function to capture a frame exactly as in the original working code
			captureThread(camera);
		}
	}

	// Close camera and release resources
	bool camera_close()
	{
		if (!camera_initialized)
		{
			debug_println(0, "Camera not initialized, cannot close");
			return false;
		}

		// Stop the stream
		camera_stop_streaming();

		// Delete the command queue if it exists
		if (command_queue != NULL)
		{
			vQueueDelete(command_queue);
			command_queue = NULL;
		}

		// Unset camera initialized flag
		camera_initialized = false;
		return true;
	}

} // extern "C"
