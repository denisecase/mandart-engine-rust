#!/usr/bin/env bash

# ============================================================
# 1_setup_rustup.sh - Configure Rust Development Environment
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Install or update Rust and the required development tools.
#
# WHEN: Use during initial setup or when returning to the project.
#
# WHY: Maintain a current, consistent Rust development environment
#      without unnecessarily removing working installations.
#
# HOW: Open the repository in VS Code.
#      Windows: Use the Git Bash terminal.
#      macOS/Linux: Use a Bash terminal.
#      Run from the project root:
#
#      ./1_setup_rustup.sh
#
# TOOLS: Rustup, Cargo, rustfmt, Clippy, wasm-pack,
#        wasm-bindgen-cli, cargo-outdated, and cargo-audit.
#
# OBS: Windows and WSL maintain independent Rust installations.
# OBS: Installs Rustup only if it is not already available.
# OBS: Updates the stable Rust toolchain.
# OBS: Installs the required WebAssembly compilation target.
# OBS: Installs or updates globally installed Cargo tools.
# OBS: Does not modify project dependency declarations or Cargo.lock.
# OBS: Stops immediately if a command fails.
#
# SKILLS: Rust, Cargo, WebAssembly, dependency management,
#         and cross-platform development.
# ============================================================

set -euo pipefail


# === A) IDENTIFY DEVELOPMENT ENVIRONMENT ===

# WHY: Windows, macOS, Linux, and WSL maintain separate toolchains.
#      Display the environment to help diagnose toolchain conflicts.

echo "=== Development Environment ==="

uname -s
echo "MSYSTEM=${MSYSTEM:-not set}"
pwd


# === B) INSTALL OR UPDATE RUSTUP ===

# WHY: Rustup manages Rust toolchains, compilation targets,
#      and standard development components.
#
# NOTE: Preserve existing installations whenever possible.

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustup &>/dev/null; then
    echo "=== Install Rustup ==="

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
        sh -s -- -y
else
    echo "=== Update Rustup ==="

    rustup self update
fi

# WHY: Unix installations may provide a shell environment file.
#      Windows installations may not provide this file.

if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi


# === C) CONFIGURE STABLE RUST TOOLCHAIN ===

# WHY: Keep the compiler current to support modern dependencies.
#      Use the stable channel rather than a nightly toolchain.

echo "=== Update Stable Rust ==="

rustup update stable
rustup default stable


# === D) INSTALL REQUIRED COMPONENTS AND TARGETS ===

# WHY: rustfmt provides standard Rust formatting.
# WHY: Clippy provides additional static analysis and linting.

echo "=== Install Rust Development Components ==="

rustup component add rustfmt clippy

# WHY: The WASM target enables compilation for web browsers.
# NOTE: Rustup already provides the native host compilation target.

echo "=== Install WebAssembly Target ==="

rustup target add wasm32-unknown-unknown


# === E) INSTALL OR UPDATE CARGO TOOLS ===

# WHY: cargo-outdated identifies available dependency updates.
# WHY: cargo-audit checks dependencies against security advisories.
# WHY: wasm-bindgen-cli supports Rust and JavaScript interoperability.
# WHY: wasm-pack builds and packages browser-compatible WASM.
#
# NOTE: Cargo skips already-installed tools when their versions
#       are current.
# NOTE: --locked uses each tool's published dependency lockfile
#       when available.

echo "=== Install or Update Cargo Tools ==="

cargo install --locked cargo-outdated wasm-bindgen-cli wasm-pack cargo-audit


# === F) VERIFY DEVELOPMENT ENVIRONMENT ===

# WHY: Confirm tool locations, active versions, and installed targets
#      before building, testing, or releasing the project.

echo "=== Verify Tool Locations ==="

command -v rustup
command -v rustc
command -v cargo

echo "=== Verify Tool Versions ==="

rustup --version
rustc --version
cargo --version
rustfmt --version
cargo clippy --version
cargo outdated --version
cargo audit --version
wasm-bindgen --version
wasm-pack --version

echo "=== Verify Active Toolchain and Targets ==="

rustup show
rustup target list --installed

echo "Rust development environment ready."
