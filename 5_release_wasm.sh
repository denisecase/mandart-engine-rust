#!/usr/bin/env bash

# ============================================================
# 5_release_wasm.sh - Build WebAssembly Release
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Build browser-compatible MandArt engine artifacts.
#
# WHY: Provide verified WebAssembly and JavaScript bindings
#      for the engine demonstration and MandArt Web application.
#
# REQ: Rustup, Cargo, wasm-pack, and the WASM target.
#
# OBS: Verifies the workspace before packaging.
# OBS: Preserves incremental build artifacts.
# OBS: Generates deployment artifacts in public/pkg/.
# OBS: Does not commit, tag, publish, or deploy artifacts.
#
# RUN: ./5_release_wasm.sh
# ============================================================

set -euo pipefail

echo "=== Verify workspace ==="

# WHY: Invoke Bash explicitly for cross-platform compatibility.
#      Windows and Linux handle executable permissions differently.
bash ./3_build_and_test.sh

echo "=== Verify wasm-pack ==="

wasm-pack --version

echo "=== Build WebAssembly release ==="

(
    cd mandart-wasm

    wasm-pack build \
        --target web \
        --release \
        --out-dir ../public/pkg \
        --features wasm \
        --locked
)

echo "WebAssembly release artifacts are ready in public/pkg/."
