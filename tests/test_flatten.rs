//! test_flatten.rs
//!
//! WHAT: Verify flattening and reconstruction of multidimensional grids.
//! WHY: Protect data interoperability between Rust and JavaScript.
//! REQ: Preserve values, dimensions, RGB ordering, and orientation.
//! REQ: Use row-major ordering (grid[y][x]) consistently.

use mandart_core::{
    flatten_colored_grid, flatten_grid, flatten_image_definition, unflatten_colored_grid,
    unflatten_grid, unflatten_image_definition,
};

// === Test Fixtures ===

// WHY: Non-square grids with distinct values reveal
//      transposition and orientation errors.
fn make_iteration_grid() -> Vec<Vec<f64>> {
    vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]
}

fn make_colored_grid() -> Vec<Vec<String>> {
    vec![
        vec![
            "#FF0000".to_string(),
            "#00FF00".to_string(),
            "#0000FF".to_string(),
        ],
        vec![
            "#FFFF00".to_string(),
            "#FF00FF".to_string(),
            "#00FFFF".to_string(),
        ],
    ]
}

fn make_image_definition() -> Vec<Vec<[f64; 3]>> {
    vec![
        vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [0.0, 0.0, 255.0]],
        vec![
            [255.0, 255.0, 0.0],
            [255.0, 0.0, 255.0],
            [0.0, 255.0, 255.0],
        ],
    ]
}

// === Iteration Grid Flattening ===

