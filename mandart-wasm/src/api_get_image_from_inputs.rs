//! `api_get_image_from_inputs.rs` - WASM binding for direct image generation from inputs.

use log::info;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

use crate::api_types::{JsArtImageColorInputs, JsArtImageShapeInputs};
use mandart_core::get_colored_grid::get_colored_grid;
use mandart_core::get_grid_from_shape_inputs::get_grid_from_shape_inputs;
use mandart_core::get_image_from_colored_grid::get_image_from_colored_grid;

/// Structure for image data to return to JavaScript
#[derive(Serialize, Deserialize)]
pub struct JsImageData {
    pub data: Vec<u8>, // RGBA pixel data
    pub width: u32,
    pub height: u32,
}

// WHAT: Cache key preserving the exact representation of shape inputs.
//
// WHY: Deep magnification makes small coordinate changes significant.
// WHY: Negative coordinates and rotation angles must retain their signs.
// WHY: Hash collisions must not cause distinct shapes to share a grid.
//
// REQ: Preserve floating-point precision without rounding.
// REQ: Include all shape input fields.
// REQ: Exclude color inputs so recoloring can reuse existing grids.
//
// OBS: f64::to_bits() preserves the exact IEEE 754 binary representation.
// OBS: HashMap checks key equality in addition to hash values.
#[derive(PartialEq, Eq, Hash, Clone)]
struct SimpleGridCacheKey {
    image_width: u32,
    image_height: u32,
    iterations_max: u64,
    scale: u64,
    x_center: u64,
    y_center: u64,
    theta: u64,
    r_sq_limit: u64,
    mand_power_real: i32,
    d_f_iter_min: u64,
}

impl From<&JsArtImageShapeInputs> for SimpleGridCacheKey {
    fn from(inputs: &JsArtImageShapeInputs) -> Self {
        Self {
            image_width: inputs.image_width,
            image_height: inputs.image_height,
            iterations_max: inputs.iterations_max.to_bits(),
            scale: inputs.scale.to_bits(),
            x_center: inputs.x_center.to_bits(),
            y_center: inputs.y_center.to_bits(),
            theta: inputs.theta.to_bits(),
            r_sq_limit: inputs.r_sq_limit.to_bits(),
            mand_power_real: inputs.mand_power_real,
            d_f_iter_min: inputs.d_f_iter_min.to_bits(),
        }
    }
}

// Cache size control
const MAX_CACHE_SIZE: usize = 5; // Maximum number of grids to cache
// Limit for image dimensions to prevent excessive memory allocation
const MAX_IMAGE_DIMENSION: u32 = 10_000;
const MAX_TOTAL_PIXELS: u32 = 100_000_000;

