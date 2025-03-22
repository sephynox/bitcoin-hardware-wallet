#!/bin/bash

if [ "$1" == "esp32" ]; then
    echo "Switching to ESP32 toolchain"
    rustup default esp
    echo "Now using ESP toolchain for Xtensa architecture"
else
    echo "Switching to standard toolchain"
    rustup default nightly-2023-08-08
    echo "Now using standard nightly toolchain"
fi