Import("env")

def after_build(source, target, env):
    print("Building SPIFFS image...")
    env.Execute("pio run --target buildfs")

def after_upload(source, target, env):
    # Check if SPIFFS upload is enabled
    if env.get('UPLOAD_SPIFFS', '1') == '1':
        print("Uploading SPIFFS filesystem...")
        env.Execute("pio run --target uploadfs")
    else:
        print("Skipping SPIFFS upload (UPLOAD_SPIFFS=0)")

# Add the post-build action to build the SPIFFS image
env.AddPostAction("$BUILD_DIR/${PROGNAME}.elf", after_build)

# Add the post-upload action to upload the SPIFFS image
env.AddPostAction("upload", after_upload)
