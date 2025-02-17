from PIL import Image
import struct
import sys

def convert_to_rgb565(image_path, output_path):
    # Open and convert image to RGB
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
                # Write as little-endian
                f.write(struct.pack('<H', rgb565))

if __name__ == '__main__':
    if len(sys.argv) != 3:
        print("Usage: python convert_image.py input.bmp output.raw")
        sys.exit(1)
    
    convert_to_rgb565(sys.argv[1], sys.argv[2])