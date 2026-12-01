//! ============================================================
//! mandart-cli/src/preview.rs
//! ============================================================
//! Updated: 2026-11-30
//!
//! WHAT: Generate Gallery previews from MandArt definitions.
//!
//! WHY: Provide visual representations for discoveries that
//!      do not have contributed artwork images.
//! WHY: Avoid repeated mathematical computation in the browser.
//!
//! REQ: Use the shared MandArt computational engine.
//! REQ: Preserve original mathematical and artistic inputs.
//! REQ: Never modify source definitions.
//! REQ: Never overwrite existing images.
//! REQ: Preserve the original artwork aspect ratio.
//! REQ: Return an error when preview generation fails.
//!
//! OBS: Render at original resolution before downsampling.
//! WHY: Color mapping depends on the calculated iteration grid.
//! OBS: Generated previews are derivatives, not original artwork.
//! OBS: Catalog association and provenance are managed externally.
//! ============================================================

use image::imageops::{FilterType, resize};
use image::{DynamicImage, ImageFormat, RgbImage};

use mandart_core::get_colored_grid;
use mandart_core::get_grid_from_shape_inputs;
use mandart_core::get_image_from_colored_grid;
use mandart_core::get_inputs_from_picdef_string::{ArtImageColorInputs, ArtImageShapeInputs};
use mandart_core::{get_color_inputs_from_picdef_string, get_shape_inputs_from_picdef_string};

use serde_json::Value;

