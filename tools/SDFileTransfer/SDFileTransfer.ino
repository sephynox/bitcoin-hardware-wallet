#include <SD.h>
#include <SPI.h>

#define SD_CS_PIN 4
#define BUFFER_SIZE 512
#define START_MARKER 0x55AA
#define END_MARKER 0xAA55
#define ACK 0x06
#define NACK 0x15
#define TIMEOUT 5000  // 5 seconds timeout

struct FileHeader {
    uint16_t marker;      // START_MARKER
    uint32_t fileSize;    // File size in bytes
    uint16_t nameLength;  // Length of filename
    // Filename follows in transmission
};

// Test function declarations
void testSDCard();
void testSPI();

void setup() {
    Serial.begin(115200);
    while (!Serial) {
        delay(100);
    }
    
    Serial.println(F("Starting SD card tests..."));
    
    // Test SPI first
    testSPI();
    
    // Then test SD card
    testSDCard();
}

void testSPI() {
    Serial.println(F("\n=== Testing SPI ==="));
    
    // Configure SPI pins
    pinMode(SD_CS_PIN, OUTPUT);
    digitalWrite(SD_CS_PIN, HIGH);  // Deselect SD card
    
    pinMode(MOSI, OUTPUT);
    pinMode(MISO, INPUT);
    pinMode(SCK, OUTPUT);
    
    Serial.println(F("SPI Pins configured:"));
    Serial.println(F("- MOSI (11) as OUTPUT"));
    Serial.println(F("- MISO (12) as INPUT"));
    Serial.println(F("- SCK  (13) as OUTPUT"));
    Serial.println(F("- CS   (4)  as OUTPUT"));
    
    // Initialize SPI
    SPI.begin();
    SPI.setClockDivider(SPI_CLOCK_DIV32);  // Even slower speed for testing
    delay(100);
    
    // Basic SPI test
    digitalWrite(SD_CS_PIN, LOW);
    delay(100);
    
    // Send a test command (CMD0 - GO_IDLE_STATE)
    SPI.transfer(0x40);  // CMD0
    SPI.transfer(0x00);  // argument
    SPI.transfer(0x00);
    SPI.transfer(0x00);
    SPI.transfer(0x00);
    SPI.transfer(0x95);  // CRC
    
    // Read response
    uint8_t response = 0xFF;
    for(int i = 0; i < 10; i++) {
        response = SPI.transfer(0xFF);
        if(response != 0xFF) break;
    }
    
    digitalWrite(SD_CS_PIN, HIGH);
    
    Serial.print(F("SPI test response: 0x"));
    Serial.println(response, HEX);
    Serial.println(F("Expected response: 0x01"));
    Serial.println(response == 0x01 ? F("SPI TEST PASSED") : F("SPI TEST FAILED"));
}

void testSDCard() {
    Serial.println(F("\n=== Testing SD Card ==="));
    
    // Try SD initialization
    if (!SD.begin(SD_CS_PIN)) {
        Serial.println(F("SD Card initialization failed!"));
        Serial.println(F("Possible issues:"));
        Serial.println(F("1. Card not properly inserted"));
        Serial.println(F("2. Card not formatted as FAT32"));
        Serial.println(F("3. Card might be damaged"));
        Serial.println(F("4. Wiring issues"));
        Serial.write(NACK);
        while(1);
    }
    
    // Try to get card info
    Sd2Card card;
    SdVolume volume;
    
    if (!card.init(SPI_HALF_SPEED, SD_CS_PIN)) {
        Serial.println(F("Card init failed!"));
        Serial.write(NACK);
        while(1);
    }
    
    Serial.println(F("Card type: "));
    switch(card.type()) {
        case SD_CARD_TYPE_SD1:
            Serial.println(F("SD1"));
            break;
        case SD_CARD_TYPE_SD2:
            Serial.println(F("SD2"));
            break;
        case SD_CARD_TYPE_SDHC:
            Serial.println(F("SDHC"));
            break;
        default:
            Serial.println(F("Unknown"));
    }
    
    // Try to open volume
    if (!volume.init(card)) {
        Serial.println(F("Could not find FAT16/FAT32 partition"));
        Serial.write(NACK);
        while(1);
    }
    
    // Try to create a test file
    File testFile = SD.open("test.txt", FILE_WRITE);
    if (testFile) {
        testFile.println("SD card test");
        testFile.close();
        Serial.println(F("Test file created successfully"));
        
        // Try to read it back
        testFile = SD.open("test.txt");
        if (testFile) {
            Serial.println(F("Test file contents:"));
            while(testFile.available()) {
                Serial.write(testFile.read());
            }
            testFile.close();
            Serial.println(F("\nSD CARD TEST PASSED"));
            Serial.write(ACK);
        } else {
            Serial.println(F("Error reading test file"));
            Serial.write(NACK);
        }
    } else {
        Serial.println(F("Error creating test file"));
        Serial.write(NACK);
    }
}

