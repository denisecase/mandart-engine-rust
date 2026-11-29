//! test_wasm_api.rs
//!
//! WHAT: Verify the MandArt WebAssembly API.
//! WHY: Protect interoperability between Rust and JavaScript.
//! REQ: Follow the grid representation contract in ARCH.md.
//! REQ: Preserve shape inputs, color inputs, and pixel orientation.
//! REQ: Produce results equivalent to the core computational engine.
//!
//! RUN: wasm-pack test --node mandart-wasm

// WHY: JavaScript bindings require a WebAssembly runtime.
#![cfg(target_arch = "wasm32")]

use mandart_core::get_image_from_colored_grid::get_wasm_compatible_image;
use mandart_core::{
    get_color_inputs_from_picdef_string, get_colored_grid, get_grid_from_shape_inputs,
    get_image_from_colored_grid, get_shape_inputs_from_picdef_string,
};
use mandart_wasm::{
    JsArtImageColorInputs, JsArtImageShapeInputs, api_get_grid_from_shape_inputs,
    api_get_image_from_inputs, api_get_inputs_from_picdef_string, api_get_version,
};
use serde::Deserialize;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

const TOLERANCE: f64 = 1e-10;

// === Test Fixtures ===

// WHY: A small non-square image exposes orientation errors
//      without requiring expensive fractal calculations.
const PICDEF: &str = r#"
{
    "imageWidth": 5,
    "imageHeight": 3,
    "iterationsMax": 100,
    "scale": 2.5,
    "xCenter": -0.5,
    "yCenter": 0.25,
    "theta": 15.0,
    "dFIterMin": 0.1,
    "rSqLimit": 4.0,
    "mandPowerReal": 2,
    "nBlocks": 10,
    "spacingColorFar": 1.0,
    "spacingColorNear": 1.0,
    "yY": 0.25,
    "mandColor": {"r": 10, "g": 20, "b": 30},
    "hues": [
        {"num": 1, "r": 255, "g": 0, "b": 0},
        {"num": 2, "r": 0, "g": 255, "b": 0},
        {"num": 3, "r": 0, "g": 0, "b": 255}
    ]
}
"#;

