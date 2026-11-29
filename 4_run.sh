#!/usr/bin/env bash

# ============================================================
# 4_run.sh - Run MandArt CLI
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Run the native MandArt command-line application.
#
# WHY: Verify mathematical calculations and image generation
#      independently of the browser and WebAssembly.
#
# OBS: Cargo builds the executable when necessary.
# OBS: Input and output directories are controlled by config.toml.
# OBS: Optional arguments are forwarded to the CLI.
#
# RUN: ./4_run.sh
# ============================================================

set -euo pipefail

echo "=== Run MandArt CLI ==="

cargo run --locked -p mandart-cli --bin mandart-cli -- "$@"

echo "MandArt CLI finished."
