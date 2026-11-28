#!/usr/bin/env bash

# ============================================================
# 2_install_deps.sh - Fetch and Inspect Project Dependencies
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Fetch, inspect, and audit Cargo workspace dependencies.
#
# WHEN: Use after initial setup, toolchain updates, or changes
#       to project dependencies.
#
# WHY: Prepare reproducible builds and identify dependency
#      updates and security concerns before building.
#
# HOW: Open the repository in VS Code.
#      Windows: Use the Git Bash terminal.
#      macOS/Linux: Use a Bash terminal.
#      Run from the project root:
#
#      ./2_install_deps.sh
#
# REQ: Complete 1_setup_rustup.sh first.
# REQ: Cargo.lock exists and is consistent with Cargo.toml.
#
# TOOLS: Cargo, cargo-outdated, and cargo-audit.
#
# OBS: Cargo manages Rust project dependencies.
# OBS: Global development tools are installed in step 1.
# OBS: Does not require Homebrew or sudo.
# OBS: Does not modify Cargo.toml or Cargo.lock.
# OBS: Reports available dependency updates.
# OBS: Checks dependencies against known security advisories.
# OBS: Stops immediately if a command fails.
#
# SKILLS: Rust, dependency management, reproducible builds,
#         software supply chain, and security auditing.
# ============================================================

set -euo pipefail


# === A) VERIFY RUST TOOLCHAIN ===

# WHY: Confirm that the current terminal is using the intended
#      Rust installation before fetching project dependencies.

echo "=== Verify Rust and Cargo ==="

rustup show active-toolchain
rustc --version
cargo --version


# === B) FETCH PROJECT DEPENDENCIES ===

# WHY: Download dependencies before compilation.
# WHY: --locked preserves the versions recorded in Cargo.lock
#      and fails if the lockfile requires modification.

echo "=== Fetch Locked Project Dependencies ==="

cargo fetch --locked


# === C) INSPECT DEPENDENCY TREE ===

# WHY: Show direct and transitive dependencies across the workspace.
#      Useful for understanding dependency relationships and
#      investigating security advisories.

echo "=== Display Workspace Dependency Tree ==="

cargo tree --workspace --locked


# === D) INSPECT AVAILABLE UPDATES ===

# WHY: Identify newer dependency versions without changing
#      the versions currently used by the project.
#
# NOTE: Run cargo update separately when intentionally updating
#       project dependencies. Review and commit Cargo.lock changes.

echo "=== Inspect Available Dependency Updates ==="

cargo outdated --workspace


# === E) AUDIT PROJECT DEPENDENCIES ===

# WHY: Identify known security vulnerabilities and maintenance
#      concerns using the RustSec advisory database.
#
# NOTE: Maintenance warnings do not necessarily indicate
#       known security vulnerabilities.

echo "=== Audit Project Dependencies ==="

cargo audit

echo "Project dependencies ready."
