#!/usr/bin/env bash

# ============================================================
# 3_build_and_test.sh - Verify Rust Workspace
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Build and test all packages in the MandArt workspace.
#
# WHY: Establish a verified baseline before running the CLI
#      or releasing WebAssembly artifacts.
#
# OBS: Stops immediately if any command fails.
# OBS: Preserves incremental build artifacts.
# OBS: Uses locked dependency versions.
# OBS: Verifies native and WebAssembly compilation.
#
# RUN: ./3_build_and_test.sh
# ============================================================

set -euo pipefail

echo "=== Check formatting ==="

cargo fmt --all
cargo fmt --all -- --check

echo "=== Check workspace ==="

cargo check --workspace --all-features --locked

echo "=== Build workspace ==="

cargo build --workspace --all-features --locked

echo "=== Run workspace tests ==="

cargo test --workspace --all-features --locked

echo "=== Run Clippy ==="

cargo clippy --fix --allow-dirty
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

echo "=== Check WebAssembly target ==="

cargo check -p mandart-wasm --target wasm32-unknown-unknown --features wasm --locked

echo "=== Run WebAssembly integration tests ==="

# WHY: Native Cargo tests do not execute WebAssembly bindings.
# REQ: Verify the WASM API in an actual JavaScript runtime.
# REQ: Preserve locked dependency versions.
wasm-pack test --node mandart-wasm --locked

echo "All workspace verification checks passed."
