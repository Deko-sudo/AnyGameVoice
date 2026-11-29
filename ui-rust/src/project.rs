//! Canonical project metadata and the asynchronous project-opening workflow.
use crate::{
    cast, dialogue,
    dom::{by_id, node},
    dubbing, navigation, player,
};
use js_sys::{Array, Object, Promise, Reflect};
use std::{cell::RefCell, collections::HashSet};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    HtmlButtonElement, HtmlElement, HtmlInputElement, HtmlOptionElement, HtmlSelectElement,
    HtmlTextAreaElement,
};

#[wasm_bindgen]
extern "C" {
    fn api(path: &str, body: &JsValue) -> Promise;
    fn notice(text: &str, kind: &str);
    #[wasm_bindgen(js_name = friendlyError)]
    fn friendly_error(error: JsValue) -> String;
    #[wasm_bindgen(js_name = resetProject)]
    fn reset_project();
    #[wasm_bindgen(js_name = renderCharacters)]
    fn render_characters();
    #[wasm_bindgen(js_name = renderJob)]
    fn render_job();
    #[wasm_bindgen(js_name = agvClearJob)]
    fn clear_job();
    fn icon(name: &str) -> web_sys::Element;
}

struct Project {
    path: String,
    engine: String,
    voices: Array,
    engines: JsValue,
    blend: JsValue,
    job: JsValue,
    loading: bool,
    setup_busy: bool,
    preferred: Option<String>,
    epoch: u64,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            path: String::new(),
            engine: String::new(),
            voices: Array::new(),
            engines: Object::new().into(),
            blend: default_voice_blend(),
            job: JsValue::NULL,
            loading: false,
            setup_busy: false,
            preferred: None,
            epoch: 0,
        }
    }
}
thread_local! { static PROJECT: RefCell<Project> = RefCell::new(Project::default()); }

#[wasm_bindgen]
pub fn default_voice_blend() -> JsValue {
    let value = Object::new();
    Reflect::set(&value, &"strength".into(), &0.95.into()).unwrap();
    Reflect::set(&value, &"base_voice".into(), &"".into()).unwrap();
    Reflect::set(&value, &"protected_voices".into(), &Array::new()).unwrap();
    value.into()
}
#[wasm_bindgen]
pub fn game_path() -> String {
    PROJECT.with(|p| p.borrow().path.clone())
}
#[wasm_bindgen]
pub fn set_game_path(path: String) {
    PROJECT.with(|p| p.borrow_mut().path = path);
}
#[wasm_bindgen]
pub fn game_engine() -> String {
    PROJECT.with(|p| p.borrow().engine.clone())
}
#[wasm_bindgen]
pub fn set_game_engine(engine: String) {
    PROJECT.with(|p| p.borrow_mut().engine = engine);
}
#[wasm_bindgen]
pub fn voices() -> Array {
    PROJECT.with(|p| p.borrow().voices.clone())
}
#[wasm_bindgen]
pub fn set_voices(value: Array) {
    PROJECT.with(|p| p.borrow_mut().voices = value);
}
#[wasm_bindgen]
pub fn engines() -> JsValue {
    PROJECT.with(|p| p.borrow().engines.clone())
}
#[wasm_bindgen]
pub fn set_engines(value: JsValue) {
    PROJECT.with(|p| p.borrow_mut().engines = value);
}
#[wasm_bindgen]
pub fn voice_blend() -> JsValue {
    PROJECT.with(|p| p.borrow().blend.clone())
}
#[wasm_bindgen]
pub fn set_voice_blend(value: JsValue) {
    PROJECT.with(|p| p.borrow_mut().blend = value);
}
#[wasm_bindgen]
pub fn current_job() -> JsValue {
    PROJECT.with(|p| p.borrow().job.clone())
}
#[wasm_bindgen]
pub fn set_job(value: JsValue) {
    PROJECT.with(|p| p.borrow_mut().job = value);
}
#[wasm_bindgen]
pub fn is_loading() -> bool {
    PROJECT.with(|p| p.borrow().loading)
}
#[wasm_bindgen]
pub fn setup_busy() -> bool {
    PROJECT.with(|p| p.borrow().setup_busy)
}
#[wasm_bindgen]
pub fn set_setup_busy(value: bool) {
    PROJECT.with(|p| p.borrow_mut().setup_busy = value);
}
#[wasm_bindgen]
pub fn preferred_target() -> Option<String> {
    PROJECT.with(|p| p.borrow().preferred.clone())
}
#[wasm_bindgen]
pub fn set_preferred_target(value: Option<String>) {
    PROJECT.with(|p| p.borrow_mut().preferred = value);
}
#[wasm_bindgen]
pub fn invalidate_project() {
    PROJECT.with(|p| p.borrow_mut().epoch += 1);
}

