#!/usr/bin/env bash

# ============================================================
# 6_package_npm.sh - Prepare npm Distribution
# ============================================================
# Updated: 2026-11-28
#
# WHAT: Package and verify the MandArt WebAssembly distribution.
#
# WHY: Distribute the computational engine through npm.
# WHY: Preserve licensing, attribution, and citation metadata.
# WHY: Include native computational reference results.
# WHY: Use the same packaging procedure locally and in CI.
#
# REQ: Run 5_release_wasm.sh before packaging.
# REQ: Generate native reference images before packaging.
# REQ: Package version and reference version MUST agree.
# REQ: Distribute only explicitly authorized package contents.
#
# OBS: Does not rebuild the computational engine.
# OBS: Does not publish to npm.
# OBS: Does not commit, tag, or deploy artifacts.
# OBS: Preserves the original WebAssembly build directory.
# OBS: Generates the npm tarball and checksum in dist-npm/.
#
# CUSTOM: Configure package name and repository URL.
#
# RUN: ./6_package_npm.sh
# ============================================================

set -euo pipefail

# ============================================================
# === A) CONFIGURE: Distribution identity and paths ===
# ============================================================

PACKAGE_NAME="@denisecase/mandart-wasm"
REPOSITORY_URL="git+https://github.com/denisecase/mandart-engine-rust.git"

WASM_PACKAGE_DIR="public/pkg"
REFERENCE_FILE="target/reference-images/numerical-agreement.json"

STAGING_DIR="target/npm-package"
DIST_DIR="dist-npm"

echo "=== Verify development tools ==="

node --version
npm --version

# ============================================================
# === B) ASSEMBLE: Prepare isolated package directory ===
# ============================================================

echo "=== Prepare npm package ==="

# WHY: Preserve the original WASM distribution for the
#      engine demonstration and local development.
# WHY: Prevent obsolete files from previous builds
#      entering the npm distribution.

rm -rf "$STAGING_DIR"
mkdir -p "$STAGING_DIR/verification"
mkdir -p "$DIST_DIR"

# WHY: Copy only the required WebAssembly distribution files.

for file in \
    package.json \
    mandart_wasm.js \
    mandart_wasm_bg.wasm \
    mandart_wasm.d.ts \
    mandart_wasm_bg.wasm.d.ts
do
    cp "$WASM_PACKAGE_DIR/$file" "$STAGING_DIR/"
done

# WHY: Include consumer documentation, licensing,
#      attribution, and scholarly citation metadata.

cp LICENSE "$STAGING_DIR/"
cp NOTICE "$STAGING_DIR/"
cp CITATION.cff "$STAGING_DIR/"
cp mandart-wasm/README.md "$STAGING_DIR/README.md"

# WHY: Distribute native computational reference evidence
#      with the engine version it describes.

cp "$REFERENCE_FILE" "$STAGING_DIR/verification/"

# ============================================================
# === C) CONFIGURE: npm package metadata ===
# ============================================================

echo "=== Configure npm metadata ==="

(
    cd "$STAGING_DIR"

    npm pkg set "name=$PACKAGE_NAME"
    npm pkg set "publishConfig.access=public"
    npm pkg set "publishConfig.registry=https://registry.npmjs.org/"

    npm pkg set "repository.type=git"
    npm pkg set "repository.url=$REPOSITORY_URL"

    # WHY: Define an explicit distribution allowlist.

    npm pkg delete files

    npm pkg set \
        'files[0]=mandart_wasm.js' \
        'files[1]=mandart_wasm_bg.wasm' \
        'files[2]=mandart_wasm.d.ts' \
        'files[3]=mandart_wasm_bg.wasm.d.ts' \
        'files[4]=README.md' \
        'files[5]=LICENSE' \
        'files[6]=NOTICE' \
        'files[7]=CITATION.cff' \
        'files[8]=verification/'

    cat package.json
)

# ============================================================
# === D) VERIFY: Package inputs and reference metadata ===
# ============================================================

echo "=== Verify package inputs ==="

# WHY: Derive the expected version from the Rust workspace
#      rather than maintaining a separate npm version.

EXPECTED_VERSION="$(
    cargo metadata --locked --no-deps --format-version 1 |
        node --input-type=module -e '
            import { readFileSync } from "node:fs";

            const metadata = JSON.parse(readFileSync(0, "utf8"));
            const crates = metadata.packages.filter(
                (crate) => [
                    "mandart-engine-rust",
                    "mandart-core",
                    "mandart-cli",
                    "mandart-wasm",
                ].includes(crate.name),
            );

            if (crates.length !== 4) {
                throw new Error("Expected four MandArt packages");
            }

            const versions = new Set(crates.map((crate) => crate.version));

            if (versions.size !== 1) {
                throw new Error("MandArt package versions disagree");
            }

            console.log(crates[0].version);
        '
)"

