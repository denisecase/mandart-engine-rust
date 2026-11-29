# MandArt CLI

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)

A native command-line application for generating mathematical
fractal images and numerical iteration grids from existing
MandArt picture definitions.

MandArt CLI uses the shared MandArt Core computational library,
providing access to the same mathematical calculations used
by the MandArt WebAssembly engine.

## Features

- Local processing of MandArt picture definitions.
- Batch processing of `.mandart` files.
- Fractional iteration grid calculation.
- Artistic color mapping.
- PNG image generation.
- CSV iteration grid export.
- TOML-based configuration.
- Configurable diagnostic logging.
- No browser or graphical interface required.

## Requirements

- [Rust and Cargo](https://rustup.rs/)

Rust and Cargo are required to install the application
from crates.io.

Once compiled, the native executable does not require a
browser, JavaScript runtime, or WebAssembly runtime.

## Installation

```bash
cargo install mandart-cli --locked
```

Ensure that the Cargo binary directory is included in
your system PATH.

## Quick Start

Create a working directory for your MandArt files.

Organize the directory as follows:

```text
mandart-project/
├── config.toml
├── input/
│   ├── example-01.mandart
│   └── example-02.mandart
└── output/
```

Place valid MandArt picture definitions in the `input/`
directory.

Create `config.toml` with the following settings:

```toml
# Folder containing MandArt picture definitions.
input_folder = "input"

# Folder for generated images and iteration grids.
output_folder = "output"
```

From the working directory, run:

```bash
mandart-cli
```

The application reads `config.toml`, processes the MandArt
picture definitions, and writes the generated files to
the configured output directory.

## Configuration

The application accepts an optional configuration file path
as its first positional argument.

```bash
mandart-cli config.toml
```

To use a different configuration:

```bash
mandart-cli alternate-config.toml
```

### Configuration Settings

| Setting         | Default  | Purpose                                   |
| --------------- | -------- | ----------------------------------------- |
| `input_folder`  | `input`  | Directory containing `.mandart` files     |
| `output_folder` | `output` | Directory for generated CSV and PNG files |

If the configuration file is unavailable, the application
uses its default settings.

Relative directory paths are interpreted relative to the
current working directory.

## Generated Files

For each successfully processed MandArt picture definition,
the application generates a numerical iteration grid and
a corresponding fractal image.

Example:

```text
output/
├── example-01.csv
├── example-01.png
├── example-02.csv
└── example-02.png
```

| Extension | Contents                   |
| --------- | -------------------------- |
| `.csv`    | Fractional iteration grid  |
| `.png`    | Color-mapped fractal image |

Output filenames correspond to the input filename stems.

Existing files with matching output names may be overwritten.
Use a separate output directory when preserving previous
calculation results.

## Diagnostic Logging

The application uses environment-based Rust logging.

In Bash or Windows Git Bash:

```bash
RUST_LOG=info mandart-cli
```

In PowerShell:

```powershell
$env:RUST_LOG = "info"
mandart-cli
```

Logging provides information about input processing,
mathematical calculations, color mapping, and generated files.

Use `RUST_LOG=debug` when additional diagnostics are needed.

Review diagnostic messages for individual file-processing
errors when processing a collection of picture definitions.

## Computational Pipeline

```mermaid
flowchart TD
    A[MandArt Files] --> B[Picture Definition Parsing]
    B --> C[Shape Inputs]
    B --> D[Color Inputs]
    C --> E[Fractional Iteration Grid]
    E --> F[CSV Export]
    E --> G[Color Mapping]
    D --> G
    G --> H[PNG Export]
```

The mathematical grid is calculated independently of its
artistic color representation.

This separation supports numerical verification and comparison
with other MandArt implementations.

## Local Operation

The application processes local files.

No external computational service or network connection
is required during normal image generation.

Picture definitions and generated images remain under
the user's control.

## Build from Source

For development instructions, see the
[MandArt Engine Rust repository](https://github.com/denisecase/mandart-engine-rust).

The repository provides scripts for dependency management,
workspace verification, native execution, and WebAssembly
release builds.

## Documentation

- [Source repository](https://github.com/denisecase/mandart-engine-rust)
- [Architecture](https://github.com/denisecase/mandart-engine-rust/blob/main/ARCH.md)
- [Changelog](https://github.com/denisecase/mandart-engine-rust/blob/main/CHANGELOG.md)

## Related Projects

- [MandArt Core](https://github.com/denisecase/mandart-engine-rust/tree/main/mandart-core)
  - Shared Rust computational library.
- [MandArt Web](https://github.com/denisecase/mandart-web)
  - Browser-based artistic exploration.
- [MandArt Discoveries](https://github.com/denisecase/MandArt-Discoveries)
  - Collection of discovered MandArt definitions and images.

## Authors and Attribution

MandArt CLI builds upon the original MandArt computational
software developed by Bruce H. Johnson between 1990 and 2024,
with implementation contributions from Denise M. Case.

The native command-line application continues the development
of the original MandArt computational system.

## Citation

If you use this software in research, please cite it using
the metadata provided in
[CITATION.cff](https://github.com/denisecase/mandart-engine-rust/blob/main/CITATION.cff).

## License

Copyright 2026 Denise M. Case.

Based on the original MandArt software:
Copyright 1990-2024 Bruce H. Johnson.

The software is licensed under the
[Apache License, Version 2.0](https://github.com/denisecase/mandart-engine-rust/blob/main/LICENSE).

See [NOTICE](https://github.com/denisecase/mandart-engine-rust/blob/main/NOTICE)
for copyright and attribution information.

Original MandArt artwork and artistic picture definitions
are excluded from this software license unless explicitly
licensed otherwise.

Third-party components remain subject to their respective licenses.