#[derive(Debug, Deserialize, PartialEq)]
struct TestImageData {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

fn make_inputs() -> (JsArtImageShapeInputs, JsArtImageColorInputs) {
    let shape = get_shape_inputs_from_picdef_string(PICDEF).unwrap();
    let color = get_color_inputs_from_picdef_string(PICDEF).unwrap();

    (
        JsArtImageShapeInputs::from_rust(&shape),
        JsArtImageColorInputs::from_rust(&color),
    )
}

fn generate_wasm_image(
    shape: &JsArtImageShapeInputs,
    color: &JsArtImageColorInputs,
) -> TestImageData {
    let js_shape = serde_wasm_bindgen::to_value(shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(color).unwrap();

    let result = api_get_image_from_inputs(js_shape, js_color).unwrap();

    serde_wasm_bindgen::from_value(result).unwrap()
}

// === API Availability ===

#[wasm_bindgen_test]
fn test_wasm_version_is_available() {
    let version = api_get_version();

    assert!(version.starts_with("mandart-wasm v"));
    assert_eq!(
        version,
        format!("mandart-wasm v{}", env!("CARGO_PKG_VERSION"))
    );
}

// === Iteration Grid ===

#[wasm_bindgen_test]
fn test_wasm_grid_preserves_rectangular_dimensions() {
    let (shape, _) = make_inputs();

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let result = api_get_grid_from_shape_inputs(js_shape).unwrap();

    let grid: Vec<Vec<f64>> = serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(grid.len(), shape.image_height as usize);

    for row in &grid {
        assert_eq!(row.len(), shape.image_width as usize);
    }
}

#[wasm_bindgen_test]
fn test_wasm_grid_matches_core_calculation() {
    let (shape, _) = make_inputs();

    let expected = get_grid_from_shape_inputs(&shape.to_rust());

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let result = api_get_grid_from_shape_inputs(js_shape).unwrap();

    let actual: Vec<Vec<f64>> = serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(actual.len(), expected.len());

    for (actual_row, expected_row) in actual.iter().zip(&expected) {
        assert_eq!(actual_row.len(), expected_row.len());

        for (actual_value, expected_value) in actual_row.iter().zip(expected_row) {
            assert!(
                (actual_value - expected_value).abs() <= TOLERANCE,
                "Expected {expected_value}, got {actual_value}"
            );
        }
    }
}

#[wasm_bindgen_test]
fn test_wasm_grid_origin_is_inside_mandelbrot_set() {
    let (mut shape, _) = make_inputs();

    shape.image_width = 1;
    shape.image_height = 1;
    shape.x_center = 0.0;
    shape.y_center = 0.0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let result = api_get_grid_from_shape_inputs(js_shape).unwrap();

    let grid: Vec<Vec<f64>> = serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(grid, vec![vec![shape.iterations_max]]);
}

#[wasm_bindgen_test]
fn test_wasm_grid_known_exterior_point() {
    let (mut shape, _) = make_inputs();

    shape.image_width = 1;
    shape.image_height = 1;
    shape.x_center = 1.0;
    shape.y_center = 0.0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let result = api_get_grid_from_shape_inputs(js_shape).unwrap();

    let grid: Vec<Vec<f64>> = serde_wasm_bindgen::from_value(result).unwrap();

    // WHY: The first calculated iterate reaches z = 2,
    //      exactly at the squared escape radius of 4.
    assert!((grid[0][0] - 1.0).abs() <= TOLERANCE);
}

// === Image Generation ===

#[wasm_bindgen_test]
fn test_wasm_image_preserves_dimensions() {
    let (shape, color) = make_inputs();

    let image = generate_wasm_image(&shape, &color);

    assert_eq!(image.width, shape.image_width);
    assert_eq!(image.height, shape.image_height);
}

#[wasm_bindgen_test]
fn test_wasm_image_has_four_bytes_per_pixel() {
    let (shape, color) = make_inputs();

    let image = generate_wasm_image(&shape, &color);

    assert_eq!(image.data.len(), (image.width * image.height * 4) as usize);
}

#[wasm_bindgen_test]
fn test_wasm_image_matches_core_pipeline() {
    let (shape, color) = make_inputs();

    let rust_shape = shape.to_rust();
    let rust_color = color.to_rust();

    let grid = get_grid_from_shape_inputs(&rust_shape);
    let colored = get_colored_grid(&grid, &rust_shape, &rust_color);
    let image = get_image_from_colored_grid(&colored);

    let (width, height, data) = get_wasm_compatible_image(&image);

    let expected = TestImageData {
        width,
        height,
        data,
    };

    let actual = generate_wasm_image(&shape, &color);

    assert_eq!(actual, expected);
}

#[wasm_bindgen_test]
fn test_wasm_image_pixels_are_fully_opaque() {
    let (shape, color) = make_inputs();

    let image = generate_wasm_image(&shape, &color);

    let (pixels, remainder) = image.data.as_chunks::<4>();

    assert!(remainder.is_empty());
    assert!(pixels.iter().all(|pixel| pixel[3] == 255));
}

#[wasm_bindgen_test]
fn test_wasm_image_known_interior_color() {
    let (mut shape, color) = make_inputs();

    shape.image_width = 1;
    shape.image_height = 1;
    shape.x_center = 0.0;
    shape.y_center = 0.0;

    let image = generate_wasm_image(&shape, &color);

    assert_eq!(image.width, 1);
    assert_eq!(image.height, 1);

    // RGB interior color plus fully opaque alpha.
    assert_eq!(image.data, vec![10, 20, 30, 255]);
}

// === Picture Definition Parsing ===

#[wasm_bindgen_test]
fn test_wasm_shape_parsing_matches_core() {
    let expected = get_shape_inputs_from_picdef_string(PICDEF).unwrap();

    let result = api_get_inputs_from_picdef_string(PICDEF.to_string());

    let (actual, _): (JsArtImageShapeInputs, JsArtImageColorInputs) =
        serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(actual.image_width, expected.image_width);
    assert_eq!(actual.image_height, expected.image_height);
    assert_eq!(actual.iterations_max, expected.iterations_max);
    assert_eq!(actual.scale, expected.scale);
    assert_eq!(actual.x_center, expected.x_center);
    assert_eq!(actual.y_center, expected.y_center);
    assert_eq!(actual.theta, expected.theta);
    assert_eq!(actual.d_f_iter_min, expected.d_f_iter_min);
    assert_eq!(actual.r_sq_limit, expected.r_sq_limit);
    assert_eq!(actual.mand_power_real, expected.mand_power_real);
}

#[wasm_bindgen_test]
fn test_wasm_color_parsing_matches_core() {
    let expected = get_color_inputs_from_picdef_string(PICDEF).unwrap();

    let result = api_get_inputs_from_picdef_string(PICDEF.to_string());

    let (_, actual): (JsArtImageShapeInputs, JsArtImageColorInputs) =
        serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(actual.n_blocks, expected.n_blocks);
    assert_eq!(actual.n_colors, expected.n_colors);
    assert_eq!(actual.spacing_color_far, expected.spacing_color_far);
    assert_eq!(actual.spacing_color_near, expected.spacing_color_near);
    assert_eq!(actual.y_y_input, expected.y_y_input);
    assert_eq!(actual.mand_color, expected.mand_color);
    assert_eq!(actual.colors, expected.colors);
    assert_eq!(actual.hues, expected.hues);
}

#[wasm_bindgen_test]
fn test_wasm_parser_preserves_hue_number_ordering() {
    // WHY: Array position must not override explicit hue numbering.
    let json = r#"
    {
        "hues": [
            {"num": 3, "r": 0, "g": 0, "b": 255},
            {"num": 1, "r": 255, "g": 0, "b": 0},
            {"num": 2, "r": 0, "g": 255, "b": 0}
        ]
    }"#;

    let expected = get_color_inputs_from_picdef_string(json).unwrap();

    let result = api_get_inputs_from_picdef_string(json.to_string());

    let (_, actual): (JsArtImageShapeInputs, JsArtImageColorInputs) =
        serde_wasm_bindgen::from_value(result).unwrap();

    assert_eq!(actual.colors, expected.colors);
    assert_eq!(actual.hues, expected.hues);
}

// === Error Handling ===

#[wasm_bindgen_test]
fn test_wasm_image_rejects_empty_palette() {
    let (shape, mut color) = make_inputs();

    color.n_colors = 0;
    color.colors.clear();
    color.hues.clear();

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_inconsistent_palette_count() {
    let (shape, mut color) = make_inputs();

    color.n_colors += 1;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_supports_single_color_palette() {
    let (shape, mut color) = make_inputs();

    color.n_colors = 1;
    color.colors = vec![[100.0, 120.0, 140.0]];
    color.hues = vec![[1.0, 100.0, 120.0, 140.0]];

    let image = generate_wasm_image(&shape, &color);

    assert_eq!(image.width, shape.image_width);
    assert_eq!(image.height, shape.image_height);
    assert_eq!(
        image.data.len(),
        (shape.image_width * shape.image_height * 4) as usize
    );
}

#[wasm_bindgen_test]
fn test_wasm_grid_rejects_invalid_inputs() {
    let result = api_get_grid_from_shape_inputs(JsValue::NULL);

    assert!(result.is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_invalid_shape_inputs() {
    let (_, color) = make_inputs();

    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    let result = api_get_image_from_inputs(JsValue::NULL, js_color);

    assert!(result.is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_zero_width() {
    let (mut shape, color) = make_inputs();

    shape.image_width = 0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_zero_height() {
    let (mut shape, color) = make_inputs();

    shape.image_height = 0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_zero_scale() {
    let (mut shape, color) = make_inputs();

    shape.scale = 0.0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}

#[wasm_bindgen_test]
fn test_wasm_image_rejects_zero_iterations() {
    let (mut shape, color) = make_inputs();

    shape.iterations_max = 0.0;

    let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

    assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
}
