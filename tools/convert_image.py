import struct
import sys
import os

# Try to import PIL, but provide fallback if not available
try:
    from PIL import Image
    HAS_PIL = True
except ImportError:
    HAS_PIL = False
    print("Warning: PIL module not found. Falling back to direct BMP conversion.")
    print("For better image support, install PIL with: pip install Pillow")

def convert_bmp_direct(bmp_path, output_path, swap_bytes=True):
    """Direct BMP to RGB565 conversion without PIL"""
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
            
            # Check if it's a 24-bit BMP
            if bits_per_pixel != 24:
                print(f"Error: Only 24-bit BMPs are supported. This is a {bits_per_pixel}-bit BMP")
                return False
            
            # Get data offset
            data_offset = struct.unpack('<I', header[10:14])[0]
            
            # Calculate row size (BMP rows are padded to 4-byte boundaries)
            row_size = ((width * 3 + 3) // 4) * 4
            
            # Create output file
            with open(output_path, 'wb') as out_file:
                # Write header (width and height as uint16)
                out_file.write(struct.pack('<HH', width, height))
                
                # Process each row (BMP is stored bottom-to-top)
                for y in range(height-1, -1, -1):
                    # Seek to the start of the row
                    bmp_file.seek(data_offset + y * row_size)
                    
                    # Read the entire row
                    row_data = bmp_file.read(width * 3)
                    
                    # Process each pixel in the row
                    for x in range(width):
                        # BMP format is BGR
                        b = row_data[x * 3]
                        g = row_data[x * 3 + 1]
                        r = row_data[x * 3 + 2]
                        
                        # Convert to RGB565
                        rgb565 = ((r & 0xF8) << 8) | ((g & 0xFC) << 3) | (b >> 3)
                        
                        # Swap bytes if needed
                        if swap_bytes:
                            rgb565 = ((rgb565 & 0xFF) << 8) | ((rgb565 >> 8) & 0xFF)
                        
                        # Write as little-endian
                        out_file.write(struct.pack('<H', rgb565))
            
            print(f"Successfully converted {os.path.basename(bmp_path)} ({width}x{height})")
            return True
            
    except Exception as e:
        print(f"Error converting {bmp_path}: {e}")
        return False

def convert_to_rgb565(image_path, output_path, swap_bytes=True):
    """Convert image to RGB565 format using PIL if available"""
    # If PIL is not available, fall back to direct BMP conversion
    if not HAS_PIL:
        return convert_bmp_direct(image_path, output_path, swap_bytes)
    
    # Use PIL for conversion
    img = Image.open(image_path).convert('RGB')
    width, height = img.size
    
    # Create output file
    with open(output_path, 'wb') as f:
        # Write header (width and height as uint16)
        f.write(struct.pack('<HH', width, height))
        
        # Convert pixels to RGB565
        for y in range(height):
            for x in range(width):
                r, g, b = img.getpixel((x, y))
                # Convert to RGB565
                rgb565 = ((r & 0xF8) << 8) | ((g & 0xFC) << 3) | (b >> 3)
                
                # Swap bytes if needed for the display
                if swap_bytes:
                    rgb565 = ((rgb565 & 0xFF) << 8) | ((rgb565 >> 8) & 0xFF)
                
                # Write as little-endian
                f.write(struct.pack('<H', rgb565))
    
    print(f"Successfully converted {os.path.basename(image_path)} ({width}x{height})")
    return True

if __name__ == '__main__':
    if len(sys.argv) < 3:
        print("Usage: python convert_image.py input.bmp output.raw [no_swap]")
        print("  Add 'no_swap' as third argument to disable byte swapping")
        sys.exit(1)
    
    swap_bytes = True
    if len(sys.argv) > 3 and sys.argv[3] == "no_swap":
        swap_bytes = False
    
    success = convert_to_rgb565(sys.argv[1], sys.argv[2], swap_bytes)
    if not success:
        sys.exit(1)
