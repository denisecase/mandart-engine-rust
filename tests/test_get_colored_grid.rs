//! test_get_colored_grid.rs
//!
//! WHAT: Verify color mapping and interpolation.
//! WHY: Protect the independent recoloring of existing iteration grids.
//! REQ: Preserve dimensions, palette behavior, and interior colors.

use mandart_core::get_colored_grid;
use mandart_core::get_inputs_from_picdef_string::{ArtImageColorInputs, ArtImageShapeInputs};

const TOLERANCE: f64 = 1e-10;

const RED: [f64; 3] = [255.0, 0.0, 0.0];
const BLUE: [f64; 3] = [0.0, 0.0, 255.0];
const GREEN: [f64; 3] = [0.0, 255.0, 0.0];
const PURPLE: [f64; 3] = [127.5, 0.0, 127.5];

// === Test Fixtures ===

fn make_shape_inputs() -> ArtImageShapeInputs {
    ArtImageShapeInputs {
        image_width: 3,
        image_height: 2,
        iterations_max: 30.0,
        scale: 1.0,
        x_center: 0.0,
        y_center: 0.0,
        theta: 0.0,
        d_f_iter_min: 0.0,
        r_sq_limit: 4.0,
        mand_power_real: 2,
    }
}

fn make_color_inputs() -> ArtImageColorInputs {
    ArtImageColorInputs {
        n_blocks: 2,
        n_colors: 2,
        spacing_color_far: 1.0,
        spacing_color_near: 1.0,
        y_y_input: 0.0,
        mand_color: GREEN,
        colors: vec![RED, BLUE],
        hues: vec![[1.0, 255.0, 0.0, 0.0], [2.0, 0.0, 0.0, 255.0]],
    }
}

// WHY: With iteration minimum 10 and maximum 30,
//      two linear color blocks each span 10 iterations.
//
//      10 = start of first block
//      15 = midpoint of first block
//      20 = start of second block
//      25 = midpoint of second block
//      30 = interior threshold
fn make_iteration_grid() -> Vec<Vec<f64>> {
    vec![vec![10.0, 15.0, 20.0], vec![25.0, 30.0, 30.0]]
}

fn assert_rgb(actual: &[f64], expected: [f64; 3]) {
    assert_eq!(actual.len(), 3);

    for (actual_value, expected_value) in actual.iter().zip(expected) {
        assert!(
            (*actual_value - expected_value).abs() < TOLERANCE,
            "Expected {expected:?}, got {actual:?}"
        );
    }
}

// === Grid Structure ===

#[test]
fn test_colored_grid_preserves_rectangular_dimensions() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_eq!(colored.len(), 2);

    for row in &colored {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_each_pixel_has_three_rgb_components() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    for pixel in colored.iter().flatten() {
        assert_eq!(pixel.len(), 3);
    }
}

#[test]
fn test_coloring_is_deterministic() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let first = get_colored_grid(&grid, &shape, &colors);
    let second = get_colored_grid(&grid, &shape, &colors);

    assert_eq!(first, second);
}

// === Palette Mapping ===

#[test]
fn test_first_color_block_starts_with_first_palette_color() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_rgb(&colored[0][0], RED);
}

#[test]
fn test_second_color_block_starts_with_second_palette_color() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_rgb(&colored[0][2], BLUE);
}

#[test]
fn test_linear_interpolation_between_palette_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    // WHY: Halfway between red and blue produces purple.
    assert_rgb(&colored[0][1], PURPLE);
}

#[test]
fn test_palette_wraps_from_last_color_to_first_color() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    // WHY: Halfway from the last palette color (blue)
    //      back to the first palette color (red).
    assert_rgb(&colored[1][0], PURPLE);
}

#[test]
fn test_rgb_components_remain_in_valid_range() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    for component in colored.iter().flatten().flatten() {
        assert!(component.is_finite());
        assert!((0.0..=255.0).contains(component));
    }
}

// === Interior Coloring ===

#[test]
fn test_interior_pixels_use_mandelbrot_color() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_rgb(&colored[1][1], GREEN);
    assert_rgb(&colored[1][2], GREEN);
}

#[test]
fn test_all_interior_grid() {
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let grid = vec![vec![30.0, 30.0, 30.0], vec![30.0, 30.0, 30.0]];

    let colored = get_colored_grid(&grid, &shape, &colors);

    for pixel in colored.iter().flatten() {
        assert_rgb(pixel, GREEN);
    }
}

