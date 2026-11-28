/* @ts-self-types="./mandart_wasm.d.ts" */

/**
 * Represents color inputs in a WASM-compatible structure
 */
export class JsArtImageColorInputs {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        JsArtImageColorInputsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_jsartimagecolorinputs_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get n_blocks() {
        const ret = wasm.__wbg_get_jsartimagecolorinputs_n_blocks(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get n_colors() {
        const ret = wasm.__wbg_get_jsartimagecolorinputs_n_colors(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get spacing_color_far() {
        const ret = wasm.__wbg_get_jsartimagecolorinputs_spacing_color_far(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get spacing_color_near() {
        const ret = wasm.__wbg_get_jsartimagecolorinputs_spacing_color_near(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get y_y_input() {
        const ret = wasm.__wbg_get_jsartimagecolorinputs_y_y_input(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get mand_color as Float64Array
     * @returns {Float64Array}
     */
    get mand_color() {
        const ret = wasm.jsartimagecolorinputs_mand_color(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} n_blocks
     * @param {number} n_colors
     * @param {number} spacing_color_far
     * @param {number} spacing_color_near
     * @param {number} y_y_input
     * @param {Float64Array} mand_color_js
     * @param {Array<any>} colors_js
     * @param {Array<any>} hues_js
     */
    constructor(n_blocks, n_colors, spacing_color_far, spacing_color_near, y_y_input, mand_color_js, colors_js, hues_js) {
        const ret = wasm.jsartimagecolorinputs_new(n_blocks, n_colors, spacing_color_far, spacing_color_near, y_y_input, mand_color_js, colors_js, hues_js);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        JsArtImageColorInputsFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Set mand_color from Float64Array
     * @param {Float64Array} value
     */
    set mand_color(value) {
        wasm.jsartimagecolorinputs_set_mand_color(this.__wbg_ptr, value);
    }
    /**
     * @param {number} arg0
     */
    set n_blocks(arg0) {
        wasm.__wbg_set_jsartimagecolorinputs_n_blocks(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set n_colors(arg0) {
        wasm.__wbg_set_jsartimagecolorinputs_n_colors(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set spacing_color_far(arg0) {
        wasm.__wbg_set_jsartimagecolorinputs_spacing_color_far(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set spacing_color_near(arg0) {
        wasm.__wbg_set_jsartimagecolorinputs_spacing_color_near(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set y_y_input(arg0) {
        wasm.__wbg_set_jsartimagecolorinputs_y_y_input(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) JsArtImageColorInputs.prototype[Symbol.dispose] = JsArtImageColorInputs.prototype.free;

/**
 * Represents shape inputs in a WASM-compatible structure
 */
export class JsArtImageShapeInputs {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        JsArtImageShapeInputsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_jsartimageshapeinputs_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get d_f_iter_min() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_d_f_iter_min(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get image_height() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_image_height(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get image_width() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_image_width(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get iterations_max() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_iterations_max(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get mand_power_real() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_mand_power_real(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get r_sq_limit() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_r_sq_limit(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get scale() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_scale(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get theta() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_theta(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get x_center() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_x_center(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get y_center() {
        const ret = wasm.__wbg_get_jsartimageshapeinputs_y_center(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} image_width
     * @param {number} image_height
     * @param {number} iterations_max
     * @param {number} scale
     * @param {number} x_center
     * @param {number} y_center
     * @param {number} theta
     * @param {number} r_sq_limit
     * @param {number} mand_power_real
     * @param {number} d_f_iter_min
     */
    constructor(image_width, image_height, iterations_max, scale, x_center, y_center, theta, r_sq_limit, mand_power_real, d_f_iter_min) {
        const ret = wasm.jsartimageshapeinputs_new(image_width, image_height, iterations_max, scale, x_center, y_center, theta, r_sq_limit, mand_power_real, d_f_iter_min);
        this.__wbg_ptr = ret;
        JsArtImageShapeInputsFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} arg0
     */
    set d_f_iter_min(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_d_f_iter_min(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set image_height(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_image_height(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set image_width(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_image_width(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set iterations_max(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_iterations_max(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set mand_power_real(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_mand_power_real(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set r_sq_limit(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_r_sq_limit(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set scale(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_scale(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set theta(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_theta(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set x_center(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_x_center(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set y_center(arg0) {
        wasm.__wbg_set_jsartimageshapeinputs_y_center(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) JsArtImageShapeInputs.prototype[Symbol.dispose] = JsArtImageShapeInputs.prototype.free;

/**
 * **WASM API: Clear the grid cache**
 *
 * This function allows clients to explicitly clear the grid cache,
 * which might be useful for low-memory situations.
 *
 * # Returns
 * * The number of cache entries that were cleared
 * @returns {number}
 */
export function api_clear_grid_cache() {
    const ret = wasm.api_clear_grid_cache();
    return ret >>> 0;
}

/**
 * **WASM API: Compute a Mandelbrot grid from shape inputs**
 *
 * Takes shape inputs from JavaScript and returns a 2D grid of iteration values.
 *
 * # Arguments
 * * `js_inputs` - Shape inputs in JavaScript format
 *
 * # Returns
 * * A 2D array of iteration values as a JsValue
 * @param {any} js_inputs
 * @returns {any}
 */
export function api_get_grid_from_shape_inputs(js_inputs) {
    const ret = wasm.api_get_grid_from_shape_inputs(js_inputs);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * **WASM API: Generate an image directly from shape and color inputs**
 *
 * This function optimizes performance by caching uncolored grids and
 * reusing them when possible.
 *
 * # Arguments
 * * `js_shape_inputs` - Shape inputs in JavaScript format
 * * `js_color_inputs` - Color inputs in JavaScript format
 *
 * # Returns
 * * An image data structure as a JsValue
 * @param {any} js_shape_inputs
 * @param {any} js_color_inputs
 * @returns {any}
 */
export function api_get_image_from_inputs(js_shape_inputs, js_color_inputs) {
    const ret = wasm.api_get_image_from_inputs(js_shape_inputs, js_color_inputs);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * **WASM API: Extract inputs from a PictureDefinition JSON string**
 *
 * This function parses a PictureDefinition JSON string and extracts
 * shape and color inputs for Mandelbrot grid generation.
 *
 * @param {string} picdef_json - The JSON string representing a PictureDefinition
 * @returns {[JsArtImageShapeInputs, JsArtImageColorInputs]} A tuple containing:
 *   - Shape inputs for grid calculation
 *   - Color inputs for grid coloring
 *
 * @example
 * ```javascript
 * const [shapeInputs, colorInputs] = mandart.api_get_inputs_from_picdef_string(jsonString);
 * console.log(shapeInputs.image_width); // Access specific properties
 * ```
 *
 * @remarks
 * - Provides default values if certain JSON fields are missing
 * - Extracts core parameters for Mandelbrot image generation
 * - Converts Swift-generated PictureDefinition JSON to WebAssembly-compatible inputs
 * @param {string} picdef_json
 * @returns {any}
 */
export function api_get_inputs_from_picdef_string(picdef_json) {
    const ptr0 = passStringToWasm0(picdef_json, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.api_get_inputs_from_picdef_string(ptr0, len0);
    return ret;
}

/**
 * Returns version information about the MandArt library
 * @returns {string}
 */
export function api_get_version() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.api_get_version();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Exposes `load_or_compute_default_grid()` to JavaScript.
 * @returns {Float64Array}
 */
export function api_load_or_compute_default_grid() {
    const ret = wasm.api_load_or_compute_default_grid();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

export function init() {
    wasm.init();
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Error_208446807d0d1e30: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_Number_ff192a72a0dcdf6d: function(arg0) {
            const ret = Number(arg0);
            return ret;
        },
        __wbg_String_8564e559799eccda: function(arg0, arg1) {
            const ret = String(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_bigint_get_as_i64_11da4b52cd0aedef: function(arg0, arg1) {
            const v = arg1;
            const ret = typeof(v) === 'bigint' ? v : undefined;
            getDataViewMemory0().setBigInt64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? BigInt(0) : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_boolean_get_4f1baf9a00be3c74: function(arg0) {
            const v = arg0;
            const ret = typeof(v) === 'boolean' ? v : undefined;
            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
        },
        __wbg___wbindgen_debug_string_f249a2a76caa9a55: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_in_3f58a9d3b3a7eed2: function(arg0, arg1) {
            const ret = arg0 in arg1;
            return ret;
        },
        __wbg___wbindgen_is_bigint_5fa10641e039d3ef: function(arg0) {
            const ret = typeof(arg0) === 'bigint';
            return ret;
        },
        __wbg___wbindgen_is_function_741ff2bb612836f5: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_object_8b968c3ab8e96595: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_undefined_be5b34249ff1fc15: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_38d7bfbe4cc84039: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_jsval_loose_eq_b2f214e2e4b30e36: function(arg0, arg1) {
            const ret = arg0 == arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_934b640d0889af78: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_7ce8eee7fd327545: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_call_40b008ba32f73991: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_debug_29e5044b8c3730bb: function(arg0) {
            console.debug(arg0);
        },
        __wbg_done_57e08d0be6e30c02: function(arg0) {
            const ret = arg0.done;
            return ret;
        },
        __wbg_error_757e9472f8410341: function(arg0, arg1) {
            let deferred0_0;
            let deferred0_1;
            try {
                deferred0_0 = arg0;
                deferred0_1 = arg1;
                console.error(getStringFromWasm0(arg0, arg1));
            } finally {
                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
            }
        },
        __wbg_error_d1fc0193610e0e39: function(arg0) {
            console.error(arg0);
        },
        __wbg_get_635eea311fa1a291: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_d7176cfb76d71114: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_index_4b7ea14f5ecf64df: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_unchecked_e6325ad374eff861: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_with_ref_key_fc601247060b7204: function(arg0, arg1) {
            const ret = arg0[arg1];
            return ret;
        },
        __wbg_info_ef9e889444913d2f: function(arg0) {
            console.info(arg0);
        },
        __wbg_instanceof_ArrayBuffer_12cdaa4161423e6b: function(arg0) {
            let result;
            try {
                result = arg0 instanceof ArrayBuffer;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Uint8Array_d7aeb0dcb3108fea: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Uint8Array;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_bcf1376d0d732d08: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_isSafeInteger_1a35ba4d31e71d38: function(arg0) {
            const ret = Number.isSafeInteger(arg0);
            return ret;
        },
        __wbg_iterator_e4c5e8f68ada7b58: function() {
            const ret = Symbol.iterator;
            return ret;
        },
        __wbg_length_186163212ffe79c3: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_5a8bb8abe1e54e15: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_b03a0fabb109b1e9: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_log_ff86bbb34c295e21: function(arg0) {
            console.log(arg0);
        },
        __wbg_new_13de428334042d26: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_37eb45aaf5eeb820: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_bb74001155cb8ca8: function() {
            const ret = new Error();
            return ret;
        },
        __wbg_new_cd4348290afae586: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_from_slice_aaf85a9746711968: function(arg0, arg1) {
            const ret = new Float64Array(getArrayF64FromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_with_length_07edd8a7019b8c30: function(arg0) {
            const ret = new Float64Array(arg0 >>> 0);
            return ret;
        },
        __wbg_next_178c1651c11432b3: function(arg0) {
            const ret = arg0.next;
            return ret;
        },
        __wbg_next_af5ac6a08bb0a717: function() { return handleError(function (arg0) {
            const ret = arg0.next();
            return ret;
        }, arguments); },
        __wbg_prototypesetcall_13162965d1fe7aa3: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_set_59dc36dce85e2698: function(arg0, arg1, arg2) {
            arg0.set(getArrayF64FromWasm0(arg1, arg2));
        },
        __wbg_set_d2d33b52458e984a: function(arg0, arg1, arg2) {
            arg0[arg1 >>> 0] = arg2;
        },
        __wbg_set_e4b9a833d288759a: function(arg0, arg1, arg2) {
            arg0[arg1] = arg2;
        },
        __wbg_stack_575c4e0918581b9c: function(arg0, arg1) {
            const ret = arg1.stack;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg_valueOf_6db341d77a0b1da4: function(arg0) {
            const ret = arg0.valueOf();
            return ret;
        },
        __wbg_value_e0f328965e184931: function(arg0) {
            const ret = arg0.value;
            return ret;
        },
        __wbg_warn_228ff2257384d295: function(arg0) {
            console.warn(arg0);
        },
        __wbindgen_generic_0000000000000001: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0) {
            // Cast intrinsic for `U64 -> Externref`.
            const ret = BigInt.asUintN(64, arg0);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./mandart_wasm_bg.js": import0,
    };
}

const JsArtImageColorInputsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_jsartimagecolorinputs_free(ptr, 1));
const JsArtImageShapeInputsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_jsartimageshapeinputs_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('mandart_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
