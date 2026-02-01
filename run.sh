#!/usr/bin/env bash

# Navigate to the portfolio directory
cd portfolio

# Clean previous builds
cargo clean

# Build the project in test mode
trunk serve 