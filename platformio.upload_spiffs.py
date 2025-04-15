Import("env")

def after_build(source, target, env):
    print("Building SPIFFS image...")
    env.Execute("pio run --target buildfs")

def after_upload(source, target, env):
    print("Uploading SPIFFS filesystem...")
    env.Execute("pio run --target uploadfs")

# Add the post-build action to build the SPIFFS image
env.AddPostAction("$BUILD_DIR/${PROGNAME}.elf", after_build)

# Add the post-upload action to upload the SPIFFS image
env.AddPostAction("upload", after_upload)
