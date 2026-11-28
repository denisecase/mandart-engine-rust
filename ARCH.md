# Layered Architecture for `.mandart` JSON Handling

## 1. Input/Output Layer (File Handling)

This layer manages reading and writing `.mandart` JSON files.

### Responsibilities

- Save the `PictureDefinition` to a `.mandart` file
- Load a `.mandart` file and convert it to `PictureDefinition`
- Ensure file validation (handle missing or corrupted data)

### Implementation

- Swift: saveMandArtImageInputs(), loadMandArtFile(from:)
- Rust: save_mandart_file(), load_mandart_file()
- JavaScript: saveMandArtFile(), loadMandArtFile()

## 2. Parsing Layer (JSON Conversion)

This layer encodes and decodes JSON to/from `PictureDefinition`.

### Responsibilities

- Convert objects to JSON
- Parse JSON into `PictureDefinition`
- Ensure proper data types (e.g., Double, Int, UUID, Array<Hue>)

### Implementation

- Swift: JSONEncoder/Decoder for Codable structs
- Rust: serde_json for Deserialize and Serialize
- JavaScript: JSON.parse() and JSON.stringify()

## 3. Data Layer (In-Memory Representation)

This layer holds the actual objects that are used in computations.

### Responsibilities

- Manage `PictureDefinition` and `Hue` instances
- Ensure correct data validation (e.g., Hue list is not empty)
- Provide computed properties (e.g., calculatedRightNumber)
- Trigger updates when needed (e.g., in SwiftUI via objectWillChange.send())

### Implementation

- Swift: @Model PictureDefinition with computed properties
- Rust: struct PictureDefinition with impl methods
- JavaScript: class PictureDefinition

## 4. Computation Layer (Processing Inputs)

This layer uses the structured data for grid calculations.

### Responsibilities

- Extract `ArtImageShapeInputs` from `PictureDefinition`
- Extract `ArtImageColorInputs` from `PictureDefinition`
- Ensure proper conversions (e.g., Double to f64, Float64Array in JS)
- Prepare data for Mandelbrot rendering

### Implementation

- Swift: extractShapeInputs()
- Rust: extract_shape_inputs()
- JavaScript: extractShapeInputs()

## 5. Rendering Layer (Generating Images)

This layer converts the computed grid into an image.

### Responsibilities

- Run `calcGrid()` using structured inputs
- Run `colorGrid()` to apply the hues
- Convert output to a usable format
  - Swift: CGImage, UIImage
  - Rust: Vec<Vec<String>> (#RRGGBB)
  - JavaScript: ImageData (Uint8ClampedArray)

## Summary of Layers & Function Responsibilities

| Layer            | Swift Functions          | Rust Functions            | JavaScript Functions    |
| ---------------- | ------------------------ | ------------------------- | ----------------------- |
| 1. File Handling | saveMandArtImageInputs() | save_mandart_file()       | saveMandArtFile()       |
|                  | loadMandArtFile(from:)   | load_mandart_file()       | loadMandArtFile()       |
| 2. JSON Parsing  | toJSON(), fromJSON()     | to_json(), from_json()    | toJSON(), fromJSON()    |
| 3. Data Handling | PictureDefinition Model  | struct PictureDefinition  | class PictureDefinition |
|                  | Hue Model                | struct Hue                | class Hue               |
| 4. Computation   | extractShapeInputs()     | extract_shape_inputs()    | extractShapeInputs()    |
| 5. Rendering     | calcGrid(), colorGrid()  | calc_grid(), color_grid() | calcGrid(), colorGrid() |

## Grid Representation Contract

All MandArt components MUST use consistent row-major grid representation.

### Dimensions and Indexing

- Width is the number of columns.
- Height is the number of rows.
- The outer collection contains height rows.
- Each row contains width elements.
- Access a grid element using `grid[y][x]`.
- Access an RGB component using `grid[y][x][channel]`.
- RGB channel order is red, green, blue.

### Flattening and Reconstruction

Flattened grids MUST preserve row-major ordering.

- Scalar index: `y * width + x`
- RGB component index: `(y * width + x) * 3 + channel`

For example, a grid with width 3 and height 2:

    [
        [1, 2, 3],
        [4, 5, 6]
    ]

Flattens to:

    [1, 2, 3, 4, 5, 6]

Unflattening MUST reconstruct the original grid without
transposition, rotation, or loss of values.

### Applicability

This contract applies to all representations of MandArt grids:

- Fractional iteration grids
- RGB color grids
- Hexadecimal color grids
- CSV grid serialization
- WebAssembly data exchange
- JavaScript grid processing
- PNG image generation
- Canvas rendering

### Verification

Regression tests MUST include non-square grids with distinct
values to detect dimension, ordering, and transposition errors.

Square grids alone are insufficient to verify dimensional correctness.

Relevant tests:

- `tests/test_flatten.rs`
- `tests/test_get_grid_from_shape_inputs.rs`
- `tests/test_get_colored_grid.rs`
- `tests/test_get_image_from_colored_grid.rs`
- `tests/test_io_csv.rs`
