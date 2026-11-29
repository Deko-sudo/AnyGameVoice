use std::cell::{Cell, RefCell};
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};
use web_sys::{Event, EventTarget, HtmlElement};

thread_local! {
    static MOUNTED: Cell<bool> = const { Cell::new(false) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}
struct Listener {
    target: EventTarget,
    callback: Closure<dyn FnMut(Event)>,
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback("click", self.callback.as_ref().unchecked_ref());
    }
}

/// Navigation is implemented here; the compatibility bridge updates the remaining JS project state.
#[wasm_bindgen]
pub fn set_navigation_tab(tab: &str) -> Result<(), JsValue> {
    let window =
        web_sys::window().ok_or_else(|| JsValue::from_str("Studio window is unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("Studio document is unavailable"))?;
    let names = ["dialogue", "voices", "jobs", "research"];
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
    let bridge = js_sys::Reflect::get(&window, &"agvStudioNavigation".into())?;
    let update =
        js_sys::Reflect::get(&bridge, &"setTabState".into())?.dyn_into::<js_sys::Function>()?;
    update.call1(&bridge, &tab.into())?;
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

#[wasm_bindgen]
pub fn mount_navigation() -> Result<(), JsValue> {
    if MOUNTED.with(Cell::get) {
        return Ok(());
    }
    let result = (|| {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or_else(|| JsValue::from_str("Studio document is unavailable"))?;
        for name in ["dialogue", "voices", "jobs", "research"] {
            let target: EventTarget = document
                .query_selector(&format!("[data-tab=\"{name}\"]"))?
                .ok_or_else(|| JsValue::from_str(&format!("Missing {name} tab")))?
                .unchecked_into();
            let callback = Closure::wrap(Box::new(move |_: Event| {
                if let Err(error) = set_navigation_tab(name) {
                    web_sys::console::error_1(&error);
                }
            }) as Box<dyn FnMut(Event)>);
            target.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
            LISTENERS.with(|listeners| listeners.borrow_mut().push(Listener { target, callback }));
        }
        Ok(())
    })();
    if result.is_ok() {
        MOUNTED.with(|mounted| mounted.set(true));
    } else {
        LISTENERS.with(|listeners| listeners.borrow_mut().clear());
    }
    result
}
