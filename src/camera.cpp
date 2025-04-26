#include <Arduino.h>
#include <SPI.h>
#include "camera.h"
#include <string.h>
#include "Arducam_Mega.h"
#include "ArducamLink.h"

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
}

// Command data structure for queue
typedef struct
{
    uint8_t data[32]; // Command data
    uint8_t length;   // Length of command data
} CommandData;

// Global queue handle
static QueueHandle_t command_queue = NULL;

// Global variables
bool camera_initialized = false;
bool camera_exists = false;
bool any_spi_initialized = false;

// Camera operations
uint8_t temp = 0xff;
uint8_t commandBuff[20] = {0};
uint8_t commandLength = 0;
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

// Task
TaskHandle_t camera_task_handle = NULL;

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

void stopTask()
{
    if (camera_task_handle != NULL)
    {
        debug_println(2, "Stopping camera task");
        vTaskDelete(camera_task_handle);
        camera_task_handle = NULL;
    }
}

// Read buffer callback for camera
uint8_t readBuffer(uint8_t *imagebuf, uint8_t length)
{
    static uint32_t accumulatedLength = 0;

    if (imagebuf[0] == 0xff && imagebuf[1] == 0xd8)
    {
        // Start of a new JPEG frame
        jpegHeadFlag = 1;
        readImageLength = 0;
        accumulatedLength = 0;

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

        // Send the data to ArducamLink
        // uartWriteBuffer(imagebuf, length);

        // Append to frame buffer if there's space
        if (frame_buffer != NULL && frame_buffer_length + length <= frame_buffer_capacity)
        {
            memcpy(frame_buffer + frame_buffer_length, imagebuf, length);
            frame_buffer_length += length;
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
    debug_println(3, "Stop callback, resetting camera...");
    reset(&myCAM);
}

// Camera task that runs the main camera loop
void camera_task(void *parameter)
{
    debug_println(1, "Camera task started");

    char msg[255] = {0};

    // Command data for receiving from queue
    CommandData received_cmd;

    while (1)
    {
        // Check for commands in the queue (non-blocking)
        if (command_queue != NULL && xQueueReceive(command_queue, &received_cmd, 0) == pdTRUE)
        {
            // Process the command
            sprintf(msg, "Processing command from queue with length: %d", received_cmd.length);
            debug_println(3, msg);

            uartCommandProcessing(&myCAM, received_cmd.data);
        }

        captureThread(&myCAM);
        vTaskDelay(10 / portTICK_PERIOD_MS);
    }
}

bool init_camera()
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
        myCAM = createArducamCamera(PIN_NUM_CS);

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
        command_queue = xQueueCreate(5, sizeof(CommandData)); // Buffer for 5 commands
        if (command_queue == NULL)
        {
            debug_println(0, "Failed to create command queue");
            return false;
        }
        debug_println(2, "Command queue created");
    }

    debug_println(2, "Camera begin completed!");

    // Register callbacks
    registerCallback(&myCAM, readBuffer, 200, stop_callback);
    debug_println(2, "Camera callbacks registered");

    // Start the camera task if not already running
    if (camera_task_handle == NULL)
    {
        xTaskCreate(
            camera_task,        // Task function
            "camera_task",      // Name
            8192,               // Stack size
            NULL,               // Parameters
            10,                 // Priority
            &camera_task_handle // Task handle
        );

        if (camera_task_handle == NULL)
        {
            debug_println(0, "Failed to create camera task");
            return false;
        }
    }

    camera_initialized = true;
    any_spi_initialized = true;

    return true;
}

// Start camera streaming
bool camera_start_stream(uint8_t resolution)
{
    if (!camera_initialized)
    {
        // Initialize camera if not already initialized
        init_camera();
    }

    debug_println(3, "Starting camera stream...");

    // Map resolution value to camera mode
    CAM_VIDEO_MODE mode;

    switch (resolution)
    {
    case 0:
        mode = CAM_VIDEO_MODE_0; // QQVGA
        break;
    case 1:
        mode = CAM_VIDEO_MODE_1; // QVGA
        break;
    default:
        mode = CAM_VIDEO_MODE_0; // Default to QQVGA
        break;
    }

    // Create command buffer for SET_VIDEO_RESOLUTION
    uint8_t cmd_buffer[2] = {0};
    cmd_buffer[0] = SET_VIDEO_RESOLUTION; // Command ID
    cmd_buffer[1] = (uint8_t)mode;        // Mode parameter

    // Send the command to the buffer
    if (!send_camera_command(cmd_buffer, 2))
    {
        debug_println(0, "Failed to send start stream command");
        return false;
    }

    // Reset frame flags
    new_frame_available = false;
    return true;
}

