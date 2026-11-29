use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, Event, EventInit, HtmlButtonElement, HtmlElement, HtmlOptionElement,
    HtmlSelectElement, KeyboardEvent, MutationObserver, MutationObserverInit,
};

struct Select {
    original: HtmlSelectElement,
    button: HtmlButtonElement,
    menu: HtmlElement,
    value: HtmlElement,
    typed: RefCell<(String, f64)>,
    was_hidden: bool,
}

thread_local! {
    static CONTROLS: RefCell<Vec<Rc<Select>>> = const { RefCell::new(Vec::new()) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
    static OBSERVERS: RefCell<Vec<Observer>> = const { RefCell::new(Vec::new()) };
    static SYNC_CALLBACK: RefCell<Option<Closure<dyn FnMut()>>> = const { RefCell::new(None) };
    static PREVIOUS_SYNC: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    static MOUNTED: Cell<bool> = const { Cell::new(false) };
}

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

fn attr(element: &Element, name: &str, value: &str) {
    let _ = element.set_attribute(name, value);
}

fn js_method(element: &Element, name: &str) {
    if let Ok(value) = js_sys::Reflect::get(element, &JsValue::from_str(name)) {
        if let Some(function) = value.dyn_ref::<js_sys::Function>() {
            let _ = function.call0(element);
        }
    }
}

fn sync(control: &Select) {
    control.button.set_disabled(control.original.disabled());
    let options = control.original.options();
    let selected = control.original.selected_index();
    let text = u32::try_from(selected)
        .ok()
        .and_then(|i| options.item(i))
        .and_then(|node| node.text_content())
        .unwrap_or_else(|| "Выберите значение".into());
    control.value.set_text_content(Some(&text));
    control.menu.set_text_content(None);
    for i in 0..options.length() {
        let Some(option) = options
            .item(i)
            .and_then(|v| v.dyn_into::<HtmlOptionElement>().ok())
        else {
            continue;
        };
        let item: HtmlButtonElement = document()
            .create_element("button")
            .unwrap()
            .unchecked_into();
        item.set_type("button");
        item.set_class_name("material-select-option");
        item.set_disabled(option.disabled());
        item.set_tab_index(-1);
        attr(&item, "role", "option");
        attr(&item, "data-index", &i.to_string());
        attr(
            &item,
            "aria-selected",
            if option.selected() { "true" } else { "false" },
        );
        let label = document().create_element("span").unwrap();
        label.set_text_content(option.text_content().as_deref());
        let check = document().create_element("span").unwrap();
        check.set_class_name("material-select-check");
        attr(&check, "aria-hidden", "true");
        check.set_text_content(Some("✓"));
        let _ = item.append_child(&label);
        let _ = item.append_child(&check);
        let _ = control.menu.append_child(&item);
    }
}

fn position(control: &Select) {
    let window = web_sys::window().unwrap();
    let rect = control.button.get_bounding_client_rect();
    let vw = window.inner_width().unwrap().as_f64().unwrap();
    let vh = window.inner_height().unwrap().as_f64().unwrap();
    let width = rect.width().max(260.0).min(vw - 24.0);
    let below = vh - rect.bottom() - 12.0;
    let above = rect.top() - 12.0;
    let down = below >= 336.0 || below >= above;
    let height = (if down { below } else { above } - 6.0).clamp(0.0, 336.0);
    let left = rect.left().min(vw - width - 12.0).max(12.0);
    let top = if down {
        rect.bottom() + 6.0
    } else {
        (rect.top() - height - 6.0).max(12.0)
    };
    let style = control.menu.style();
    let _ = style.set_property("width", &format!("{width}px"));
    let _ = style.set_property("max-height", &format!("{height}px"));
    let _ = style.set_property("left", &format!("{left}px"));
    let _ = style.set_property("top", &format!("{top}px"));
}

fn focus_option(control: &Select, mode: i32) {
    let list = control
        .menu
        .query_selector_all("[role=option]:not(:disabled)")
        .unwrap();
    let count = list.length() as i32;
    if count == 0 {
        return;
    }
    let active = document().active_element();
    let mut focused = -1;
    let mut selected = 0;
    for i in 0..count {
        let item: Element = list.item(i as u32).unwrap().unchecked_into();
        if active.as_ref() == Some(&item) {
            focused = i;
        }
        if item.get_attribute("aria-selected").as_deref() == Some("true") {
            selected = i;
        }
    }
    let index = match mode {
        2 => 0,
        -2 => count - 1,
        _ if focused < 0 => selected,
        _ => (focused + mode + count) % count,
    };
    if let Some(item) = list
        .item(index as u32)
        .and_then(|v| v.dyn_into::<HtmlElement>().ok())
    {
        let _ = item.focus();
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        item.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

struct Listener {
    target: web_sys::EventTarget,
    name: &'static str,
    callback: Closure<dyn FnMut(Event)>,
    capture: bool,
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_ref().unchecked_ref(),
            self.capture,
        );
    }
}

struct Observer {
    observer: MutationObserver,
    _callback: Closure<dyn FnMut(JsValue, MutationObserver)>,
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn listen(
    target: &web_sys::EventTarget,
    name: &'static str,
    capture: bool,
    f: impl FnMut(Event) + 'static,
) -> Result<(), JsValue> {
    let callback = Closure::<dyn FnMut(Event)>::new(f);
    target.add_event_listener_with_callback_and_bool(
        name,
        callback.as_ref().unchecked_ref(),
        capture,
    )?;
    LISTENERS.with(|listeners| {
        listeners.borrow_mut().push(Listener {
            target: target.clone(),
            name,
            callback,
            capture,
        })
    });
    Ok(())
}

fn on(
    target: &web_sys::EventTarget,
    name: &'static str,
    f: impl FnMut(Event) + 'static,
) -> Result<(), JsValue> {
    listen(target, name, false, f)
}

fn create(id: &str, label: &str) -> Result<(), JsValue> {
    let doc = document();
    let select: HtmlSelectElement = doc
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("Missing select: {id}")))?
        .dyn_into()?;
    let menu: HtmlElement = doc.create_element("div")?.unchecked_into();
    if !js_sys::Reflect::has(&menu, &JsValue::from_str("showPopover")).unwrap_or(false) {
        return Ok(());
    }
    let button: HtmlButtonElement = doc.create_element("button")?.unchecked_into();
    button.set_type("button");
    button.set_class_name("material-select-trigger");
    attr(&button, "aria-label", label);
    attr(&button, "aria-haspopup", "listbox");
    attr(&button, "aria-expanded", "false");
    attr(&button, "aria-controls", &format!("{id}-menu"));
    let value: HtmlElement = doc.create_element("span").unwrap().unchecked_into();
    value.set_class_name("material-select-value");
    let arrow = doc.create_element("span").unwrap();
    arrow.set_class_name("material-select-arrow");
    attr(&arrow, "aria-hidden", "true");
    let _ = button.append_child(&value);
    let _ = button.append_child(&arrow);
    menu.set_id(&format!("{id}-menu"));
    menu.set_class_name("material-select-menu");
    attr(&menu, "popover", "auto");
    attr(&menu, "role", "listbox");
    attr(&menu, "aria-label", label);
    let was_hidden = select.hidden();
    let control = Rc::new(Select {
        original: select,
        button,
        menu,
        value,
        typed: RefCell::new((String::new(), 0.0)),
        was_hidden,
    });
    CONTROLS.with(|controls| controls.borrow_mut().push(Rc::clone(&control)));
    control
        .original
        .parent_node()
        .ok_or_else(|| JsValue::from_str("Select has no parent."))?
        .insert_before(&control.button, control.original.next_sibling().as_ref())?;
    doc.body()
        .ok_or_else(|| JsValue::from_str("Document has no body."))?
        .append_child(&control.menu)?;
    control.original.set_hidden(true);
    sync(&control);

    let c = Rc::clone(&control);
    on(&control.button, "click", move |_| {
        sync(&c);
        position(&c);
        js_method(&c.menu, "showPopover");
        position(&c);
        focus_option(&c, 0);
    })?;
    let c = Rc::clone(&control);
    on(&control.button, "keydown", move |event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        if key.key() == "ArrowDown" || key.key() == "ArrowUp" {
            event.prevent_default();
            sync(&c);
            position(&c);
            js_method(&c.menu, "showPopover");
            position(&c);
            focus_option(&c, 0);
        }
    })?;
    let c = Rc::clone(&control);
    on(&control.menu, "toggle", move |_| {
        attr(
            &c.button,
            "aria-expanded",
            if c.menu.matches(":popover-open").unwrap_or(false) {
                "true"
            } else {
                "false"
            },
        );
    })?;
    let c = Rc::clone(&control);
    on(&control.menu, "click", move |event| {
        let Some(target) = event.target().and_then(|v| v.dyn_into::<Element>().ok()) else {
            return;
        };
        let Some(item) = target.closest("[data-index]").ok().flatten() else {
            return;
        };
        let Some(index) = item
            .get_attribute("data-index")
            .and_then(|v| v.parse::<i32>().ok())
        else {
            return;
        };
        c.original.set_selected_index(index);
        let init = EventInit::new();
        init.set_bubbles(true);
        for kind in ["input", "change"] {
            let _ = c
                .original
                .dispatch_event(&Event::new_with_event_init_dict(kind, &init).unwrap());
        }
        js_method(&c.menu, "hidePopover");
        let _ = c.button.focus();
    })?;
    let c = Rc::clone(&control);
    on(&control.menu, "keydown", move |event| {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        match key.key().as_str() {
            "ArrowDown" => {
                event.prevent_default();
                focus_option(&c, 1);
            }
            "ArrowUp" => {
                event.prevent_default();
                focus_option(&c, -1);
            }
            "Home" => {
                event.prevent_default();
                focus_option(&c, 2);
            }
            "End" => {
                event.prevent_default();
                focus_option(&c, -2);
            }
            "Escape" => {
                event.prevent_default();
                js_method(&c.menu, "hidePopover");
                let _ = c.button.focus();
            }
            "Tab" => {
                js_method(&c.menu, "hidePopover");
                let _ = c.button.focus();
            }
            value
                if value.chars().count() == 1
                    && !key.ctrl_key()
                    && !key.meta_key()
                    && !key.alt_key() =>
            {
                let now = js_sys::Date::now();
                let mut typed = c.typed.borrow_mut();
                if now - typed.1 > 700.0 {
                    typed.0.clear();
                }
                typed.0.push_str(&value.to_lowercase());
                typed.1 = now;
                let list = c
                    .menu
                    .query_selector_all("[role=option]:not(:disabled)")
                    .unwrap();
                for i in 0..list.length() {
                    if let Some(item) = list.item(i).and_then(|v| v.dyn_into::<HtmlElement>().ok())
                    {
                        if item
                            .text_content()
                            .unwrap_or_default()
                            .trim()
                            .to_lowercase()
                            .starts_with(&typed.0)
                        {
                            event.prevent_default();
                            let _ = item.focus();
                            let options = web_sys::ScrollIntoViewOptions::new();
                            options.set_block(web_sys::ScrollLogicalPosition::Nearest);
                            item.scroll_into_view_with_scroll_into_view_options(&options);
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    })?;
    let c = Rc::clone(&control);
    let observer_callback =
        Closure::<dyn FnMut(JsValue, MutationObserver)>::new(move |_, _| sync(&c));
    let observer = MutationObserver::new(observer_callback.as_ref().unchecked_ref())?;
    let options = MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    options.set_attributes(true);
    observer.observe_with_options(&control.original, &options)?;
    OBSERVERS.with(|observers| {
        observers.borrow_mut().push(Observer {
            observer,
            _callback: observer_callback,
        })
    });
    Ok(())
}

#[wasm_bindgen]
pub fn sync_material_selects() {
    CONTROLS.with(|controls| {
        for control in controls.borrow().iter() {
            sync(control);
        }
    });
}

#[wasm_bindgen]
pub fn mount_material_selects() -> Result<(), JsValue> {
    if MOUNTED.with(|mounted| mounted.replace(true)) {
        return Ok(());
    }
    let result = mount();
    if result.is_err() {
        unmount_material_selects();
    }
    result
}

fn mount() -> Result<(), JsValue> {
    create("dub-direction", "Язык перевода")?;
    create("dub-provider", "Переводчик")?;
    create("dub-format", "Формат API")?;
    let callback = Closure::<dyn FnMut()>::new(sync_material_selects);
    let window = web_sys::window().unwrap();
    let name = JsValue::from_str("syncMaterialSelects");
    let previous = if js_sys::Reflect::has(&window, &name)? {
        Some(js_sys::Reflect::get(&window, &name)?)
    } else {
        None
    };
    if !js_sys::Reflect::set(
        &web_sys::window().unwrap(),
        &JsValue::from_str("syncMaterialSelects"),
        callback.as_ref(),
    )? {
        return Err(JsValue::from_str(
            "Could not register select synchronization.",
        ));
    }
    PREVIOUS_SYNC.with(|stored| *stored.borrow_mut() = previous);
    SYNC_CALLBACK.with(|stored| *stored.borrow_mut() = Some(callback));
    let window = web_sys::window().unwrap();
    on(&window, "resize", |_| {
        CONTROLS.with(|controls| {
            for c in controls.borrow().iter() {
                if c.menu.matches(":popover-open").unwrap_or(false) {
                    position(c);
                }
            }
        })
    })?;
    listen(&document(), "scroll", true, |event: Event| {
        CONTROLS.with(|controls| {
            for control in controls.borrow().iter() {
                if !control.menu.matches(":popover-open").unwrap_or(false) {
                    continue;
                }
                let target = event
                    .target()
                    .and_then(|value| value.dyn_into::<web_sys::Node>().ok());
                if target
                    .as_ref()
                    .is_none_or(|node| !control.menu.contains(Some(node)))
                {
                    position(control);
                }
            }
        });
    })?;
    Ok(())
}

#[wasm_bindgen]
pub fn unmount_material_selects() {
    if !MOUNTED.with(|mounted| mounted.replace(false)) {
        return;
    }
    LISTENERS.with(|listeners| listeners.borrow_mut().clear());
    OBSERVERS.with(|observers| observers.borrow_mut().clear());
    CONTROLS.with(|controls| {
        for control in controls.borrow_mut().drain(..) {
            let active = document().active_element();
            let had_focus = active.as_ref().is_some_and(|element| {
                element == control.button.as_ref() || control.menu.contains(Some(element))
            });
            control.button.remove();
            control.menu.remove();
            control.original.set_hidden(control.was_hidden);
            if had_focus && !control.was_hidden {
                let _ = control.original.focus();
            }
        }
    });
    let window = web_sys::window().unwrap();
    let name = JsValue::from_str("syncMaterialSelects");
    SYNC_CALLBACK.with(|stored| {
        if let Some(callback) = stored.borrow().as_ref() {
            let current = js_sys::Reflect::get(&window, &name).ok();
            if current
                .as_ref()
                .is_some_and(|value| js_sys::Object::is(value, callback.as_ref()))
            {
                PREVIOUS_SYNC.with(|previous| {
                    if let Some(value) = previous.borrow().as_ref() {
                        let _ = js_sys::Reflect::set(&window, &name, value);
                    } else {
                        let _ = js_sys::Reflect::delete_property(&window, &name);
                    }
                });
            }
        }
    });
    PREVIOUS_SYNC.with(|stored| *stored.borrow_mut() = None);
    SYNC_CALLBACK.with(|stored| *stored.borrow_mut() = None);
}
