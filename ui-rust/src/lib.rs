use wasm_bindgen::prelude::*;

mod automatic;
mod cast;
mod dialogue;
mod dom;
mod dubbing;
mod material_select;
mod navigation;
mod picker;
mod player;
mod project;
mod project_io;
mod setup;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    material_select::mount_material_selects()
}