void loop() {
    if (Serial.available() >= sizeof(FileHeader)) {
        FileHeader header;
        
        // Read header
        if (Serial.readBytes((uint8_t*)&header, sizeof(FileHeader)) != sizeof(FileHeader)) {
            Serial.println(F("Failed to read header"));
            Serial.write(NACK);
            return;
        }

        if (header.marker != START_MARKER) {
            Serial.print(F("Invalid start marker: "));
            Serial.println(header.marker, HEX);
            Serial.write(NACK);
            return;
        }

        // Read filename
        char filename[32];  // Max filename length
        if (header.nameLength >= sizeof(filename)) {
            Serial.println(F("Filename too long"));
            Serial.write(NACK);
            return;
        }

        if (Serial.readBytes(filename, header.nameLength) != header.nameLength) {
            Serial.println(F("Failed to read filename"));
            Serial.write(NACK);
            return;
        }
        filename[header.nameLength] = '\0';

        // Remove existing file if it exists
        if (SD.exists(filename)) {
            Serial.print(F("Removing existing file: "));
            Serial.println(filename);
            SD.remove(filename);
        }

        // Create new file
        File file = SD.open(filename, FILE_WRITE);
        if (!file) {
            Serial.println(F("Failed to create file"));
            Serial.write(NACK);
            return;
        }

        Serial.print(F("Created file: "));
        Serial.println(filename);
        Serial.write(ACK);  // Ready to receive file data
        Serial.flush();

        // Receive file data
        uint32_t bytesReceived = 0;
        uint8_t buffer[BUFFER_SIZE];
        unsigned long lastReceiveTime = millis();

        while (bytesReceived < header.fileSize) {
            if (Serial.available()) {
                lastReceiveTime = millis();
                int bytesToRead = min(BUFFER_SIZE, header.fileSize - bytesReceived);
                int bytesRead = Serial.readBytes(buffer, bytesToRead);
                
                if (bytesRead > 0) {
                    file.write(buffer, bytesRead);
                    bytesReceived += bytesRead;
                    Serial.write(ACK);
                    Serial.flush();
                }
            } else if (millis() - lastReceiveTime > TIMEOUT) {
                Serial.println(F("Timeout during transfer"));
                file.close();
                SD.remove(filename);
                Serial.write(NACK);
                return;
            }
        }

        file.close();

        // Verify end marker
        uint16_t endMarker;
        if (Serial.readBytes((uint8_t*)&endMarker, sizeof(endMarker)) != sizeof(endMarker) ||
            endMarker != END_MARKER) {
            Serial.println(F("Invalid end marker"));
            SD.remove(filename);
            Serial.write(NACK);
            return;
        }

        Serial.write(ACK);
        Serial.print(F("File written successfully: "));
        Serial.println(filename);
        Serial.flush();
    }
}