#[test]
fn test_changing_interior_color_preserves_exterior_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    let first = get_colored_grid(&grid, &shape, &colors);

    colors.mand_color = [255.0, 255.0, 255.0];

    let second = get_colored_grid(&grid, &shape, &colors);

    assert_eq!(first[0], second[0]);
    assert_eq!(first[1][0], second[1][0]);

    assert_ne!(first[1][1], second[1][1]);
    assert_ne!(first[1][2], second[1][2]);

    assert_rgb(&second[1][1], [255.0, 255.0, 255.0]);
}

// === Recoloring ===

#[test]
fn test_palette_change_produces_different_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    let first = get_colored_grid(&grid, &shape, &colors);

    colors.colors = vec![BLUE, RED];
    colors.hues = vec![[1.0, 0.0, 0.0, 255.0], [2.0, 255.0, 0.0, 0.0]];

    let second = get_colored_grid(&grid, &shape, &colors);

    assert_ne!(first, second);

    assert_rgb(&second[0][0], BLUE);
    assert_rgb(&second[0][2], RED);
}

#[test]
fn test_recoloring_preserves_original_iteration_grid() {
    let grid = make_iteration_grid();
    let original = grid.clone();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    let _first = get_colored_grid(&grid, &shape, &colors);

    colors.mand_color = RED;

    let _second = get_colored_grid(&grid, &shape, &colors);

    assert_eq!(grid, original);
}

#[test]
fn test_single_color_palette() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    colors.n_colors = 1;
    colors.colors = vec![RED];
    colors.hues = vec![[1.0, 255.0, 0.0, 0.0]];

    let colored = get_colored_grid(&grid, &shape, &colors);

    for row in &colored[..1] {
        for pixel in row {
            assert_rgb(pixel, RED);
        }
    }

    assert_rgb(&colored[1][0], RED);
    assert_rgb(&colored[1][1], GREEN);
}

#[test]
fn test_color_spacing_plateau() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    colors.y_y_input = 0.5;

    let colored = get_colored_grid(&grid, &shape, &colors);

    // WHY: A plateau of 0.5 keeps the first half of
    //      each block at its starting palette color.
    assert_rgb(&colored[0][1], RED);
    assert_rgb(&colored[1][0], BLUE);
}

// === Boundary Conditions ===

#[test]
fn test_empty_iteration_grid_returns_black_pixel() {
    let shape = make_shape_inputs();
    let colors = make_color_inputs();

    let colored = get_colored_grid(&[], &shape, &colors);

    // OBS: Documented here as the existing fallback behavior.
    assert_eq!(colored, vec![vec![vec![0.0, 0.0, 0.0]]]);
}

#[test]
fn test_empty_palette_preserves_dimensions_and_fallback_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    colors.n_colors = 0;
    colors.colors.clear();
    colors.hues.clear();

    let colored = get_colored_grid(&grid, &shape, &colors);

    // REQ: Preserve the dimensions of the supplied iteration grid.
    assert_eq!(colored.len(), 2);

    for row in &colored {
        assert_eq!(row.len(), 3);
    }

    // OBS: Exterior points use black when no palette is available.
    assert_rgb(&colored[0][0], [0.0, 0.0, 0.0]);
    assert_rgb(&colored[0][1], [0.0, 0.0, 0.0]);
    assert_rgb(&colored[0][2], [0.0, 0.0, 0.0]);
    assert_rgb(&colored[1][0], [0.0, 0.0, 0.0]);

    // REQ: Interior points retain the Mandelbrot interior color.
    assert_rgb(&colored[1][1], GREEN);
    assert_rgb(&colored[1][2], GREEN);
}

#[test]
fn test_inconsistent_palette_count_uses_fallback_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    colors.n_colors = 3;

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_eq!(
        colored,
        vec![
            vec![
                vec![0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0],
            ],
            vec![vec![0.0, 0.0, 0.0], GREEN.to_vec(), GREEN.to_vec(),],
        ]
    );
}

#[test]
fn test_zero_declared_palette_count_uses_fallback_colors() {
    let grid = make_iteration_grid();
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    // WHY: A zero declared count must not reach palette wrapping,
    //      even when the supplied color vector is nonempty.
    colors.n_colors = 0;

    let colored = get_colored_grid(&grid, &shape, &colors);

    assert_rgb(&colored[0][0], [0.0, 0.0, 0.0]);
    assert_rgb(&colored[1][1], GREEN);
}

#[test]
fn test_empty_palette_preserves_all_interior_pixels() {
    let shape = make_shape_inputs();
    let mut colors = make_color_inputs();

    colors.n_colors = 0;
    colors.colors.clear();
    colors.hues.clear();

    let grid = vec![vec![30.0, 30.0, 30.0], vec![30.0, 30.0, 30.0]];

    let colored = get_colored_grid(&grid, &shape, &colors);

    for pixel in colored.iter().flatten() {
        assert_rgb(pixel, GREEN);
    }
}
