//! generate_reference_images.rs
//!
//! WHAT: Generate native Rust reference images for cross-target
//!       numerical agreement verification.
//!
//! WHY: Verify that the distributed WebAssembly engine produces
//!      the same RGBA image representation as native Rust.
//!
//! REQ: Use the existing core picture definition parser.
//! REQ: Use the existing core mathematical engine.
//! REQ: Use the existing core artistic color mapping.
//! REQ: Use the existing core RGBA image representation.
//! REQ: Preserve complete picture definitions with reference results.
//! REQ: Preserve fixture identity and ordering.
//! REQ: Do not duplicate mathematical or artistic algorithms.
//!
//! OBS: Input fixtures contain a shared base picture definition
//!      and fixture-specific top-level property overrides.
//! OBS: Array and object overrides replace entire property values.
//! OBS: Reference results contain uncompressed RGBA components.
//! OBS: Reference generation does not require WebAssembly.
//! OBS: Reference generation does not modify input fixtures.
//!
//! RUN: cargo run --locked --release --example generate_reference_images

use mandart_core::get_image_from_colored_grid::get_wasm_compatible_image;
use mandart_core::{
    get_color_inputs_from_picdef_string, get_colored_grid, get_grid_from_shape_inputs,
    get_image_from_colored_grid, get_shape_inputs_from_picdef_string,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::path::Path;

// === Configuration ===

// WHY: Resolve paths relative to the workspace manifest rather
//      than depending on the current working directory.
const WORKSPACE_ROOT: &str = env!("CARGO_MANIFEST_DIR");

const INPUT_PATH: &str = "tests/fixtures/numerical-agreement.json";

const OUTPUT_PATH: &str = "target/reference-images/numerical-agreement.json";

const SCHEMA_VERSION: u32 = 1;

// === Input Structures ===

#[derive(Debug, Deserialize)]
struct FixtureDocument {
    schema_version: u32,
    description: String,
    base_picture_definition: Value,
    fixtures: Vec<Fixture>,
}

#[derive(Debug, Deserialize)]
struct Fixture {
    id: String,
    description: String,
    overrides: Value,
}

// === Output Structures ===

#[derive(Debug, Serialize)]
struct ReferenceDocument {
    schema_version: u32,
    description: String,
    generator: String,
    engine_version: String,
    reference_target: String,
    pixel_format: String,
    pixel_order: String,
    fixtures: Vec<ReferenceFixture>,
}

#[derive(Debug, Serialize)]
struct ReferenceFixture {
    id: String,
    description: String,
    picture_definition: Value,
    expected: ReferenceImage,
}

#[derive(Debug, Serialize)]
struct ReferenceImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

// === Fixture Preparation ===

/// Construct a complete picture definition for one fixture.
///
/// WHY: Store common inputs once while allowing each fixture
///      to isolate specific mathematical or artistic parameters.
///
/// REQ: Preserve JSON values without numerical conversion.
/// REQ: Replace complete top-level properties.
/// REQ: Do not modify the shared base definition.
fn build_picture_definition(base: &Value, overrides: &Value) -> Result<Value, Box<dyn Error>> {
    let mut definition = base
        .as_object()
        .ok_or("Base picture definition must be a JSON object")?
        .clone();

    let overrides = overrides
        .as_object()
        .ok_or("Fixture overrides must be a JSON object")?;

    for (key, value) in overrides {
        // WHY: Reject misspelled or unexpected fixture properties
        //      rather than silently accepting unused overrides.
        if !definition.contains_key(key) {
            return Err(format!("Unknown picture definition property: {key}").into());
        }

        definition.insert(key.clone(), value.clone());
    }

    Ok(Value::Object(definition))
}

// === Native Reference Generation ===

/// Generate an RGBA reference image using the native core engine.
///
/// REQ: Exercise the complete computational pipeline.
/// REQ: Preserve dimensions and row-major RGBA component ordering.
/// REQ: Do not use the WebAssembly API to generate native references.
fn generate_reference_image(picture_definition: &Value) -> Result<ReferenceImage, Box<dyn Error>> {
    let json = serde_json::to_string(picture_definition)?;

    // A) Parse the mathematical and artistic inputs.

    let shape = get_shape_inputs_from_picdef_string(&json)
        .map_err(|error| format!("Shape parsing failed: {error:?}"))?;

    let color = get_color_inputs_from_picdef_string(&json)
        .map_err(|error| format!("Color parsing failed: {error:?}"))?;

    // REQ: Reference fixtures must contain renderable inputs.
    if shape.image_width == 0 || shape.image_height == 0 {
        return Err("Reference image dimensions must be positive".into());
    }

    if color.n_colors == 0 || color.n_colors != color.colors.len() {
        return Err("Reference image requires a valid color palette".into());
    }

    // B) Calculate the mathematical iteration grid.

    let iteration_grid = get_grid_from_shape_inputs(&shape);

    // REQ: Verify the mathematical grid representation.
    if iteration_grid.len() != shape.image_height as usize
        || iteration_grid
            .iter()
            .any(|row| row.len() != shape.image_width as usize)
    {
        return Err("Invalid iteration grid dimensions".into());
    }

    // C) Apply artistic interpretation.

    let colored_grid = get_colored_grid(&iteration_grid, &shape, &color);

    // REQ: Verify the colored grid representation.
    if colored_grid.len() != shape.image_height as usize
        || colored_grid.iter().any(|row| {
            row.len() != shape.image_width as usize || row.iter().any(|pixel| pixel.len() != 3)
        })
    {
        return Err("Invalid colored grid representation".into());
    }

    // D) Generate the native RGB image.

    let image = get_image_from_colored_grid(&colored_grid);

    // E) Convert to the shared RGBA image representation.

    let (width, height, data) = get_wasm_compatible_image(&image);

    // REQ: Preserve the requested image dimensions.
    if width != shape.image_width || height != shape.image_height {
        return Err("Reference image dimensions do not match inputs".into());
    }

    // REQ: Each pixel must contain four RGBA components.
    let expected_length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or("Reference image component count overflow")?;

    if data.len() != expected_length {
        return Err("Invalid reference image RGBA component count".into());
    }

    // REQ: Current MandArt images must be fully opaque.
    let (pixels, remainder) = data.as_chunks::<4>();

    if !remainder.is_empty() {
        return Err("Incomplete reference image RGBA pixel".into());
    }

    if pixels.iter().any(|pixel| pixel[3] != 255) {
        return Err("Unexpected reference image alpha component".into());
    }

    Ok(ReferenceImage {
        width,
        height,
        data,
    })
}

// === Main ===

fn main() -> Result<(), Box<dyn Error>> {
    let workspace_root = Path::new(WORKSPACE_ROOT);

    let input_path = workspace_root.join(INPUT_PATH);
    let output_path = workspace_root.join(OUTPUT_PATH);

    println!("=== Generate native MandArt reference images ===");
    println!("Input: {}", input_path.display());

    // A) Read and validate the fixture document.

    let contents = fs::read_to_string(&input_path)?;
    let document: FixtureDocument = serde_json::from_str(&contents)?;

    if document.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "Unsupported fixture schema version: {}",
            document.schema_version
        )
        .into());
    }

    if document.fixtures.is_empty() {
        return Err("No reference fixtures were supplied".into());
    }

    let mut seen_ids = HashSet::new();
    let mut references = Vec::with_capacity(document.fixtures.len());

    // B) Generate each native reference image.

    for fixture in &document.fixtures {
        // REQ: Fixture identifiers must be nonempty and unique.
        if fixture.id.trim().is_empty() {
            return Err("Fixture identifier must not be empty".into());
        }

        if !seen_ids.insert(fixture.id.as_str()) {
            return Err(format!("Duplicate fixture identifier: {}", fixture.id).into());
        }

        let picture_definition =
            build_picture_definition(&document.base_picture_definition, &fixture.overrides)
                .map_err(|error| format!("Fixture {}: {error}", fixture.id))?;

        let expected = generate_reference_image(&picture_definition)
            .map_err(|error| format!("Fixture {}: {error}", fixture.id))?;

        println!(
            "PASS: {} - {}x{}, {} RGBA components",
            fixture.id,
            expected.width,
            expected.height,
            expected.data.len()
        );

        references.push(ReferenceFixture {
            id: fixture.id.clone(),
            description: fixture.description.clone(),
            picture_definition,
            expected,
        });
    }

    // C) Construct the reference result document.

    let reference_document = ReferenceDocument {
        schema_version: SCHEMA_VERSION,
        description: document.description,
        generator: "generate_reference_images".to_string(),
        engine_version: env!("CARGO_PKG_VERSION").to_string(),
        reference_target: format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
        pixel_format: "RGBA8".to_string(),
        pixel_order: "row-major".to_string(),
        fixtures: references,
    };

    // D) Write the generated reference results.

    // WHY: Keep generated artifacts separate from source fixtures.
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // WHY: Compact JSON avoids placing every RGBA component
    //      on a separate line in the generated reference file.
    let output = serde_json::to_string(&reference_document)?;

    fs::write(&output_path, output + "\n")?;

    println!();
    println!(
        "Generated {} native reference images.",
        reference_document.fixtures.len()
    );
    println!("Output: {}", output_path.display());

    Ok(())
}
