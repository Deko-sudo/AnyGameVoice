use wasm_bindgen::prelude::*;

mod material_select;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    material_select::mount_material_selects()
}
