#!/usr/bin/env bash

# ============================================================
# sit.sh - Release Verification (Task 2 and Task 3)
# ============================================================
# Updated: 2026-11-30
#
# WHAT: Run the CHANGELOG.md release verification commands
#       in order and stop on the first failure.
#
# REQ: Run from the repository root in Git Bash.
# OBS: Does not commit, tag, publish, or deploy.
# OBS: cargo update modifies Cargo.lock.
#
# RUN: bash ./sit.sh
# ============================================================

# Flags for strict error handling:
# -e: exit immediately if any command fails (returns a nonzero status). Without it, the script would keep going after a failed cargo test and might reach the packaging steps.
# -u: treat an unset variable as an error instead of silently expanding it to an empty string. This catches typos like $PACKAGE_NAM.
# -o pipefail: in a pipeline like a | b, the pipeline fails if any command in it fails, not just the last one. Without it, cargo metadata | node ... would succeed even if cargo metadata failed.
set -euo pipefail

# === Task 2. Prepare for Release ===

echo "=== Task 2. Prepare for Release ==="

cargo check --workspace
cargo fmt --all
bash ./3_build_and_test.sh

cargo update
bash ./2_install_deps.sh

cargo fmt --all
cargo clippy --locked --workspace --all-targets -- -D warnings

bash ./5_release_wasm.sh
bash ./4_run.sh

cargo run --locked --release --example generate_reference_images

# === Task 3. Inspect package contents ===

echo "=== Task 3. Inspect package contents ==="

cargo package --locked --list -p mandart-core --allow-dirty
cargo package --locked --list -p mandart-cli --allow-dirty

cat public/pkg/package.json

bash ./6_package_npm.sh

echo "All release verification steps passed."
