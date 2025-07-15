use wasm_bindgen::JsCast;
use web_sys;
#[derive(Serialize, Deserialize)]
pub struct MapEntry {
    pub key: u32,
    pub value: String,
}
use bincode::serde::Compat;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

mod utils;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet() {
    unsafe {
        alert("Hello, hello-wasm!");
    }
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[derive(Serialize, Deserialize)]
pub struct MyStruct {
    pub x: u32,
    pub y: u32,
    pub set: BTreeMap<u32, String>,
}

#[wasm_bindgen]
pub fn serialize_struct(x: u32, y: u32, set: JsValue) -> Result<Vec<u8>, JsValue> {
    // Expecting set as a JS array of objects: [{key: u32, value: String}, ...]
    let vec: Vec<MapEntry> = serde_wasm_bindgen::from_value(set)
        .map_err(|e| JsValue::from_str(&format!("serde_wasm_bindgen error: {}", e)))?;
    let set: BTreeMap<u32, String> = vec.into_iter().map(|e| (e.key, e.value)).collect();
    let my = MyStruct { x, y, set };
    bincode::encode_to_vec(Compat(&my), bincode::config::standard())
        .map_err(|e| JsValue::from_str(&format!("bincode error: {}", e)))
}

#[wasm_bindgen]
pub fn deserialize_struct(bytes: &[u8]) -> Result<JsValue, JsValue> {
    let (obj, _): (MyStruct, _) =
        bincode::serde::borrow_decode_from_slice(bytes, bincode::config::standard())
            .map_err(|e| JsValue::from_str(&format!("bincode error: {}", e)))?;
    // Convert set to array of {key, value}
    // Return set as an array of {key, value} objects
    let set_vec = js_sys::Array::new();
    for (key, value) in obj.set {
        let entry = js_sys::Object::new();
        js_sys::Reflect::set(
            &entry,
            &JsValue::from_str("key"),
            &JsValue::from_f64(key as f64),
        )
        .unwrap();
        js_sys::Reflect::set(
            &entry,
            &JsValue::from_str("value"),
            &JsValue::from_str(&value),
        )
        .unwrap();
        set_vec.push(&entry);
    }
    let result = js_sys::Object::new();
    js_sys::Reflect::set(
        &result,
        &JsValue::from_str("x"),
        &JsValue::from_f64(obj.x as f64),
    )
    .unwrap();
    js_sys::Reflect::set(
        &result,
        &JsValue::from_str("y"),
        &JsValue::from_f64(obj.y as f64),
    )
    .unwrap();
    js_sys::Reflect::set(&result, &JsValue::from_str("set"), &set_vec).unwrap();
    Ok(JsValue::from(result))
}
