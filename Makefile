.PHONY: build clean lint test flash monitor all help check release debug

# Project name
PROJ_NAME := bitcoin-hardware-wallet

# Build configuration
release ?=

ifdef release
	release_flag := --release
	target := release
else
	release_flag :=
	target := debug
endif

# Default target
default: build

# Build everything
all: clean build

# Just check compilation without building
check:
	cargo check

# Build the project
build:
	cargo build $(release_flag)

# Clean build artifacts
clean:
	cargo clean
	rm -rf .pio/build/
	rm -rf .embuild/
	rm -rf target/
	rm -rf build/

# Lint code
lint:
	cargo clippy --fix --allow-staged --allow-dirty
	cargo fmt

# Run tests with host system's default target
test:
	# Use a shell script to unset CARGO_BUILD_TARGET and run tests
	sh -c 'unset CARGO_BUILD_TARGET; cargo test --all-features --workspace'

# Convert images using PlatformIO script
images:
	python platformio.convert_images.py

# Flash to ESP32
flash:
	cargo espflash flash --monitor

# Monitor ESP32
monitor:
	cargo espflash monitor

# Build and flash
deploy: build flash

# Build for release
release:
	$(MAKE) build release=1

# Build for debug
debug:
	$(MAKE) build

# Help information
help:
	@echo "Makefile"
	@echo "=================================="
	@echo "Available targets:"
	@echo "  make              - Build in debug mode"
	@echo "  make build        - Build in debug mode"
	@echo "  make release      - Build in release mode"
	@echo "  make debug        - Build in debug mode (explicit)"
	@echo "  make clean        - Clean build artifacts"
	@echo "  make check        - Check compilation without building"
	@echo "  make lint         - Lint code with clippy and format
	@echo "  make test         - Run tests"
	@echo "  make images       - Convert images using PlatformIO script"
	@echo "  make flash        - Flash to ESP32"
	@echo "  make monitor      - Monitor ESP32 serial output"
	@echo "  make deploy       - Build and flash to ESP32"
	@echo "  make all          - Clean, build, and test"
	@echo "  make help         - Show this help message"
