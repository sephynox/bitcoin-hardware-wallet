cmake_minimum_required(VERSION 3.5)

project(alloy-wallet)

# Define the cryptography provider for libtropic
set(LT_USE_TREZOR_CRYPTO ON CACHE BOOL "Use Trezor crypto library as the cryptography provider")

# Include our implementation paths
include_directories(
    ${CMAKE_CURRENT_SOURCE_DIR}/src
)

# The critical part - register our port implementation directly with SDK
# This matches the approach used in the STM32 reference
set(SDK_SRCS
    ${CMAKE_CURRENT_SOURCE_DIR}/src/libtropic_port_esp32.c
    ${CMAKE_CURRENT_SOURCE_DIR}/src/lt_crypto_trezor_esp32.c
    CACHE INTERNAL ""
)

# Define we're using ESP32 port - this helps with conditional compilation
add_compile_definitions(
    LIBTROPIC_PORT_ESP32=1
    LIBTROPIC_ESP32=1
)

# Add libtropic library - it will now incorporate our port implementation
add_subdirectory(lib/libtropic)
include_directories(lib/libtropic/include)

# Create the port library for our application to use
add_library(libtropic_port STATIC
    ${CMAKE_CURRENT_SOURCE_DIR}/src/libtropic_hal.cpp
    ${CMAKE_CURRENT_SOURCE_DIR}/src/tropic.cpp
    ${CMAKE_CURRENT_SOURCE_DIR}/src/libtropic_esp32.cpp
)

# Link our application code with the libtropic SDK and our port
target_link_libraries(libtropic_port PUBLIC tropic)

# Add CXX flags for C++ compatibility 
set_target_properties(libtropic_port PROPERTIES
    CXX_STANDARD 11
    CXX_STANDARD_REQUIRED YES
    CXX_EXTENSIONS NO
)
