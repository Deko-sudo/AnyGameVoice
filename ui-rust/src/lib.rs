use wasm_bindgen::prelude::*;

mod appearance;
mod automatic;
mod cast;
mod color_scheme;
mod dialogue;
mod dom;
mod dubbing;
mod jobs;
mod material_select;
mod models;
mod navigation;
mod network;
mod picker;
mod player;
mod project;
mod project_io;
mod setup;
mod studio;
mod theme_catalog;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    appearance::mount_appearance()?;
    material_select::mount_material_selects()?;
    if let Some(root) = dom::doc().document_element() {
        root.remove_attribute("data-ui-loading")?;
    }
    Ok(())
}

#[wasm_bindgen]
pub async fn boot_studio() -> Result<(), JsValue> {
    studio::mount_studio()?;
    models::mount_models()?;
    jobs::mount_jobs()?;
    project_io::mount_project_io()?;
    setup::mount_setup()?;
    automatic::mount_automatic()?;
    player::mount_player()?;
    picker::mount_picker()?;
    cast::mount_cast()?;
    dialogue::mount_dialogue()?;
    navigation::mount_navigation()?;
    dubbing::mount_dubbing()?;
    studio::initialize_studio().await
}
