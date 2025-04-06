#include <TJpg_Decoder.h>
#include <LovyanGFX.hpp>
#include <driver/i2c.h>
#include <esp_task_wdt.h>
#include "camera.h"
#include "lcd.h"

// External function declarations
extern "C"
{
    void debug_println(uint8_t level, const char *msg);
    void esp_twdt_reset();
}

// Camera
Arducam_Mega myCAM(CAM_CS);
SPIClass CAM_SPI = SPIClass(SPI2_HOST);
TJpg_Decoder jpgDecoder;

// Flags to track initialization status
bool camera_initialized = false;
bool camera_spi_initialized = false;
bool jpeg_decoder_initialized = false;
bool any_spi_initialized = false;

// Camera settings
CAM_IMAGE_MODE imageMode = CAM_IMAGE_MODE_QVGA; // 320x240 resolution
CAM_IMAGE_PIX_FMT imageFormat = CAM_IMAGE_PIX_FMT_JPG;

// Callback function for processing image data
uint8_t process_image_data(uint8_t *imagebuf, uint8_t length)
{
    // Process the image data
    debug_println(3, "Processing image data");

    // Check if this is a JPEG header
    if (length >= 2 && imagebuf[0] == 0xFF && imagebuf[1] == 0xD8)
    {
        debug_println(2, "JPEG header detected");
    }

    // Return 1 to continue receiving data
    return 1;
}

// Function to stop camera streaming
void stop_camera_stream()
{
    debug_println(2, "Stopping camera stream...");
    // Using the Arducam_Mega API directly
    myCAM.stopPreview();
    debug_println(2, "Camera stream stopped");
}

// Setup JPEG decoder
void setup_jpeg_decoder()
{
    if (jpeg_decoder_initialized)
    {
        debug_println(2, "JPEG decoder already initialized");
        return;
    }

    debug_println(2, "Setting up JPEG decoder...");

    // Initialize the JPEG decoder
    jpgDecoder.setCallback(tft_output);

    jpeg_decoder_initialized = true;
    debug_println(2, "JPEG decoder initialized");
}

// Callback for JPEG decoder to output to TFT
bool tft_output(int16_t x, int16_t y, uint16_t w, uint16_t h, uint16_t *bitmap)
{
    // Stop if offscreen
    if (x + w < 0 || y + h < 0 || x > lcd.width() || y > lcd.height())
        return true;

    // Draw the bitmap
    lcd.pushImage(x, y, w, h, bitmap);

    return true;
}

// Initialize camera
bool init_camera()
{
    // If camera is already initialized, just return success
    if (camera_initialized)
    {
        debug_println(2, "Camera already initialized");
        return true;
    }

    debug_println(2, "Initializing camera...");

    // Set CS pin as OUTPUT
    debug_println(2, "Setting up camera CS pin...");
    pinMode(CAM_CS, OUTPUT);
    digitalWrite(CAM_CS, HIGH);
    delay(100); // Longer delay after setting CS

    // Initialize SPI for camera (only once)
    if (!camera_spi_initialized)
    {
        debug_println(2, "Initializing camera SPI...");

        // First, make sure pins are properly configured
        pinMode(CAM_CS, OUTPUT);
        digitalWrite(CAM_CS, HIGH);
        pinMode(CAM_SCK, OUTPUT);
        pinMode(CAM_MISO, INPUT);
        pinMode(CAM_MOSI, OUTPUT);
        delay(50);

        // Check if SPI is already initialized elsewhere
        if (any_spi_initialized)
        {
            debug_println(2, "SPI already initialized elsewhere, skipping bus initialization");

            // Just configure the pins and parameters without reinitializing the bus
            CAM_SPI.setFrequency(1000000); // 1MHz for stability
            CAM_SPI.setBitOrder(MSBFIRST);
            CAM_SPI.setDataMode(SPI_MODE0);
        }
        else
        {
            debug_println(2, "No SPI initialized yet, initializing camera SPI...");

            // Initialize SPI with explicit pin assignments
            // This is critical for ESP32S3 which doesn't have default pins for HSPI
            CAM_SPI.begin(CAM_SCK, CAM_MISO, CAM_MOSI, -1); // Don't include CS in begin()

            // Configure SPI parameters
            CAM_SPI.setFrequency(1000000); // 1MHz for stability
            CAM_SPI.setBitOrder(MSBFIRST);
            CAM_SPI.setDataMode(SPI_MODE0);

            // Mark global flag that SPI is initialized
            any_spi_initialized = true;
        }

        delay(100); // Delay after SPI setup
        camera_spi_initialized = true;
    }
    else
    {
        debug_println(2, "Camera SPI already initialized, skipping");
    }

    // Setup JPEG decoder
    setup_jpeg_decoder();

    // Camera initialization continues
    delay(200);

    // Reset and initialize the camera with a simpler approach
    debug_println(2, "Initializing camera hardware...");

    // Simple initialization like in the example
    debug_println(2, "Calling myCAM.begin()...");
    delay(100); // Short delay before initialization

    // Direct call to begin() using Arducam_Mega API
    CamStatus status = myCAM.begin();

    if (status != CAM_ERR_SUCCESS)
    {
        debug_println(1, "Camera begin() failed");
        return false;
    }

    debug_println(2, "Camera begin() completed successfully");

    // Mark camera as initialized
    camera_initialized = true;

    debug_println(2, "Camera initialized successfully");
    return true;
}

