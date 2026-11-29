//! Compatible project files, downloads and the JSON editor.
use crate::project::{get, hidden, input, label, select, text};
use crate::{
    dialogue,
    dom::{by_id, delay, doc, Listener},
    dubbing, project,
};
use js_sys::{Array, Object, Reflect, JSON};
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Blob, BlobPropertyBag, HtmlButtonElement, HtmlDetailsElement, HtmlDialogElement, HtmlElement,
    HtmlTextAreaElement, Url,
};

#[wasm_bindgen]
extern "C" {
    fn settings() -> JsValue;
    fn api(path: &str, body: &JsValue) -> js_sys::Promise;
    fn notice(text: &str, kind: &str);
    #[wasm_bindgen(js_name = friendlyError)]
    fn friendly_error(error: JsValue) -> String;
    #[wasm_bindgen(js_name = renderVoiceOptions)]
    fn render_voice_options();
}

thread_local! { static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) }; }
fn error(message: &str) -> JsValue {
    js_sys::Error::new(message).into()
}
fn pretty(value: &JsValue) -> Result<String, JsValue> {
    Ok(
        JSON::stringify_with_replacer_and_space(value, &JsValue::NULL, &2.into())?
            .as_string()
            .unwrap_or_default(),
    )
}
fn dialog() -> Result<HtmlDialogElement, JsValue> {
    by_id("project-json-dialog")?.dyn_into().map_err(Into::into)
}
fn editor() -> Result<HtmlTextAreaElement, JsValue> {
    by_id("project-json-text")?.dyn_into().map_err(Into::into)
}
fn launch(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    spawn_local(async {
        if let Err(error) = task.await {
            notice(&friendly_error(error), "error");
        }
    });
}
#[wasm_bindgen]
pub fn download_json(value: JsValue, filename: &str) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type("application/json");
    let blob =
        Blob::new_with_str_sequence_and_options(&Array::of1(&pretty(&value)?.into()), &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let anchor: HtmlElement = doc().create_element("a")?.dyn_into()?;
    anchor.set_attribute("href", &url)?;
    anchor.set_attribute("download", filename)?;
    doc()
        .body()
        .ok_or("Document body unavailable")?
        .append_child(&anchor)?;
    anchor.click();
    anchor.remove();
    spawn_local(async move {
        let _ = delay(1000).await;
        let _ = Url::revoke_object_url(&url);
    });
    Ok(())
}
#[wasm_bindgen]
pub async fn validate_project_json(raw: &str) -> Result<JsValue, JsValue> {
    if raw.encode_utf16().count() > 1_000_000 {
        return Err(error("Файл проекта слишком большой."));
    }
    let data = JSON::parse(raw)
        .map_err(|_| error("Проверьте синтаксис JSON: кавычки, запятые и скобки."))?;
    if text(&data, "schema") != "anygamevoice-project"
        || get(&data, "version").as_f64() != Some(1.0)
        || get(&data, "path").as_string().is_none()
        || !matches!(
            text(&data, "engine").as_str(),
            "piper" | "xtts" | "silero" | "bark"
        )
    {
        return Err(error(
            "Выберите JSON-файл настроек, сохранённый AnyGameVoice.",
        ));
    }
    for key in ["out", "voice", "emotion", "language"] {
        if get(&data, key).as_string().is_none() {
            return Err(error("В файле проекта отсутствуют обязательные настройки."));
        }
    }
    let assignments = get(&data, "character_voices");
    if !assignments.is_object()
        || assignments.is_null()
        || Array::is_array(&assignments)
        || Object::values(&Object::from(assignments))
            .iter()
            .any(|v| v.as_string().is_none())
    {
        return Err(error("Некорректные назначения голосов."));
    }
    Reflect::delete_property(&Object::from(data.clone()), &"api_key".into())?;
    let endpoint = get(&data, "base_url");
    if endpoint.is_truthy()
        && dubbing::safe_dubbing_endpoint(&endpoint.as_string().unwrap_or_default()).is_empty()
    {
        return Err(error("Укажите HTTP(S)-адрес API без ключей и параметров."));
    }
    let blend = get(&data, "voice_blend");
    let blend = if blend.is_undefined() || blend.is_null() {
        project::default_voice_blend()
    } else {
        blend
    };
    let validated = JsFuture::from(api("/api/studio/project/voice-blend", &blend)).await?;
    Reflect::set(&data, &"voice_blend".into(), &validated)?;
    Ok(data)
}

