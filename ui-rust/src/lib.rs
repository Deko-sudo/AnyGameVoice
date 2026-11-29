use wasm_bindgen::prelude::*;

mod cast;
mod dialogue;
mod dom;
mod dubbing;
mod material_select;
mod navigation;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    material_select::mount_material_selects()
}
