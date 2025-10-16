.PHONY: build build-pi build-release test clean help

# Default target
all: build

# Build for current platform (debug mode)
build:
	@echo "Building for current platform..."
	cargo build

# Build for current platform (release mode with optimizations)
build-release:
	@echo "Building release version for current platform..."
	cargo build --release
	@echo "Binary available at: target/release/twenty-four"

# Cross-compile for Raspberry Pi Zero 2W (64-bit ARM)
# Target: aarch64-unknown-linux-gnu
# NOTE: Requires cross-compiler toolchain. Install with:
#   Debian/Ubuntu: sudo apt-get install gcc-aarch64-linux-gnu
#   Or use 'cross' tool: cargo install cross
build-pi:
	@echo "Cross-compiling for Raspberry Pi Zero 2W (aarch64)..."
	@echo "Installing target if needed..."
	@rustup target add aarch64-unknown-linux-gnu 2>/dev/null || true
	@echo "Building..."
	@if command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then \
		CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
		cargo build --release --target=aarch64-unknown-linux-gnu; \
		echo "Binary available at: target/aarch64-unknown-linux-gnu/release/twenty-four"; \
		echo ""; \
		echo "To use on Raspberry Pi:"; \
		echo "  scp target/aarch64-unknown-linux-gnu/release/twenty-four pi@<pi-ip>:~/"; \
	else \
		echo "ERROR: aarch64-linux-gnu-gcc not found!"; \
		echo ""; \
		echo "Install cross-compiler with:"; \
		echo "  Debian/Ubuntu: sudo apt-get install gcc-aarch64-linux-gnu"; \
		echo "  Fedora/RHEL:   sudo dnf install gcc-aarch64-linux-gnu"; \
		echo ""; \
		echo "Or use the 'cross' tool (recommended):"; \
		echo "  cargo install cross"; \
		echo "  cross build --release --target=aarch64-unknown-linux-gnu"; \
		exit 1; \
	fi

# Run tests
test:
	@echo "Running tests..."
	cargo test

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean

# Show help
help:
	@echo "Available targets:"
	@echo "  make build         - Build for current platform (debug)"
	@echo "  make build-release - Build optimized release for current platform"
	@echo "  make build-pi      - Cross-compile for Raspberry Pi Zero 2W (aarch64)"
	@echo "  make test          - Run all tests"
	@echo "  make clean         - Remove build artifacts"
	@echo "  make help          - Show this help message"
	@echo ""
	@echo "Example usage:"
	@echo "  make build"
	@echo "  ./target/debug/twenty-four word1 word2 ... word24"
