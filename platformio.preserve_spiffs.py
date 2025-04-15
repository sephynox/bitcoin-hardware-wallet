Import("env")

def preserve_spiffs(source, target, env):
    print("Using custom upload command to preserve SPIFFS...")
    
    # Get the path to the firmware binary
    firmware_path = str(source[0])
    
    # Get the upload port
    upload_port = env.subst("$UPLOAD_PORT")
    if not upload_port:
        upload_port = "auto"  # Use auto-detection if not specified
    
    # Get the upload speed
    upload_speed = env.subst("$UPLOAD_SPEED")
    if not upload_speed:
        upload_speed = "921600"  # Default speed
    
    # Build the esptool.py command to flash only the application partition
    # This skips the SPIFFS partition
    cmd = [
        "esptool.py",
        "--chip", "esp32s3",
        "--port", upload_port,
        "--baud", upload_speed,
        "--before", "default_reset",
        "--after", "hard_reset",
        "write_flash",
        "--flash_mode", "dio",
        "--flash_freq", "80m",
        "--flash_size", "16MB",
        "0x10000", firmware_path  # Only flash the application at 0x10000
    ]
    
    # Execute the command
    import subprocess
    print("Executing:", " ".join(cmd))
    subprocess.call(cmd)
    
    return True

# Replace the default upload command with our custom one
env.Replace(UPLOADCMD=preserve_spiffs)