export PACKAGE_NAME STAGING_DIR EXPECTED_VERSION

node --input-type=module <<'JS'
import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";

const root = process.env.STAGING_DIR;
const version = process.env.EXPECTED_VERSION;

const files = [
    "mandart_wasm.js",
    "mandart_wasm_bg.wasm",
    "mandart_wasm.d.ts",
    "mandart_wasm_bg.wasm.d.ts",
    "package.json",
    "README.md",
    "LICENSE",
    "NOTICE",
    "CITATION.cff",
    "verification/numerical-agreement.json",
];

for (const file of files) {
    assert.ok(statSync(`${root}/${file}`).size > 0, file);
}

const metadata = JSON.parse(
    readFileSync(`${root}/package.json`, "utf8"),
);

const reference = JSON.parse(
    readFileSync(
        `${root}/verification/numerical-agreement.json`,
        "utf8",
    ),
);

assert.match(version, /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/);

assert.equal(metadata.name, process.env.PACKAGE_NAME);
assert.equal(metadata.version, version);
assert.equal(metadata.license, "Apache-2.0");

assert.equal(reference.schema_version, 1);
assert.equal(reference.engine_version, version);
assert.equal(reference.pixel_format, "RGBA8");
assert.equal(reference.pixel_order, "row-major");
assert.ok(Array.isArray(reference.fixtures));
assert.ok(reference.fixtures.length > 0);

console.log(`PASS: Package metadata for ${metadata.name}@${version}`);
console.log(`PASS: ${reference.fixtures.length} native reference fixtures`);
JS

# ============================================================
# === E) BUILD: Create npm distribution tarball ===
# ============================================================

echo "=== Build npm distribution ==="

# WHY: Derive the archive name from npm rather than
#      duplicating npm package naming conventions.

PACK_RESULT="$(
    npm pack "./$STAGING_DIR" \
        --ignore-scripts \
        --json \
        --pack-destination "$DIST_DIR"
)"

ARCHIVE_NAME="$(
    printf '%s' "$PACK_RESULT" |
        node --input-type=module -e '
            import assert from "node:assert/strict";
            import { readFileSync } from "node:fs";

            const packages = JSON.parse(readFileSync(0, "utf8"));

            assert.equal(packages.length, 1);
            console.log(packages[0].filename);
        '
)"

ARCHIVE="$DIST_DIR/$ARCHIVE_NAME"

# ============================================================
# === F) VERIFY: Actual packaged distribution contents ===
# ============================================================

echo "=== Verify distribution contents ==="

# WHY: Verify the actual archive rather than assuming
#      npm included all required files.
# REQ: Reject both missing and unexpected distribution files.

EXPECTED_CONTENTS="$(
    printf '%s\n' \
        package/CITATION.cff \
        package/LICENSE \
        package/NOTICE \
        package/README.md \
        package/mandart_wasm.js \
        package/mandart_wasm.d.ts \
        package/mandart_wasm_bg.wasm \
        package/mandart_wasm_bg.wasm.d.ts \
        package/package.json \
        package/verification/numerical-agreement.json |
        LC_ALL=C sort
)"

ACTUAL_CONTENTS="$(tar -tzf "$ARCHIVE" | LC_ALL=C sort)"

diff -u \
    <(printf '%s\n' "$EXPECTED_CONTENTS") \
    <(printf '%s\n' "$ACTUAL_CONTENTS")

printf '%s\n' "$ACTUAL_CONTENTS"

echo "PASS: npm distribution contents"

# ============================================================
# === G) VERIFY: Generate distribution checksum ===
# ============================================================

echo "=== Generate distribution checksum ==="

(
    cd "$DIST_DIR"

    sha256sum "$ARCHIVE_NAME" > SHA256SUMS.txt
    sha256sum --check SHA256SUMS.txt
)

# ============================================================
# === COMPLETE ===
# ============================================================

echo
echo "=== npm distribution ready ==="

ls -lh "$ARCHIVE" "$DIST_DIR/SHA256SUMS.txt"

echo
echo "Package: $PACKAGE_NAME"
echo "Version: $EXPECTED_VERSION"
echo "Archive: $ARCHIVE"
echo
echo "No package has been published."