pub(crate) fn get(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &key.into()).unwrap_or(JsValue::UNDEFINED)
}
pub(crate) fn text(value: &JsValue, key: &str) -> String {
    get(value, key).as_string().unwrap_or_default()
}
pub(crate) fn object(pairs: &[(&str, JsValue)]) -> Result<JsValue, JsValue> {
    let object = Object::new();
    for (key, value) in pairs {
        Reflect::set(&object, &(*key).into(), value)?;
    }
    Ok(object.into())
}
pub(crate) async fn call(owner: &str, method: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let window = web_sys::window().ok_or("Studio window unavailable")?;
    let owner = get(&window, owner);
    let callback = get(&owner, method);
    if let Some(callback) = callback.dyn_ref::<js_sys::Function>() {
        let parameters = Array::new();
        for arg in args {
            parameters.push(arg);
        }
        let result = callback.apply(&owner, &parameters)?;
        if result.is_instance_of::<Promise>() {
            JsFuture::from(result.unchecked_into::<Promise>()).await
        } else {
            Ok(result)
        }
    } else {
        Ok(JsValue::UNDEFINED)
    }
}
pub(crate) fn input(id: &str) -> Result<HtmlInputElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
pub(crate) fn select(id: &str) -> Result<HtmlSelectElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
pub(crate) fn label(id: &str, value: &str) -> Result<(), JsValue> {
    by_id(id)?.set_text_content(Some(value));
    Ok(())
}
pub(crate) fn hidden(id: &str, value: bool) -> Result<(), JsValue> {
    by_id(id)?.dyn_into::<HtmlElement>()?.set_hidden(value);
    Ok(())
}

fn render_project(data: &JsValue, demo: bool, restored: &JsValue) -> Result<String, JsValue> {
    let path = text(data, "path");
    let engine = text(data, "engine");
    let lines = Array::from(&get(data, "lines"));
    let characters = Array::from(&get(data, "characters"));
    input("game-path")?.set_value(&path);
    let language = text(data, "language");
    if !language.is_empty() && !restored.is_truthy() {
        let target = preferred_target().unwrap_or_else(|| {
            if language == "en" {
                "ru".into()
            } else {
                String::new()
            }
        });
        select("dub-direction")?.set_value(&target);
        let target = select("dub-direction")?.value();
        select("voice-language")?.set_value(if target.is_empty() {
            &language
        } else {
            &target
        });
    }
    dialogue::replace_lines(lines.clone());
    cast::set_roster(characters.clone(), demo);
    set_game_path(path.clone());
    set_game_engine(engine.clone());
    if get(restored, "schema").is_truthy() {
        let blend = get(restored, "voice_blend");
        set_voice_blend(if blend.is_truthy() {
            blend
        } else {
            default_voice_blend()
        });
        dubbing::set_dubbing(restored.clone())?;
    }
    let assignments = get(restored, "character_voices");
    cast::replace_assignments(assignments.dyn_into::<Object>().ok());
    clear_job();
    for id in ["job-indicator", "mini-progress"] {
        hidden(id, true)?;
    }
    let name: String = if demo {
        "Ночной сигнал".into()
    } else if engine == "source_lostcoast" {
        "Half-Life 2: Lost Coast".into()
    } else {
        path.rsplit(['/', '\\'])
            .find(|part| !part.is_empty())
            .unwrap_or("")
            .into()
    };
    label("project-title", &name)?;
    label("crumb", &name)?;
    label(
        "heading-kicker",
        if demo {
            "УЧЕБНАЯ СЦЕНА · REN’PY"
        } else {
            "ПРОЕКТ ОЗВУЧКИ"
        },
    )?;
    label(
        "project-description",
        if demo {
            "Небольшая история, чтобы освоиться в студии. Выберите голоса и попробуйте запись."
        } else if input("auto-mode")?.checked() {
            "Подготовка, запись и сохранение выполняются автоматически."
        } else {
            "Назначьте голоса персонажам и создайте аудио для игровых реплик."
        },
    )?;
    let badge = by_id("engine-badge")?;
    badge.set_text_content(None);
    badge.append_child(&icon("folder"))?;
    let engine_name = match engine.as_str() {
        "renpy" => "Ren’Py",
        "rpgmaker" => "RPG Maker",
        "godot" => "Godot",
        "redengine" => "REDengine",
        "source_lostcoast" => "Source · Lost Coast",
        other => other,
    };
    node(&badge, "span", "", engine_name)?;
    let total = get(data, "total").as_f64().unwrap_or_default() as usize;
    for id in ["stat-lines", "nav-lines"] {
        label(id, &total.to_string())?;
    }
    for id in ["stat-characters", "nav-characters"] {
        label(id, &characters.length().to_string())?;
    }
    let file_count = lines
        .iter()
        .map(|line| text(&line, "source_file"))
        .collect::<HashSet<_>>()
        .len();
    label("stat-files", &file_count.to_string())?;
    label(
        "project-state",
        if total > 0 {
            "Диалоги извлечены"
        } else {
            "Исследование доступно"
        },
    )?;
    label(
        "dialogue-caption",
        "Выберите реплику, чтобы послушать голос",
    )?;
    let saved_out = text(restored, "out");
    input("output-path")?.set_value(&if saved_out.is_empty() {
        text(data, "suggested_out")
    } else {
        saved_out
    });
    let speaker = select("speaker-filter")?;
    speaker.set_text_content(None);
    speaker.add_with_html_option_element(&HtmlOptionElement::new_with_text_and_value(
        "Все персонажи",
        "",
    )?)?;
    for character in characters.iter() {
        let name = text(&character, "name");
        speaker.add_with_html_option_element(&HtmlOptionElement::new_with_text_and_value(
            &cast::speaker_name(&name),
            &name,
        )?)?;
    }
    input("line-search")?.set_value("");
    hidden("empty-state", true)?;
    for id in ["table-wrap", "table-toolbar", "table-footer"] {
        hidden(id, lines.length() == 0)?;
    }
    let preview = dialogue::preview_text();
    by_id("preview-text")?
        .dyn_into::<HtmlTextAreaElement>()?
        .set_value(if preview.is_empty() {
            "У каждой истории есть голос."
        } else {
            &preview
        });
    dialogue::set_view("all")?;
    render_characters();
    render_job();
    navigation::set_navigation_tab("dialogue")?;
    Ok(name)
}

