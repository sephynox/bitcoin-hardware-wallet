#include "spiffs_storage.h"
#include <SPIFFS.h>
#include <Arduino.h>
#include <FS.h>

static File currentFile;

bool setup_spiffs()
{
    return SPIFFS.begin(true);
}

bool spiffs_file_exists(const uint8_t *filename, uint8_t len)
{
    char name[256];
    memcpy(name, filename, len);
    name[len] = '\0';

    return SPIFFS.exists(name);
}

bool spiffs_open_file(const uint8_t *filename, uint8_t len)
{
    char name[256];
    memcpy(name, filename, len);
    name[len] = '\0';

    currentFile = SPIFFS.open(name, "r");
    return currentFile ? true : false;
}

bool spiffs_read_bytes(uint8_t *buffer, size_t len)
{
    if (!currentFile)
        return false;

    size_t bytesRead = currentFile.read(buffer, len);
    return bytesRead == len;
}

void spiffs_close_file()
{
    if (currentFile)
    {
        currentFile.close();
    }
}

uint64_t spiffs_get_file_size()
{
    if (!currentFile)
        return 0;

    return currentFile.size();
}

bool spiffs_create_file(const uint8_t *filename, uint8_t len)
{
    char name[256];
    memcpy(name, filename, len);
    name[len] = '\0';

    currentFile = SPIFFS.open(name, "w");
    return currentFile ? true : false;
}

bool spiffs_write_bytes(const uint8_t *buffer, size_t len)
{
    if (!currentFile)
        return false;

    size_t bytesWritten = currentFile.write(buffer, len);
    return bytesWritten == len;
}

bool spiffs_delete_file(const uint8_t *filename, uint8_t len)
{
    char name[256];
    memcpy(name, filename, len);
    name[len] = '\0';

    return SPIFFS.remove(name);
}

bool spiffs_create_dir(const uint8_t *dirname, uint8_t len)
{
    // SPIFFS doesn't support directories, but we can simulate them
    // by creating an empty file with the directory name
    char name[256];
    memcpy(name, dirname, len);
    name[len] = '\0';

    // Add a trailing slash if not present
    size_t nameLen = strlen(name);
    if (nameLen > 0 && name[nameLen - 1] != '/')
    {
        strcat(name, "/");
    }

    // Create a marker file to represent the directory
    char dirMarker[300];
    strcpy(dirMarker, name);
    strcat(dirMarker, ".dir");

    File dirFile = SPIFFS.open(dirMarker, "w");
    if (dirFile)
    {
        dirFile.close();
        return true;
    }
    return false;
}

int32_t spiffs_list_files(const uint8_t *dirname, uint8_t len, uint8_t *buffer, size_t buffer_len)
{
    char name[256];
    memcpy(name, dirname, len);
    name[len] = '\0';

    // Add a trailing slash if not present
    size_t nameLen = strlen(name);
    if (nameLen > 0 && name[nameLen - 1] != '/')
    {
        strcat(name, "/");
    }

    File root = SPIFFS.open("/");
    if (!root || !root.isDirectory())
    {
        return -1;
    }

    size_t offset = 0;
    File file;

    while (file = root.openNextFile())
    {
        String fileName = file.name();

        // Check if the file is in the requested directory
        if (fileName.startsWith(name))
        {
            // Extract just the filename without the directory path
            String baseName = fileName.substring(nameLen);

            // Skip subdirectories and hidden files
            if (baseName.indexOf('/') >= 0 || baseName.startsWith("."))
            {
                file.close();
                continue;
            }

            // Copy the filename to the buffer
            size_t baseNameLen = baseName.length();
            if (offset + baseNameLen + 1 > buffer_len)
            {
                file.close();
                break; // Buffer is full
            }

            memcpy(buffer + offset, baseName.c_str(), baseNameLen);
            buffer[offset + baseNameLen] = '\n'; // Add newline separator
            offset += baseNameLen + 1;
        }

        file.close();
    }

    root.close();

    if (offset > 0)
    {
        // Replace the last newline with null terminator
        buffer[offset - 1] = '\0';
    }

    return offset;
}
