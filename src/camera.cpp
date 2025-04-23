#include <Arduino.h>
#include <SPI.h>
#include "camera.h"
#include <string.h>
#include "Arducam_Mega.h"
#include "ArducamLink.h"

// External function declarations
extern "C" {
    void debug_println(uint8_t level, const char *msg);
}

// Global variables
bool camera_initialized = false;
bool camera_spi_initialized = false;
bool any_spi_initialized = false;

// Camera operations
uint8_t temp             = 0xff;
uint8_t commandBuff[20]  = {0};
uint8_t commandLength    = 0;
uint8_t sendFlag         = TRUE;
uint32_t readImageLength = 0;
uint8_t jpegHeadFlag     = 0;

// Camera
ArducamCamera myCAM;

// Buffer for camera operations
bool new_frame_available = false;
uint8_t* frame_buffer = NULL;
uint32_t frame_buffer_length = 0;
uint32_t frame_buffer_capacity = 0;

// Task
TaskHandle_t camera_task_handle = NULL;

// Clear buffer callback for camera 
void clearBuffer()
{
    // Clean up frame buffer
    if (frame_buffer != NULL) {
        free(frame_buffer);

        frame_buffer = NULL;
        frame_buffer_length = 0;
        frame_buffer_capacity = 0;
    }
}

void stopTask()
{
    if (camera_task_handle != NULL) {
        debug_println(2, "Stopping camera task");
        vTaskDelete(camera_task_handle);
        camera_task_handle = NULL;
    }
}

// Read buffer callback for camera
uint8_t readBuffer(uint8_t* imagebuf, uint8_t length)
{
    static uint32_t accumulatedLength = 0;
    
    if (imagebuf[0] == 0xff && imagebuf[1] == 0xd8) {
        // Start of a new JPEG frame
        jpegHeadFlag = 1;
        readImageLength = 0;
        accumulatedLength = 0;
        
        char debug_msg[100];
        sprintf(debug_msg, "Starting new JPEG frame, expected total length: %lu", (unsigned long)myCAM.totalLength);
        debug_println(1, debug_msg);
        
        // Reset frame buffer
        if (frame_buffer != NULL) {
            clearBuffer();
        }
        
        // Allocate buffer based on expected image size
        frame_buffer_capacity = myCAM.totalLength;
        frame_buffer = (uint8_t*)malloc(frame_buffer_capacity);
        if (frame_buffer == NULL) {
            debug_println(0, "Failed to allocate frame buffer");
            return sendFlag;
        }
        
        // Copy data to frame buffer
        memcpy(frame_buffer, imagebuf, length);
        frame_buffer_length = length;
        accumulatedLength = length;
        
        // Original ArduCAM protocol handling
        arducamUartWrite(0xff);
        arducamUartWrite(0xAA);
        arducamUartWrite(0x01);
        arducamUartWrite((uint8_t)(myCAM.totalLength & 0xff));
        arducamUartWrite((uint8_t)((myCAM.totalLength >> 8) & 0xff));
        arducamUartWrite((uint8_t)((myCAM.totalLength >> 16) & 0xff));
        arducamUartWrite((uint8_t)((myCAM.receivedLength >> 24) & 0xff));
        arducamUartWrite(myCAM.currentPixelFormat);
    }
    else if (jpegHeadFlag == 1) {
        // Continue receiving frame data
        readImageLength += length;
        accumulatedLength += length;
        
        // Log progress every ~600 bytes to avoid flooding logs
        if (accumulatedLength % 600 < length) {
            char debug_msg[100];
            sprintf(debug_msg, "Progress: %lu/%lu bytes (%.1f%%)", 
                    (unsigned long)accumulatedLength, 
                    (unsigned long)myCAM.totalLength,
                    (float)accumulatedLength * 100.0f / myCAM.totalLength);
            debug_println(2, debug_msg);
        }
        
        // Append to frame buffer if there's space
        if (frame_buffer != NULL && frame_buffer_length + length <= frame_buffer_capacity) {
            memcpy(frame_buffer + frame_buffer_length, imagebuf, length);
            frame_buffer_length += length;
        }
        
        // Check if we've received the complete frame or close to it (within 100 bytes)
        if (accumulatedLength >= myCAM.totalLength || 
            (myCAM.totalLength - accumulatedLength < 100 && accumulatedLength >= myCAM.totalLength * 0.95)) {
            // Frame complete or close enough
            jpegHeadFlag = 0;
            
            // Signal that a new frame is available for display
            new_frame_available = true;

            char debug_msg[100];
            sprintf(debug_msg, "Frame complete: %lu/%lu bytes", 
                    (unsigned long)frame_buffer_length, 
                    (unsigned long)myCAM.totalLength);
            debug_println(1, debug_msg);
            
            // Original ArduCAM protocol handling
            arducamUartWrite(0xff);
            arducamUartWrite(0xBB);
        }
    }
    
    return sendFlag;
}

// Stop preview callback - matches example exactly
void stop_preview()
{
    readImageLength = 0;
    jpegHeadFlag    = 0;
    uint32_t len    = 9;

    arducamUartWrite(0xff);
    arducamUartWrite(0xBB);
    arducamUartWrite(0xff);
    arducamUartWrite(0xAA);
    arducamUartWrite(0x06);
    arducamUartWriteBuff((uint8_t*)&len, 4);
    arducamUartWrite(0xff);
    arducamUartWrite(0xBB);
}

