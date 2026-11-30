//! Folder and installed-game pickers. Request epochs prevent a closed or newer
//! dialog from receiving the results of an earlier directory scan.
use crate::dom::{by_id, doc, node, Listener};
use js_sys::{Array, JsString, Object, Promise, Reflect};
use std::{cell::RefCell, cmp::Ordering};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{future_to_promise, spawn_local, JsFuture};
use web_sys::{
    Element, Event, HtmlButtonElement, HtmlDialogElement, HtmlElement, HtmlInputElement,
    KeyboardEvent,
};

#[wasm_bindgen]
extern "C" {
    fn api(path: &str) -> Promise;
    #[wasm_bindgen(js_name = loadGame)]
    fn load_game() -> Promise;
    #[wasm_bindgen(js_name = friendlyError)]
    fn friendly_error(error: JsValue) -> String;
    fn notice(text: &str);
    fn icon(name: &str) -> Element;
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Purpose {
    #[default]
    Game,
    Sdk,
}

#[derive(Default)]
struct Folder {
    epoch: u64,
    purpose: Purpose,
    selection: Option<JsValue>,
    opener: Option<HtmlElement>,
}

#[derive(Default, PartialEq)]
enum Discovery {
    #[default]
    Searching,
    Found,
    Empty,
    Failed,
}

#[derive(Default)]
struct Library {
    epoch: u64,
    games: Vec<JsValue>,
    libraries: Vec<String>,
    discovery: Discovery,
    error: String,
    inflight: Option<Promise>,
    opener: Option<HtmlElement>,
}

thread_local! {
    static FOLDER: RefCell<Folder> = RefCell::new(Folder::default());
    static LIBRARY: RefCell<Library> = RefCell::new(Library::default());
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

fn get(object: &JsValue, name: &str) -> JsValue {
    Reflect::get(object, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
fn text(object: &JsValue, name: &str) -> String {
    let value = get(object, name);
    value
        .as_string()
        .or_else(|| value.as_f64().map(|n| n.to_string()))
        .unwrap_or_default()
}
fn rows(object: &JsValue, name: &str) -> Vec<JsValue> {
    let values = get(object, name);
    if Array::is_array(&values) {
        Array::from(&values).iter().collect()
    } else {
        Vec::new()
    }
}
fn dialog(id: &str) -> Result<HtmlDialogElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn input(id: &str) -> Result<HtmlInputElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn button(id: &str) -> Result<HtmlButtonElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn hidden(id: &str, value: bool) -> Result<(), JsValue> {
    by_id(id)?.dyn_into::<HtmlElement>()?.set_hidden(value);
    Ok(())
}
fn label(id: &str, value: &str) -> Result<(), JsValue> {
    by_id(id)?.set_text_content(Some(value));
    Ok(())
}
fn active() -> Option<HtmlElement> {
    doc().active_element().and_then(|e| e.dyn_into().ok())
}
fn restore_focus(opener: Option<HtmlElement>) {
    if let Some(opener) = opener {
        let disabled = get(&opener, "disabled").as_bool().unwrap_or(false);
        if opener.is_connected() && !disabled {
            let _ = opener.focus();
        }
    }
}
fn occupied() -> Result<bool, JsValue> {
    Ok(button("extract-button")?.disabled())
}
fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_1(&error);
    }
}
fn launch(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    spawn_local(async move {
        report(task.await);
    });
}
async fn request(path: &str) -> Result<JsValue, JsValue> {
    JsFuture::from(api(path)).await
}
fn message(id: &str, class: &str, value: &str) -> Result<(), JsValue> {
    let list = by_id(id)?;
    list.set_text_content(None);
    node(&list, "p", class, value)?;
    Ok(())
}
fn folder_valid(epoch: u64) -> bool {
    FOLDER.with(|slot| slot.borrow().epoch == epoch)
        && dialog("folder-picker").is_ok_and(|d| d.open())
}
fn folder_loading(value: &str) -> Result<(), JsValue> {
    button("folder-select")?.set_disabled(true);
    button("folder-up")?.set_disabled(true);
    hidden("folder-error", true)?;
    message("folder-list", "muted", value)
}
fn path_button(
    parent: &Element,
    class: &str,
    name: &str,
    path: &str,
    with_icon: bool,
) -> Result<(), JsValue> {
    let child: HtmlButtonElement = node(parent, "button", class, name)?.dyn_into()?;
    child.set_type("button");
    child.set_attribute("data-path", path)?;
    if with_icon {
        child.prepend_with_node_1(&icon("folder"))?;
    }
    Ok(())
}

async fn browse_folders(path: String) -> Result<(), JsValue> {
    let epoch = FOLDER.with(|slot| {
        let mut state = slot.borrow_mut();
        state.epoch += 1;
        state.selection = None;
        state.epoch
    });
    folder_loading("Читаем папки…")?;
    let encoded = js_sys::encode_uri_component(&path)
        .as_string()
        .unwrap_or_default();
    let response = request(&format!("/api/studio/folders?path={encoded}")).await;
    if !folder_valid(epoch) {
        return Ok(());
    }
    match response {
        Ok(data) => {
            input("folder-path")?.set_value(&text(&data, "path"));
            button("folder-up")?.set_disabled(text(&data, "parent").is_empty());
            button("folder-select")?.set_disabled(false);
            let list = by_id("folder-list")?;
            list.set_text_content(None);
            let folders = rows(&data, "folders");
            for folder in &folders {
                path_button(
                    &list,
                    "folder-entry",
                    &text(folder, "name"),
                    &text(folder, "path"),
                    true,
                )?;
            }
            if folders.is_empty() {
                node(
                    &list,
                    "p",
                    "muted",
                    "Вложенных папок нет. Можно открыть текущую папку.",
                )?;
            }
            FOLDER.with(|slot| slot.borrow_mut().selection = Some(data));
        }
        Err(error) => {
            by_id("folder-list")?.set_text_content(None);
            label("folder-error", &friendly_error(error))?;
            hidden("folder-error", false)?;
        }
    }
    Ok(())
}

async fn open_folder(purpose: Purpose) -> Result<(), JsValue> {
    if occupied()? || dialog("folder-picker")?.open() {
        return Ok(());
    }
    let epoch = FOLDER.with(|slot| {
        let mut state = slot.borrow_mut();
        state.epoch += 1;
        state.purpose = purpose;
        state.selection = None;
        state.opener = active();
        state.epoch
    });
    let (title, action) = match purpose {
        Purpose::Game => ("Выберите папку игры", "Открыть эту папку"),
        Purpose::Sdk => ("Выберите папку Ren’Py SDK", "Использовать SDK"),
    };
    label("folder-picker-title", title)?;
    label("folder-select", action)?;
    hidden("folder-shortcuts", true)?;
    by_id("folder-shortcuts")?.set_text_content(None);
    input("folder-path")?.set_value("");
    folder_loading("Ищем игровые библиотеки…")?;
    dialog("folder-picker")?.show_modal()?;
    if purpose == Purpose::Sdk {
        return browse_folders(String::new()).await;
    }
    let data = request("/api/studio/games").await;
    if !folder_valid(epoch) {
        return Ok(());
    }
    let mut initial = String::new();
    if let Ok(data) = data {
        let shortcuts = rows(&data, "folder_shortcuts");
        let list = by_id("folder-shortcuts")?;
        for shortcut in &shortcuts {
            let path = text(shortcut, "path");
            path_button(
                &list,
                "text-link",
                &format!("{} · {path}", text(shortcut, "name")),
                &path,
                false,
            )?;
        }
        hidden("folder-shortcuts", shortcuts.is_empty())?;
        if let Some(first) = shortcuts.first() {
            initial = text(first, "path");
        }
    }
    browse_folders(initial).await
}

fn select_folder() -> Result<(), JsValue> {
    if button("folder-select")?.disabled() {
        return Ok(());
    }
    let selected = FOLDER.with(|slot| {
        let mut state = slot.borrow_mut();
        state.epoch += 1;
        state
            .selection
            .take()
            .filter(|selected| {
                input("folder-path")
                    .is_ok_and(|field| field.value().trim() == text(selected, "path"))
            })
            .map(|selected| (text(&selected, "path"), state.purpose))
    });
    let Some((path, purpose)) = selected else {
        return Ok(());
    };
    dialog("folder-picker")?.close();
    match purpose {
        Purpose::Sdk => {
            input("renpy-sdk")?.set_value(&path);
            input("renpy-sdk")?.dispatch_event(&Event::new("change")?)?;
            notice("Папка SDK выбрана. Нажмите «Продолжить автоматически», чтобы проверить SDK и установить озвучку.");
        }
        Purpose::Game => {
            input("game-path")?.set_value(&path);
            let _ = load_game();
        }
    }
    Ok(())
}
fn path_click(event: Event) -> Result<(), JsValue> {
    let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return Ok(());
    };
    if let Some(child) = target.closest("button[data-path]")? {
        if let Some(path) = child.get_attribute("data-path") {
            launch(browse_folders(path));
        }
    }
    Ok(())
}
fn period(value: &str) -> String {
    if value.ends_with(['.', '!', '?']) {
        value.into()
    } else {
        format!("{value}.")
    }
}
fn choice_state() -> Result<(), JsValue> {
    let (found, title, hint) = LIBRARY.with(|slot| {
        let state = slot.borrow();
        let count = state.games.len();
        match state.discovery {
            Discovery::Found => (
                true,
                format!("Выбрать из библиотеки ({count})"),
                format!(
                    "Найдено игр: {count} · библиотек: {}. Выберите игру или укажите папку.",
                    state.libraries.len()
                ),
            ),
            Discovery::Failed => (
                false,
                "Повторить поиск".into(),
                format!("{} Можно выбрать папку вручную.", period(&state.error)),
            ),
            Discovery::Empty => (
                false,
                "Найти игры".into(),
                "Игры автоматически не найдены. Можно выбрать папку вручную.".into(),
            ),
            Discovery::Searching => (
                false,
                "Ищем игры…".into(),
                "Ищем установленные игры…".into(),
            ),
        }
    });
    for (id, primary) in [("steam-games", found), ("browse-game", !found)] {
        let element = by_id(id)?;
        element.class_list().toggle_with_force("primary", primary)?;
        element
            .class_list()
            .toggle_with_force("secondary", !primary)?;
    }
    label("steam-games", &title)?;
    label("source-hint", &hint)
}
fn filter_games() -> Result<(), JsValue> {
    let query: String = JsString::from(input("steam-filter")?.value().trim())
        .to_locale_lower_case(None)
        .into();
    let games = LIBRARY.with(|slot| slot.borrow().games.clone());
    let list = by_id("steam-list")?;
    list.set_text_content(None);
    let mut count = 0;
    for game in games {
        let name = text(&game, "name");
        let lower: String = JsString::from(name.as_str())
            .to_locale_lower_case(None)
            .into();
        if !lower.contains(&query) {
            continue;
        }
        count += 1;
        let child: HtmlButtonElement = node(&list, "button", "steam-game", "")?.dyn_into()?;
        child.set_type("button");
        child.set_attribute("data-path", &text(&game, "path"))?;
        child.append_child(&icon("folder"))?;
        node(&child, "span", "", &name)?;
        let source = text(&game, "source");
        node(
            &child,
            "small",
            "",
            if source.is_empty() { "Steam" } else { &source },
        )?;
        if text(&game, "appid") == "340" {
            node(
                &child,
                "small",
                "",
                "Короткая игра · установка мода поддерживается",
            )?;
        }
    }
    if count == 0 {
        message("steam-list", "muted", "По этому названию игр нет.")?;
    }
    Ok(())
}

fn discover_games() -> Result<Promise, JsValue> {
    if let Some(promise) = LIBRARY.with(|slot| slot.borrow().inflight.clone()) {
        return Ok(promise);
    }
    LIBRARY.with(|slot| slot.borrow_mut().discovery = Discovery::Searching);
    choice_state()?;
    let promise = future_to_promise(async {
        let response = request("/api/studio/games").await;
        LIBRARY.with(|slot| {
            let mut state = slot.borrow_mut();
            match &response {
                Ok(data) => {
                    state.games = rows(data, "games");
                    state.games.sort_by(|a, b| {
                        let special = (text(a, "appid") != "340").cmp(&(text(b, "appid") != "340"));
                        if special != Ordering::Equal {
                            return special;
                        }
                        JsString::from(text(a, "name"))
                            .locale_compare(
                                &text(b, "name"),
                                &Array::of1(&"ru".into()),
                                &Object::new(),
                            )
                            .cmp(&0)
                    });
                    state.libraries = rows(data, "libraries")
                        .iter()
                        .filter_map(JsValue::as_string)
                        .collect();
                    state.discovery = if state.games.is_empty() {
                        Discovery::Empty
                    } else {
                        Discovery::Found
                    };
                }
                Err(error) => {
                    state.games.clear();
                    state.libraries.clear();
                    state.error = friendly_error(error.clone());
                    state.discovery = Discovery::Failed;
                }
            }
            state.inflight = None;
        });
        choice_state()?;
        response
    });
    LIBRARY.with(|slot| slot.borrow_mut().inflight = Some(promise.clone()));
    Ok(promise)
}

async fn open_library() -> Result<(), JsValue> {
    if occupied()? || dialog("steam-picker")?.open() {
        return Ok(());
    }
    let epoch = LIBRARY.with(|slot| {
        let mut state = slot.borrow_mut();
        state.epoch += 1;
        state.opener = active();
        state.epoch
    });
    input("steam-filter")?.set_value("");
    hidden("steam-filter", true)?;
    label("game-libraries", "Ищем библиотеки…")?;
    message("steam-list", "muted", "Ищем установленные игры…")?;
    dialog("steam-picker")?.show_modal()?;
    let response = JsFuture::from(discover_games()?).await;
    if LIBRARY.with(|slot| slot.borrow().epoch != epoch) || !dialog("steam-picker")?.open() {
        return Ok(());
    }
    match response {
        Ok(_) => {
            let libraries = LIBRARY.with(|slot| slot.borrow().libraries.clone());
            label(
                "game-libraries",
                &if libraries.is_empty() {
                    "Библиотеки автоматически не найдены.".into()
                } else {
                    format!("Найденные папки: {}", libraries.join(" · "))
                },
            )?;
            if LIBRARY.with(|slot| slot.borrow().discovery == Discovery::Empty) {
                message(
                    "steam-list",
                    "muted",
                    "Игры не найдены в доступных библиотеках. Выберите папку вручную.",
                )?;
            } else {
                hidden("steam-filter", false)?;
                filter_games()?;
            }
        }
        Err(error) => {
            label("game-libraries", "Поиск библиотек завершился ошибкой.")?;
            message(
                "steam-list",
                "notice error",
                &format!("{} Выберите папку вручную.", period(&friendly_error(error))),
            )?;
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn mount_picker() -> Result<(), JsValue> {
    if EVENTS.with(|events| !events.borrow().is_empty()) {
        return Ok(());
    }
    EVENTS.with(|events| -> Result<(), JsValue> {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let mut listeners = Vec::new();
        for (id, purpose) in [("browse-game", Purpose::Game), ("browse-sdk", Purpose::Sdk)] {
            listeners.push(Listener::new(by_id(id)?, "click", move |_| {
                launch(open_folder(purpose));
                Ok(())
            })?);
        }
        listeners.push(Listener::new(by_id("source-form")?, "submit", |event| {
            event.prevent_default();
            if !occupied()? {
                if input("game-path")?.value().trim().is_empty() {
                    launch(open_folder(Purpose::Game));
                } else {
                    let _ = load_game();
                }
            }
            Ok(())
        })?);
        listeners.push(Listener::new(by_id("folder-path")?, "input", |_| {
            FOLDER.with(|slot| {
                let mut state = slot.borrow_mut();
                state.epoch += 1;
                state.selection = None;
            });
            folder_loading("Нажмите Enter, чтобы открыть указанный путь.")
        })?);
        listeners.push(Listener::new(
            by_id("folder-path-form")?,
            "submit",
            |event| {
                event.prevent_default();
                launch(browse_folders(input("folder-path")?.value().trim().into()));
                Ok(())
            },
        )?);
        listeners.push(Listener::new(by_id("folder-up")?, "click", |_| {
            let parent =
                FOLDER.with(|slot| slot.borrow().selection.as_ref().map(|s| text(s, "parent")));
            if let Some(parent) = parent.filter(|s| !s.is_empty()) {
                launch(browse_folders(parent));
            }
            Ok(())
        })?);
        listeners.push(Listener::new(by_id("folder-select")?, "click", |_| {
            select_folder()
        })?);
        for id in ["folder-list", "folder-shortcuts"] {
            listeners.push(Listener::new(by_id(id)?, "click", path_click)?);
        }
        listeners.push(Listener::new(by_id("folder-picker")?, "close", |_| {
            if !dialog("folder-picker")?.open() {
                let opener = FOLDER.with(|slot| {
                    let mut state = slot.borrow_mut();
                    state.epoch += 1;
                    state.selection = None;
                    state.opener.take()
                });
                restore_focus(opener);
            }
            Ok(())
        })?);
        for id in ["steam-games", "help-choose"] {
            listeners.push(Listener::new(by_id(id)?, "click", move |_| {
                if id == "help-choose" {
                    dialog("help-dialog")?.close();
                }
                launch(open_library());
                Ok(())
            })?);
        }
        listeners.push(Listener::new(by_id("steam-filter")?, "input", |_| {
            filter_games()
        })?);
        listeners.push(Listener::new(by_id("steam-list")?, "click", |event| {
            let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return Ok(());
            };
            if let Some(path) = target
                .closest("button[data-path]")?
                .and_then(|b| b.get_attribute("data-path"))
            {
                LIBRARY.with(|slot| slot.borrow_mut().epoch += 1);
                dialog("steam-picker")?.close();
                input("game-path")?.set_value(&path);
                let _ = load_game();
            }
            Ok(())
        })?);
        listeners.push(Listener::new(by_id("steam-picker")?, "keydown", |event| {
            if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                if key.key() == "Escape" && !key.is_composing() {
                    event.prevent_default();
                    dialog("steam-picker")?.close();
                }
            }
            Ok(())
        })?);
        listeners.push(Listener::new(by_id("steam-picker")?, "close", |_| {
            if !dialog("steam-picker")?.open() {
                let opener = LIBRARY.with(|slot| {
                    let mut state = slot.borrow_mut();
                    state.epoch += 1;
                    state.opener.take()
                });
                restore_focus(opener);
            }
            Ok(())
        })?);
        *events.borrow_mut() = listeners;
        Ok(())
    })?;
    launch(async {
        let _ = JsFuture::from(discover_games()?).await;
        Ok(())
    });
    Ok(())
}
