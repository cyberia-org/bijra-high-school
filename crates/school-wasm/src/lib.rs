use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn programs_json(category: &str, query: &str) -> String {
    school_core::programs_json(category, query)
}

#[wasm_bindgen]
pub fn checklist_summary_json(ids_csv: &str) -> String {
    school_core::checklist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    school_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    school_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn listing_meta_json() -> String {
    school_core::listing_meta_json()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    school_core::MAPS_URL.to_string()
}
