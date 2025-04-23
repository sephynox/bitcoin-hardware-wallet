#include "delay.h"
#include <unistd.h>

void delayMs(uint32_t ms) {
    vTaskDelay(ms / portTICK_PERIOD_MS);
}

void delayUs(uint32_t us) {
    usleep(us);
}

void arducamDelayMs(uint16_t ms) {
    delayMs(ms);
}

void arducamDelayUs(uint16_t us) {
    delayUs(us);
}