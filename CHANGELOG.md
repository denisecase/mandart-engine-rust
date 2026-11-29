# Changelog

<!-- markdownlint-disable MD024 -->

All notable changes to this project will be documented in this file.

The format is based on **[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)**
and this project adheres to **[Semantic Versioning](https://semver.org/spec/v2.0.0.html)**.

---

## [Unreleased]

---

## [0.2.0] - 2026-11-28

### Added

- Native regression tests for empty and inconsistent color palettes.
- Geometry cache verification covering all ten mathematical shape parameters.
- Test-only instrumentation to count actual geometry computations.
- 28 WebAssembly tests verifying geometry computation, cache reuse,
  cache invalidation, and recoloring behavior.
- Verification that invalid palettes do not initiate mathematical computation.
- 17 deterministic fixtures for cross-target numerical agreement.
- Native reference image generator using the existing core computational pipeline.
- Reference image validation for dimensions, RGBA component counts,
  row-major representation, and opacity.
- Reproducible native RGBA reference results for subsequent WASM comparison.

### Changed

- Simplified palette index wrapping using modulo arithmetic.

### Fixed

- Prevented an infinite loop when coloring with an empty palette.
- Preserved interior colors and image dimensions when native coloring
  encounters an invalid palette.
- Rejected empty and inconsistent palettes at the WASM image generation boundary.

---

## [0.1.0] - 2026-11-28

### Added

- Initial Rust computational engine for MandArt fractal art.
- Cargo workspace with shared core, native CLI, and WebAssembly crates.
- Rust 2024 edition and locked workspace dependencies.
- Mandelbrot and generalized fractal calculations with configurable powers.
- Fractional iteration calculations with configurable magnification,
  center coordinates, rotation, and escape radius.
- Configurable color palettes, color spacing, and interior colors.
- Shared picture definition parsing for existing `.mandart` files.
- Row-major grid representation and reconstruction.
- CSV serialization and deserialization of iteration and color grids.
- PNG image generation and WebAssembly-compatible RGBA output.
- Precision-preserving iteration grid caching for responsive recoloring.
- Documented computational architecture and mathematical rotation conventions.
- Native integration and documentation tests.
- WebAssembly API and grid cache integration tests.
- Repeatable development, dependency auditing, verification, and release scripts.
- Strict formatting and Clippy verification.
- GitHub Actions workflows for pre-release verification, link checking,
  SBOM generation, and release publication.

---

## Notes on Versioning and Releases

- We use **SemVer**:
  - **MAJOR** - breaking changes
  - **MINOR** - backward-compatible additions
  - **PATCH** - fixes, documentation, tooling
- Versions are driven by git tags.
- Tag `vX.Y.Z` to release.

## Release Procedure

Follow these steps when creating a new release.

### Task 1. Update release metadata

1. Update `CITATION.cff`: version and date releases.
2. Update `CHANGELOG.md`: move from unreleased, add entry, update links
3. Update version in `mandart-core/Cargo.toml`.
4. Update version and core version in `mandart-cli/Cargo.toml`.
5. Update version and core version in `mandart-wasm/Cargo.toml`.
6. Update version and core version in `Cargo.toml`.

### Task 2. Validate

Install or update Node.js as needed.
Run in **PowerShell**:

```pwsh
nvm list
nvm list available
nvm install 24.22.3
nvm use 24.22.3
node --version
npm --version
```

Run in **Windows Git Bash**:

```bash
node --version
node -p "process.versions.uv"
which node
where.exe node

# recommended
uvx gha-tools autoupdate --pin=all --write .github/workflows
uvx zizmor@latest .github/ --fix=all
npx markdownlint-cli2 --fix

cargo generate-lockfile
cargo fmt --all
./2_install_deps.sh
./3_build_and_test.sh
./4_run.sh
./5_release_wasm.sh

cargo run --locked --release --example generate_reference_images

cargo package --locked --list -p mandart-core
cargo package --locked -p mandart-core

for crate in mandart-core mandart-cli; do
    cp LICENSE "$crate/"
    cp NOTICE "$crate/"
    cp CITATION.cff "$crate/"
done

```

### Task 3. Commit, push, tag

```shell
git add -A
git commit -m "Prepare X.Y.Z"
git push -u origin main
```

Verify actions run on GitHub. After success:

```shell
git tag vX.Y.Z -m "X.Y.Z"
git push origin vX.Y.Z
```

## Only As Needed (delete a tag)

```shell
git tag -d vX.Z.Y
git push origin :refs/tags/vX.Z.Y
```

## Links

[Unreleased]: https://github.com/denisecase/mandart-engine-rust/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.2.0
[0.1.0]: https://github.com/denisecase/mandart-engine-rust/releases/tag/v0.1.0

<!-- markdownlint-enable MD024 -->
