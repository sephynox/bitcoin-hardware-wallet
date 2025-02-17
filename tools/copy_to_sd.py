Import("env") # type: ignore

import os
import time
import serial
import struct
import shutil
import subprocess

from typing import Optional


print("=== SD Card Copy Script Started ===")

# Constants matching Arduino sketch
START_MARKER = 0x55AA
END_MARKER = 0xAA55
ACK = 0x06
NACK = 0x15
BUFFER_SIZE = 512


class SDFileTransfer:
    def __init__(self, port: str, baud: int = 115200):
        self.port = port
        self.baud = baud
        self.serial: Optional[serial.Serial] = None

    def __enter__(self):
        print(f"Opening serial port {self.port} at {self.baud} baud...")
        self.serial = serial.Serial(self.port, self.baud, timeout=5)
        time.sleep(2)  # Wait for Arduino reset
        
        # Wait for Arduino to be ready
        print("Waiting for Arduino ready signal...")
        start_time = time.time()
        while (time.time() - start_time) < 10:  # 10 second timeout
            if self.serial.in_waiting:
                response = self.serial.read(1)[0]
                if response == ACK:
                    print("Arduino is ready!")
                    return self
                else:
                    print(f"Unexpected response: {hex(response)}")
        print("Timeout waiting for Arduino ready signal")
        raise TimeoutError("Arduino not responding")

    def __exit__(self, exc_type, exc_val, exc_tb):
        if self.serial:
            self.serial.close()

    def wait_for_ack(self, timeout: int = 5) -> bool:
        start_time = time.time()
        while (time.time() - start_time) < timeout:
            if self.serial.in_waiting:
                response = self.serial.read(1)[0]
                if response == ACK:
                    return True
                elif response == NACK:
                    print(f"Received NACK")
                    return False
                else:
                    print(f"Unexpected response: {hex(response)}")
        print("Timeout waiting for ACK")
        return False

    def transfer_file(self, filepath: str) -> bool:
        filename = os.path.basename(filepath)
        filesize = os.path.getsize(filepath)
        
        print(f"Preparing to transfer {filename} ({filesize} bytes)")

        # Send file header
        header = struct.pack('<HLH', START_MARKER, filesize, len(filename))
        print(f"Sending header: START_MARKER={hex(START_MARKER)}, size={filesize}, name_len={len(filename)}")
        self.serial.write(header)
        self.serial.write(filename.encode())
        self.serial.flush()

        if not self.wait_for_ack():
            print(f"Failed to get ACK for header of {filename}")
            return False

        # Send file data
        with open(filepath, 'rb') as f:
            while True:
                data = f.read(BUFFER_SIZE)
                if not data:
                    break
                
                self.serial.write(data)
                self.serial.flush()
                if not self.wait_for_ack():
                    print(f"Failed to get ACK during transfer of {filename}")
                    return False

        # Send end marker
        print("Sending end marker...")
        self.serial.write(struct.pack('<H', END_MARKER))
        self.serial.flush()
        if not self.wait_for_ack():
            print(f"Failed to get ACK for end marker of {filename}")
            return False

        print(f"Successfully transferred {filename}")
        return True
    

def get_upload_port(env):
    """Get the upload port from various possible sources"""
    upload_port = None
    
    # Try getting from project option first
    upload_port = env.GetProjectOption("upload_port", default=None)
    if upload_port:
        return upload_port

    # Try getting from environment UPLOAD_PORT
    try:
        upload_port = env.subst("$UPLOAD_PORT")
        if upload_port and upload_port != "$UPLOAD_PORT":  # Check if actually substituted
            return upload_port
    except:
        pass

    # Try to auto-detect Arduino port
    import serial.tools.list_ports
    ports = list(serial.tools.list_ports.grep(""))  # List all ports
    for port in ports:
        # Check common Arduino identifiers
        if any(id in port.description.lower() for id in ["arduino", "uno", "mega", "ch340", "ft232", "acm"]):
            return port.device

    return None


