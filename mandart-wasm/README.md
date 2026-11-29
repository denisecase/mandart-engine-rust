# MandArt WASM

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-WASM-654FF0?logo=webassembly&logoColor=white)](https://webassembly.org/)
[![JavaScript](https://img.shields.io/badge/JavaScript-ES_Modules-F7DF1E?logo=javascript&logoColor=black)](https://developer.mozilla.org/en-US/docs/Web/JavaScript)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://www.apache.org/licenses/LICENSE-2.0)

A Rust-powered WebAssembly computational engine for generating,
exploring, and recoloring mathematical fractal art in web applications.

MandArt WASM provides JavaScript access to the shared MandArt Core
computational library through WebAssembly and generated JavaScript
bindings.

The engine separates mathematical geometry from artistic color
mapping, enabling responsive recoloring without unnecessarily
recalculating the underlying fractal structure.

## Features

- Compiled Rust computational engine.
- Browser-compatible WebAssembly distribution.
- Native JavaScript ES module interface.
- Generated TypeScript declarations.
- MandArt picture definition parsing.
- Mandelbrot and generalized fractal calculations.
- Fractional iteration calculations.
- Configurable mathematical geometry.
- Configurable artistic color palettes and color spacing.
- Precision-preserving mathematical grid caching.
- Row-major RGBA image generation.
- Compatibility with browser Canvas rendering.
- Local computation without a remote processing service.

## Installation

Add MandArt WASM to an existing JavaScript project.

```bash
npm install @denisecase/mandart-wasm
```

For reproducible application builds, pin the selected dependency
version and commit the application's package lockfile.

JavaScript consumers do not need to install Rust, Cargo,
or wasm-pack.

## Requirements

- A browser supporting WebAssembly and JavaScript ES modules.
- An HTTP or HTTPS server for browser-based execution.

Node.js and npm are useful for package installation,
development, and automated verification.

A JavaScript framework is not required.

## Quick Start

For applications using a build tool that supports the generated
WebAssembly package, import and initialize the engine.

```javascript
import init, {
    api_get_version,
    api_get_inputs_from_picdef_string,
    api_get_image_from_inputs,
} from "@denisecase/mandart-wasm";

await init();

console.log(api_get_version());
```

Initialization loads the compiled WebAssembly module.

Initialize the engine before invoking computational API functions.

## Native Browser ES Modules

Applications that use native browser ES modules without a bundler
can serve the JavaScript bindings and their corresponding
WebAssembly binary directly.

For example, make the following files available in a served
application directory:

```text
public/
└── pkg/
    ├── mandart_wasm.js
    └── mandart_wasm_bg.wasm
```

Keep the JavaScript bindings and WebAssembly binary from the
same package version together.

Import the engine using its browser-accessible URL.

```javascript
import init, {
    api_get_version,
    api_get_inputs_from_picdef_string,
    api_get_image_from_inputs,
} from "./pkg/mandart_wasm.js";

await init();

console.log(api_get_version());
```

Serve the application over HTTP or HTTPS rather than opening
the HTML file directly using a `file://` URL.

Configure the server to serve WebAssembly files using the
`application/wasm` media type.

## Generate a Fractal Image

Load a valid MandArt picture definition and extract its
mathematical and artistic inputs.

```javascript
const response = await fetch("./example.mandart");

if (!response.ok) {
    throw new Error(`Unable to load picture: ${response.status}`);
}

const pictureDefinition = await response.text();

const [shapeInputs, colorInputs] =
    api_get_inputs_from_picdef_string(pictureDefinition);

const image = api_get_image_from_inputs(
    shapeInputs,
    colorInputs,
);

console.log(image.width, image.height);
```

The image result contains:

| Field | Contents |
| --- | --- |
| `width` | Image width in pixels |
| `height` | Image height in pixels |
| `data` | Flattened row-major RGBA components |

The number of RGBA components is:

```text
width × height × 4
```

Use valid MandArt picture definitions and handle exceptions
when processing external or user-provided inputs.

## Render to a Canvas

The image result can be converted into browser `ImageData`
and displayed using a two-dimensional Canvas context.

Given an HTML canvas:

```html
<canvas id="mandart-canvas"></canvas>
```

Render the generated image:

```javascript
const canvas = document.getElementById("mandart-canvas");

canvas.width = image.width;
canvas.height = image.height;

const context = canvas.getContext("2d");

const imageData = new ImageData(
    new Uint8ClampedArray(image.data),
    image.width,
    image.height,
);

context.putImageData(imageData, 0, 0);
```

## Artistic Recoloring

Mathematical geometry and artistic color inputs are independent.

For example, change the interior color while preserving
the mathematical shape inputs.

```javascript
const updatedColorInputs = {
    ...colorInputs,
    mand_color: [40, 60, 100],
};

const recoloredImage = api_get_image_from_inputs(
    shapeInputs,
    updatedColorInputs,
);
```

The engine can reuse a previously calculated fractional
iteration grid when the mathematical inputs remain unchanged.

Applications can therefore experiment with artistic color
mappings while preserving the original mathematical structure.

## Computational Architecture

```mermaid
flowchart TD
    A[JavaScript Application] --> B[MandArt WASM API]
    B --> C[Shape Inputs]
    B --> D[Color Inputs]
    C --> E{Matching Cached Grid?}
    E -->|Yes| F[Reuse Grid]
    E -->|No| G[Calculate Grid]
    G --> H[Cache Grid]
    H --> I[Color Mapping]
    F --> I
    D --> I
    I --> J[RGBA Image]
    J --> K[Browser Canvas]
```

The cache preserves the exact representation of mathematical
shape inputs, including floating-point coordinates and
rotation values.

Color inputs are excluded from the mathematical cache key.

The image generation interface maintains a bounded cache
of previously calculated mathematical grids.

## Public API

| Function | Purpose |
| --- | --- |
| `api_get_version()` | Return engine version information |
| `api_get_inputs_from_picdef_string(json)` | Extract shape and color inputs |
| `api_get_grid_from_shape_inputs(shape)` | Calculate a fractional iteration grid |
| `api_get_image_from_inputs(shape, color)` | Generate a color-mapped RGBA image |
| `api_clear_grid_cache()` | Remove cached mathematical grids |
| `api_load_or_compute_default_grid(...)` | Load or calculate a default grid |

The package includes generated TypeScript declarations.

See the source repository for implementation details
and additional API documentation.

### Clear the Geometry Cache

Applications can explicitly clear the mathematical grid cache.

```javascript
import {
    api_clear_grid_cache,
} from "@denisecase/mandart-wasm";

const removedCount = api_clear_grid_cache();

console.log(`Removed ${removedCount} cached grids.`);
```

Routine artistic recoloring does not require clearing
the mathematical cache.

## Numerical Verification

The MandArt Engine Rust workspace includes native regression
tests, WebAssembly integration tests, and deterministic
native reference image generation.

The distributed package includes native computational
reference results for downstream numerical verification.

These results allow applications to compare WebAssembly
image generation against reference results produced by
the native Rust computational engine.

Reference agreement is evaluated for specific fixtures and
does not establish equivalence for every possible input.

## Local-First Operation

The WebAssembly engine executes locally within the
application's WebAssembly runtime.

No remote computational service is required.

Applications control picture definition loading, image
rendering, file storage, and export.

When an application stores its required assets locally,
the computational engine can support offline operation.

## Interactive Demonstration

Try the independently hosted
[MandArt Engine Test Page](https://denisecase.github.io/mandart-engine-rust/).

See [MandArt Web](https://github.com/denisecase/mandart-web)
for an example of integrating the engine into an
interactive fractal art application.

## Documentation

- [Source repository](https://github.com/denisecase/mandart-engine-rust)
- [Architecture](https://github.com/denisecase/mandart-engine-rust/blob/main/ARCH.md)
- [Rotation conventions](https://github.com/denisecase/mandart-engine-rust/blob/main/ROTATION.md)
- [Changelog](https://github.com/denisecase/mandart-engine-rust/blob/main/CHANGELOG.md)

## Related Projects

- [MandArt Core](https://github.com/denisecase/mandart-engine-rust/tree/main/mandart-core)
  - Shared Rust computational library.
- [MandArt Web](https://github.com/denisecase/mandart-web)
  - Browser-based artistic exploration.
- [MandArt](https://github.com/denisecase/MandArt)
  - SwiftUI application for discovering and creating MandArt.
- [MandArt Discoveries](https://github.com/denisecase/MandArt-Discoveries)
  - Collection of discovered MandArt definitions and images.

## Authors and Attribution

MandArt WASM builds upon the original MandArt computational
software developed by Bruce H. Johnson between 1990 and 2024,
with implementation contributions from Denise M. Case.

The Rust and WebAssembly implementation continues the
development of the original MandArt computational system.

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
