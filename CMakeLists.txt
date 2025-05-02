cmake_minimum_required(VERSION 3.5)

project(alloy-wallet)

# Add libtropic library
add_subdirectory(lib/libtropic)
include_directories(lib/libtropic/include)