def upload_transfer_sketch(env, upload_port):
    """Upload the SD file transfer sketch temporarily"""
    transfer_sketch_dir = os.path.join(env.get('PROJECT_DIR'), "tools", "SDFileTransfer")
    
    # Create src directory if it doesn't exist
    src_dir = os.path.join(transfer_sketch_dir, "src")
    os.makedirs(src_dir, exist_ok=True)
    
    # Copy the .ino file to src/main.cpp
    sketch_file = os.path.join(transfer_sketch_dir, "SDFileTransfer.ino")
    main_cpp = os.path.join(src_dir, "main.cpp")
    
    if not os.path.exists(sketch_file):
        raise FileNotFoundError(f"Transfer sketch not found at {sketch_file}")
    
    # Copy the sketch file
    print(f"Copying sketch from {sketch_file} to {main_cpp}")
    with open(sketch_file, 'r') as src, open(main_cpp, 'w') as dst:
        dst.write('#include <Arduino.h>\n')  # Add Arduino header
        dst.write(src.read())
    
    # Create platformio.ini in the transfer sketch directory
    transfer_config_file = os.path.join(transfer_sketch_dir, "platformio.ini")
    print(f"Creating config file at {transfer_config_file}")
    config_content = f"""
[env:transfer]
platform = atmelavr
board = uno
framework = arduino
upload_speed = 115200
upload_port = {upload_port}
upload_flags =
    -V
    -v
    -D
    -b115200
lib_deps = 
    arduino-libraries/SD@^1.2.4
monitor_speed = 115200
build_flags = 
    -D ARDUINO_ARCH_AVR
    -D SERIAL_RX_BUFFER_SIZE=256
    -D SERIAL_TX_BUFFER_SIZE=256
"""
    with open(transfer_config_file, 'w') as f:
        f.write(config_content)
        
    try:
        # First verify the port is available
        import serial
        try:
            # Try to open and close the port to ensure it's available
            ser = serial.Serial(upload_port)
            ser.close()
            # Wait for the port to be ready after closing
            time.sleep(2)
        except serial.SerialException as e:
            print(f"Error accessing port {upload_port}: {e}")
            print("Please check if:")
            print("1. The Arduino is properly connected")
            print("2. You have the right permissions (try: sudo usermod -a -G dialout $USER)")
            print("3. No other program is using the port")
            raise

        # Reset the Arduino before upload
        print("Resetting Arduino...")
        try:
            ser = serial.Serial(upload_port, 1200)
            ser.dtr = False
            time.sleep(0.5)
            ser.dtr = True
            ser.close()
            time.sleep(2)  # Wait for Arduino to reset
        except:
            print("Warning: Could not reset Arduino automatically")
            
        print("\nBuilding transfer sketch...")
        build_result = subprocess.run(
            ["pio", "run", "-d", transfer_sketch_dir],
            capture_output=True,
            text=True,
            timeout=60  # 1 minute timeout
        )
        if build_result.returncode != 0:
            print("Build failed:")
            print(build_result.stdout)
            print(build_result.stderr)
            raise subprocess.CalledProcessError(build_result.returncode, "pio build")
            
        # Try upload multiple times
        max_attempts = 3
        for attempt in range(max_attempts):
            try:
                print(f"\nUploading transfer sketch (attempt {attempt + 1}/{max_attempts})...")
                upload_result = subprocess.run(
                    ["pio", "run", "-d", transfer_sketch_dir, "-t", "upload", "-v"],
                    capture_output=True,
                    text=True,
                    timeout=60  # 1 minute timeout
                )
                if upload_result.returncode == 0:
                    print("Upload successful!")
                    break
                else:
                    print(f"Upload attempt {attempt + 1} failed:")
                    print(upload_result.stdout)
                    print(upload_result.stderr)
                    if attempt < max_attempts - 1:
                        print("Waiting before retry...")
                        time.sleep(5)  # Wait between attempts
            except subprocess.TimeoutExpired:
                print(f"Upload attempt {attempt + 1} timed out")
                if attempt < max_attempts - 1:
                    print("Waiting before retry...")
                    time.sleep(5)
                else:
                    raise
        else:
            raise Exception("All upload attempts failed")
            
    except Exception as e:
        print(f"Error during build/upload: {e}")
        raise
    finally:
        # Clean up the temporary files
        if os.path.exists(transfer_config_file):
            os.remove(transfer_config_file)
        if os.path.exists(src_dir):
            shutil.rmtree(src_dir)


def copy_files_to_sd(source, target, env):
    print("\n=== Starting SD Card Copy Process ===")
    
    data_dir = os.path.join(env.get('PROJECT_DIR'), "data")
    if not os.path.exists(data_dir):
        print("No data directory found, skipping SD card upload")
        return

    files = os.listdir(data_dir)
    if not files:
        print("No files found in data directory")
        return

    print(f"Found {len(files)} files to transfer")
    
    upload_port = get_upload_port(env)
    
    if not upload_port:
        print("ERROR: No upload port found. Please either:")
        print("1. Specify upload_port in platformio.ini, or")
        print("2. Connect your Arduino board")
        return

    print(f"Using upload port: {upload_port}")

    try:
        print("Uploading file transfer sketch...")
        # Wait for Arduino to be ready
        time.sleep(1)
        upload_transfer_sketch(env, upload_port)
        
        # Wait for Arduino to reset after upload
        time.sleep(2)
        
        print("Starting file transfer...")
        with SDFileTransfer(upload_port) as transfer:
            for filename in files:
                filepath = os.path.join(data_dir, filename)
                print(f"Transferring {filename}...")
                if not transfer.transfer_file(filepath):
                    print(f"Failed to transfer {filename}")
                    return
        
        print("All files transferred successfully")
        
    except subprocess.TimeoutExpired:
        print("Upload timed out. Please ensure the Arduino is properly connected and try again.")
        return
    except Exception as e:
        print(f"Error during file transfer: {str(e)}")
        return
    finally:
        print("Restoring main sketch...")
        time.sleep(1)  # Wait before uploading main sketch
        env.Execute("pio run -t upload")

    print("=== SD Card Copy Process Completed ===")


def reset_arduino(port):
    import serial
    try:
        ser = serial.Serial(port, 1200)
        ser.dtr = False
        time.sleep(0.5)
        ser.dtr = True
        ser.close()
        time.sleep(2)  # Wait for Arduino to reset
    except:
        print("Warning: Could not reset Arduino")


# Register the callback
print("Registering SD card copy callback...")
env.AddPreAction("upload", copy_files_to_sd) # type: ignore
print("=== SD Card Copy Script Setup Complete ===")