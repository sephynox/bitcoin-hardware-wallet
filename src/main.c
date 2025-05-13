//
// ESP-IDF main stub file. Calls into Rust.
//

#include <stdio.h>

#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

static const char *TAG = "main";

extern void system_setup(void);
extern void system_loop(void);
extern void test(void);

// Function to run test() in a thread with larger stack
void run_test_with_large_stack(void *params)
{
	// Call the original test function
	test();

	// Delete the task when done
	vTaskDelete(NULL);
}

void app_main(void)
{
	// // Create a thread with larger stack for the test function
	// create_task_with_psram_stack(
	// 	(TaskFunction_t)run_test_with_large_stack, // Function pointer
	// 	"test_thread",							   // Thread name
	// 	128 * 1024,								   // Stack size (128KB)
	// 	NULL,									   // Parameters
	// 	5,										   // Priority
	// 	-1										   // Core ID (-1 for any core)
	// );

	// Initialize the system
	system_setup();

	// Main loop
	while (1)
	{
		system_loop();
	}
}
