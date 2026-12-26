use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    squchanvt_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    squchanvt_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn space_cat_transmission(seed: u32) -> String {
    squchanvt_core::space_cat_transmission(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    squchanvt_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    squchanvt_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    squchanvt_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    squchanvt_core::viewport_tier(width).to_string()
}
