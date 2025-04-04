Import("env")
import os
import glob
import subprocess
import sys
import struct

def convert_bmp_to_rgb565(bmp_path, output_path, swap_bytes=True):
    """
    Convert a BMP file to RGB565 format without using PIL
    """
    print(f"Converting BMP directly: {bmp_path}")
    
    try:
        with open(bmp_path, 'rb') as bmp_file:
            # Read BMP header
            header = bmp_file.read(54)
            
            # Check if it's a valid BMP file
            if header[0:2] != b'BM':
                print(f"Error: {bmp_path} is not a valid BMP file")
                return False
            
            # Extract width and height
            width = struct.unpack('<I', header[18:22])[0]
            height = struct.unpack('<I', header[22:26])[0]
            bits_per_pixel = struct.unpack('<H', header[28:30])[0]
            
            # Check if it's a 24-bit or 32-bit BMP
            if bits_per_pixel != 24 and bits_per_pixel != 32:
                print(f"Error: Only 24-bit and 32-bit BMPs are supported. This is a {bits_per_pixel}-bit BMP")
                return False
            
            # Get data offset
            data_offset = struct.unpack('<I', header[10:14])[0]
            
            # Seek to pixel data
            bmp_file.seek(data_offset)
            
            # Calculate bytes per pixel
            bytes_per_pixel = bits_per_pixel // 8
            
            # Calculate row size (BMP rows are padded to 4-byte boundaries)
            row_size = ((width * bytes_per_pixel + 3) // 4) * 4
            
            # Create output file
            with open(output_path, 'wb') as out_file:
                # Write header (width and height as uint16)
                out_file.write(struct.pack('<HH', width, height))
                
                # Process each row (BMP is stored bottom-to-top)
                for y in range(height-1, -1, -1):
                    # Seek to the start of the row
                    bmp_file.seek(data_offset + y * row_size)
                    
                    # Read the entire row
                    row_data = bmp_file.read(width * bytes_per_pixel)
                    
                    # Process each pixel in the row
                    for x in range(width):
                        # BMP format is BGR(A)
                        pixel_offset = x * bytes_per_pixel
                        b = row_data[pixel_offset]
                        g = row_data[pixel_offset + 1]
                        r = row_data[pixel_offset + 2]
                        # Alpha channel is ignored if present
                        
                        # Convert to RGB565
                        rgb565 = ((r & 0xF8) << 8) | ((g & 0xFC) << 3) | (b >> 3)
                        
                        # Swap bytes if needed
                        if swap_bytes:
                            rgb565 = ((rgb565 & 0xFF) << 8) | ((rgb565 >> 8) & 0xFF)
                        
                        # Write as little-endian
                        out_file.write(struct.pack('<H', rgb565))
            
            print(f"Successfully converted {os.path.basename(bmp_path)} ({width}x{height}, {bits_per_pixel}-bit)")
            return True
            
    except Exception as e:
        print(f"Error converting {bmp_path}: {e}")
        return False

def convert_images(source, target, env):
    print("========== IMAGE CONVERSION STARTED ==========")
    # Get paths
    project_dir = env.get('PROJECT_DIR', os.getcwd())
    images_dir = os.path.join(project_dir, 'assets', 'images')
    output_dir = os.path.join(project_dir, 'data', 'images')
    
    print(f"Project dir: {project_dir}")
    print(f"Images dir: {images_dir}")
    print(f"Output dir: {output_dir}")
    
    # Create directories if they don't exist
    for dir_path in [images_dir, output_dir]:
        if not os.path.exists(dir_path):
            os.makedirs(dir_path)
            print(f"Created directory: {dir_path}")
    
    # Find all image files
    image_files = []
    for ext in ['*.bmp']:  # Only supporting BMP for now
        found_files = glob.glob(os.path.join(images_dir, ext))
        image_files.extend(found_files)
        print(f"Found {len(found_files)} {ext} files")
    
    if not image_files:
        print("No image files found to convert!")
        return
    
    # Get display byte order from environment
    swap_bytes = env.get('DISPLAY_SWAP_BYTES', 'yes').lower() in ['yes', 'true', '1']
    
    # Convert each image
    for img_path in image_files:
        filename = os.path.basename(img_path)
        name, ext = os.path.splitext(filename)
        output_path = os.path.join(output_dir, f"{name}.raw")
        
        print(f"Converting image: {img_path} -> {output_path}")
        
        # Convert based on file extension
        if ext.lower() == '.bmp':
            success = convert_bmp_to_rgb565(img_path, output_path, swap_bytes)
            if success:
                print(f"Successfully converted {filename}")
            else:
                print(f"Failed to convert {filename}")
        else:
            print(f"Unsupported image format: {ext}")
    
    print("========== IMAGE CONVERSION COMPLETED ==========")

# Make sure the script is actually running
print("========== PLATFORMIO.CONVERT_IMAGES.PY LOADED ==========")

# Add the conversion as a pre-action before building the filesystem
env.AddPreAction("$BUILD_DIR/spiffs.bin", convert_images)
print("Added image conversion as pre-action for SPIFFS build")

# Also add it as a pre-action for the main build to ensure it runs
env.AddPreAction("buildprog", convert_images)
print("Added image conversion as pre-action for main build")

# Execute image conversion directly
print("About to execute image conversion directly")
convert_images(None, None, env)
print("Executed image conversion directly")
