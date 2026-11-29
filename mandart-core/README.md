# MandArt Core

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)

A reusable Rust computational library for generating and coloring
mathematical fractal art.

MandArt Core separates mathematical geometry from artistic color
mapping, allowing applications to reuse calculated fractal structures
when experimenting with colors.

The library provides the shared computational foundation for the
MandArt native command-line application and WebAssembly interface.

## Features

- Mandelbrot and generalized fractal calculations.
- Fractional iteration calculations.
- Configurable magnification, center coordinates, rotation,
  fractal power, and escape radius.
- Configurable color palettes and nonlinear color spacing.
- Independent mathematical grid calculation and artistic color mapping.
- Row-major grid and image representation.
- MandArt picture definition parsing.
- CSV serialization and deserialization.
- PNG image generation.
- WebAssembly-compatible RGBA image conversion.

## Installation

Add MandArt Core to an existing Rust project.

```bash
cargo add mandart-core
```

For a specific dependency version, use the version appropriate
for your application.

MandArt Core uses the Rust 2024 edition.

## Quick Start

Generate a PNG image from an existing `.mandart` picture definition.

```rust
use mandart_core::{
    get_color_inputs_from_picdef_string,
    get_colored_grid,
    get_grid_from_shape_inputs,
    get_image_from_colored_grid,
    get_picdef_from_mandart_file,
    get_shape_inputs_from_picdef_string,
    save_image_to_png,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Extract the original picture definition.
    let picdef = get_picdef_from_mandart_file("example.mandart")?;

    // Interpret mathematical and artistic inputs independently.
    let shape = get_shape_inputs_from_picdef_string(&picdef)?;
    let color = get_color_inputs_from_picdef_string(&picdef)?;

    // Calculate the mathematical structure.
    let grid = get_grid_from_shape_inputs(&shape);

    // Apply the artistic color mapping.
    let colored_grid = get_colored_grid(&grid, &shape, &color);

    // Generate and save the image.
    let image = get_image_from_colored_grid(&colored_grid);
    save_image_to_png(&image, "example.png")?;

    Ok(())
}
```

Use a valid MandArt picture definition as input.

## Computational Model

The engine separates mathematical calculations from artistic
interpretation.

```mermaid
flowchart TD
    A[MandArt Picture Definition] --> B[Shape Inputs]
    A --> C[Color Inputs]
    B --> D[Fractional Iteration Grid]
    D --> E[Color Mapping]
    C --> E
    E --> F[Colored Grid]
    F --> G[Image]
```

### Mathematical Geometry

Shape inputs determine the mathematical structure.

These include:

- Image width and height.
- Maximum iterations.
- Magnification.
- Center coordinates.
- Rotation.
- Squared escape radius.
- Fractal power.
- Minimum fractional iteration adjustment.

### Artistic Color Mapping

Color inputs determine how the mathematical structure is displayed.

These include:

- Exterior color palette.
- Interior color.
- Number of color blocks.
- Near and far color spacing.
- Color mapping adjustment.

### Recoloring

Applications can retain a calculated fractional iteration grid
and apply different color inputs without repeating the mathematical
calculation.

This supports artistic exploration while preserving the underlying
mathematical structure.

## Data Representation

Mathematical and colored grids use row-major representation.

Grid values are addressed using `grid[y][x]`, where:

- `y` identifies the row.
- `x` identifies the column.

Grid dimensions correspond to image height and image width.

Colors are represented internally using 64-bit floating-point
RGB components and converted to unsigned 8-bit components
when generating images.

## Verification

The MandArt workspace includes native mathematical regression tests,
image representation tests, WebAssembly tests, and deterministic
native reference image generation.

These verification mechanisms support computational correctness,
reproducibility, and cross-platform interoperability.

See the project architecture documentation for additional details.

## Documentation

- [Rust API documentation](https://docs.rs/mandart-core)
- [Source repository](https://github.com/denisecase/mandart-engine-rust)
- [Architecture](https://github.com/denisecase/mandart-engine-rust/blob/main/ARCH.md)
- [Rotation conventions](https://github.com/denisecase/mandart-engine-rust/blob/main/ROTATION.md)
- [Changelog](https://github.com/denisecase/mandart-engine-rust/blob/main/CHANGELOG.md)

## Related Projects

- [MandArt Web](https://github.com/denisecase/mandart-web)
  - Browser-based artistic exploration.
- [MandArt](https://github.com/denisecase/MandArt)
  - SwiftUI application for discovering and creating MandArt.
- [MandArt Discoveries](https://github.com/denisecase/MandArt-Discoveries)
  - Collection of discovered MandArt definitions and images.

## Authors and Attribution

MandArt Core builds upon the original MandArt computational
software developed by Bruce H. Johnson between 1990 and 2024,
with implementation contributions from Denise M. Case.

The Rust implementation continues the development of the
original MandArt computational system.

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