bool init_camera()
{
    // Reset camera-related flags
    camera_initialized = false;
    camera_spi_initialized = false;

    debug_println(2, "Initializing Camera...");
    
    // Create camera with CS pin - exactly like example
    myCAM = createArducamCamera(PIN_NUM_CS);
    
    // Initialize camera - exactly like example
    int result = begin(&myCAM);
    if (result != 0) {
        debug_println(0, "Camera initialization failed");
        return false;
    }
    
    debug_println(2, "Camera begin completed!");

    // Register callbacks - exactly like example
    registerCallback(&myCAM, readBuffer, 200, stop_preview);
    debug_println(2, "Camera callbacks registered");

    // Main camera loop - similar to example
    camera_initialized = true;
    any_spi_initialized = true;
    
    return true;
}

// Camera task that runs the main camera loop
void camera_task(void* parameter)
{
    debug_println(1, "Camera task started");

    while (1) {
        if (arducamUartAvailable()) {
            temp = arducamUartRead();
            if (temp == 0x55) {
                while (arducamUartAvailable()) {
                    commandBuff[commandLength] = arducamUartRead();
                    if (commandBuff[commandLength] == 0xAA) {
                        break;
                    }
                    commandLength++;
                }

                uartCommandProcessing(&myCAM, commandBuff);
                commandLength = 0;
            }
        }

        // Check if we have a complete frame
        if (new_frame_available && frame_buffer != NULL) {
            char debug_msg[50];
            sprintf(debug_msg, "New frame ready: %lu bytes", (unsigned long)frame_buffer_length);
            debug_println(1, debug_msg);
        }

        captureThread(&myCAM);
        vTaskDelay(20/portTICK_PERIOD_MS);
    }
}

// Start camera streaming
bool camera_start_stream(uint8_t resolution)
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized, cannot start stream");
        return false;
    }
    
    debug_println(1, "Starting camera stream...");
    
    // Map resolution value to camera mode
    CAM_VIDEO_MODE mode;
    
    switch (resolution) {
        case 0:
            mode = CAM_VIDEO_MODE_0;  // QQVGA
            break;
        case 1:
            mode = CAM_VIDEO_MODE_1;  // QVGA
            break;
        default:
            mode = CAM_VIDEO_MODE_0;  // Default to QQVGA
            break;
    }
    
    // Set video mode and start preview
    startPreview(&myCAM, mode);
    
    // Reset frame flags
    new_frame_available = false;

    // Start the camera task if not already running
    if (camera_task_handle == NULL) {
        xTaskCreate(
            camera_task,          // Task function
            "camera_task",        // Name
            4096,                 // Stack size
            NULL,                 // Parameters
            5,                    // Priority
            &camera_task_handle   // Task handle
        );
        
        if (camera_task_handle == NULL) {
            debug_println(0, "Failed to create camera task");
            return false;
        }
    }

    debug_println(1, "Camera stream started");
    return true;
}

// End camera streaming
bool camera_end_stream()
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized");
        return false;
    }
    
    debug_println(1, "Stopping camera stream...");
    
    // Stop the camera task if running
    stopTask();
    // Clean up frame buffer
    clearBuffer();
    
    // Stop preview
    stopPreview(&myCAM);

    debug_println(1, "Camera stream stopped");
    return true;
}

// Get current camera frame
bool camera_get_current_frame(uint8_t** buffer, uint32_t* size)
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized");
        return false;
    }
    
    // Check if a new frame is available
    if (new_frame_available) {
        debug_println(2, "New frame available flag!");
        return false;
    } 
    
    if (frame_buffer == NULL) {
        debug_println(0, "Frame buffer is NULL");
        return false;
    }
    
    // Return the current frame
    *buffer = frame_buffer;
    *size = frame_buffer_length;
    
    char debug_msg[50];
    sprintf(debug_msg, "Returning frame: %lu bytes", (unsigned long)frame_buffer_length);
    debug_println(1, debug_msg);
    
    // Reset flag so we don't return the same frame multiple times
    new_frame_available = false;
    
    return true;
}

// Take a photo and save to buffer
bool take_photo(uint8_t* buffer, size_t* size, size_t max_size)
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized, cannot take photo");
        return false;
    }
    
    debug_println(1, "Taking photo...");
    
    // Take picture with VGA resolution in JPEG format
    takePicture(&myCAM, CAM_IMAGE_MODE_VGA, CAM_IMAGE_PIX_FMT_JPG);
    
    // Photo is handled by the callback
    debug_println(1, "Photo taken");
    
    return true;
}

// Set camera resolution
bool set_camera_resolution(uint8_t resolution)
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized, cannot set resolution");
        return false;
    }
    
    // Map resolution value to camera mode
    CAM_IMAGE_MODE mode;
    
    switch (resolution) {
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
    
    // Set resolution for both image and video modes
    takePicture(&myCAM, mode, CAM_IMAGE_PIX_FMT_JPG);
    
    debug_println(1, "Camera resolution set");
    return true;
}

// Close camera and release resources
void close_camera()
{
    if (camera_initialized) {
        stopPreview(&myCAM);
        camera_initialized = false;
    }

    // Stop the camera task if running
    stopTask();
    // Clear the buffer
    clearBuffer();
    
    debug_println(1, "Camera closed");
}

// Debug function to print camera status
void print_camera_status()
{
    char status[100];
    sprintf(status, "Camera Status: initialized=%d", 
            camera_initialized ? 1 : 0);
    debug_println(0, status);
}