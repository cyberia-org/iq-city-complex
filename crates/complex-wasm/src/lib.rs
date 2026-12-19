use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn places_json(category: &str) -> String {
    complex_core::places_json(category)
}

#[wasm_bindgen]
pub fn place_count() -> usize {
    complex_core::place_count()
}

#[wasm_bindgen]
pub fn address() -> String {
    complex_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn complex_name() -> String {
    complex_core::NAME.to_string()
}
