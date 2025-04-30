//
// ESP-IDF main stub file. Calls into Rust.
//

#include <stdio.h>

static const char *TAG = "main";

extern void system_setup(void);
extern void system_loop(void);

void app_main(void)
{
    // Initialize the system
    system_setup();

    // Main loop
    while (1)
    {
        system_loop();
    }
}
