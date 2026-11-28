//! test_get_grid_from_shape_inputs.rs
//!
//! WHAT: Verify the mathematical iteration grid.
//! WHY: Protect the computational foundation of MandArt.
//! REQ: Preserve grid dimensions, numerical accuracy, and determinism.

use mandart_core::get_grid_from_shape_inputs;
use mandart_core::get_inputs_from_picdef_string::ArtImageShapeInputs;

const TOLERANCE: f64 = 1e-10;

// === Test Fixtures ===

fn make_shape_inputs() -> ArtImageShapeInputs {
    ArtImageShapeInputs {
        image_width: 5,
        image_height: 3,
        iterations_max: 100.0,
        scale: 100.0,
        x_center: 0.0,
        y_center: 0.0,
        theta: 0.0,
        d_f_iter_min: 0.1,
        r_sq_limit: 4.0,
        mand_power_real: 2,
    }
}

// WHY: A single pixel isolates a known complex-plane coordinate
//      from image dimensions, magnification, and rotation.
fn iteration_at(x: f64, y: f64, power: i32) -> f64 {
    let mut inputs = make_shape_inputs();

    inputs.image_width = 1;
    inputs.image_height = 1;
    inputs.x_center = x;
    inputs.y_center = y;
    inputs.mand_power_real = power;

    get_grid_from_shape_inputs(&inputs)[0][0]
}

fn assert_approximately_equal(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "Expected {expected}, got {actual}"
    );
}

// === Grid Structure ===

#[test]
fn test_rectangular_grid_dimensions() {
    let inputs = make_shape_inputs();
    let grid = get_grid_from_shape_inputs(&inputs);

    // REQ: Outer dimension represents rows (height).
    assert_eq!(grid.len(), inputs.image_height as usize);

    // REQ: Inner dimension represents columns (width).
    for row in &grid {
        assert_eq!(row.len(), inputs.image_width as usize);
    }
}

#[test]
fn test_single_pixel_grid() {
    let mut inputs = make_shape_inputs();
    inputs.image_width = 1;
    inputs.image_height = 1;

    let grid = get_grid_from_shape_inputs(&inputs);

    assert_eq!(grid.len(), 1);
    assert_eq!(grid[0].len(), 1);
}

#[test]
fn test_grid_calculation_is_deterministic() {
    let inputs = make_shape_inputs();

    let first = get_grid_from_shape_inputs(&inputs);
    let second = get_grid_from_shape_inputs(&inputs);

    assert_eq!(first, second);
}

#[test]
fn test_grid_contains_finite_values() {
    let mut inputs = make_shape_inputs();
    inputs.scale = 1.0;

    let grid = get_grid_from_shape_inputs(&inputs);

    assert!(grid.iter().flatten().all(|value| value.is_finite()));
}

// === Mathematical Correctness ===

#[test]
fn test_origin_is_inside_quadratic_mandelbrot_set() {
    // WHY: For c = 0, the orbit remains at zero.
    assert_eq!(iteration_at(0.0, 0.0, 2), 100.0);
}

#[test]
fn test_negative_one_is_inside_quadratic_mandelbrot_set() {
    // WHY: For c = -1, the orbit alternates between zero and -1.
    assert_eq!(iteration_at(-1.0, 0.0, 2), 100.0);
}

#[test]
fn test_negative_two_has_bounded_quadratic_orbit() {
    // WHY: For c = -2, the orbit reaches 2 and remains there.
    // OBS: The current engine uses a >= escape comparison.
    //      Use a larger escape radius to distinguish boundedness
    //      from merely reaching the default radius.
    let mut inputs = make_shape_inputs();
    inputs.image_width = 1;
    inputs.image_height = 1;
    inputs.x_center = -2.0;
    inputs.r_sq_limit = 9.0;

    let grid = get_grid_from_shape_inputs(&inputs);

    assert_eq!(grid[0][0], inputs.iterations_max);
}

#[test]
fn test_positive_one_is_outside_quadratic_mandelbrot_set() {
    // WHY: For c = 1, the orbit grows without bound.
    let value = iteration_at(1.0, 0.0, 2);

    assert!(value.is_finite());
    assert!(value < 100.0);
}

#[test]
fn test_known_escape_boundary_iteration() {
    // WHY: The current algorithm starts with z = c.
    //      For c = 1, the first calculated iterate is z = 2.
    //      Squared magnitude is exactly 4, so the fractional
    //      correction at the escape threshold is zero.
    assert_approximately_equal(iteration_at(1.0, 0.0, 2), 1.0);
}

#[test]
fn test_exterior_point_has_fractional_iteration_value() {
    // WHY: Fractional iterations support smooth color transitions.
    let value = iteration_at(1.5, 0.0, 2);

    assert!(value.is_finite());
    assert!(value < 100.0);
    assert!(value.fract().abs() > TOLERANCE);
}

#[test]
fn test_iteration_limit_for_interior_point() {
    let mut inputs = make_shape_inputs();
    inputs.iterations_max = 25.0;

    let grid = get_grid_from_shape_inputs(&inputs);

    assert!(
        grid.iter()
            .flatten()
            .all(|&value| value == inputs.iterations_max)
    );
}

// === Geometry ===

#[test]
fn test_magnification_changes_iteration_grid() {
    let mut inputs = make_shape_inputs();
    inputs.scale = 1.0;

    let first = get_grid_from_shape_inputs(&inputs);

    inputs.scale = 100.0;

    let second = get_grid_from_shape_inputs(&inputs);

    assert_ne!(first, second);
}

#[test]
fn test_center_position_changes_iteration_grid() {
    let mut inputs = make_shape_inputs();

    let first = get_grid_from_shape_inputs(&inputs);

    inputs.x_center = 2.0;

    let second = get_grid_from_shape_inputs(&inputs);

    assert_ne!(first, second);
}

#[test]
fn test_rotation_changes_iteration_grid() {
    let mut inputs = make_shape_inputs();
    inputs.x_center = 0.5;
    inputs.scale = 2.0;

    let first = get_grid_from_shape_inputs(&inputs);

    inputs.theta = 90.0;

    let second = get_grid_from_shape_inputs(&inputs);

    assert_ne!(first, second);
}

// === Mandelbrot Powers ===

#[test]
fn test_origin_is_bounded_for_multiple_powers() {
    for power in [2, 3, 4, 5] {
        assert_eq!(
            iteration_at(0.0, 0.0, power),
            100.0,
            "Unexpected result for power {power}"
        );
    }
}

#[test]
fn test_exterior_point_escapes_for_multiple_powers() {
    for power in [2, 3, 4, 5] {
        let value = iteration_at(1.0, 0.0, power);

        assert!(value.is_finite());
        assert!(value < 100.0);
    }
}

#[test]
fn test_mandelbrot_power_changes_iteration_grid() {
    let mut inputs = make_shape_inputs();
    inputs.scale = 1.0;

    let quadratic = get_grid_from_shape_inputs(&inputs);

    inputs.mand_power_real = 3;

    let cubic = get_grid_from_shape_inputs(&inputs);

    assert_ne!(quadratic, cubic);
}
