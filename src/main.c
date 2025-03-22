//
// ESP-IDF main stub file. Calls into Rust.
//

#include "esp_system.h"
#include "esp_log.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

static const char *TAG = "main";

extern void system_setup(void);
extern void system_loop(void);

void app_main(void)
{
    // Initialize logging
    esp_log_level_set(TAG, ESP_LOG_INFO);

    // Short delay for stability
    vTaskDelay(1000 / portTICK_PERIOD_MS);

    ESP_LOGI(TAG, "Starting...");
    system_setup();

    // Main loop
    while (1)
    {
        system_loop();
        vTaskDelay(1000 / portTICK_PERIOD_MS);
    }
}