// WHAT: Test-only count of actual geometry computations.
//
// WHY: Cache entry counts alone cannot prove that existing
//      grids were reused rather than recalculated.
//
// REQ: Count actual invocations of the mathematical grid
//      calculation within the cached image generation path.
// REQ: Exclude diagnostics from production WASM builds.
#[cfg(all(test, target_arch = "wasm32"))]
thread_local! {
    static GEOMETRY_COMPUTATION_COUNT: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

// Thread-local storage for grid cache
thread_local! {
    static GRID_CACHE: std::cell::RefCell<HashMap<SimpleGridCacheKey, Vec<Vec<f64>>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// **WASM API: Generate an image directly from shape and color inputs**
///
/// This function optimizes performance by caching uncolored grids and
/// reusing them when possible.
///
/// # Arguments
/// * `js_shape_inputs` - Shape inputs in JavaScript format
/// * `js_color_inputs` - Color inputs in JavaScript format
///
/// # Returns
/// * An image data structure as a JsValue
#[wasm_bindgen]
pub fn api_get_image_from_inputs(
    js_shape_inputs: JsValue,
    js_color_inputs: JsValue,
) -> Result<JsValue, JsValue> {
    info!("🖼️ WASM: Generating image directly from inputs");

    // Parse the JS inputs with more robust error handling
    let shape_inputs: JsArtImageShapeInputs = match serde_wasm_bindgen::from_value(js_shape_inputs)
    {
        Ok(inputs) => inputs,
        Err(err) => {
            let error_message = format!(
                "Shape input parsing failed: {}. Ensure correct JSON structure and type compatibility.",
                err
            );
            return Err(JsValue::from_str(&error_message));
        }
    };

    let color_inputs: JsArtImageColorInputs = match serde_wasm_bindgen::from_value(js_color_inputs)
    {
        Ok(inputs) => inputs,
        Err(err) => {
            let error_message = format!(
                "Color input parsing failed: {}. Verify input JSON format.",
                err
            );
            return Err(JsValue::from_str(&error_message));
        }
    };

    // Comprehensive input validation
    if shape_inputs.image_width == 0 || shape_inputs.image_height == 0 {
        return Err(JsValue::from_str(
            "Invalid image dimensions: width and height must be positive",
        ));
    }

    if shape_inputs.image_width > MAX_IMAGE_DIMENSION
        || shape_inputs.image_height > MAX_IMAGE_DIMENSION
    {
        let error_message = format!(
            "Image dimensions too large. Max allowed: {}x{}",
            MAX_IMAGE_DIMENSION, MAX_IMAGE_DIMENSION
        );
        return Err(JsValue::from_str(&error_message));
    }

    let total_pixels = shape_inputs
        .image_width
        .saturating_mul(shape_inputs.image_height);
    if total_pixels > MAX_TOTAL_PIXELS {
        let error_message = format!(
            "Total pixels exceed limit. Current: {}, Max: {}",
            total_pixels, MAX_TOTAL_PIXELS
        );
        return Err(JsValue::from_str(&error_message));
    }

    if shape_inputs.iterations_max <= 0.0 {
        return Err(JsValue::from_str("Iterations must be a positive number"));
    }

    if shape_inputs.scale <= 0.0 {
        return Err(JsValue::from_str("Scale must be a positive number"));
    }

    // REQ: Image generation requires a nonempty exterior palette.
    // REQ: The declared color count must match the supplied colors.
    // WHY: Reject invalid artistic inputs before computing geometry.
    if color_inputs.n_colors == 0 || color_inputs.n_colors != color_inputs.colors.len() {
        return Err(JsValue::from_str(
            "Invalid color palette: a nonempty, consistent palette is required",
        ));
    }

    // Add detailed logging
    info!(
        "Processing image: {}x{}, max_iter: {:.2}, scale: {:.4}",
        shape_inputs.image_width,
        shape_inputs.image_height,
        shape_inputs.iterations_max,
        shape_inputs.scale
    );

    // Convert to Rust types
    let rust_shape_inputs = shape_inputs.to_rust();
    let rust_color_inputs = color_inputs.to_rust();

    // Create a cache key from the shape inputs
    let cache_key = SimpleGridCacheKey::from(&shape_inputs);

    // Try to get a cached grid or calculate a new one
    let iter_grid = GRID_CACHE.with(|cache| {
        let mut cache_ref = cache.borrow_mut();

        if let Some(cached_grid) = cache_ref.get(&cache_key) {
            info!("Using cached grid for shape inputs");
            cached_grid.clone()
        } else {
            info!("Calculating new grid for shape inputs");
            // Calculate the grid using the core function
            #[cfg(all(test, target_arch = "wasm32"))]
            GEOMETRY_COMPUTATION_COUNT.with(|count| {
                count.set(count.get() + 1);
            });

            let new_grid = get_grid_from_shape_inputs(&rust_shape_inputs);

            // Manage cache size
            if cache_ref.len() >= MAX_CACHE_SIZE {
                // Remove the first entry (arbitrary choice)
                if let Some(key_to_remove) = cache_ref.keys().next().cloned() {
                    cache_ref.remove(&key_to_remove);
                }
            }

            // Store the new grid in the cache
            cache_ref.insert(cache_key, new_grid.clone());

            new_grid
        }
    });

    // Color the grid using the core function
    let colored_grid = get_colored_grid(&iter_grid, &rust_shape_inputs, &rust_color_inputs);

    // Generate the image using the core functions
    let img = get_image_from_colored_grid(&colored_grid);

    // Convert image to WASM-compatible format
    let width = img.width();
    let height = img.height();
    let mut data = Vec::with_capacity((width * height * 4) as usize);

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y);
            data.push(pixel[0]); // R
            data.push(pixel[1]); // G
            data.push(pixel[2]); // B
            data.push(255); // A (fully opaque)
        }
    }

    // Create a JS-compatible structure
    let js_image_data = JsImageData {
        width,
        height,
        data,
    };

    // Return as JS value
    match serde_wasm_bindgen::to_value(&js_image_data) {
        Ok(js_image) => Ok(js_image),
        Err(err) => Err(JsValue::from_str(&format!(
            "Failed to convert image to JS: {}",
            err
        ))),
    }
}

