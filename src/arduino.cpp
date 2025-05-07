#include <Arduino.h>
#include <Wire.h>
#include <SPI.h>
#include <SD.h>
#include <SPIFFS.h>
#include <esp_task_wdt.h>
#include <esp32/spiram.h>
#include <esp32/himem.h>
#include "stdint.h"
#include "lcd.h"
#include "led.h"
#include "sd_card.h"
#include "camera.h"
#include "touch.h"
#include "tropic.h"
#include "spiffs_storage.h"

// Define pins
#define TFT_BL 2
#define I2S_DOUT 17
#define I2S_BCLK 42
#define I2S_LRC 18
// SD card pins are defined in sd_card.h
// LED pin is defined in led.h
// Camera pins are defined in camera.h

extern "C"
{
	void setup_lcd()
	{
		driver_setup_lcd();
	}

	void lcd_start_write()
	{
		tft_start_write();
	}

	void lcd_end_write()
	{
		tft_end_write();
	}

	void lcd_fill_screen(uint32_t color)
	{
		tft_fill_screen(color);
	}

	void lcd_draw_line(int16_t x0, int16_t y0, int16_t x1, int16_t y1, uint32_t color)
	{
		tft_draw_line(x0, y0, x1, y1, color);
	}

	void lcd_set_text_color(uint32_t color)
	{
		tft_set_text_color(color);
	}

	void lcd_set_text_size(uint32_t size)
	{
		tft_set_text_size(size);
	}

	void lcd_set_cursor(int16_t x, int16_t y)
	{
		tft_set_cursor(x, y);
	}

	void lcd_print_text(const uint8_t *text)
	{
		tft_print_text(text);
	}

	void lcd_draw_rgb_bitmap(int16_t x, int16_t y, const uint16_t *bitmap, int16_t w, int16_t h)
	{
		tft_draw_rgb_bitmap(x, y, bitmap, w, h);
	}

	void lcd_draw_jpg(int16_t x, int16_t y, const uint8_t *jpg_data, size_t jpg_size)
	{
		tft_draw_jpg(x, y, jpg_data, jpg_size);
	}

	void setup_flash()
	{
		init_flash_led();
	}

	void flash_on()
	{
		flash_led_on();
	}

	void flash_off()
	{
		flash_led_off();
	}

	void flash_pulse(uint32_t duration_ms)
	{
		flash_led_pulse(duration_ms);
	}

	void setup_sd_card()
	{
		init_sd_card();
	}

	void sd_card_open_file(const uint8_t *filename, uint8_t len)
	{
		sd_open_file(filename, len);
	}

	bool sd_card_read_bytes(uint8_t *buffer, size_t len)
	{
		return sd_read_bytes(buffer, len);
	}

	void sd_card_close_file()
	{
		sd_close_file();
	}

	bool setup_spiffs_storage()
	{
		return setup_spiffs();
	}

	bool spiffs_storage_file_exists(const uint8_t *filename, uint8_t len)
	{
		return spiffs_file_exists(filename, len);
	}

	bool spiffs_storage_open_file(const uint8_t *filename, uint8_t len)
	{
		return spiffs_open_file(filename, len);
	}

	bool spiffs_storage_read_bytes(uint8_t *buffer, size_t len)
	{
		return spiffs_read_bytes(buffer, len);
	}

	void spiffs_storage_close_file()
	{
		spiffs_close_file();
	}

	uint64_t spiffs_storage_get_file_size()
	{
		return spiffs_get_file_size();
	}

	bool spiffs_storage_create_file(const uint8_t *filename, uint8_t len)
	{
		return spiffs_create_file(filename, len);
	}

	bool spiffs_storage_write_bytes(const uint8_t *buffer, size_t len)
	{
		return spiffs_write_bytes(buffer, len);
	}

	bool spiffs_storage_delete_file(const uint8_t *filename, uint8_t len)
	{
		return spiffs_delete_file(filename, len);
	}

	bool spiffs_storage_create_dir(const uint8_t *dirname, uint8_t len)
	{
		return spiffs_create_dir(dirname, len);
	}

	int32_t spiffs_storage_list_files(const uint8_t *dirname, uint8_t len, uint8_t *buffer, size_t buffer_len)
	{
		return spiffs_list_files(dirname, len, buffer, buffer_len);
	}

	void serial_println(const char *msg)
	{
		Serial.println(msg);
	}

	void debug_println(uint8_t level, const char *msg)
	{
		const char *level_str;

		switch (level)
		{
		case 0:
			level_str = "ERROR";
			break;
		case 1:
			level_str = "WARN";
			break;
		case 2:
			level_str = "INFO";
			break;
		case 3:
			level_str = "DEBUG";
			break;
		case 4:
			level_str = "TRACE";
			break;
		default:
			level_str = "UNKNOWN";
			break;
		}

		// Always print to Serial
		Serial.print(level_str);
		Serial.print(" - ");
		Serial.println(msg);
	}

	void setup_serial()
	{
		// Initialize serial first for debugging
		Serial.begin(115200);
		delayMs(100); // Give serial time to initialize
	}

	void delay_ms(uint32_t ms)
	{
		delay(ms);
	}

	void delay_us(uint32_t us)
	{
		delayMicroseconds(us);
	}

	uint64_t micro_seconds()
	{
		return micros();
	}

	void esp_twdt_reset()
	{
		esp_task_wdt_reset();
	}

	void esp_twdt_delete(void *handle)
	{
		esp_task_wdt_delete((TaskHandle_t)handle);
	}

	void disable_watchdog_timer()
	{
		// Disable the watchdog timer for the current task
		esp_task_wdt_delete(NULL);

		// Disable the watchdog timer for all tasks
		esp_task_wdt_deinit();

		// Disable the watchdog timer for the idle tasks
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
	}

	// Touch screen functions
	void setup_touch()
	{
		touch_init();
	}

	bool touch_screen_has_signal()
	{
		return touch_has_signal();
	}

	bool touch_screen_touched(int *x, int *y)
	{
		return touch_get_point(x, y);
	}

	bool touch_screen_released()
	{
		return touch_released();
	}

	int touch_screen_get_x()
	{
		return touch_get_last_x();
	}

	int touch_screen_get_y()
	{
		return touch_get_last_y();
	}

	// Get multiple touch points (for multi-touch support)
	int touch_screen_get_points(int *x_array, int *y_array, int max_points)
	{
		return touch_get_points(x_array, y_array, max_points);
	}

// Maximum number of tasks we'll track
#define MAX_PSRAM_TASKS 10

	// Structure to track task resources
	typedef struct
	{
		TaskHandle_t handle;
		StackType_t *stack;
		StaticTask_t *tcb;
	} PsramTaskResources;

	// Array to store task resources
	static PsramTaskResources psram_tasks[MAX_PSRAM_TASKS];

	// Initialize the array
	void init_psram_tasks()
	{
		static bool initialized = false;
		if (!initialized)
		{
			memset(psram_tasks, 0, sizeof(psram_tasks));
			initialized = true;
		}
	}

	// Find a free slot in the array
	int find_free_psram_task_slot()
	{
		init_psram_tasks();
		for (int i = 0; i < MAX_PSRAM_TASKS; i++)
		{
			if (psram_tasks[i].handle == NULL)
			{
				return i;
			}
		}
		return -1; // No free slots
	}

	// Find a task in the array
	int find_psram_task(TaskHandle_t handle)
	{
		init_psram_tasks();
		for (int i = 0; i < MAX_PSRAM_TASKS; i++)
		{
			if (psram_tasks[i].handle == handle)
			{
				return i;
			}
		}
		return -1; // Not found
	}

	/**
	 * Create a FreeRTOS task with a stack in PSRAM and TCB in internal memory
	 *
	 * @param pvTaskCode Function pointer to the task entry point
	 * @param pcName Task name
	 * @param usStackDepth Stack size in words (not bytes)
	 * @param pvParameters Parameters to pass to the task
	 * @param uxPriority Task priority
	 * @param xCoreID Core ID (0 or 1) for pinned tasks, or -1 for unpinned
	 * @return TaskHandle_t Handle to the created task, or NULL if failed
	 */
	TaskHandle_t create_task_with_psram_stack(
		TaskFunction_t pvTaskCode,
		const char *pcName,
		uint32_t usStackDepth,
		void *pvParameters,
		UBaseType_t uxPriority,
		BaseType_t xCoreID)
	{
		// Find a free slot to track this task
		int slot = find_free_psram_task_slot();
		if (slot < 0)
		{
			// No free slots to track this task
			debug_println(0, "No free slots to track PSRAM task");
			return NULL;
		}

		// Create the task using the dynamic API with explicit memory allocation
		TaskHandle_t xHandle = NULL;
		BaseType_t result;

		// Add more detailed logging
		char msg[128];
		// Add more detailed logging
		sprintf(msg, "Creating task with name: %s, stack: %lu words, priority: %lu, core: %ld",
				pcName, usStackDepth, uxPriority, xCoreID);
		debug_println(1, msg);
		sprintf(msg, "Task function pointer: %p, parameters: %p", pvTaskCode, pvParameters);
		debug_println(1, msg);

		// According to ESP-IDF docs, we should use xTaskCreatePinnedToCore
		// and set CONFIG_SPIRAM_ALLOW_STACK_EXTERNAL_MEMORY=y in sdkconfig
		if (xCoreID < 0)
		{
			debug_println(1, "Creating unpinned PSRAM task");
			result = xTaskCreate(
				pvTaskCode,
				pcName,
				usStackDepth,
				pvParameters,
				uxPriority,
				&xHandle);
		}
		else
		{
			debug_println(1, "Creating pinned PSRAM task");
			result = xTaskCreatePinnedToCore(
				pvTaskCode,
				pcName,
				usStackDepth,
				pvParameters,
				uxPriority,
				&xHandle,
				xCoreID);
		}

		if (result != pdPASS || xHandle == NULL)
		{
			char msg[128];
			sprintf(msg, "Failed to create task: %s, result: %d, handle: %p", pcName, result, xHandle);
			debug_println(0, msg);
			return NULL;
		}

		debug_println(1, "Task created successfully");

		// Store the task handle
		psram_tasks[slot].handle = xHandle;
		psram_tasks[slot].stack = NULL; // We don't have direct access
		psram_tasks[slot].tcb = NULL;	// We don't have direct access

		return xHandle;
	}

	/**
	 * Delete a task created with create_task_with_psram_stack
	 *
	 * @param xHandle Handle to the task to delete
	 */
	void delete_task_with_psram_stack(TaskHandle_t xHandle)
	{
		if (xHandle == NULL)
		{
			return;
		}

		// Find the task in our tracking array
		int slot = find_psram_task(xHandle);
		if (slot < 0)
		{
			// Task not found in our tracking array
			// Just delete the task and return
			vTaskDelete(xHandle);
			return;
		}

		// Get the resources
		StackType_t *puxStackBuffer = psram_tasks[slot].stack;
		StaticTask_t *pxTaskBuffer = psram_tasks[slot].tcb;

		// Delete the task
		vTaskDelete(xHandle);

		// Free the allocated memory
		if (puxStackBuffer != NULL)
		{
			heap_caps_free(puxStackBuffer);
		}

		if (pxTaskBuffer != NULL)
		{
			heap_caps_free(pxTaskBuffer);
		}

		// Clear the slot
		psram_tasks[slot].handle = NULL;
		psram_tasks[slot].stack = NULL;
		psram_tasks[slot].tcb = NULL;
	}
}
