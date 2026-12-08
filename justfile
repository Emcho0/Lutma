set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

default:
    @just --list

# Check the entire workspace
check:
    cargo check --workspace

# Build the entire workspace
build:
    cargo build --workspace

# Format Rust and TOML files
fmt:
    cargo fmt --all
    tombi format

# Lint the entire workspace
lint: check
    cargo clippy --workspace --all-targets
    tombi lint

# Clean build artifacts
clean:
    cargo clean