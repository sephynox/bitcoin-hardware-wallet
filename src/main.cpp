//
// Arduino main stub file. Calls into Rust.
//

#include <Arduino.h>

extern "C"
{
    void arduino_setup();
    void arduino_loop();
}

void setup()
{
    Serial.begin(115200);
    delay(1000);
    Serial.println("Starting...");
    arduino_setup();
}

void loop()
{
    arduino_loop();
    delay(1000);
}