#[test]
fn test_flatten_iteration_grid_preserves_row_major_order() {
    let grid = make_iteration_grid();

    let flat = flatten_grid(grid);

    assert_eq!(flat, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn test_flatten_iteration_grid_preserves_fractional_values() {
    let grid = vec![vec![1.25, 2.5], vec![3.75, 4.125]];

    let flat = flatten_grid(grid);

    assert_eq!(flat, vec![1.25, 2.5, 3.75, 4.125]);
}

#[test]
fn test_flatten_empty_iteration_grid() {
    assert!(flatten_grid(Vec::new()).is_empty());
}

#[test]
fn test_flatten_single_iteration_value() {
    assert_eq!(flatten_grid(vec![vec![42.5]]), vec![42.5]);
}

// === Iteration Grid Reconstruction ===

#[test]
fn test_unflatten_iteration_grid_preserves_dimensions() {
    let flat = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];

    let grid = unflatten_grid(flat, 3, 2);

    assert_eq!(grid.len(), 2);

    for row in &grid {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_unflatten_iteration_grid_preserves_row_major_order() {
    let flat = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];

    let grid = unflatten_grid(flat, 3, 2);

    assert_eq!(grid, make_iteration_grid());
}

#[test]
fn test_iteration_grid_round_trip() {
    let original = make_iteration_grid();

    let flat = flatten_grid(original.clone());
    let restored = unflatten_grid(flat, 3, 2);

    assert_eq!(restored, original);
}

#[test]
fn test_square_iteration_grid_round_trip() {
    // WHY: Even a square grid can contain orientation errors
    //      that cannot be detected by dimension checks alone.
    let original = vec![vec![1.0, 2.0], vec![3.0, 4.0]];

    let flat = flatten_grid(original.clone());
    let restored = unflatten_grid(flat, 2, 2);

    assert_eq!(restored, original);
}

#[test]
fn test_unflatten_empty_iteration_grid() {
    assert!(unflatten_grid(Vec::new(), 3, 2).is_empty());
}

#[test]
fn test_unflatten_iteration_grid_with_zero_dimensions() {
    assert!(unflatten_grid(vec![1.0], 0, 1).is_empty());
    assert!(unflatten_grid(vec![1.0], 1, 0).is_empty());
}

// === Hexadecimal Color Grid Flattening ===

#[test]
fn test_flatten_colored_grid_preserves_color_order() {
    let grid = make_colored_grid();

    let flat = flatten_colored_grid(grid);

    assert_eq!(
        flat,
        vec![
            "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF",
        ]
    );
}

#[test]
fn test_flatten_empty_colored_grid() {
    assert!(flatten_colored_grid(Vec::new()).is_empty());
}

// === Hexadecimal Color Grid Reconstruction ===

#[test]
fn test_unflatten_colored_grid_preserves_dimensions() {
    let flat = flatten_colored_grid(make_colored_grid());

    let grid = unflatten_colored_grid(flat, 3, 2);

    assert_eq!(grid.len(), 2);

    for row in &grid {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_colored_grid_round_trip() {
    let original = make_colored_grid();

    let flat = flatten_colored_grid(original.clone());
    let restored = unflatten_colored_grid(flat, 3, 2);

    assert_eq!(restored, original);
}

#[test]
fn test_unflatten_empty_colored_grid() {
    assert!(unflatten_colored_grid(Vec::new(), 3, 2).is_empty());
}

#[test]
fn test_unflatten_colored_grid_with_zero_dimensions() {
    let flat = vec!["#FF0000".to_string()];

    assert!(unflatten_colored_grid(flat.clone(), 0, 1).is_empty());
    assert!(unflatten_colored_grid(flat, 1, 0).is_empty());
}

// === RGB Image Definition Flattening ===

#[test]
fn test_flatten_image_definition_preserves_rgb_order() {
    let grid = make_image_definition();

    let flat = flatten_image_definition(grid);

    assert_eq!(
        flat,
        vec![
            255.0, 0.0, 0.0, 0.0, 255.0, 0.0, 0.0, 0.0, 255.0, 255.0, 255.0, 0.0, 255.0, 0.0,
            255.0, 0.0, 255.0, 255.0,
        ]
    );
}

#[test]
fn test_flatten_image_definition_has_three_values_per_pixel() {
    let grid = make_image_definition();

    let flat = flatten_image_definition(grid);

    assert_eq!(flat.len(), 3 * 2 * 3);
}

#[test]
fn test_flatten_image_definition_preserves_fractional_colors() {
    let grid = vec![vec![[127.5, 63.25, 191.75]]];

    let flat = flatten_image_definition(grid);

    assert_eq!(flat, vec![127.5, 63.25, 191.75]);
}

#[test]
fn test_flatten_empty_image_definition() {
    // REQ: Flattening an empty grid should produce an empty vector,
    //      consistently with the other flattening functions.
    assert!(flatten_image_definition(Vec::new()).is_empty());
}

// === RGB Image Definition Reconstruction ===

#[test]
fn test_unflatten_image_definition_preserves_dimensions() {
    let flat = flatten_image_definition(make_image_definition());

    let grid = unflatten_image_definition(flat, 3, 2);

    assert_eq!(grid.len(), 2);

    for row in &grid {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_image_definition_round_trip() {
    let original = make_image_definition();

    let flat = flatten_image_definition(original.clone());
    let restored = unflatten_image_definition(flat, 3, 2);

    assert_eq!(restored, original);
}

#[test]
fn test_unflatten_single_rgb_pixel() {
    let flat = vec![255.0, 127.5, 0.0];

    let grid = unflatten_image_definition(flat, 1, 1);

    assert_eq!(grid, vec![vec![[255.0, 127.5, 0.0]]]);
}

#[test]
fn test_unflatten_empty_image_definition() {
    assert!(unflatten_image_definition(Vec::new(), 3, 2).is_empty());
}

#[test]
fn test_unflatten_image_definition_with_zero_dimensions() {
    let flat = vec![255.0, 0.0, 0.0];

    assert!(unflatten_image_definition(flat.clone(), 0, 1).is_empty());
    assert!(unflatten_image_definition(flat, 1, 0).is_empty());
}

#[test]
fn test_unflatten_incomplete_rgb_pixel() {
    let flat = vec![255.0, 127.5];

    assert!(unflatten_image_definition(flat, 1, 1).is_empty());
}