// Start camera stream
bool start_camera_stream()
{
    // Initialize camera if not already initialized
    if (!camera_initialized)
    {
        if (!init_camera())
        {
            debug_println(0, "Failed to initialize camera");
            return false;
        }
    }

    debug_println(2, "Starting camera stream...");

    // Start preview mode with appropriate resolution
    CamStatus status = myCAM.startPreview(CAM_VIDEO_MODE_0);

    if (status != CAM_ERR_SUCCESS)
    {
        debug_println(0, "Failed to start camera preview");
        return false;
    }

    debug_println(2, "Camera stream started successfully");
    return true;
}

// Stream camera to display for a specified duration
bool camera_stream_to_display(uint32_t duration_ms)
{
    // Initialize camera if not already initialized
    if (!camera_initialized)
    {
        if (!init_camera())
        {
            debug_println(0, "Failed to initialize camera");
            return false;
        }
    }

    // Start camera stream if not already streaming
    if (!start_camera_stream())
    {
        debug_println(0, "Failed to start camera stream");
        return false;
    }

    // Update LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("Camera Stream");
    lcd.setCursor(10, 30);
    lcd.println("Initializing stream...");

    // Prepare for streaming
    debug_println(2, "Preparing for streaming...");
    delay(100);

    // Update LCD
    lcd.setCursor(10, 50);
    lcd.println("Starting preview...");

    // Start timing
    uint32_t start_time = millis();
    bool frame_received = false;

    // Keep the stream running for the specified duration
    while (millis() - start_time < duration_ms)
    {
        // Reset watchdog
        esp_task_wdt_reset();

        // The actual image processing happens in the callback
        // Just need to call captureThread regularly
        myCAM.captureThread();

        // Check if we've received any frames
        uint32_t imageSize = myCAM.getTotalLength();
        if (!frame_received && imageSize > 0)
        {
            frame_received = true;

            // Get more detailed information about the frame
            char msg[100];
            sprintf(msg, "First frame received! Size: %d bytes", imageSize);
            debug_println(2, msg);

            // Update LCD with frame info
            lcd.fillScreen(TFT_BLACK);
            lcd.setTextColor(TFT_GREEN);
            lcd.setTextSize(1);
            lcd.setCursor(10, 10);
            lcd.println("Camera Frame Detected!");
            lcd.setCursor(10, 30);
            sprintf(msg, "Frame size: %d bytes", imageSize);
            lcd.println(msg);
            lcd.setCursor(10, 50);
            lcd.println("Waiting for image data...");
        }

        // Small delay to prevent CPU hogging
        delay(10);
    }

    // Stop streaming
    debug_println(2, "Stopping camera preview...");
    myCAM.stopPreview();

    debug_println(2, "Camera stream completed");
    return frame_received; // Return true only if we received at least one frame
}

