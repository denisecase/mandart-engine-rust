# MandArt Engine (Rust)

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Cargo](https://img.shields.io/badge/Cargo-managed-000000?logo=rust)](https://doc.rust-lang.org/cargo/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-WASM-654FF0?logo=webassembly&logoColor=white)](https://webassembly.org/)
[![Node.js](https://img.shields.io/badge/Node.js-LTS-339933?logo=nodedotjs&logoColor=white)](https://nodejs.org/)
[![wasm-pack](https://img.shields.io/badge/wasm--pack-enabled-654FF0)](https://github.com/wasm-bindgen/wasm-pack)

[![Pre-release Rust](https://github.com/denisecase/mandart-engine-rust/actions/workflows/pre-release-rust.yml/badge.svg)](https://github.com/denisecase/mandart-engine-rust/actions/workflows/pre-release-rust.yml)
[![Links](https://github.com/denisecase/mandart-engine-rust/actions/workflows/links.yml/badge.svg)](https://github.com/denisecase/mandart-engine-rust/actions/workflows/links.yml)
[![SBOM](https://github.com/denisecase/mandart-engine-rust/actions/workflows/sbom.yml/badge.svg)](https://github.com/denisecase/mandart-engine-rust/actions/workflows/sbom.yml)
[![GitHub Release](https://img.shields.io/github/v/release/denisecase/mandart-engine-rust)](https://github.com/denisecase/mandart-engine-rust/releases/latest)

A Rust computational engine for generating and coloring mathematical
fractal art, with native command-line and browser-based WebAssembly
(WASM) interfaces.

MandArt builds upon the original computational software developed
by Bruce H. Johnson between 1990 and 2024, with implementation
contributions from Denise M. Case.

The Rust implementation continues the development of MandArt as
an open-source, independently reusable computational engine.

The engine separates mathematical structure from artistic color
mapping, allowing users to explore colors without unnecessarily
recalculating the underlying fractal geometry.

## Installation

MandArt Engine Rust provides three distribution interfaces.

| Package | Registry | Intended Use |
| --- | --- | --- |
| `mandart-core` | crates.io | Rust library integration |
| `mandart-cli` | crates.io | Native command-line execution |
| `@denisecase/mandart-wasm` | npm | JavaScript and browser integration |

### Rust Library

Add the computational engine to an existing Rust project.

```bash
cargo add mandart-core
```

### Native Command-Line Application

Install the native MandArt command-line application.

```bash
cargo install mandart-cli --locked
```

### JavaScript and WebAssembly

Add the compiled MandArt WebAssembly engine to a JavaScript project.

```bash
npm install @denisecase/mandart-wasm
```

JavaScript consumers do not need to install Rust, Cargo,
or wasm-pack.

The npm package provides the compiled WebAssembly binary,
JavaScript bindings, TypeScript declarations, and native
computational reference results.

### Build from Source

To develop or modify the computational engine, follow the
development environment instructions below.

## MandArt Ecosystem

- [MandArt](https://github.com/denisecase/MandArt) - SwiftUI application
  for discovering and creating MandArt.
- [MandArt Web](https://github.com/denisecase/mandart-web) - Browser-based
  application for creating and recoloring MandArt.
- [MandArt Discoveries](https://github.com/denisecase/MandArt-Discoveries) -
  Collection of discovered MandArt definitions and images.
- [MandArt Engine Test Page](https://denisecase.github.io/mandart-engine-rust/) -
  Browser-based demonstration of the Rust WASM engine.

## Architecture

The project is organized as a Cargo workspace with three crates.

| Crate          | Responsibility                                                                  |
| -------------- | ------------------------------------------------------------------------------- |
| `mandart-core` | Mathematical calculations, color mapping, image generation, and data processing |
| `mandart-cli`  | Native command-line application                                                 |
| `mandart-wasm` | WebAssembly interface for browser-based applications                            |

The computational engine separates mathematical grid calculations
from color mapping, allowing applications to reuse a calculated
grid when experimenting with colors.

See [Architecture](ARCH.md) and [Rotation](ROTATION.md)
for additional technical information.

## Development Environment

### Required Tools

- [Rustup](https://rustup.rs/) - Rust toolchain manager
- Rust stable toolchain
- Cargo - Rust package and build manager
- Bash - Script execution
- wasm-pack - WebAssembly packaging

### Recommended Tools

- [Visual Studio Code](https://code.visualstudio.com/)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
- cargo-audit - Dependency security auditing
- cargo-outdated - Dependency version inspection

### Development

Open the repository in VS Code.
Use **Git Bash** on Windows or **Bash** on macOS/Linux.
Use the same environment for all Rust commands.

Install the VS Code **rust-analyzer** extension.

### Use Scripts for Setup, Build, Test, and Release

Run from the repository root.
Change mode on the scripts to be executable.

```bash
chmod +x *.sh
```

Install and configure Rustup and development tools.

```bash
./1_setup_rustup.sh
```

Restart terminal to refresh PATH.
In VS Code User settings.json, you may need:

```jsonc
// WHY: Check Rust projects using their configured compilation targets.
//      Do not globally force WebAssembly compilation.
//      MandArt verifies its WASM target in 3_build_and_test.sh.
"rust-analyzer.checkOnSave": true,
```

After updating any versions and typical update-build-test-etc:

```bash
cargo generate-lockfile
./2_install_deps.sh

cargo fmt --all
cargo clippy --fix --allow-dirty

./3_build_and_test.sh
./4_run.sh
./5_release_wasm.sh
```

## Initial Environment Setup

Install and configure Rustup and the required development tools.

```bash
chmod +x *.sh
./1_setup_rustup.sh
```

Restart the terminal if necessary to refresh PATH.

Verify the installation.

```bash
rustup show
rustc --version
cargo --version
rustfmt --version
cargo clippy --version
wasm-pack --version
```

### Exceptional Installation Recovery

The following script is intended only for exceptional recovery
from conflicting or damaged Rust installations.

Review the script before running it.

```bash
./0_remove_old_rust.sh
```

Do not remove an existing working Rust installation during
routine development or toolchain updates.

## Routine Development

### Fetch Project Dependencies

Fetch the dependencies specified in the Cargo workspace
without modifying dependency declarations or the lockfile.

```bash
./2_install_deps.sh
```

### Build and Test

Verify the complete Rust workspace.

```bash
./3_build_and_test.sh
```

This script performs:

1. Rust formatting checks.
2. Workspace compilation checks.
3. Native workspace builds.
4. Workspace tests.
5. Clippy linting.
6. WebAssembly target compilation checks.

All verification steps must pass before preparing a release.

### Run the Native Engine

Run the MandArt command-line application.

```bash
./4_run.sh
```

The application reads MandArt definitions, calculates
fractional iteration grids, applies color mapping, and
generates CSV and PNG output files.

Input and output directories are controlled by `config.toml`.

## Generate Gallery Previews

Generate a PNG preview from a single MandArt picture definition:

```bash
cargo run --release --locked -p mandart-cli -- \
    preview input/example.mandart output/example-preview.png
```

The optional final argument specifies the maximum preview edge in pixels.

```bash
cargo run --release --locked -p mandart-cli -- \
    preview input/example.mandart output/example-preview.png 768
```

The default maximum edge is 512 pixels.

Preview generation:

- Uses the shared MandArt computational engine.
- Calculates the artwork using its original mathematical and artistic inputs.
- Preserves image orientation and aspect ratio.
- Uses Lanczos3 downsampling.
- Does not enlarge smaller artwork.
- Does not generate CSV iteration grids.
- Does not modify source picture definitions.
- Refuses to overwrite existing images.
- Returns a nonzero exit status when generation fails.

Generated previews are computational derivatives of the source definitions, not original contributed artwork.

### Developer: Local Preview Generation

Assume repositories are siblings:

parent/
├── mandart-engine-rust/
└── MandArt-Discoveries/

Run from mandart-engine-rust:

```bash
cargo run --release --locked -p mandart-cli -- \
    preview \
    "../MandArt-Discoveries/denisecase/Frame19_peacock_2026-11-30T19-27-59-228Z.mandart" \
    "output/Frame19_peacock_2026-11-30T19-27-59-228Z.png"
```

## Updates

### Update the Rust Toolchain

Update the existing stable Rust installation.

```bash
rustup update stable
```

Verify the workspace after updating.

```bash
./3_build_and_test.sh
```

### Inspect Project Dependencies

```bash
cargo tree --workspace --locked
cargo outdated --workspace
cargo audit
```

### Update Project Dependencies

Update dependency versions within the constraints declared
in the Cargo manifests.

```bash
cargo update
./3_build_and_test.sh
```

Review and commit intentional changes to `Cargo.lock`.
Keep `Cargo.lock` under version control to support
reproducible application builds.

## Quality Checks

Individual verification commands can also be run directly.

### Formatting

Check formatting without modifying source files.

```bash
cargo fmt --all -- --check
```

Apply standard Rust formatting when desired.

```bash
cargo fmt --all
```

### Compilation

```bash
cargo check --workspace --all-features --locked
```

### Linting

```bash
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

### Testing

List discovered tests.

```bash
cargo test --workspace --all-features --locked -- --list
```

Run all workspace tests.

```bash
cargo test --workspace --all-features --locked
```

### WebAssembly Compilation

```bash
cargo check -p mandart-wasm --target wasm32-unknown-unknown --features wasm --locked
```

## Build WebAssembly Release Artifacts

Build verified, browser-compatible WebAssembly artifacts
and JavaScript bindings.

```bash
./5_release_wasm.sh
```

Generated artifacts are placed in `public/pkg/`.

The release script verifies the workspace before packaging.

The script does not automatically commit, tag, publish,
or deploy the generated artifacts.

## Development Scripts

| Script                 | Responsibility                        | Frequency      |
| ---------------------- | ------------------------------------- | -------------- |
| `0_remove_old_rust.sh` | Exceptional installation recovery     | Rarely         |
| `1_setup_rustup.sh`    | Configure the development environment | Initial setup  |
| `2_install_deps.sh`    | Fetch locked project dependencies     | As needed      |
| `3_build_and_test.sh`  | Verify the complete workspace         | Frequently     |
| `4_run.sh`             | Run the native engine                 | As needed      |
| `5_release_wasm.sh`    | Build verified WASM artifacts         | Before release |

## Project Data

| Directory      | Responsibility                                  |
| -------------- | ----------------------------------------------- |
| `input/`       | MandArt definitions and reference images        |
| `input_small/` | Reduced input collection                        |
| `input_swift/` | Swift reference calculations                    |
| `output/`      | Generated CSV grids and images                  |
| `public/pkg/`  | WebAssembly and JavaScript deployment artifacts |
| `target/`      | Cargo compilation artifacts                     |
| `tests/`       | Workspace root package integration tests        |

Preserve reference inputs and calculations used for numerical
verification.

Generated calculation results and Cargo compilation artifacts
are excluded from Git tracking.

## Interoperability

The engine supports interoperability between Swift, Rust,
and JavaScript for mathematical grid calculations and
color mapping.

### Basic Number Types

| Purpose                     | Swift      | Rust       | JavaScript     |
| --------------------------- | ---------- | ---------- | -------------- |
| Signed 32-bit integer       | `Int32`    | `i32`      | `number`       |
| 64-bit floating-point value | `Double`   | `f64`      | `number`       |
| 64-bit floating-point array | `[Double]` | `Vec<f64>` | `Float64Array` |

JavaScript numbers use 64-bit floating-point representation,
including when representing integer values.

### Color Representation

The engine represents RGB colors internally using
64-bit floating-point components (`[f64; 3]`).

Image encoders may require unsigned 8-bit RGB components
(`[u8; 3]`).

Color conversion must account for the expected component
range, rounding, and valid output bounds.

### Mathematical Grid

The fractional iteration grid represents calculated
mathematical values independently of their displayed colors.

The intended rendering pipeline is:

1. Load a MandArt definition.
2. Extract shape inputs.
3. Calculate the fractional iteration grid.
4. Extract color inputs.
5. Apply color mapping.
6. Generate an image.

Applications can reuse the fractional iteration grid when
only color inputs change.

## View Project Structure

Use the optional project shape script to display a concise
view of the local repository.

```powershell
./shape.ps1
```

The project-specific `shape.config.psd1` file collapses large
data and generated artifact directories without hiding
their presence in the project structure.

## WebAssembly Test Page

The engine provides a browser-based demonstration for
testing WebAssembly integration independently of MandArt Web.

See <https://denisecase.github.io/mandart-engine-rust/>.

![MandArt Engine WebAssembly test page](./index.png)

## Annotations

[.annotations/annotations.md](https://github.com/denisecase/mandart-engine-rust/blob/main/.annotations/annotations.md)

## Changelog

[CHANGELOG.md](https://github.com/denisecase/mandart-engine-rust/blob/main/CHANGELOG.md)

## Citation

[CITATION.cff](https://github.com/denisecase/mandart-engine-rust/blob/main/CITATION.cff)

## License

The software is licensed under the
[Apache License, Version 2.0](LICENSE).

See [NOTICE](NOTICE) for copyright and attribution information.

Original MandArt artwork and artistic picture definitions
are excluded from the software license unless explicitly
licensed otherwise.

Third-party components remain subject to their respective licenses.

## Releases

- [GitHub Releases](https://github.com/denisecase/mandart-engine-rust/releases)
- [mandart-core on crates.io](https://crates.io/crates/mandart-core)
- [mandart-cli on crates.io](https://crates.io/crates/mandart-cli)
- [MandArt WASM on npm](https://www.npmjs.com/package/@denisecase/mandart-wasm)