use std::fs::{self, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::Path;

// ============================================================
// === A) CONFIGURE: Preview generation limits ===
// ============================================================

// WHY: Provide sufficiently detailed previews without
//      transferring full-resolution artwork to every visitor.
pub const DEFAULT_PREVIEW_MAX_EDGE: u32 = 512;

// WHY: Protect native memory during full-resolution rendering.
// OBS: Larger source images require separate resource review.
// OBS: These are preview-generation limits, not engine limits.
const MAX_SOURCE_PIXELS: u64 = 4_194_304;
const MAX_SOURCE_DIMENSION: u32 = 8192;
const MAX_ITERATIONS: f64 = 1_000_000.0;
const MAX_COLOR_BLOCKS: u32 = 10_000;

// ============================================================
// === B) VALIDATE: Source definition and rendering inputs ===
// ============================================================

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

/// Verify required source values before the existing parser
/// can substitute default mathematical or artistic parameters.
fn validate_definition(definition: &Value) -> io::Result<()> {
    for key in ["imageWidth", "imageHeight", "nBlocks"] {
        if !definition[key]
            .as_u64()
            .is_some_and(|value| u32::try_from(value).is_ok())
        {
            return Err(invalid_input(format!(
                "Missing or invalid integer field: {key}"
            )));
        }
    }

    for key in [
        "xCenter",
        "yCenter",
        "scale",
        "theta",
        "iterationsMax",
        "rSqLimit",
        "dFIterMin",
        "spacingColorFar",
        "spacingColorNear",
        "yY",
    ] {
        if !definition[key].as_f64().is_some_and(f64::is_finite) {
            return Err(invalid_input(format!(
                "Missing or invalid numerical field: {key}"
            )));
        }
    }

    // OBS: Older quadratic definitions may omit the exponent.
    if let Some(power) = definition.get("mandPowerReal")
        && !power
            .as_i64()
            .is_some_and(|value| i32::try_from(value).is_ok())
    {
        return Err(invalid_input("Invalid Mandelbrot exponent"));
    }

    let hues = definition["hues"]
        .as_array()
        .filter(|hues| !hues.is_empty())
        .ok_or_else(|| invalid_input("Missing exterior palette"))?;

    for hue in hues {
        for key in ["num", "r", "g", "b"] {
            if !hue[key].as_f64().is_some_and(f64::is_finite) {
                return Err(invalid_input(format!("Invalid palette field: {key}")));
            }
        }
    }

    // OBS: Historical definitions may omit the interior color.
    // REQ: Reject malformed explicitly supplied interior colors.
    if let Some(color) = definition.get("mandColor") {
        let valid = if let Some(rgb) = color.as_array() {
            rgb.len() == 3
                && rgb
                    .iter()
                    .all(|value| value.as_f64().is_some_and(f64::is_finite))
        } else {
            ["r", "g", "b"]
                .iter()
                .all(|key| color[*key].as_f64().is_some_and(f64::is_finite))
        };

        if !valid {
            return Err(invalid_input("Invalid MandArt interior color"));
        }
    }

    Ok(())
}

/// Verify mathematical parameters and resource requirements.
fn validate_inputs(shape: &ArtImageShapeInputs, color: &ArtImageColorInputs) -> io::Result<()> {
    let pixels = u64::from(shape.image_width) * u64::from(shape.image_height);

    if shape.image_width == 0
        || shape.image_height == 0
        || shape.image_width > MAX_SOURCE_DIMENSION
        || shape.image_height > MAX_SOURCE_DIMENSION
        || pixels > MAX_SOURCE_PIXELS
    {
        return Err(invalid_input(
            "Source artwork exceeds preview rendering limits",
        ));
    }

    if !shape.scale.is_finite()
        || shape.scale <= 0.0
        || !shape.iterations_max.is_finite()
        || shape.iterations_max < 1.0
        || shape.iterations_max > MAX_ITERATIONS
        || shape.r_sq_limit <= 1.0
        || !shape.d_f_iter_min.is_finite()
    {
        return Err(invalid_input(
            "Invalid or excessive mathematical parameters",
        ));
    }

    // REQ: Accept every spacing value the color-block formula can evaluate.
    // OBS: block_bound[i] = far * i + mid * i^near, where
    //      mid = (R - n * far) / n^near and R = iterationsMax - minimum iteration.
    // WHY: spacingColorFar is a linear width. Zero is valid (pure power-law
    //      spacing, as in Frame70, Frame69, and Frame29). Negative values give
    //      negative block widths, so no pixel can fall in those blocks.
    // WHY: spacingColorNear is an exponent and must be positive. Zero makes
    //      0^0 = 1 and moves the first boundary above zero. A negative value
    //      makes 0^near infinite, so no pixel receives a color.
    // OBS: Contributed definitions use far 0 to 100 and near 4 to 40.
    if color.n_colors == 0
        || color.n_colors != color.colors.len()
        || color.n_blocks == 0
        || color.n_blocks > MAX_COLOR_BLOCKS
        || color.spacing_color_far < 0.0
        || color.spacing_color_near <= 0.0
        || !(0.0..=1.0).contains(&color.y_y_input)
    {
        return Err(invalid_input("Invalid or excessive artistic parameters"));
    }

    Ok(())
}

// ============================================================
// === C) SIZE: Preserve artwork proportions ===
// ============================================================

/// Determine preview dimensions without enlarging the image.
fn preview_dimensions(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let longest_edge = width.max(height);

    if longest_edge <= max_edge {
        return (width, height);
    }

    let ratio = f64::from(max_edge) / f64::from(longest_edge);

    let preview_width = (f64::from(width) * ratio).round() as u32;

    let preview_height = (f64::from(height) * ratio).round() as u32;

    (preview_width.max(1), preview_height.max(1))
}

/// Resize completed artwork without changing its geometry.
fn resize_preview(image: RgbImage, max_edge: u32) -> RgbImage {
    let (width, height) = preview_dimensions(image.width(), image.height(), max_edge);

    if width == image.width() && height == image.height() {
        return image;
    }

    // WHY: High-quality downsampling preserves fine artistic detail.
    resize(&image, width, height, FilterType::Lanczos3)
}

// ============================================================
// === D) WRITE: Protect existing artwork ===
// ============================================================

/// Save a newly generated PNG without replacing existing files.
fn write_new_png(image: RgbImage, output: &Path) -> io::Result<()> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    // REQ: Never overwrite an existing image.
    // WHY: create_new provides an exclusive filesystem operation,
    //      including when multiple processes attempt generation.
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;

    let mut writer = BufWriter::new(file);

    let result = DynamicImage::ImageRgb8(image)
        .write_to(&mut writer, ImageFormat::Png)
        .map_err(io::Error::other)
        .and_then(|()| writer.flush());

    drop(writer);

    // REQ: Do not leave a known incomplete PNG after a write failure.
    if result.is_err() {
        let _ = fs::remove_file(output);
    }

    result
}

// ============================================================
// === E) GENERATE: Definition to preview ===
// ============================================================