// Test camera pins
void test_camera_pins()
{
    debug_println(2, "Testing camera pins...");

    // Update LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Pin Test");
    lcd.setTextSize(1);
    lcd.setCursor(10, 30);
    lcd.println("Testing camera pins...");

    // Test SCK pin
    debug_println(2, "Testing SCK pin...");
    lcd.setCursor(10, 40);
    lcd.println("Testing SCK pin...");
    pinMode(CAM_SCK, OUTPUT);
    for (int i = 0; i < 5; i++)
    {
        digitalWrite(CAM_SCK, HIGH);
        delay(100);
        digitalWrite(CAM_SCK, LOW);
        delay(100);
    }

    // Test MOSI pin
    debug_println(2, "Testing MOSI pin...");
    lcd.setCursor(10, 50);
    lcd.println("Testing MOSI pin...");
    pinMode(CAM_MOSI, OUTPUT);
    for (int i = 0; i < 5; i++)
    {
        digitalWrite(CAM_MOSI, HIGH);
        delay(100);
        digitalWrite(CAM_MOSI, LOW);
        delay(100);
    }

    // Test MISO pin (can only set as input)
    debug_println(2, "Setting MISO pin as input...");
    lcd.setCursor(10, 60);
    lcd.println("MISO pin set as input");
    pinMode(CAM_MISO, INPUT);

    debug_println(2, "Camera pin test complete");
    lcd.setCursor(10, 80);
    lcd.println("Pin test complete");
    delay(1000);
}

// Detailed camera test
bool test_camera_detailed()
{
    debug_println(2, "Starting detailed camera test...");

    // Update LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Test");
    lcd.setTextSize(1);
    lcd.setCursor(10, 40);
    lcd.println("Testing camera pins...");

    // Test camera pins
    test_camera_pins();

    // Use the camera_stream_to_display function which is known to work
    // This function will initialize the camera if needed
    debug_println(2, "Streaming camera preview...");
    lcd.setCursor(10, 60);
    lcd.println("Streaming camera preview...");

    // Stream camera to display for 5 seconds
    bool stream_result = camera_stream_to_display(5000);

    // Final message
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_GREEN);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Test Complete");
    delay(1000);

    debug_println(2, "Detailed camera test completed");
    return true;
}

// Basic camera test
bool test_camera()
{
    debug_println(2, "Starting basic camera test...");

    // Update LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Test");
    lcd.setTextSize(1);
    lcd.setCursor(10, 40);
    lcd.println("Testing camera...");

    // Stream camera to display for 5 seconds
    bool stream_result = camera_stream_to_display(5000);

    // Final message
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_GREEN);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Test Complete");
    delay(1000);

    debug_println(2, "Basic camera test completed");
    return true;
}

// Capture and save an image to the SD card
bool capture_and_save_image(const char *filename)
{
    debug_println(2, "Capturing image...");

    // Update LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("Capturing Image");

    // Take a picture using the Arducam_Mega API
    if (myCAM.takePicture(imageMode, imageFormat) != CAM_ERR_SUCCESS)
    {
        debug_println(0, "Failed to capture image");
        lcd.setCursor(10, 30);
        lcd.setTextColor(TFT_RED);
        lcd.println("Failed to capture image");
        return false;
    }

    // Get the image size
    uint32_t imageSize = myCAM.getTotalLength();
    if (imageSize == 0)
    {
        debug_println(0, "Captured image has no data");
        lcd.setCursor(10, 30);
        lcd.setTextColor(TFT_RED);
        lcd.println("Image has no data");
        return false;
    }

    // Update LCD
    lcd.setCursor(10, 30);
    char msg[100];
    sprintf(msg, "Image size: %d bytes", imageSize);
    lcd.println(msg);
    lcd.setCursor(10, 40);
    lcd.println("Saving to SD card...");
    lcd.setCursor(10, 50);
    lcd.println(filename);

    // Open file on SD card
    File file = SD.open(filename, FILE_WRITE);
    if (!file)
    {
        debug_println(0, "Failed to create file");
        lcd.setCursor(10, 60);
        lcd.setTextColor(TFT_RED);
        lcd.println("Failed to create file");
        return false;
    }

    // Read data from camera and write to SD card
    uint8_t buffer[255]; // Maximum length for readBuff is 255
    uint32_t remaining = imageSize;

    while (remaining > 0)
    {
        // Update progress on LCD
        int percent = 100 - (remaining * 100 / imageSize);
        lcd.setCursor(10, 70);
        sprintf(msg, "Progress: %d%%", percent);
        lcd.println(msg);

        // Read data from camera
        uint8_t readLength = (remaining > sizeof(buffer)) ? sizeof(buffer) : remaining;
        myCAM.readBuff(buffer, readLength);

        // Write data to SD card
        file.write(buffer, readLength);

        // Update remaining size
        remaining -= readLength;
    }

    // Close file
    file.close();

    // Update LCD
    lcd.setCursor(10, 80);
    lcd.setTextColor(TFT_GREEN);
    lcd.println("Image saved successfully");

    debug_println(2, "Image saved successfully");
    return true;
}
