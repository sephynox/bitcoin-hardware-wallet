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

uint8_t temp             = 0xff;
uint8_t commandBuff[20]  = {0};
uint8_t commandLength    = 0;
uint8_t sendFlag         = TRUE;
uint32_t readImageLength = 0;
uint8_t jpegHeadFlag     = 0;

// Camera
ArducamCamera myCAM;

// Buffer for camera operations
uint8_t buffer[MAX_FIFO_SIZE];

// Read buffer callback for camera - matches example exactly
uint8_t readBuffer(uint8_t* imagebuf, uint8_t length)
{
    if (imagebuf[0] == 0xff && imagebuf[1] == 0xd8) {
        jpegHeadFlag    = 1;
        readImageLength = 0;
        arducamUartWrite(0xff);
        arducamUartWrite(0xAA);
        arducamUartWrite(0x01);
        arducamUartWrite((uint8_t)(myCAM.totalLength & 0xff));
        arducamUartWrite((uint8_t)((myCAM.totalLength >> 8) & 0xff));
        arducamUartWrite((uint8_t)((myCAM.totalLength >> 16) & 0xff));
        arducamUartWrite((uint8_t)((myCAM.receivedLength >> 24) & 0xff));
        arducamUartWrite(myCAM.currentPixelFormat);
    }
    if (jpegHeadFlag == 1) {
        readImageLength += length;
        uartWriteBuffer(imagebuf, length);
    }
    if (readImageLength == myCAM.totalLength) {
        jpegHeadFlag = 0;
        arducamUartWrite(0xff);
        arducamUartWrite(0xBB);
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
    
    debug_println(2, "Camera begin complete");

    // Register callbacks - exactly like example
    registerCallback(&myCAM, readBuffer, 200, stop_preview);
    debug_println(2, "Callbacks registered");

    // Main camera loop - similar to example
    camera_initialized = true;
    any_spi_initialized = true;
    
    // Start a separate task for camera processing
    xTaskCreate(camera_task, "camera_task", 4096, NULL, 5, NULL);
    
    return true;
}

// Camera task that runs the main camera loop
void camera_task(void* parameter)
{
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
        captureThread(&myCAM);
        vTaskDelay(20/portTICK_PERIOD_MS);
    }
}

// Stream camera to display for specified duration
bool camera_stream_to_display(uint32_t duration_ms)
{
    if (!camera_initialized) {
        debug_println(0, "Camera not initialized, cannot stream");
        return false;
    }
    
    debug_println(1, "Starting camera stream to display...");
    
    // Set video mode to VGA
    startPreview(&myCAM, CAM_VIDEO_MODE_0);
    
    uint32_t start_time = millis();
    
    while (millis() - start_time < duration_ms) {
        // Process any pending camera data
        delayMs(100);
        
        // Check for errors
        if (!camera_initialized) {
            debug_println(0, "Camera disconnected during streaming");
            return false;
        }
    }
    
    // Stop preview
    stopPreview(&myCAM);
    debug_println(1, "Camera stream completed");
    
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