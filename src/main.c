//
// ESP-IDF main stub file. Calls into Rust.
//

#include "esp_system.h"
#include "esp_log.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_task_wdt.h"

static const char *TAG = "main";

extern void system_setup(void);
extern void system_loop(void);

// Function to disable the watchdog timer for the idle task
static void disable_idle_task_wdt(void)
{
    TaskHandle_t idle_0 = xTaskGetIdleTaskHandleForCPU(0);
    TaskHandle_t idle_1 = xTaskGetIdleTaskHandleForCPU(1);

    if (idle_0 != NULL)
    {
        esp_task_wdt_delete(idle_0);
    }

    if (idle_1 != NULL)
    {
        esp_task_wdt_delete(idle_1);
    }

    ESP_LOGI(TAG, "Idle task watchdog disabled");
}

void app_main(void)
{
    // Initialize logging
    esp_log_level_set(TAG, ESP_LOG_INFO);

    // Short delay for stability
    vTaskDelay(1000 / portTICK_PERIOD_MS);

    ESP_LOGI(TAG, "Starting...");

    // Disable the watchdog timer
    esp_task_wdt_deinit();

    // Disable the watchdog timer for the idle task
    disable_idle_task_wdt();

    // Initialize the system
    system_setup();

    // Main loop
    while (1)
    {
        system_loop();
        vTaskDelay(1000 / portTICK_PERIOD_MS);
    }
}