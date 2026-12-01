//! ============================================================
//! mandart-cli/tests/cli.rs
//! ============================================================
//! Updated: 2026-11-30
//!
//! WHAT: Integration tests for the native MandArt CLI.
//!
//! REQ: Return appropriate exit codes for preview commands.
//! REQ: Preserve source definitions and existing preview images.
//! REQ: Reject invalid inputs and excessive resource requirements.
//! REQ: Isolate test artifacts from repository data.
//!
//! WHY: Verify the executable interface used by downstream
//!      applications and MandArt Discoveries.
//! ============================================================

use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::tempdir;

// ============================================================
// === A) CONFIGURE: Test helpers ===
// ============================================================

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mandart-cli"))
}

// WHY: Small synthetic artwork keeps integration tests fast
//      without depending on contributed artistic definitions.
fn definition() -> Value {
    json!({
        "imageWidth": 32,
        "imageHeight": 24,
        "xCenter": -0.75,
        "yCenter": 0.0,
        "scale": 20.0,
        "theta": 0.0,
        "iterationsMax": 100,
        "rSqLimit": 400,
        "dFIterMin": 0.1,
        "mandPowerReal": 2,
        "nBlocks": 10,
        "spacingColorFar": 0,
        "spacingColorNear": 15,
        "yY": 0,
        "hues": [
            {"num": 1, "r": 0, "g": 255, "b": 0},
            {"num": 2, "r": 255, "g": 0, "b": 0}
        ]
    })
}

fn write_definition(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

fn preview(input: &Path, output: &Path, max_edge: &str) -> Output {
    cli()
        .arg("preview")
        .arg(input)
        .arg(output)
        .arg(max_edge)
        .output()
        .unwrap()
}

fn assert_success(result: &Output) {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn assert_failure(result: &Output, expected: &str) {
    assert_eq!(result.status.code(), Some(1));

    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains(expected), "{stderr}");
}

// ============================================================
// === B) TEST: CLI interface ===
// ============================================================

#[test]
fn reports_package_version() {
    let result = cli().arg("--version").output().unwrap();

    assert_success(&result);

    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        concat!("mandart-cli ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn preview_requires_input_and_output() {
    let result = cli().arg("preview").output().unwrap();

    assert_failure(&result, "Usage:");
}

#[test]
fn preview_rejects_invalid_maximum_edges() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("art.mandart");
    let output = dir.path().join("art.png");

    write_definition(&input, &definition());

    for edge in ["0", "-1", "abc"] {
        let result = preview(&input, &output, edge);

        assert_failure(&result, "Invalid maximum preview edge");
        assert!(!output.exists());
    }
}

// ============================================================
// === C) TEST: Successful preview generation ===
// ============================================================

#[test]
fn preview_generates_png_and_preserves_source() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("art.mandart");
    let output = dir.path().join("previews/art.png");

    write_definition(&input, &definition());

    let original = fs::read(&input).unwrap();
    let result = preview(&input, &output, "16");

    assert_success(&result);

    let image = image::open(&output).unwrap();

    assert_eq!(image.width(), 16);
    assert_eq!(image.height(), 12);
    assert_eq!(fs::read(&input).unwrap(), original);
}

#[test]
fn preview_accepts_supported_interior_color_forms() {
    let dir = tempdir().unwrap();

    let forms = [
        ("absent", None),
        ("object", Some(json!({"r": 25, "g": 100, "b": 200}))),
        ("array", Some(json!([25, 100, 200]))),
    ];

    for (name, color) in forms {
        let mut value = definition();

        if let Some(color) = color {
            value["mandColor"] = color;
        }

        let input = dir.path().join(format!("{name}.mandart"));
        let output = dir.path().join(format!("{name}.png"));

        write_definition(&input, &value);

        let result = preview(&input, &output, "32");

        assert_success(&result);
        assert!(output.is_file());
    }
}

// ============================================================
// === D) TEST: File protection and invalid inputs ===
// ============================================================

#[test]
fn preview_refuses_to_overwrite_existing_file() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("art.mandart");
    let output = dir.path().join("art.png");

    write_definition(&input, &definition());

    let original = b"Existing artwork";
    fs::write(&output, original).unwrap();

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Refusing to overwrite");
    assert_eq!(fs::read(&output).unwrap(), original);
}

#[test]
fn preview_rejects_missing_input() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("missing.mandart");
    let output = dir.path().join("art.png");

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Preview generation failed");
    assert!(!output.exists());
}

#[test]
fn preview_rejects_malformed_json() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("invalid.mandart");
    let output = dir.path().join("art.png");

    fs::write(&input, "not valid JSON").unwrap();

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Preview generation failed");
    assert!(!output.exists());
}

#[test]
fn preview_rejects_incorrect_file_extensions() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("art.txt");
    let output = dir.path().join("art.png");

    write_definition(&input, &definition());

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Expected a .mandart input file");
    assert!(!output.exists());

    let input = dir.path().join("art.mandart");
    let output = dir.path().join("art.jpg");

    write_definition(&input, &definition());

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Expected a .png output file");
    assert!(!output.exists());
}

// ============================================================
// === E) TEST: Resource limits ===
// ============================================================

#[test]
fn preview_rejects_excessive_source_dimensions() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("large.mandart");
    let output = dir.path().join("large.png");

    let mut value = definition();
    value["imageWidth"] = json!(8193);

    write_definition(&input, &value);

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Source artwork exceeds preview rendering limits");
    assert!(!output.exists());
}

#[test]
fn preview_rejects_excessive_pixel_count() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("large.mandart");
    let output = dir.path().join("large.png");

    let mut value = definition();
    value["imageWidth"] = json!(4096);
    value["imageHeight"] = json!(4096);

    write_definition(&input, &value);

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Source artwork exceeds preview rendering limits");
    assert!(!output.exists());
}

#[test]
fn preview_rejects_excessive_iterations() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("large.mandart");
    let output = dir.path().join("large.png");

    let mut value = definition();
    value["iterationsMax"] = json!(1_000_001);

    write_definition(&input, &value);

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Invalid or excessive mathematical parameters");
    assert!(!output.exists());
}

#[test]
fn preview_rejects_excessive_color_blocks() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("large.mandart");
    let output = dir.path().join("large.png");

    let mut value = definition();
    value["nBlocks"] = json!(10_001);

    write_definition(&input, &value);

    let result = preview(&input, &output, "32");

    assert_failure(&result, "Invalid or excessive artistic parameters");
    assert!(!output.exists());
}

// ============================================================
// === F) TEST: Configuration-driven batch processing ===
// ============================================================

#[test]
fn batch_generates_grid_and_image() {
    let dir = tempdir().unwrap();
    let input_dir = dir.path().join("input");
    let output_dir = dir.path().join("output");

    fs::create_dir(&input_dir).unwrap();

    write_definition(&input_dir.join("art.mandart"), &definition());

    let result = cli().current_dir(dir.path()).output().unwrap();

    assert_success(&result);
    assert!(output_dir.join("art.csv").is_file());
    assert!(output_dir.join("art.png").is_file());
}

#[test]
fn batch_handles_empty_input_directory() {
    let dir = tempdir().unwrap();

    fs::create_dir(dir.path().join("input")).unwrap();

    let result = cli()
        .current_dir(dir.path())
        .env("RUST_LOG", "warn")
        .output()
        .unwrap();

    assert_success(&result);

    assert!(String::from_utf8_lossy(&result.stderr).contains("No `.mandart` files found"));
}
