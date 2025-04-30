#ifndef __DELAY_H
#define __DELAY_H

#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "freertos/task.h"

// ESP32 delay functions
#ifdef __cplusplus
extern "C"
{
#endif

	// Function declarations instead of macros
	void delayMs(uint32_t ms);
	void delayUs(uint32_t us);

	// Arduino compatibility
	void arducamDelayMs(uint16_t ms);
	void arducamDelayUs(uint16_t us);

#ifdef __cplusplus
}
#endif

#endif
