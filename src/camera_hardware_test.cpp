/*
 * Comprehensive hardware test for Arducam camera
 * This file tests all aspects of the camera hardware and provides detailed feedback
 */

#include <Arduino.h>
#include <SPI.h>
#include "camera.h"
#include "lcd.h"
#include "ArducamLink.h"
#include "ArducamUart.h"

// External declarations
extern Arducam_Mega myCAM;
extern SPIClass CAM_SPI;
extern ArducamLink myUartLink;

// Define our own debug_println function to avoid linker errors
// This should match the function signature used elsewhere in the project
static void debug_println(uint8_t level, const char *msg) {
    // Simple implementation that forwards to Serial
    if (level <= 2) { // Only show important messages
        Serial.print("[DIAG] Level ");
        Serial.print(level);
        Serial.print(": ");
        Serial.println(msg);
    }
}

// Run all hardware tests in sequence
bool run_full_diagnostic()
{
    debug_println(0, "======= STARTING FULL CAMERA DIAGNOSTIC =======");
    
    // Update LCD with diagnostic start
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Diagnostic");
    lcd.setTextSize(1);
    lcd.setCursor(10, 40);
    lcd.println("Starting comprehensive test...");
    delay(1000);
    
    // Test 1: Verify pin definitions
    debug_println(0, "TEST 1: Verifying pin definitions");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("TEST 1: Pin Definitions");
    
    char pinMsg[100];
    sprintf(pinMsg, "CS: %d, SCK: %d, MISO: %d, MOSI: %d", CAM_CS, CAM_SCK, CAM_MISO, CAM_MOSI);
    debug_println(0, pinMsg);
    lcd.setCursor(10, 30);
    lcd.println(pinMsg);
    
    if (CAM_CS <= 0 || CAM_SCK <= 0 || CAM_MISO <= 0 || CAM_MOSI <= 0) {
        lcd.setCursor(10, 50);
        lcd.setTextColor(TFT_RED);
        lcd.println("ERROR: Invalid pin definitions!");
        debug_println(0, "ERROR: One or more pins have invalid definitions");
        delay(2000);
        return false;
    }
    
    lcd.setCursor(10, 50);
    lcd.setTextColor(TFT_GREEN);
    lcd.println("Pin definitions OK");
    delay(1000);
    
    // Test 2: Hardware connectivity
    debug_println(0, "TEST 2: Basic hardware connectivity");
    if (!test_spi_hardware()) {
        debug_println(0, "Hardware test failed!");
        delay(2000);
        return false;
    }
    
    delay(1000);
    
    // Test 3: SPI communication
    debug_println(0, "TEST 3: SPI communication test");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("TEST 3: SPI Communication");
    
    // Test all SPI modes to find a working one
    lcd.setCursor(10, 30);
    lcd.println("Testing all SPI modes...");
    bool anyModeWorks = test_all_spi_modes();
    
    if (!anyModeWorks) {
        debug_println(0, "WARNING: No SPI mode returned non-zero values");
        lcd.setCursor(10, 60);
        lcd.setTextColor(TFT_YELLOW);
        lcd.println("WARNING: No ideal SPI mode found");
        lcd.setCursor(10, 70);
        lcd.println("Camera may still work with MODE0");
        delay(2000);
        // Continue anyway - we've seen the camera can still work
        // even if no mode returns non-zero values
    }
    
    // Test 4: Try standard SPI communication
    debug_println(0, "TEST 4: Standard SPI test");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("TEST 4: Standard SPI Test");
    
    bool spiWorks = test_spi_communication();
    if (!spiWorks) {
        debug_println(0, "Standard SPI test failed");
        lcd.setCursor(10, 70);
        lcd.setTextColor(TFT_YELLOW);
        lcd.println("Standard SPI test failed");
        lcd.setCursor(10, 80);
        lcd.println("Will try alternative init...");
        delay(2000);
    } else {
        debug_println(0, "Standard SPI test PASSED");
        lcd.setCursor(10, 70);
        lcd.setTextColor(TFT_GREEN);
        lcd.println("Standard SPI test PASSED");
        delay(2000);
    }
    
    // Test 5: Try camera initialization
    debug_println(0, "TEST 5: Camera initialization");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("TEST 5: Camera Initialization");
    
    // Reset camera state
    camera_initialized = false;
    
    if (!init_camera()) {
        debug_println(0, "Camera initialization FAILED");
        lcd.setCursor(10, 70);
        lcd.setTextColor(TFT_RED);
        lcd.println("Camera initialization FAILED");
        delay(2000);
        return false;
    }
    
    debug_println(0, "Camera initialization SUCCESS");
    lcd.setCursor(10, 70);
    lcd.setTextColor(TFT_GREEN);
    lcd.println("Camera initialized successfully");
    delay(2000);
    
    // Test 6: Try camera streaming
    debug_println(0, "TEST 6: Camera streaming test");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(1);
    lcd.setCursor(10, 10);
    lcd.println("TEST 6: Camera Streaming");
    lcd.setCursor(10, 30);
    lcd.println("Testing video stream...");
    
    // Try streaming for 5 seconds
    bool streamSuccess = camera_stream_to_display(5000);
    
    if (!streamSuccess) {
        debug_println(0, "Camera streaming FAILED - no frames received");
        lcd.fillScreen(TFT_BLACK);
        lcd.setTextColor(TFT_RED);
        lcd.setTextSize(1);
        lcd.setCursor(10, 10);
        lcd.println("Camera streaming FAILED");
        lcd.setCursor(10, 30);
        lcd.println("No frames were received");
        lcd.setCursor(10, 50);
        lcd.println("Camera may be faulty or incompatible");
        delay(3000);
        return false;
    }
    
    // Final results
    debug_println(0, "======= CAMERA DIAGNOSTIC COMPLETE =======");
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_GREEN);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Diagnostic Complete");
    lcd.setTextSize(1);
    lcd.setCursor(10, 40);
    lcd.println("All tests completed");
    lcd.setCursor(10, 60);
    lcd.println("See debug output for details");
    
    delay(2000);
    return true;
}