/// Generate one Gallery preview using the shared MandArt engine.
pub fn generate_preview(input: &Path, output: &Path, max_edge: u32) -> io::Result<()> {
    if max_edge == 0 {
        return Err(invalid_input("Maximum preview edge must be positive"));
    }

    if input.extension().and_then(|ext| ext.to_str()) != Some("mandart") {
        return Err(invalid_input("Expected a .mandart input file"));
    }

    if output.extension().and_then(|ext| ext.to_str()) != Some("png") {
        return Err(invalid_input("Expected a .png output file"));
    }

    if output.try_exists()? {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Refusing to overwrite {}", output.display()),
        ));
    }

    // REQ: Read the original definition without modifying it.
    let picdef = fs::read_to_string(input)?;

    let definition: Value = serde_json::from_str(&picdef).map_err(io::Error::other)?;

    validate_definition(&definition)?;

    let shape = get_shape_inputs_from_picdef_string(&picdef)?;

    let color = get_color_inputs_from_picdef_string(&picdef)?;

    validate_inputs(&shape, &color)?;

    log::info!("Generating preview for {}", input.display());

    // REQ: Calculate using the original mathematical definition.
    let grid = get_grid_from_shape_inputs(&shape);

    // REQ: Preserve the original artistic interpretation.
    let colored_grid = get_colored_grid(&grid, &shape, &color);

    drop(grid);

    let image = get_image_from_colored_grid(&colored_grid);

    drop(colored_grid);

    let preview = resize_preview(image, max_edge);

    let width = preview.width();
    let height = preview.height();

    write_new_png(preview, output)?;

    println!("Preview saved: {} ({}x{})", output.display(), width, height,);

    Ok(())
}

// ============================================================
// === F) TEST: Preview dimensions and image preservation ===
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_far_spacing_and_negative_iteration_offset_are_accepted() {
        // OBS: Contributed definitions such as Frame70 and Frame07 use these values.
        let picdef = r#"{
            "imageWidth": 100, "imageHeight": 100, "nBlocks": 10,
            "xCenter": -0.75, "yCenter": 0, "scale": 90, "theta": 0,
            "iterationsMax": 300, "rSqLimit": 400, "dFIterMin": -1,
            "spacingColorFar": 0, "spacingColorNear": 15, "yY": 0,
            "hues": [{ "num": 1, "r": 0, "g": 255, "b": 0 }]
        }"#;

        let definition: Value = serde_json::from_str(picdef).unwrap();
        validate_definition(&definition).unwrap();

        let shape = get_shape_inputs_from_picdef_string(picdef).unwrap();
        let color = get_color_inputs_from_picdef_string(picdef).unwrap();
        validate_inputs(&shape, &color).unwrap();
    }

    #[test]
    fn landscape_preview_preserves_aspect_ratio() {
        assert_eq!(preview_dimensions(1100, 1000, 512), (512, 465));
    }

    #[test]
    fn portrait_preview_preserves_aspect_ratio() {
        assert_eq!(preview_dimensions(1000, 1100, 512), (465, 512));
    }

    #[test]
    fn square_preview_preserves_aspect_ratio() {
        assert_eq!(preview_dimensions(1000, 1000, 512), (512, 512));
    }

    #[test]
    fn preview_does_not_enlarge_small_artwork() {
        assert_eq!(preview_dimensions(200, 100, 512), (200, 100));
    }

    #[test]
    fn preview_dimensions_remain_positive() {
        assert_eq!(preview_dimensions(1, 8192, 512), (1, 512));
    }

    #[test]
    fn small_image_pixels_remain_unchanged() {
        let image = RgbImage::from_pixel(20, 10, image::Rgb([10, 100, 200]));

        let preview = resize_preview(image.clone(), 512);

        assert_eq!(preview, image);
    }

    #[test]
    fn resizing_preserves_expected_dimensions() {
        let image = RgbImage::new(1100, 1000);

        let preview = resize_preview(image, 512);

        assert_eq!(preview.dimensions(), (512, 465));
    }

    #[test]
    fn write_new_png_never_replaces_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("existing.png");

        let original = b"Existing artwork";
        fs::write(&output, original).unwrap();

        let image = RgbImage::new(2, 2);
        let error = write_new_png(image, &output).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&output).unwrap(), original);
    }
}