// End camera streaming
bool camera_end_stream()
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized");
        return false;
    }

    debug_println(1, "Stopping camera stream...");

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

// Get current camera frame
bool camera_get_current_frame(uint8_t **buffer, uint32_t *size)
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized");
        return false;
    }

    // Check if a new frame is available
    if (!new_frame_available)
    {
        return false;
    }

    if (frame_buffer == NULL)
    {
        debug_println(0, "Frame buffer is NULL");
        return false;
    }

    // Return the current frame
    *buffer = frame_buffer;
    *size = frame_buffer_length;
    // Reset flag so we don't return the same frame multiple times
    new_frame_available = false;

    return true;
}

// Take a photo and save to buffer
bool take_photo(uint8_t *buffer, size_t *size, size_t max_size)
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized, cannot take photo");
        return false;
    }

    debug_println(1, "Taking photo...");

    // Create command buffer for TAKE_PICTURE
    uint8_t cmd_buffer[1] = {0};
    cmd_buffer[0] = TAKE_PICTURE; // Command ID

    // Send the command to the buffer
    if (!send_camera_command(cmd_buffer, 1))
    {
        debug_println(0, "Failed to send take picture command");
        return false;
    }

    return true;
}

// Set camera resolution
bool set_camera_resolution(uint8_t resolution)
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized, cannot set resolution");
        return false;
    }

    // Map resolution value to camera mode
    CAM_IMAGE_MODE mode;

    switch (resolution)
    {
    case 0:
        mode = CAM_IMAGE_MODE_QQVGA;
        break;
    case 1:
        mode = CAM_IMAGE_MODE_QVGA;
        break;
    case 2:
        mode = CAM_IMAGE_MODE_VGA;
        break;
    case 3:
        mode = CAM_IMAGE_MODE_SVGA;
        break;
    case 4:
        mode = CAM_IMAGE_MODE_HD;
        break;
    case 5:
        mode = CAM_IMAGE_MODE_SXGAM;
        break;
    case 6:
        mode = CAM_IMAGE_MODE_UXGA;
        break;
    default:
        mode = CAM_IMAGE_MODE_VGA;
        break;
    }

    // Create command buffer for SET_PICTURE_RESOLUTION
    uint8_t cmd_buffer[2] = {0};
    uint8_t format_mode = (uint8_t)mode | (CAM_IMAGE_PIX_FMT_JPG << 4); // Combine resolution and format

    cmd_buffer[0] = SET_PICTURE_RESOLUTION; // Command ID
    cmd_buffer[1] = format_mode;            // Combined mode and format

    // Send the command to the buffer
    if (!send_camera_command(cmd_buffer, 2))
    {
        debug_println(0, "Failed to send set resolution command");
        return false;
    }

    return true;
}

bool camera_set_autofocus(uint8_t mode)
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized, cannot set autofocus");
        return false;
    }

    // Create command buffer for SET_FOCUS_CONTROL
    uint8_t cmd_buffer[2] = {0};
    cmd_buffer[0] = SET_FOCUS_CONTROL; // Command ID
    cmd_buffer[1] = mode;              // Mode parameter

    // Send the command to the buffer
    if (!send_camera_command(cmd_buffer, 2))
    {
        debug_println(0, "Failed to send set autofocus command");
        return false;
    }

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

// Close camera and release resources
void close_camera()
{
    if (!camera_initialized)
    {
        debug_println(0, "Camera not initialized, cannot close");
        return;
    }

    // Stop the stream
    camera_end_stream();
    // Stop the camera task if running
    stopTask();

    // Delete the command queue if it exists
    if (command_queue != NULL)
    {
        vQueueDelete(command_queue);
        command_queue = NULL;
        debug_println(2, "Command queue deleted");
    }

    // Unset camera initialized flag
    camera_initialized = false;

    debug_println(1, "Camera closed.");
}
