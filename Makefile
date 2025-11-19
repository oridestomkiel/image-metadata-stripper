.PHONY: build release test clean install run help docker-build docker-run

# Variables
BINARY_NAME := image-metadata-stripper
INSTALL_PATH := /usr/local/bin

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build debug version
	cargo build

release: ## Build optimized release version
	cargo build --release

test: ## Run tests
	cargo test

test-verbose: ## Run tests with verbose output
	cargo test -- --nocapture

clippy: ## Run clippy linter
	cargo clippy -- -D warnings

fmt: ## Format code
	cargo fmt

fmt-check: ## Check code formatting
	cargo fmt -- --check

clean: ## Clean build artifacts
	cargo clean
	rm -f Cargo.lock

install: release ## Install binary to system (requires sudo)
	sudo cp target/release/$(BINARY_NAME) $(INSTALL_PATH)/
	@echo "Installed $(BINARY_NAME) to $(INSTALL_PATH)"

uninstall: ## Uninstall binary from system (requires sudo)
	sudo rm -f $(INSTALL_PATH)/$(BINARY_NAME)
	@echo "Uninstalled $(BINARY_NAME) from $(INSTALL_PATH)"

run: ## Run the application (example usage)
	cargo run -- --help

run-example: ## Run example with test images
	@echo "Run with: cargo run -- --input ./images --output ./output --recursive"

docker-build: ## Build Docker image
	docker build -t $(BINARY_NAME):latest .

docker-run: ## Run Docker container
	docker run --rm -v $(PWD)/images:/images -v $(PWD)/output:/output \
		$(BINARY_NAME):latest --input /images --output /output --recursive

check: fmt-check clippy test ## Run all checks (fmt, clippy, test)

all: clean check release ## Clean, check, and build release
