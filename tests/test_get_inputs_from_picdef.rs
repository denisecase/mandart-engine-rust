//! test_get_inputs_from_picdef.rs
//!
//! WHAT: Verify extraction of shape and color inputs from PicDef JSON.
//! WHY: Preserve compatibility with existing MandArt picture definitions.
//! REQ: Preserve numerical values, defaults, and palette ordering.
//! REQ: Return errors for malformed JSON.
//!
//! Includes:
//! - Shape input parsing tests
//! - Color input parsing tests
//! - Verify every shape input
//! - Adds color input verification
//! - Checks defaults, hue sorting, and malformed JSON handling.

use mandart_core::get_inputs_from_picdef_string::{
    get_color_inputs_from_picdef_string, get_shape_inputs_from_picdef_string,
};
use std::io::ErrorKind;

// === Shape Input Parsing ===

#[test]
fn test_shape_inputs_parsing() {
    let test_json = r#"
    {
        "imageHeight": 600,
        "imageWidth": 800,
        "iterationsMax": 1000,
        "scale": 2.5,
        "xCenter": -0.5,
        "yCenter": 0.0,
        "theta": 45,
        "dFIterMin": 0.1,
        "rSqLimit": 4.0,
        "mandPowerReal": 2
    }"#;

    let shape_inputs =
        get_shape_inputs_from_picdef_string(test_json).expect("Failed to parse shape inputs");

    assert_eq!(shape_inputs.image_height, 600);
    assert_eq!(shape_inputs.image_width, 800);
    assert_eq!(shape_inputs.iterations_max, 1000.0);
    assert_eq!(shape_inputs.scale, 2.5);
    assert_eq!(shape_inputs.x_center, -0.5);
    assert_eq!(shape_inputs.y_center, 0.0);
    assert_eq!(shape_inputs.theta, 45.0);
    assert_eq!(shape_inputs.d_f_iter_min, 0.1);
    assert_eq!(shape_inputs.r_sq_limit, 4.0);
    assert_eq!(shape_inputs.mand_power_real, 2);
}

#[test]
fn test_shape_input_defaults() {
    // OBS: These defaults preserve the current parser behavior.
    let inputs = get_shape_inputs_from_picdef_string("{}").unwrap();

    assert_eq!(inputs.image_height, 500);
    assert_eq!(inputs.image_width, 500);
    assert_eq!(inputs.iterations_max, 1000.0);
    assert_eq!(inputs.scale, 1.0);
    assert_eq!(inputs.x_center, 0.0);
    assert_eq!(inputs.y_center, 0.0);
    assert_eq!(inputs.theta, 0.0);
    assert_eq!(inputs.d_f_iter_min, 0.1);
    assert_eq!(inputs.r_sq_limit, 4.0);
    assert_eq!(inputs.mand_power_real, 2);
}

#[test]
fn test_partial_shape_inputs_preserve_defaults() {
    let json = r#"{"imageWidth": 800, "mandPowerReal": 3}"#;

    let inputs = get_shape_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.image_width, 800);
    assert_eq!(inputs.image_height, 500);
    assert_eq!(inputs.mand_power_real, 3);
    assert_eq!(inputs.iterations_max, 1000.0);
}

#[test]
fn test_fractional_and_negative_shape_values() {
    let json = r#"
    {
        "xCenter": -0.743643887037151,
        "yCenter": 0.131825904205330,
        "scale": 12345.6789,
        "theta": -22.5
    }"#;

    let inputs = get_shape_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.x_center, -0.743643887037151);
    assert_eq!(inputs.y_center, 0.131825904205330);
    assert_eq!(inputs.scale, 12345.6789);
    assert_eq!(inputs.theta, -22.5);
}

#[test]
fn test_multiple_mandelbrot_powers() {
    for power in [2, 3, 4, 5] {
        let json = format!(r#"{{"mandPowerReal": {power}}}"#);

        let inputs = get_shape_inputs_from_picdef_string(&json).unwrap();

        assert_eq!(inputs.mand_power_real, power);
    }
}

// === Color Input Parsing ===

#[test]
fn test_color_inputs_parsing() {
    let json = r#"
    {
        "nBlocks": 20,
        "spacingColorFar": 2.5,
        "spacingColorNear": 1.5,
        "yY": 0.25,
        "mandColor": {
            "r": 10.0,
            "g": 20.0,
            "b": 30.0
        },
        "hues": [
            {"num": 1, "r": 255.0, "g": 0.0, "b": 0.0},
            {"num": 2, "r": 0.0, "g": 255.0, "b": 0.0},
            {"num": 3, "r": 0.0, "g": 0.0, "b": 255.0}
        ]
    }"#;

    let inputs = get_color_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.n_blocks, 20);
    assert_eq!(inputs.n_colors, 3);
    assert_eq!(inputs.spacing_color_far, 2.5);
    assert_eq!(inputs.spacing_color_near, 1.5);
    assert_eq!(inputs.y_y_input, 0.25);
    assert_eq!(inputs.mand_color, [10.0, 20.0, 30.0]);

    assert_eq!(
        inputs.colors,
        vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [0.0, 0.0, 255.0],]
    );

    assert_eq!(
        inputs.hues,
        vec![
            [1.0, 255.0, 0.0, 0.0],
            [2.0, 0.0, 255.0, 0.0],
            [3.0, 0.0, 0.0, 255.0],
        ]
    );
}

