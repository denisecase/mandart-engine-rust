//! test_get_image_from_colored_grid.rs
//!
//! WHAT: Verify conversion of colored grids into images.
//! WHY: Protect image dimensions, pixel accuracy, and orientation.
//! REQ: Follow the grid representation contract in ARCH.md.
//! REQ: Use row-major indexing: grid[y][x].
//! REQ: Preserve RGBA byte ordering for WebAssembly.
//!
//! Includes:
//!   Square and rectangular image dimensions.
//!   Exact pixel colors and orientation.
//!   RGB component clamping.
//!   Fractional color conversion.
//!   Empty-grid fallback behavior.
//!   RGBA byte ordering for WebAssembly and Canvas.
//!
use mandart_core::get_image_from_colored_grid;
use mandart_core::get_image_from_colored_grid::get_wasm_compatible_image;

// === Test Fixtures ===

// WHY: Distinct colors in a non-square grid expose
//      dimension, ordering, and transposition errors.
fn make_rectangular_grid() -> Vec<Vec<Vec<f64>>> {
    vec![
        vec![
            vec![255.0, 0.0, 0.0],
            vec![0.0, 255.0, 0.0],
            vec![0.0, 0.0, 255.0],
        ],
        vec![
            vec![255.0, 255.0, 0.0],
            vec![255.0, 0.0, 255.0],
            vec![0.0, 255.0, 255.0],
        ],
    ]
}

// === Image Dimensions ===

#[test]
fn test_colored_grid_to_image() {
    // Create a test grid in the 3D RGB format.
    let mut test_grid = vec![vec![vec![0.0, 0.0, 0.0]; 2]; 2];

    // Add some colors.
    test_grid[0][0] = vec![255.0, 0.0, 0.0]; // Red
    test_grid[0][1] = vec![0.0, 255.0, 0.0]; // Green
    test_grid[1][0] = vec![0.0, 0.0, 255.0]; // Blue
    test_grid[1][1] = vec![255.0, 255.0, 255.0]; // White

    let image = get_image_from_colored_grid(&test_grid);

    assert_eq!(image.width(), 2);
    assert_eq!(image.height(), 2);

    assert_eq!(image.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(1, 0).0, [0, 255, 0]);
    assert_eq!(image.get_pixel(0, 1).0, [0, 0, 255]);
    assert_eq!(image.get_pixel(1, 1).0, [255, 255, 255]);
}

#[test]
fn test_rectangular_image_dimensions() {
    let grid = make_rectangular_grid();

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.width(), 3);
    assert_eq!(image.height(), 2);
}

#[test]
fn test_single_pixel_image() {
    let grid = vec![vec![vec![255.0, 128.0, 64.0]]];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.width(), 1);
    assert_eq!(image.height(), 1);
    assert_eq!(image.get_pixel(0, 0).0, [255, 128, 64]);
}

#[test]
fn test_single_row_image() {
    let grid = vec![vec![
        vec![255.0, 0.0, 0.0],
        vec![0.0, 255.0, 0.0],
        vec![0.0, 0.0, 255.0],
    ]];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.width(), 3);
    assert_eq!(image.height(), 1);

    assert_eq!(image.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(1, 0).0, [0, 255, 0]);
    assert_eq!(image.get_pixel(2, 0).0, [0, 0, 255]);
}

#[test]
fn test_single_column_image() {
    let grid = vec![
        vec![vec![255.0, 0.0, 0.0]],
        vec![vec![0.0, 255.0, 0.0]],
        vec![vec![0.0, 0.0, 255.0]],
    ];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.width(), 1);
    assert_eq!(image.height(), 3);

    assert_eq!(image.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(0, 1).0, [0, 255, 0]);
    assert_eq!(image.get_pixel(0, 2).0, [0, 0, 255]);
}

// === Pixel Accuracy and Orientation ===

#[test]
fn test_rectangular_image_preserves_pixel_orientation() {
    let grid = make_rectangular_grid();

    let image = get_image_from_colored_grid(&grid);

    // First row.
    assert_eq!(image.get_pixel(0, 0).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(1, 0).0, [0, 255, 0]);
    assert_eq!(image.get_pixel(2, 0).0, [0, 0, 255]);

    // Second row.
    assert_eq!(image.get_pixel(0, 1).0, [255, 255, 0]);
    assert_eq!(image.get_pixel(1, 1).0, [255, 0, 255]);
    assert_eq!(image.get_pixel(2, 1).0, [0, 255, 255]);
}

#[test]
fn test_rgb_byte_order() {
    let grid = make_rectangular_grid();

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(
        image.into_raw(),
        vec![
            255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 0, 255, 255,
        ]
    );
}

#[test]
fn test_image_generation_is_deterministic() {
    let grid = make_rectangular_grid();

    let first = get_image_from_colored_grid(&grid);
    let second = get_image_from_colored_grid(&grid);

    assert_eq!(first, second);
}

// === RGB Component Conversion ===

#[test]
fn test_negative_rgb_components_are_clamped() {
    let grid = vec![vec![vec![-10.0, -100.0, -1.0]]];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0]);
}

#[test]
fn test_excessive_rgb_components_are_clamped() {
    let grid = vec![vec![vec![256.0, 300.0, 1000.0]]];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.get_pixel(0, 0).0, [255, 255, 255]);
}

#[test]
fn test_fractional_rgb_components_are_truncated() {
    // OBS: The current conversion truncates rather than rounds.
    let grid = vec![vec![vec![127.9, 63.5, 191.25]]];

    let image = get_image_from_colored_grid(&grid);

    assert_eq!(image.get_pixel(0, 0).0, [127, 63, 191]);
}

// === Boundary Conditions ===

#[test]
fn test_empty_grid_returns_black_pixel() {
    // OBS: Preserve the existing empty-grid fallback behavior.
    let image = get_image_from_colored_grid(&[]);

    assert_eq!(image.width(), 1);
    assert_eq!(image.height(), 1);
    assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0]);
}

// === WebAssembly-Compatible Image Representation ===

#[test]
fn test_wasm_image_preserves_dimensions() {
    let grid = make_rectangular_grid();
    let image = get_image_from_colored_grid(&grid);

    let (width, height, _) = get_wasm_compatible_image(&image);

    assert_eq!(width, 3);
    assert_eq!(height, 2);
}

#[test]
fn test_wasm_image_has_four_bytes_per_pixel() {
    let grid = make_rectangular_grid();
    let image = get_image_from_colored_grid(&grid);

    let (width, height, rgba) = get_wasm_compatible_image(&image);

    assert_eq!(rgba.len(), (width * height * 4) as usize);
}

#[test]
fn test_wasm_image_preserves_row_major_rgba_order() {
    let grid = make_rectangular_grid();
    let image = get_image_from_colored_grid(&grid);

    let (_, _, rgba) = get_wasm_compatible_image(&image);

    assert_eq!(
        rgba,
        vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255, 255, 0, 255, 255, 0,
            255, 255, 255,
        ]
    );
}

#[test]
fn test_wasm_image_pixels_are_fully_opaque() {
    let grid = make_rectangular_grid();
    let image = get_image_from_colored_grid(&grid);

    let (_, _, rgba) = get_wasm_compatible_image(&image);

    // REQ: Each pixel contains exactly four RGBA components.
    let (pixels, remainder) = rgba.as_chunks::<4>();
    assert!(remainder.is_empty());

    // REQ: All pixels are fully opaque.
    assert!(pixels.iter().all(|pixel| pixel[3] == 255));
}
