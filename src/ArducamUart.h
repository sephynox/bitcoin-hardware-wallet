#ifndef __ARDUCAM_UART_H
#define __ARDUCAM_UART_H
#include <Arduino.h>

// Define UART functions for our environment
#define SerialBegin(baudRate)     Serial.begin(baudRate)
#define SerialWrite(ch)           Serial.write(ch)
#define SerialWriteBuff(buf, len) Serial.write(buf, len)
#define SerialPrintf(str)         Serial.print(str)
#define SerialAvailable()         Serial.available()
#define SerialRead()              Serial.read()
#define delayUs(us)               delayMicroseconds(us)

#endif // __ARDUCAM_UART_H