#[wasm_bindgen]
pub async fn load_game(demo: bool, restored: JsValue) -> Result<(), JsValue> {
    if player::is_busy()
        || is_loading()
        || setup_busy()
        || by_id("extract-button")?
            .dyn_into::<HtmlButtonElement>()?
            .disabled()
    {
        return Ok(());
    }
    let path = input("game-path")?.value().trim().to_owned();
    if path.is_empty() {
        notice("Укажите полный путь к папке игры.", "error");
        input("game-path")?.focus()?;
        return Ok(());
    }
    let preferred = preferred_target();
    if !restored.is_truthy() && !game_path().is_empty() && game_path() != path {
        reset_project();
        set_preferred_target(preferred);
        input("game-path")?.set_value(&path);
    }
    let epoch = PROJECT.with(|p| {
        let mut p = p.borrow_mut();
        p.loading = true;
        p.epoch += 1;
        p.epoch
    });
    dialogue::update_controls();
    notice("Читаем сценарии и собираем персонажей…", "");
    label("extract-button", "Читаем…")?;
    let result = async {
        call("agvAuto", "prepare", &[]).await?;
        let body = object(&[("path", path.into()), ("limit", 10000.into())])?;
        let endpoint = if demo || restored.is_truthy() { "/api/studio/extract" } else { "/api/studio/prepare" };
        let data = JsFuture::from(api(endpoint, &body)).await?;
        if PROJECT.with(|p| p.borrow().epoch != epoch) { return Ok(None); }
        if get(&data, "ready").as_bool() == Some(false) {
            call("agvAuto", "issue", &[data]).await?; return Ok(None);
        }
        let name = render_project(&data, demo, &restored)?;
        let context = object(&[("name", name.into()), ("demo", demo.into()), ("restored", restored.clone())])?;
        call("agvModels", "onGameLoaded", &[context]).await?;
        if PROJECT.with(|p| p.borrow().epoch != epoch) { return Ok(None); }
        notice(if get(&data, "total").as_f64().unwrap_or_default() == 0.0 { "Игра открыта. Извлечение её диалогов пока не поддерживается; исследование доступно." }
            else if get(&data, "truncated").as_bool() == Some(true) { "Показана часть реплик. Размер проекта превышает лимит этой версии." } else { "" }, "");
        Ok::<_, JsValue>(Some(data))
    }.await;
    if let Err(error) = &result {
        let message = friendly_error(error.clone());
        notice(&message, "error");
        let issue = object(&[("issue", message.into())])?;
        let _ = call("agvAuto", "issue", &[issue]).await;
    }
    if PROJECT.with(|p| p.borrow().epoch == epoch) {
        PROJECT.with(|p| p.borrow_mut().loading = false);
        let button = by_id("extract-button")?;
        button.set_text_content(Some("Открыть игру"));
        button.append_child(&icon("arrow"))?;
        dialogue::update_controls();
        if let Ok(Some(data)) = result {
            let context = object(&[
                ("data", data),
                ("demo", demo.into()),
                ("restored", restored),
            ])?;
            call("agvAuto", "loaded", &[context]).await?;
        }
    }
    Ok(())
}
