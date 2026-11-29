//! test_grid_cache.rs
//!
//! WHAT: Verify MandArt iteration grid caching.
//! WHY: Enable responsive recoloring without recalculating geometry.
//! REQ: Color-only changes must preserve the underlying geometry.
//! REQ: Distinct geometries must not share incorrect cached grids.
//! REQ: Cache storage must remain bounded.
//!
//! RUN: wasm-pack test --node mandart-wasm

#![cfg(target_arch = "wasm32")]

use mandart_wasm::{
    JsArtImageColorInputs, JsArtImageShapeInputs, api_clear_grid_cache, api_get_image_from_inputs,
};
use serde::Deserialize;
use wasm_bindgen_test::*;

#[derive(Debug, Deserialize, PartialEq)]
struct TestImageData {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

// === Test Fixtures ===

fn make_shape_inputs() -> JsArtImageShapeInputs {
    JsArtImageShapeInputs {
        image_width: 5,
        image_height: 3,
        iterations_max: 100.0,
        scale: 2.5,
        x_center: -0.5,
        y_center: 0.25,
        theta: 0.0,
        r_sq_limit: 4.0,
        mand_power_real: 2,
        d_f_iter_min: 0.1,
    }
}

fn make_color_inputs() -> JsArtImageColorInputs {
    JsArtImageColorInputs {
        n_blocks: 10,
        n_colors: 3,
        spacing_color_far: 1.0,
        spacing_color_near: 1.0,
        y_y_input: 0.25,
        mand_color: [10.0, 20.0, 30.0],
        colors: vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [0.0, 0.0, 255.0]],
        hues: vec![
            [1.0, 255.0, 0.0, 0.0],
            [2.0, 0.0, 255.0, 0.0],
            [3.0, 0.0, 0.0, 255.0],
        ],
    }
}

fn generate_image(shape: &JsArtImageShapeInputs, color: &JsArtImageColorInputs) -> TestImageData {
    let js_shape = serde_wasm_bindgen::to_value(shape).unwrap();
    let js_color = serde_wasm_bindgen::to_value(color).unwrap();

    let result = api_get_image_from_inputs(js_shape, js_color).unwrap();

    serde_wasm_bindgen::from_value(result).unwrap()
}

// WHY: Compare cached execution with a freshly calculated result
//      to detect accidental reuse of incorrect geometry.
fn generate_uncached_image(
    shape: &JsArtImageShapeInputs,
    color: &JsArtImageColorInputs,
) -> TestImageData {
    api_clear_grid_cache();

    generate_image(shape, color)
}

// === Cache Lifecycle ===

#[wasm_bindgen_test]
fn test_empty_cache_contains_no_entries() {
    api_clear_grid_cache();

    assert_eq!(api_clear_grid_cache(), 0);
}

#[wasm_bindgen_test]
fn test_image_generation_creates_cache_entry() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 1);
}

#[wasm_bindgen_test]
fn test_repeated_shape_uses_single_cache_entry() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let color = make_color_inputs();

    let first = generate_image(&shape, &color);
    let second = generate_image(&shape, &color);

    assert_eq!(first, second);
    assert_eq!(api_clear_grid_cache(), 1);
}

#[wasm_bindgen_test]
fn test_cache_can_be_cleared() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 1);
    assert_eq!(api_clear_grid_cache(), 0);
}

#[wasm_bindgen_test]
fn test_cache_repopulates_after_clearing() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let color = make_color_inputs();

    let first = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 1);

    let second = generate_image(&shape, &color);

    assert_eq!(first, second);
    assert_eq!(api_clear_grid_cache(), 1);
}

// === Recoloring ===

#[wasm_bindgen_test]
fn test_interior_color_change_preserves_single_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let mut color = make_color_inputs();

    // WHY: Isolate a known interior pixel so the color
    //      change must produce a different image.
    shape.image_width = 1;
    shape.image_height = 1;
    shape.x_center = 0.0;
    shape.y_center = 0.0;

    let first = generate_image(&shape, &color);

    color.mand_color = [200.0, 100.0, 50.0];

    let second = generate_image(&shape, &color);

    assert_eq!(first.data, vec![10, 20, 30, 255]);
    assert_eq!(second.data, vec![200, 100, 50, 255]);

    assert_ne!(first, second);
    assert_eq!(api_clear_grid_cache(), 1);
}

