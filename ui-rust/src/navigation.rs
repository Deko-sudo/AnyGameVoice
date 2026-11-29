use wasm_bindgen::{prelude::*, JsCast};
use web_sys::HtmlElement;

/// Updates presentation only. The studio keeps ownership of the selected tab.
#[wasm_bindgen]
pub fn set_navigation_tab(tab: &str) -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("Studio document is unavailable"))?;
    let names = ["dialogue", "voices", "jobs", "research"];
    // Check the complete component before making changes; JavaScript can fall back on error.
    let mut views = Vec::with_capacity(names.len());
    for name in names {
        let panel = document
            .get_element_by_id(&format!("{name}-panel"))
            .ok_or_else(|| JsValue::from_str(&format!("Missing {name} panel")))?
            .dyn_into::<HtmlElement>()?;
        let button = document
            .query_selector(&format!("[data-tab=\"{name}\"]"))?
            .ok_or_else(|| JsValue::from_str(&format!("Missing {name} tab")))?;
        views.push((name, panel, button));
    }
    for (name, panel, button) in views {
        let selected = name == tab;
        panel.set_hidden(!selected);
        button.class_list().toggle_with_force("active", selected)?;
        if selected {
            button.set_attribute("aria-current", "page")?;
        } else {
            button.remove_attribute("aria-current")?;
        }
    }
    Ok(())
}