#[wasm_bindgen]
pub async fn apply_project_json(data: JsValue) -> Result<(), JsValue> {
    if let Some(sdk) = get(&data, "renpy_sdk").as_string() {
        input("renpy-sdk")?.set_value(&sdk);
    }
    let automatic = get(&data, "automatic").as_bool() == Some(true);
    input("auto-mode")?.set_checked(automatic);
    by_id("manual-settings")?
        .dyn_into::<HtmlDetailsElement>()?
        .set_open(!automatic);
    dubbing::set_dubbing(data.clone())?;
    input("game-path")?.set_value(&text(&data, "path"));
    select("tts-engine")?.set_value(&text(&data, "engine"));
    input("voice-path")?.set_value(&text(&data, "voice"));
    select("voice-select")?.set_value("");
    select("voice-emotion")?.set_value(&text(&data, "emotion"));
    select("voice-language")?.set_value(&text(&data, "language"));
    let workers = get(&data, "workers").as_f64().unwrap_or_default();
    select("worker-count")?.set_value(&if matches!(workers as u32, 1 | 2 | 4)
        && workers.fract() == 0.0
    {
        (workers as u32).to_string()
    } else {
        "2".into()
    });
    project::set_voice_blend(get(&data, "voice_blend"));
    render_voice_options();
    if !text(&data, "path").trim().is_empty() {
        project::load_game(get(&data, "demo").is_truthy(), data).await?;
    } else {
        dialogue::update_controls();
    }
    Ok(())
}
async fn import_file() -> Result<(), JsValue> {
    let field = input("project-file")?;
    let Some(file) = field.files().and_then(|files| files.get(0)) else {
        return Ok(());
    };
    let result = async {
        if file.size() > 1_000_000.0 {
            return Err(error("Файл проекта слишком большой."));
        }
        let source = JsFuture::from(file.text())
            .await?
            .as_string()
            .unwrap_or_default();
        let data = validate_project_json(&source).await?;
        apply_project_json(data).await
    }
    .await;
    field.set_value("");
    result
}
async fn use_editor(download: bool) -> Result<(), JsValue> {
    hidden("project-json-error", true)?;
    for id in ["project-json-apply", "project-json-download"] {
        by_id(id)?
            .dyn_into::<HtmlButtonElement>()?
            .set_disabled(true);
    }
    let outcome = async {
        let data = validate_project_json(&editor()?.value()).await?;
        if !dialog()?.open() {
            return Ok(());
        }
        if download {
            download_json(data, "anygamevoice-project.json")?;
        } else {
            let path = text(&data, "path");
            if !project::game_path().is_empty() && path.trim().is_empty() {
                return Err(error(
                    "Оставьте путь к открытой игре или создайте новый проект.",
                ));
            }
            dialog()?.close();
            apply_project_json(data).await?;
            if path.trim().is_empty() || project::game_path() == path {
                notice("Настройки JSON применены.", "success");
            }
        }
        Ok::<(), JsValue>(())
    }
    .await;
    if let Err(error) = outcome {
        label("project-json-error", &friendly_error(error))?;
        hidden("project-json-error", false)?;
    }
    for id in ["project-json-apply", "project-json-download"] {
        by_id(id)?
            .dyn_into::<HtmlButtonElement>()?
            .set_disabled(false);
    }
    Ok(())
}
#[wasm_bindgen]
pub fn mount_project_io() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let listeners = vec![
            Listener::new(by_id("save-project")?, "click", |_| {
                download_json(settings(), "anygamevoice-project.json")?;
                notice(
                    "Настройки проекта сохранены. Их можно открыть кнопкой «Открыть проект».",
                    "success",
                );
                Ok(())
            })?,
            Listener::new(by_id("import-project")?, "click", |_| {
                input("project-file")?.click();
                Ok(())
            })?,
            Listener::new(by_id("project-file")?, "change", |_| {
                launch(import_file());
                Ok(())
            })?,
            Listener::new(by_id("project-json-open")?, "click", |_| {
                editor()?.set_value(&pretty(&settings())?);
                hidden("project-json-error", true)?;
                dialog()?.show_modal()
            })?,
            Listener::new(by_id("project-json-apply")?, "click", |_| {
                launch(use_editor(false));
                Ok(())
            })?,
            Listener::new(by_id("project-json-download")?, "click", |_| {
                launch(use_editor(true));
                Ok(())
            })?,
        ];
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