#[wasm_bindgen_test]
fn test_palette_change_preserves_single_cache_entry() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let mut color = make_color_inputs();

    generate_image(&shape, &color);

    color.colors = vec![
        [0.0, 255.0, 255.0],
        [255.0, 0.0, 255.0],
        [255.0, 255.0, 0.0],
    ];

    color.hues = vec![
        [1.0, 0.0, 255.0, 255.0],
        [2.0, 255.0, 0.0, 255.0],
        [3.0, 255.0, 255.0, 0.0],
    ];

    let recolored = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 1);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(recolored, fresh);
}

#[wasm_bindgen_test]
fn test_color_spacing_change_preserves_single_cache_entry() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let mut color = make_color_inputs();

    generate_image(&shape, &color);

    color.spacing_color_far = 2.0;
    color.spacing_color_near = 1.5;
    color.y_y_input = 0.5;

    let recolored = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 1);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(recolored, fresh);
}

#[wasm_bindgen_test]
fn test_repeated_recoloring_does_not_grow_cache() {
    api_clear_grid_cache();

    let shape = make_shape_inputs();
    let mut color = make_color_inputs();

    for red in 0..20 {
        color.mand_color = [f64::from(red), 100.0, 200.0];

        generate_image(&shape, &color);
    }

    assert_eq!(api_clear_grid_cache(), 1);
}

// === Geometry Changes ===

#[wasm_bindgen_test]
fn test_width_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    let first = generate_image(&shape, &color);

    shape.image_width = 7;

    let second = generate_image(&shape, &color);

    assert_eq!(first.width, 5);
    assert_eq!(second.width, 7);
    assert_eq!(api_clear_grid_cache(), 2);
}

#[wasm_bindgen_test]
fn test_height_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    let first = generate_image(&shape, &color);

    shape.image_height = 7;

    let second = generate_image(&shape, &color);

    assert_eq!(first.height, 3);
    assert_eq!(second.height, 7);
    assert_eq!(api_clear_grid_cache(), 2);
}

#[wasm_bindgen_test]
fn test_magnification_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.scale = 10.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_x_center_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.x_center = -1.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_y_center_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.y_center = -0.5;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_positive_rotation_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.theta = 45.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_negative_rotation_creates_distinct_cache_entry() {
    // WHY: Negative rotation angles must not collapse
    //      into the same cache key as zero rotation.
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    shape.theta = 0.0;

    generate_image(&shape, &color);

    shape.theta = -45.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_iteration_limit_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.iterations_max = 200.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_escape_radius_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.r_sq_limit = 9.0;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_power_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.mand_power_real = 3;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

#[wasm_bindgen_test]
fn test_minimum_iteration_threshold_change_creates_distinct_cache_entry() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    generate_image(&shape, &color);

    shape.d_f_iter_min = 0.2;

    let cached = generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);

    let fresh = generate_uncached_image(&shape, &color);

    assert_eq!(cached, fresh);
}

// === Cache Key Precision ===

#[wasm_bindgen_test]
fn test_small_center_change_preserves_distinct_geometry() {
    // WHY: Deep magnification makes small coordinate changes
    //      significant. Cache-key rounding must not erase them.
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    shape.scale = 1_000_000_000.0;
    shape.x_center = -0.5;

    generate_image(&shape, &color);

    shape.x_center += 0.000000001;

    generate_image(&shape, &color);

    assert_eq!(api_clear_grid_cache(), 2);
}

// === Cache Capacity ===

#[wasm_bindgen_test]
fn test_cache_storage_remains_bounded() {
    api_clear_grid_cache();

    let mut shape = make_shape_inputs();
    let color = make_color_inputs();

    // OBS: The existing implementation limits the cache
    //      to five distinct iteration grids.
    for index in 0..10 {
        shape.x_center = f64::from(index) / 10.0;

        generate_image(&shape, &color);
    }

    assert_eq!(api_clear_grid_cache(), 5);
}