#[test]
fn test_color_input_defaults() {
    let inputs = get_color_inputs_from_picdef_string("{}").unwrap();

    assert_eq!(inputs.n_blocks, 10);
    assert_eq!(inputs.spacing_color_far, 1.0);
    assert_eq!(inputs.spacing_color_near, 1.0);
    assert_eq!(inputs.y_y_input, 0.5);
    assert_eq!(inputs.mand_color, [0.0, 0.0, 0.0]);

    // OBS: Parsing an absent palette currently produces no colors.
    assert_eq!(inputs.n_colors, 0);
    assert!(inputs.colors.is_empty());
    assert!(inputs.hues.is_empty());
}

#[test]
fn test_hues_are_sorted_by_number() {
    // WHY: JSON array ordering must not override hue numbering.
    let json = r#"
    {
        "hues": [
            {"num": 3, "r": 0, "g": 0, "b": 255},
            {"num": 1, "r": 255, "g": 0, "b": 0},
            {"num": 2, "r": 0, "g": 255, "b": 0}
        ]
    }"#;

    let inputs = get_color_inputs_from_picdef_string(json).unwrap();

    assert_eq!(
        inputs.hues,
        vec![
            [1.0, 255.0, 0.0, 0.0],
            [2.0, 0.0, 255.0, 0.0],
            [3.0, 0.0, 0.0, 255.0],
        ]
    );

    assert_eq!(
        inputs.colors,
        vec![[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [0.0, 0.0, 255.0],]
    );
}

#[test]
fn test_palette_count_matches_parsed_hues() {
    let json = r#"
    {
        "hues": [
            {"num": 1, "r": 255, "g": 0, "b": 0},
            {"num": 2, "r": 0, "g": 255, "b": 0}
        ]
    }"#;

    let inputs = get_color_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.n_colors, 2);
    assert_eq!(inputs.n_colors, inputs.colors.len());
    assert_eq!(inputs.n_colors, inputs.hues.len());
}

#[test]
fn test_fractional_color_components_are_preserved() {
    let json = r#"
    {
        "mandColor": {"r": 127.5, "g": 63.25, "b": 191.75},
        "hues": [
            {"num": 1, "r": 25.5, "g": 50.25, "b": 75.75}
        ]
    }"#;

    let inputs = get_color_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.mand_color, [127.5, 63.25, 191.75]);
    assert_eq!(inputs.colors[0], [25.5, 50.25, 75.75]);
}

#[test]
fn test_incomplete_hue_is_skipped() {
    // OBS: The current parser skips incomplete hue definitions.
    let json = r#"
    {
        "hues": [
            {"num": 1, "r": 255, "g": 0, "b": 0},
            {"num": 2, "r": 0, "g": 255}
        ]
    }"#;

    let inputs = get_color_inputs_from_picdef_string(json).unwrap();

    assert_eq!(inputs.n_colors, 1);
    assert_eq!(inputs.colors, vec![[255.0, 0.0, 0.0]]);
}

// === Separation of Shape and Color Inputs ===

#[test]
fn test_shape_parsing_is_independent_of_color_inputs() {
    let first = r#"
    {
        "imageWidth": 800,
        "scale": 2.5,
        "mandColor": {"r": 255, "g": 0, "b": 0}
    }"#;

    let second = r#"
    {
        "imageWidth": 800,
        "scale": 2.5,
        "mandColor": {"r": 0, "g": 0, "b": 255}
    }"#;

    let a = get_shape_inputs_from_picdef_string(first).unwrap();
    let b = get_shape_inputs_from_picdef_string(second).unwrap();

    assert_eq!(a.image_width, b.image_width);
    assert_eq!(a.image_height, b.image_height);
    assert_eq!(a.iterations_max, b.iterations_max);
    assert_eq!(a.scale, b.scale);
    assert_eq!(a.x_center, b.x_center);
    assert_eq!(a.y_center, b.y_center);
    assert_eq!(a.theta, b.theta);
    assert_eq!(a.d_f_iter_min, b.d_f_iter_min);
    assert_eq!(a.r_sq_limit, b.r_sq_limit);
    assert_eq!(a.mand_power_real, b.mand_power_real);
}

#[test]
fn test_color_parsing_is_independent_of_shape_inputs() {
    let first = r#"
    {
        "scale": 2.5,
        "mandColor": {"r": 255, "g": 0, "b": 0}
    }"#;

    let second = r#"
    {
        "scale": 1000.0,
        "mandColor": {"r": 255, "g": 0, "b": 0}
    }"#;

    let a = get_color_inputs_from_picdef_string(first).unwrap();
    let b = get_color_inputs_from_picdef_string(second).unwrap();

    assert_eq!(a.n_blocks, b.n_blocks);
    assert_eq!(a.n_colors, b.n_colors);
    assert_eq!(a.spacing_color_far, b.spacing_color_far);
    assert_eq!(a.spacing_color_near, b.spacing_color_near);
    assert_eq!(a.y_y_input, b.y_y_input);
    assert_eq!(a.mand_color, b.mand_color);
    assert_eq!(a.colors, b.colors);
    assert_eq!(a.hues, b.hues);
}

// === Error Handling ===

#[test]
fn test_malformed_shape_json_returns_error() {
    let result = get_shape_inputs_from_picdef_string("{invalid}");

    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
}

#[test]
fn test_malformed_color_json_returns_error() {
    let result = get_color_inputs_from_picdef_string("{invalid}");

    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
}

#[test]
fn test_empty_json_string_returns_error() {
    assert!(get_shape_inputs_from_picdef_string("").is_err());
    assert!(get_color_inputs_from_picdef_string("").is_err());
}