/// **WASM API: Clear the grid cache**
///
/// This function allows clients to explicitly clear the grid cache,
/// which might be useful for low-memory situations.
///
/// # Returns
/// * The number of cache entries that were cleared
#[wasm_bindgen]
pub fn api_clear_grid_cache() -> u32 {
    let size = GRID_CACHE.with(|cache| {
        let mut cache_ref = cache.borrow_mut();
        let size = cache_ref.len();
        cache_ref.clear();
        size
    });

    info!("Grid cache cleared, removed {} entries", size);
    size as u32
}

// === Geometry Computation Verification ===
//
// WHAT: Verify actual mathematical computation counts.
//
// WHY: Cache entry counts alone cannot establish that
//      mathematical geometry was reused.
//
// REQ: Artistic changes must reuse cached geometry.
// REQ: Mathematical changes must calculate distinct geometry.
// REQ: Clearing the cache must require fresh computation.
// REQ: Invalid palettes must not initiate geometry computation.
//
// OBS: These tests execute only in the WebAssembly test runtime.
// OBS: Production builds contain no computation counter.

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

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

    fn reset_verification_state() {
        api_clear_grid_cache();

        GEOMETRY_COMPUTATION_COUNT.with(|count| {
            count.set(0);
        });
    }

    fn computation_count() -> usize {
        GEOMETRY_COMPUTATION_COUNT.with(|count| count.get())
    }

    fn generate_image(shape: &JsArtImageShapeInputs, color: &JsArtImageColorInputs) -> JsImageData {
        let js_shape = serde_wasm_bindgen::to_value(shape).unwrap();
        let js_color = serde_wasm_bindgen::to_value(color).unwrap();

        let result = api_get_image_from_inputs(js_shape, js_color).unwrap();

        serde_wasm_bindgen::from_value(result).unwrap()
    }

    // === Initial Computation ===

    #[wasm_bindgen_test]
    fn test_empty_cache_has_zero_geometry_computations() {
        reset_verification_state();

        assert_eq!(computation_count(), 0);
    }

    #[wasm_bindgen_test]
    fn test_initial_image_requires_one_geometry_computation() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let color = make_color_inputs();

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_identical_inputs_reuse_existing_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let color = make_color_inputs();

        let first = generate_image(&shape, &color);
        let second = generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
        assert_eq!(first.width, second.width);
        assert_eq!(first.height, second.height);
        assert_eq!(first.data, second.data);
    }

    // === Artistic Changes ===

    #[wasm_bindgen_test]
    fn test_interior_color_change_does_not_recompute_geometry() {
        reset_verification_state();

        let mut shape = make_shape_inputs();
        let mut color = make_color_inputs();

        // WHY: Use a known interior point to verify that
        //      recoloring actually changes the rendered pixel.
        shape.image_width = 1;
        shape.image_height = 1;
        shape.x_center = 0.0;
        shape.y_center = 0.0;

        let first = generate_image(&shape, &color);

        color.mand_color = [200.0, 100.0, 50.0];

        let second = generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
        assert_eq!(first.data, vec![10, 20, 30, 255]);
        assert_eq!(second.data, vec![200, 100, 50, 255]);
    }

    #[wasm_bindgen_test]
    fn test_palette_change_does_not_recompute_geometry() {
        reset_verification_state();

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

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_palette_size_change_does_not_recompute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        generate_image(&shape, &color);

        color.n_colors = 1;
        color.colors = vec![[100.0, 120.0, 140.0]];
        color.hues = vec![[1.0, 100.0, 120.0, 140.0]];

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_block_count_change_does_not_recompute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        generate_image(&shape, &color);

        color.n_blocks = 20;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_far_spacing_change_does_not_recompute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        generate_image(&shape, &color);

        color.spacing_color_far = 2.0;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_near_spacing_change_does_not_recompute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        generate_image(&shape, &color);

        color.spacing_color_near = 1.5;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_color_plateau_change_does_not_recompute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        generate_image(&shape, &color);

        color.y_y_input = 0.5;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
    }

    #[wasm_bindgen_test]
    fn test_repeated_recoloring_requires_one_geometry_computation() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        for red in 0..20 {
            color.mand_color = [f64::from(red), 100.0, 200.0];

            generate_image(&shape, &color);
        }

        assert_eq!(computation_count(), 1);
    }

    // === Mathematical Changes ===

    // WHY: Isolate each mathematical parameter change so that
    //      no other change can mask a missing cache-key field.
    fn assert_shape_change_recomputes_geometry(change: impl FnOnce(&mut JsArtImageShapeInputs)) {
        reset_verification_state();

        let mut shape = make_shape_inputs();
        let color = make_color_inputs();

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);

        change(&mut shape);

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);

        // REQ: Repeating the changed shape must reuse its grid.
        generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);
    }

    #[wasm_bindgen_test]
    fn test_width_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.image_width = 7;
        });
    }

    #[wasm_bindgen_test]
    fn test_height_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.image_height = 7;
        });
    }

    #[wasm_bindgen_test]
    fn test_iteration_limit_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.iterations_max = 200.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_scale_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.scale = 10.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_x_center_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.x_center = -1.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_y_center_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.y_center = -0.5;
        });
    }

    #[wasm_bindgen_test]
    fn test_rotation_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.theta = 45.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_negative_rotation_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.theta = -45.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_escape_radius_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.r_sq_limit = 9.0;
        });
    }

    #[wasm_bindgen_test]
    fn test_power_change_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.mand_power_real = 3;
        });
    }

    #[wasm_bindgen_test]
    fn test_minimum_iteration_threshold_recomputes_geometry() {
        assert_shape_change_recomputes_geometry(|shape| {
            shape.d_f_iter_min = 0.2;
        });
    }

    // === Cache Precision ===

    #[wasm_bindgen_test]
    fn test_small_coordinate_change_recomputes_geometry() {
        reset_verification_state();

        let mut shape = make_shape_inputs();
        let color = make_color_inputs();

        shape.scale = 1_000_000_000.0;

        generate_image(&shape, &color);

        shape.x_center += 0.000000001;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);
    }

    // === Cache Lifecycle ===

    #[wasm_bindgen_test]
    fn test_returning_to_cached_shape_reuses_geometry() {
        reset_verification_state();

        let mut shape = make_shape_inputs();
        let color = make_color_inputs();

        let original_scale = shape.scale;

        let first = generate_image(&shape, &color);

        shape.scale = 10.0;

        generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);

        shape.scale = original_scale;

        let restored = generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);
        assert_eq!(first.data, restored.data);
    }

    #[wasm_bindgen_test]
    fn test_clearing_cache_requires_fresh_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let color = make_color_inputs();

        let first = generate_image(&shape, &color);

        assert_eq!(computation_count(), 1);
        assert_eq!(api_clear_grid_cache(), 1);

        let second = generate_image(&shape, &color);

        assert_eq!(computation_count(), 2);
        assert_eq!(first.data, second.data);
    }

    // === Invalid Inputs ===

    #[wasm_bindgen_test]
    fn test_empty_palette_does_not_compute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        color.n_colors = 0;
        color.colors.clear();
        color.hues.clear();

        let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
        let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

        assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
        assert_eq!(computation_count(), 0);
        assert_eq!(api_clear_grid_cache(), 0);
    }

    #[wasm_bindgen_test]
    fn test_inconsistent_palette_does_not_compute_geometry() {
        reset_verification_state();

        let shape = make_shape_inputs();
        let mut color = make_color_inputs();

        color.n_colors += 1;

        let js_shape = serde_wasm_bindgen::to_value(&shape).unwrap();
        let js_color = serde_wasm_bindgen::to_value(&color).unwrap();

        assert!(api_get_image_from_inputs(js_shape, js_color).is_err());
        assert_eq!(computation_count(), 0);
        assert_eq!(api_clear_grid_cache(), 0);
    }

    // === Complete Computation Sequence ===

    #[wasm_bindgen_test]
    fn test_mathematical_and_artistic_computation_sequence() {
        reset_verification_state();

        let mut shape = make_shape_inputs();
        let mut color = make_color_inputs();

        // Initial artwork.
        generate_image(&shape, &color);
        assert_eq!(computation_count(), 1);

        // Change exterior palette.
        color.colors.reverse();
        color.hues = vec![
            [1.0, 0.0, 0.0, 255.0],
            [2.0, 0.0, 255.0, 0.0],
            [3.0, 255.0, 0.0, 0.0],
        ];

        generate_image(&shape, &color);
        assert_eq!(computation_count(), 1);

        // Change interior color.
        color.mand_color = [200.0, 100.0, 50.0];

        generate_image(&shape, &color);
        assert_eq!(computation_count(), 1);

        // Change color spacing.
        color.spacing_color_far = 2.0;
        color.spacing_color_near = 1.5;

        generate_image(&shape, &color);
        assert_eq!(computation_count(), 1);

        // Change mathematical scale.
        shape.scale = 10.0;

        generate_image(&shape, &color);
        assert_eq!(computation_count(), 2);

        // Change mathematical rotation.
        shape.theta = -45.0;

        generate_image(&shape, &color);
        assert_eq!(computation_count(), 3);

        // Render identical inputs again.
        generate_image(&shape, &color);
        assert_eq!(computation_count(), 3);
    }
}
