//! Offline palettes, user themes and synchronized appearance preferences.
use crate::{
    color_scheme,
    dom::{by_id, doc, node, Listener},
    project::{get, object, text},
    theme_catalog,
};
use js_sys::{Array, Reflect};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    Element, HtmlDialogElement, HtmlElement, HtmlFormElement, HtmlInputElement, MouseEvent,
    StorageEvent,
};

const KEY: &str = "anygamevoice.appearance.v1";
#[derive(Clone)]
struct Theme {
    id: String,
    name: String,
    seed: String,
    description: String,
}
struct Appearance {
    theme: String,
    mode: String,
    custom: Vec<Theme>,
    storage: bool,
    listeners: Vec<Listener>,
    colors: BTreeMap<(String, bool, bool), Vec<(String, String)>>,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: "iris".into(),
            mode: "system".into(),
            custom: vec![],
            storage: true,
            listeners: vec![],
            colors: BTreeMap::new(),
        }
    }
}
thread_local! {static STATE:RefCell<Appearance>=RefCell::new(Appearance::default());}
fn read<T>(f: impl FnOnce(&Appearance) -> T) -> T {
    STATE.with(|s| f(&s.borrow()))
}
fn write<T>(f: impl FnOnce(&mut Appearance) -> T) -> T {
    STATE.with(|s| f(&mut s.borrow_mut()))
}
fn themes() -> Vec<Theme> {
    theme_catalog::THEMES
        .iter()
        .map(|(id, name, seed, description)| Theme {
            id: (*id).into(),
            name: (*name).into(),
            seed: (*seed).into(),
            description: (*description).into(),
        })
        .chain(read(|s| s.custom.clone()))
        .collect()
}
fn value(id: &str) -> Result<HtmlInputElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn label(id: &str, s: &str) -> Result<(), JsValue> {
    by_id(id)?.set_text_content(Some(s));
    Ok(())
}
fn hide(id: &str, hidden: bool) -> Result<(), JsValue> {
    by_id(id)?.dyn_into::<HtmlElement>()?.set_hidden(hidden);
    Ok(())
}
fn selected() -> Theme {
    let id = read(|s| s.theme.clone());
    themes().into_iter().find(|t| t.id == id).unwrap()
}
fn colors(theme: &Theme, dark: bool) -> Result<Vec<(String, String)>, JsValue> {
    let key = (theme.seed.clone(), dark, theme.id == "graphite");
    if let Some(colors) = read(|s| s.colors.get(&key).cloned()) {
        return Ok(colors);
    }
    let roles = color_scheme::colors(&theme.seed, dark, theme.id == "graphite")
        .map_err(|e| JsValue::from_str(&e))?;
    write(|s| s.colors.insert(key, roles.clone()));
    Ok(roles)
}
fn paint(element: &Element, theme: &Theme, dark: bool) -> Result<(), JsValue> {
    let style = element.unchecked_ref::<HtmlElement>().style();
    let custom = theme.id.starts_with("user-");
    for (role, color) in colors(theme, dark)? {
        let property = format!("--md-{role}");
        if custom {
            style.set_property(&property, &color)?;
        } else {
            style.remove_property(&property)?;
        }
    }
    Ok(())
}
fn dark() -> bool {
    let mode = read(|s| s.mode.clone());
    mode == "dark"
        || (mode == "system"
            && web_sys::window()
                .unwrap()
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
                .is_some_and(|q| q.matches()))
}
fn apply() -> Result<(), JsValue> {
    let dark = dark();
    let root = doc().document_element().ok_or("Missing document root")?;
    let theme = selected();
    root.set_attribute("data-theme", &theme.id)?;
    root.set_attribute("data-mode", if dark { "dark" } else { "light" })?;
    paint(&root, &theme, dark)?;
    if let Some(meta) = doc().query_selector("meta[name=theme-color]")? {
        if let Some((_, surface)) = colors(&theme, dark)?.iter().find(|(k, _)| k == "surface") {
            meta.set_attribute("content", surface)?;
        }
    }
    Ok(())
}
fn catalog(value: &JsValue) {
    let mut seen = BTreeSet::new();
    let custom = if Array::is_array(value) {
        Array::from(value)
            .iter()
            .filter_map(|r| {
                let id = text(&r, "id");
                let seed = text(&r, "seed");
                let name = text(&r, "name");
                let tail = id.strip_prefix("user-")?;
                if tail.len() != 36
                    || !tail
                        .chars()
                        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c) || c == '-')
                    || seed.len() != 7
                    || !seed.starts_with('#')
                    || !seed[1..].chars().all(|c| c.is_ascii_hexdigit())
                    || name.trim().is_empty()
                    || name.encode_utf16().count() > 48
                    || !seen.insert(id.clone())
                {
                    return None;
                }
                Some(Theme {
                    id,
                    name,
                    seed,
                    description: "Пользовательская тема".into(),
                })
            })
            .collect()
    } else {
        vec![]
    };
    write(|s| s.custom = custom);
}
fn normalize(theme: String, mode: String) {
    let theme = if themes().iter().any(|t| t.id == theme) {
        theme
    } else {
        "iris".into()
    };
    let mode = if ["system", "light", "dark"].contains(&mode.as_str()) {
        mode
    } else {
        "system".into()
    };
    write(|s| {
        s.theme = theme;
        s.mode = mode;
    });
}
fn load() {
    let stored = web_sys::window()
        .unwrap()
        .local_storage()
        .and_then(|s| s.ok_or_else(|| JsValue::from_str("Storage unavailable")))
        .and_then(|s| s.get_item(KEY));
    let Ok(stored) = stored else {
        write(|s| s.storage = false);
        normalize("iris".into(), "system".into());
        return;
    };
    let parsed = js_sys::JSON::parse(stored.as_deref().unwrap_or("null"));
    if let Ok(value) = parsed {
        catalog(&get(&value, "custom"));
        normalize(text(&value, "theme"), text(&value, "mode"));
    } else {
        normalize("iris".into(), "system".into());
    }
}
fn save() -> Result<(), JsValue> {
    let custom = Array::new();
    for t in read(|s| s.custom.clone()) {
        custom.push(&object(&[
            ("id", t.id.into()),
            ("name", t.name.into()),
            ("seed", t.seed.into()),
        ])?);
    }
    let data = object(&[
        ("theme", read(|s| s.theme.clone()).into()),
        ("mode", read(|s| s.mode.clone()).into()),
        ("custom", custom.into()),
    ])?;
    let result = web_sys::window()
        .unwrap()
        .local_storage()
        .and_then(|s| s.ok_or_else(|| JsValue::from_str("Storage unavailable")))
        .and_then(|s| s.set_item(KEY, &String::from(js_sys::JSON::stringify(&data)?)));
    write(|s| s.storage = result.is_ok());
    Ok(())
}
fn render_catalog() -> Result<(), JsValue> {
    let grid = by_id("theme-grid")?;
    grid.set_text_content(None);
    let all = themes();
    label("palette-count", &all.len().to_string())?;
    for t in all {
        let label = node(&grid, "label", "theme-option", "")?;
        label.set_attribute("data-palette", &t.id)?;
        label.set_attribute("title", &t.description)?;
        let input = node(&label, "input", "", "")?;
        input.set_attribute("type", "radio")?;
        input.set_attribute("name", "studio-palette")?;
        input.set_attribute("value", &t.id)?;
        let preview = node(&label, "span", "theme-swatch", "")?;
        preview.set_attribute("aria-hidden", "true")?;
        for part in [
            "swatch-rail",
            "swatch-content",
            "swatch-action",
            "swatch-check",
        ] {
            node(
                &preview,
                "span",
                part,
                if part == "swatch-check" { "✓" } else { "" },
            )?;
        }
        node(&label, "span", "theme-name", &t.name)?;
    }
    Ok(())
}
fn filter() -> Result<(), JsValue> {
    let query = value("theme-search")?.value().trim().to_lowercase();
    let all = themes();
    let children = by_id("theme-grid")?.children();
    let mut visible = 0;
    for i in 0..children.length() {
        if let Some(e) = children.item(i) {
            let id = e.get_attribute("data-palette").unwrap_or_default();
            if let Some(t) = all.iter().find(|t| t.id == id) {
                let matches = format!("{} {} {}", t.name, t.description, t.id)
                    .to_lowercase()
                    .contains(&query);
                e.unchecked_ref::<HtmlElement>().set_hidden(!matches);
                if matches {
                    visible += 1;
                }
            }
        }
    }
    hide("theme-search-empty", visible > 0)
}
fn sync() -> Result<(), JsValue> {
    let theme = selected();
    for selector in ["#theme-grid input", "[name=studio-mode]"] {
        let nodes = doc().query_selector_all(selector)?;
        for i in 0..nodes.length() {
            if let Some(n) = nodes.item(i) {
                let input = n.dyn_into::<HtmlInputElement>()?;
                input.set_checked(
                    input.value()
                        == read(|s| {
                            if selector == "#theme-grid input" {
                                s.theme.clone()
                            } else {
                                s.mode.clone()
                            }
                        }),
                );
            }
        }
    }
    let nodes = doc().query_selector_all("#theme-grid [data-palette^=user-]")?;
    let all = themes();
    for i in 0..nodes.length() {
        if let Some(n) = nodes.item(i) {
            let e = n.dyn_into::<Element>()?;
            if let Some(t) = all
                .iter()
                .find(|t| Some(t.id.clone()) == e.get_attribute("data-palette"))
            {
                paint(&e, t, dark())?;
            }
        }
    }
    hide("custom-theme-remove", !theme.id.starts_with("user-"))?;
    label("appearance-current", &theme.name)?;
    by_id("appearance-button")?
        .set_attribute("aria-label", &format!("Оформление: {}", theme.name))?;
    label(
        "appearance-summary",
        &format!(
            "{} · {}{}",
            theme.name,
            if dark() {
                "Тёмная"
            } else {
                "Светлая"
            },
            if read(|s| s.mode == "system") {
                " · Как в системе"
            } else {
                ""
            }
        ),
    )?;
    label(
        "appearance-status",
        if read(|s| s.storage) {
            "Выбор сохраняется на этом устройстве."
        } else {
            "Хранилище браузера недоступно. Выбор действует до закрытия страницы."
        },
    )
}
fn update(theme: Option<String>, mode: Option<String>) -> Result<(), JsValue> {
    normalize(
        theme.unwrap_or_else(|| read(|s| s.theme.clone())),
        mode.unwrap_or_else(|| read(|s| s.mode.clone())),
    );
    apply()?;
    save()?;
    sync()
}
fn open_dialog(
    listeners: &mut Vec<Listener>,
    id: &'static str,
    trigger: &'static str,
) -> Result<(), JsValue> {
    listeners.push(Listener::new(by_id(trigger)?, "click", move |_| {
        by_id(id)?.dyn_into::<HtmlDialogElement>()?.show_modal()
    })?);
    listeners.push(Listener::new(by_id(id)?, "close", move |_| {
        by_id(trigger)?.dyn_into::<HtmlElement>()?.focus()
    })?);
    listeners.push(Listener::new(by_id(id)?, "click", move |event| {
        let dialog = by_id(id)?;
        if event
            .target()
            .as_ref()
            .is_some_and(|t| t == dialog.unchecked_ref::<web_sys::EventTarget>())
        {
            let event = event.dyn_into::<MouseEvent>()?;
            let bounds = dialog.get_bounding_client_rect();
            let x = event.client_x() as f64;
            let y = event.client_y() as f64;
            if x < bounds.left() || x > bounds.right() || y < bounds.top() || y > bounds.bottom() {
                dialog.dyn_into::<HtmlDialogElement>()?.close();
            }
        }
        Ok(())
    })?);
    Ok(())
}
#[wasm_bindgen]
pub fn mount_appearance() -> Result<(), JsValue> {
    if read(|s| !s.listeners.is_empty()) {
        return Ok(());
    }
    load();
    apply()?;
    render_catalog()?;
    let mut listeners = vec![
        Listener::new(by_id("theme-search")?, "input", |_| filter())?,
        Listener::new(by_id("custom-theme-name")?, "input", |_| {
            value("custom-theme-name")?.set_custom_validity("");
            Ok(())
        })?,
    ];
    listeners.push(Listener::new(by_id("custom-theme-form")?, "submit", |e| {
        e.prevent_default();
        let input = value("custom-theme-name")?;
        let name = input.value().trim().to_string();
        if name.is_empty()
            || themes()
                .iter()
                .any(|t| t.name.to_lowercase() == name.to_lowercase())
        {
            input.set_custom_validity("Введите уникальное название темы.");
            input.report_validity();
            return Ok(());
        }
        let id = format!(
            "user-{}",
            web_sys::window().unwrap().crypto()?.random_uuid()
        );
        write(|s| {
            s.custom.push(Theme {
                id: id.clone(),
                name,
                seed: value("custom-theme-color")
                    .map(|v| v.value())
                    .unwrap_or_else(|_| "#6750a4".into()),
                description: "Пользовательская тема".into(),
            })
        });
        render_catalog()?;
        value("theme-search")?.set_value("");
        filter()?;
        update(Some(id), None)?;
        by_id("custom-theme-form")?
            .dyn_into::<HtmlFormElement>()?
            .reset();
        if let Some(details) = by_id("custom-theme-form")?.closest("details")? {
            Reflect::set(&details, &"open".into(), &false.into())?;
        }
        Ok(())
    })?);
    listeners.push(Listener::new(
        by_id("custom-theme-remove")?,
        "click",
        |_| {
            write(|s| s.custom.retain(|t| t.id != s.theme));
            render_catalog()?;
            filter()?;
            update(Some("iris".into()), None)
        },
    )?);
    for (id, palette) in [("theme-grid", true), ("mode-options", false)] {
        listeners.push(Listener::new(by_id(id)?, "change", move |e| {
            if let Some(input) = e
                .target()
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
                .filter(|e| e.type_() == "radio")
            {
                update(
                    if palette { Some(input.value()) } else { None },
                    if palette { None } else { Some(input.value()) },
                )?;
            }
            Ok(())
        })?);
    }
    listeners.push(Listener::new(by_id("appearance-reset")?, "click", |_| {
        update(Some("iris".into()), Some("system".into()))
    })?);
    open_dialog(&mut listeners, "appearance-dialog", "appearance-button")?;
    open_dialog(&mut listeners, "licenses-dialog", "licenses-button")?;
    if let Some(media) = web_sys::window()
        .unwrap()
        .match_media("(prefers-color-scheme: dark)")?
    {
        listeners.push(Listener::new(media, "change", |_| {
            if read(|s| s.mode == "system") {
                apply()?;
                sync()?;
            }
            Ok(())
        })?);
    }
    listeners.push(Listener::new(
        web_sys::window().unwrap(),
        "storage",
        |event| {
            let event = event.dyn_into::<StorageEvent>()?;
            if event.key().is_none_or(|key| key == KEY) {
                load();
                render_catalog()?;
                filter()?;
                apply()?;
                sync()?;
            }
            Ok(())
        },
    )?);
    write(|s| s.listeners = listeners);
    sync()?;
    Ok(())
}
