//! test_io_csv.rs
//!
//! WHAT: Verify CSV serialization and deserialization of MandArt grids.
//! WHY: Preserve grid data during storage and subsequent reuse.
//! REQ: Follow the grid representation contract in ARCH.md.
//! REQ: Preserve row-major ordering and rectangular dimensions.
//! REQ: Use isolated temporary files for tests.
//! OBS: Iteration values are currently saved to six decimal places.
//! OBS: RGB components are currently saved to three decimal places.

use mandart_core::io_csv::{
    read_colored_grid_from_csv, read_grid_from_csv, save_colored_grid_to_csv, save_grid_to_csv,
};
use std::fs;
use std::io::ErrorKind;
use tempfile::tempdir;

// === Test Fixtures ===

fn make_iteration_grid() -> Vec<Vec<f64>> {
    vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]
}

fn make_colored_grid() -> Vec<Vec<[f64; 3]>> {
    vec![
        vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [0.0, 0.0, 255.0]],
        vec![
            [255.0, 255.0, 0.0],
            [255.0, 0.0, 255.0],
            [0.0, 255.0, 255.0],
        ],
    ]
}

// === Scalar Grid Round Trips ===

/// Test CSV I/O operations using a small test grid.
#[test]
fn test_io_csv_operations() {
    let test_grid = make_iteration_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("test_grid.csv");
    let test_file = path.to_str().unwrap();

    // Save the test grid as a CSV.
    save_grid_to_csv(&test_grid, test_file).expect("Failed to save CSV");

    // Load the CSV back into a grid.
    let loaded_grid = read_grid_from_csv(test_file).expect("Failed to read CSV");

    // Ensure the loaded grid matches the original.
    assert_eq!(
        loaded_grid, test_grid,
        "Loaded grid does not match original data!"
    );

    // OBS: The temporary directory automatically removes the file.
}

#[test]
fn test_iteration_csv_preserves_rectangular_dimensions() {
    let grid = make_iteration_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let restored = read_grid_from_csv(file).unwrap();

    assert_eq!(restored.len(), 2);

    for row in &restored {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_iteration_csv_preserves_row_major_order() {
    let grid = make_iteration_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let contents = fs::read_to_string(&path).unwrap();

    assert_eq!(
        contents.lines().collect::<Vec<_>>(),
        vec!["1.000000,2.000000,3.000000", "4.000000,5.000000,6.000000",]
    );
}

#[test]
fn test_iteration_csv_preserves_negative_and_zero_values() {
    let grid = vec![vec![-2.5, -0.125, 0.0], vec![0.25, 1.5, 1000.0]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let restored = read_grid_from_csv(file).unwrap();

    assert_eq!(restored, grid);
}

#[test]
fn test_iteration_csv_preserves_six_decimal_places() {
    let grid = vec![vec![1.123456, 2.654321, 0.000001]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let restored = read_grid_from_csv(file).unwrap();

    assert_eq!(restored, grid);
}

#[test]
fn test_iteration_csv_round_trip_precision() {
    // OBS: Scalar values are serialized to six decimal places.
    let grid = vec![vec![1.123456789, -2.987654321]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let restored = read_grid_from_csv(file).unwrap();

    for (original, actual) in grid[0].iter().zip(&restored[0]) {
        assert!((original - actual).abs() <= 0.0000005);
    }
}

#[test]
fn test_iteration_csv_reads_known_external_content() {
    // WHY: Verify the reader independently of the writer.
    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    fs::write(&path, "1.0,2.0,3.0\n4.0,5.0,6.0\n").unwrap();

    let grid = read_grid_from_csv(file).unwrap();

    assert_eq!(grid, make_iteration_grid());
}

#[test]
fn test_iteration_csv_handles_whitespace_and_empty_lines() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    fs::write(&path, " 1.0, 2.0, 3.0\n\n 4.0, 5.0, 6.0\n").unwrap();

    let grid = read_grid_from_csv(file).unwrap();

    assert_eq!(grid, make_iteration_grid());
}

#[test]
fn test_iteration_csv_single_pixel() {
    let grid = vec![vec![42.5]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("iterations.csv");
    let file = path.to_str().unwrap();

    save_grid_to_csv(&grid, file).unwrap();

    let restored = read_grid_from_csv(file).unwrap();

    assert_eq!(restored, grid);
}

// === RGB Color Grid Round Trips ===

#[test]
fn test_colored_csv_round_trip() {
    let grid = make_colored_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    save_colored_grid_to_csv(&grid, file).unwrap();

    let restored = read_colored_grid_from_csv(file).unwrap();

    assert_eq!(restored, grid);
}

#[test]
fn test_colored_csv_preserves_rectangular_dimensions() {
    let grid = make_colored_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    save_colored_grid_to_csv(&grid, file).unwrap();

    let restored = read_colored_grid_from_csv(file).unwrap();

    assert_eq!(restored.len(), 2);

    for row in &restored {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn test_colored_csv_preserves_row_major_rgb_order() {
    let grid = make_colored_grid();

    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    save_colored_grid_to_csv(&grid, file).unwrap();

    let contents = fs::read_to_string(&path).unwrap();

    assert_eq!(
        contents.lines().collect::<Vec<_>>(),
        vec![
            "255.000,0.000,0.000,0.000,255.000,0.000,0.000,0.000,255.000",
            "255.000,255.000,0.000,255.000,0.000,255.000,0.000,255.000,255.000",
        ]
    );
}

#[test]
fn test_colored_csv_preserves_three_decimal_places() {
    let grid = vec![vec![[127.125, 63.250, 191.875]]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    save_colored_grid_to_csv(&grid, file).unwrap();

    let restored = read_colored_grid_from_csv(file).unwrap();

    assert_eq!(restored, grid);
}

#[test]
fn test_colored_csv_round_trip_precision() {
    // OBS: RGB components are serialized to three decimal places.
    let grid = vec![vec![[127.123456, 63.654321, 191.987654]]];

    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    save_colored_grid_to_csv(&grid, file).unwrap();

    let restored = read_colored_grid_from_csv(file).unwrap();

    for (original, actual) in grid[0][0].iter().zip(&restored[0][0]) {
        assert!((original - actual).abs() <= 0.0005);
    }
}

#[test]
fn test_colored_csv_reads_known_external_content() {
    // WHY: Verify the reader independently of the writer.
    let directory = tempdir().unwrap();
    let path = directory.path().join("colors.csv");
    let file = path.to_str().unwrap();

    fs::write(
        &path,
        "255,0,0,0,255,0,0,0,255\n255,255,0,255,0,255,0,255,255\n",
    )
    .unwrap();

    let grid = read_colored_grid_from_csv(file).unwrap();

    assert_eq!(grid, make_colored_grid());
}

// === Error Handling ===

#[test]
fn test_missing_iteration_csv_returns_error() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("missing.csv");
    let file = path.to_str().unwrap();

    let result = read_grid_from_csv(file);

    assert_eq!(result.unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn test_missing_colored_csv_returns_error() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("missing.csv");
    let file = path.to_str().unwrap();

    let result = read_colored_grid_from_csv(file);

    assert_eq!(result.unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn test_empty_iteration_csv_returns_error() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("empty.csv");
    let file = path.to_str().unwrap();

    fs::write(&path, "").unwrap();

    let result = read_grid_from_csv(file);

    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
}

#[test]
fn test_empty_colored_csv_returns_error() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("empty.csv");
    let file = path.to_str().unwrap();

    fs::write(&path, "").unwrap();

    let result = read_colored_grid_from_csv(file);

    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
}