// Function to specifically diagnose camera issues
void diagnose_camera_problem() {
    debug_println(0, "Starting camera problem diagnosis");
    
    // Print camera pin definitions
    char msg[100];
    sprintf(msg, "Camera pins - CS:%d SCK:%d MISO:%d MOSI:%d", 
            CAM_CS, CAM_SCK, CAM_MISO, CAM_MOSI);
    debug_println(0, msg);
    
    // Initialize LCD
    lcd.fillScreen(TFT_BLACK);
    lcd.setTextColor(TFT_WHITE);
    lcd.setTextSize(2);
    lcd.setCursor(10, 10);
    lcd.println("Camera Diagnosis");
    lcd.setTextSize(1);
    
    // Step 1: Verify SPI bus
    debug_println(0, "Step 1: Verifying SPI bus");
    lcd.setCursor(10, 40);
    lcd.println("Step 1: Verifying SPI bus");
    
    SPI.begin();
    SPI.setFrequency(100000);
    SPI.setBitOrder(MSBFIRST);
    SPI.setDataMode(SPI_MODE0);
    
    // Test SPI pins
    pinMode(CAM_CS, OUTPUT);
    pinMode(CAM_SCK, OUTPUT);
    pinMode(CAM_MOSI, OUTPUT);
    pinMode(CAM_MISO, INPUT_PULLUP);
    
    digitalWrite(CAM_CS, HIGH);
    delay(10);
    
    // Try reading camera with all modes
    lcd.setCursor(10, 50);
    lcd.println("Testing all SPI modes:");
    
    uint8_t modes[] = {SPI_MODE0, SPI_MODE1, SPI_MODE2, SPI_MODE3};
    const char* modeNames[] = {"MODE0", "MODE1", "MODE2", "MODE3"};
    
    bool anyResponse = false;
    
    for (int mode = 0; mode < 4; mode++) {
        SPI.setDataMode(modes[mode]);
        
        digitalWrite(CAM_CS, LOW);
        delay(5);
        
        // Try reading register 0
        SPI.transfer(0x00);
        uint8_t val = SPI.transfer(0x00);
        
        digitalWrite(CAM_CS, HIGH);
        
        char result[50];
        sprintf(result, "  %s: 0x%02X", modeNames[mode], val);
        debug_println(0, result);
        
        lcd.setCursor(10, 60 + mode*10);
        lcd.println(result);
        
        if (val != 0) {
            anyResponse = true;
        }
    }
    
    if (!anyResponse) {
        lcd.setCursor(10, 100);
        lcd.setTextColor(TFT_RED);
        lcd.println("ISSUE: No response from camera");
        lcd.setCursor(10, 110);
        lcd.println("Check camera connections or hardware");
        
        debug_println(0, "DIAGNOSIS: No response from camera on any SPI mode");
        debug_println(0, "This suggests a hardware issue or disconnected camera");
    } else {
        lcd.setCursor(10, 100);
        lcd.setTextColor(TFT_GREEN);
        lcd.println("Camera responds on SPI bus");
        
        debug_println(0, "DIAGNOSIS: Camera responds on SPI bus");
        debug_println(0, "Issue may be in initialization or streaming configuration");
    }
    
    delay(5000);
}
