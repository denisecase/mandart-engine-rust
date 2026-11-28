//! `api_get_inputs_from_picdef_string.rs` - Extracts inputs from PicDef JSON

use log::info;

use wasm_bindgen::prelude::*;

// WHY: Use the core parser as the single source of truth
//      for picture definition interpretation.
use mandart_core::{get_color_inputs_from_picdef_string, get_shape_inputs_from_picdef_string};

use crate::api_types::{JsArtImageColorInputs, JsArtImageShapeInputs};

#[wasm_bindgen]
pub fn api_get_inputs_from_picdef_string(picdef_json: String) -> JsValue {
    info!("WASM: Parsing PictureDefinition from JSON string");

    // WHY: Share parsing logic with the native computational engine.
    // REQ: Native and WASM interpretation MUST be equivalent.
    let rust_shape_inputs =
        get_shape_inputs_from_picdef_string(&picdef_json).expect("Failed to parse shape inputs");

    let rust_color_inputs =
        get_color_inputs_from_picdef_string(&picdef_json).expect("Failed to parse color inputs");

    // WHY: Convert core structures into WASM-compatible structures
    //      without changing their values or ordering.
    let shape_inputs = JsArtImageShapeInputs::from_rust(&rust_shape_inputs);

    let color_inputs = JsArtImageColorInputs::from_rust(&rust_color_inputs);

    // Return the existing JavaScript-compatible representation.
    serde_wasm_bindgen::to_value(&(shape_inputs, color_inputs))
        .expect("Failed to serialize picture definition inputs")
}
