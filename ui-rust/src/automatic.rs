//! Automatic dubbing workflow and recovery of a saved background task.
use crate::project::{get, hidden, input, label, object, select, text};
use crate::{
    cast, dialogue,
    dom::{by_id, doc, node, Listener},
    dubbing, navigation, player, project,
};
use js_sys::{Array, Object, Promise, Reflect, JSON};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlButtonElement, HtmlDetailsElement, HtmlDialogElement};

#[wasm_bindgen]
extern "C" {
    fn api(path: &str, body: &JsValue) -> Promise;
    fn settings() -> JsValue;
    fn notice(text: &str, kind: &str);
    #[wasm_bindgen(js_name = friendlyError)]
    fn friendly_error(error: JsValue) -> String;
    #[wasm_bindgen(js_name = refreshVoices)]
    fn refresh_voices() -> Promise;
    #[wasm_bindgen(js_name = renderVoiceOptions)]
    fn render_voice_options();
    #[wasm_bindgen(js_name = renderJob)]
    fn render_job();
    #[wasm_bindgen(js_name = pollJob)]
    fn poll_job(id: u32) -> Promise;
    #[wasm_bindgen(js_name = openDemo)]
    fn open_demo() -> Promise;
}
thread_local! {
    static PENDING: Cell<bool> = const { Cell::new(false) };
    static RETRY_TRIAL: Cell<bool> = const { Cell::new(false) };
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}
fn active(status: &str) -> bool {
    matches!(status, "running" | "queued" | "cancelling")
}
#[wasm_bindgen]
pub fn running() -> bool {
    active(&text(&project::current_job(), "status"))
}
fn occupied() -> bool {
    player::is_busy() || project::is_loading() || project::setup_busy() || running()
}
fn number(value: &JsValue, key: &str) -> usize {
    get(value, key).as_f64().unwrap_or_default() as usize
}
fn total(value: &JsValue) -> usize {
    let n = number(value, "total");
    if n == 0 {
        dialogue::line_count()
    } else {
        n
    }
}
fn open_manual() -> Result<(), JsValue> {
    by_id("manual-settings")?
        .dyn_into::<HtmlDetailsElement>()?
        .set_open(true);
    Ok(())
}
fn spawn(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    spawn_local(async {
        if let Err(error) = task.await {
            web_sys::console::error_1(&error);
        }
    });
}
fn show(phase: &str, title: &str, detail: &str, error: bool) -> Result<(), JsValue> {
    label("auto-title", title)?;
    label("auto-detail", detail)?;
    by_id("auto-status")?
        .class_list()
        .toggle_with_force("auto-error", error)?;
    let phases = [
        "folder",
        "dialogue",
        "voice",
        "synthesis",
        "install",
        "verify",
        "result",
    ];
    let current = phases.iter().position(|step| *step == phase).unwrap_or(0);
    let steps = doc().query_selector_all("[data-step]")?;
    for index in 0..steps.length() {
        let step: Element = steps.get(index).unwrap().dyn_into()?;
        let name = step.get_attribute("data-step").unwrap_or_default();
        let hide = matches!(name.as_str(), "install" | "verify")
            && !matches!(
                project::game_engine().as_str(),
                "renpy" | "source_lostcoast"
            );
        step.dyn_ref::<web_sys::HtmlElement>()
            .ok_or("Invalid workflow step")?
            .set_hidden(hide);
        let status = match (index as usize).cmp(&current) {
            std::cmp::Ordering::Less => "done",
            std::cmp::Ordering::Equal if error => "error",
            std::cmp::Ordering::Equal => "current",
            std::cmp::Ordering::Greater => "waiting",
        };
        step.set_attribute("data-status", status)?;
        if index as usize == current {
            step.set_attribute("aria-current", "step")?;
        } else {
            step.remove_attribute("aria-current")?;
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn auto_issue(data: JsValue) -> Result<(), JsValue> {
    let message = text(&data, "issue");
    show("folder", "Нужно уточнить папку игры", &message, true)?;
    let choices = by_id("auto-choices")?;
    choices.set_text_content(None);
    let candidates = get(&data, "candidates");
    let candidates = if Array::is_array(&candidates) {
        Array::from(&candidates)
    } else {
        Array::new()
    };
    hidden("auto-choices", candidates.length() == 0)?;
    for candidate in candidates.iter() {
        let button: HtmlButtonElement = node(
            &choices,
            "button",
            "button secondary",
            &text(&candidate, "name"),
        )?
        .dyn_into()?;
        button.set_type("button");
        button.set_attribute("data-path", &text(&candidate, "path"))?;
    }
    hidden("auto-retry", true)?;
    notice(&message, "error");
    Ok(())
}

#[wasm_bindgen]
pub fn auto_prepare() -> Result<(), JsValue> {
    RETRY_TRIAL.with(|trial| trial.set(false));
    hidden("auto-choices", true)?;
    hidden("auto-retry", true)?;
    show(
        "dialogue",
        "Проверяем игру и ищем диалоги",
        "Если выбрана общая папка, найдём игру внутри или предложим список.",
        false,
    )
}

#[wasm_bindgen]
pub fn remember_job(id: u32) {
    let saved = object(&[("id", id.into()), ("project", settings())]);
    let _ = (|| -> Result<(), JsValue> {
        if let Some(storage) = web_sys::window().unwrap().session_storage()? {
            storage.set_item(
                "agv-current-job",
                &JSON::stringify(&saved?)?.as_string().unwrap_or_default(),
            )?;
        }
        Ok(())
    })();
}

#[wasm_bindgen]
pub async fn auto_start(use_selection: bool, trial: bool) -> Result<(), JsValue> {
    if PENDING.with(Cell::get) || occupied() || dialogue::line_count() == 0 {
        return Ok(());
    }
    PENDING.with(|p| p.set(true));
    RETRY_TRIAL.with(|t| t.set(trial));
    player::set_busy(true);
    dialogue::update_controls();
    let result = run_auto(use_selection, trial).await;
    PENDING.with(|p| p.set(false));
    player::set_busy(false);
    dialogue::update_controls();
    result
}

async fn run_auto(use_selection: bool, trial: bool) -> Result<(), JsValue> {
    hidden("auto-retry", true)?;
    show(
        "voice",
        "Проверяем готовность",
        if use_selection {
            "Проверяем выбранные голоса и возможность установки."
        } else {
            "Определяем язык реплик, проверяем модель и свободную память."
        },
        false,
    )?;
    notice("Подготавливаем автоматическую озвучку…", "");
    let result = async {
        JsFuture::from(refresh_voices()).await?;
        let chosen = settings();
        let translation = dubbing::dubbing_request(trial)?;
        let selection = if use_selection || (get(&translation, "translate_to").is_truthy() && get(&chosen, "voice").is_truthy()) {
            let selected = Object::new();
            for key in ["voice", "engine", "emotion", "language", "out", "workers", "character_voices", "voice_blend"] {
                Reflect::set(&selected, &key.into(), &get(&chosen, key))?;
            }
            selected.into()
        } else { JsValue::NULL };
        let body = object(&[("path", project::game_path().into()), ("sdk", input("renpy-sdk")?.value().trim().into()), ("selection", selection)])?;
        for key in Object::keys(&Object::from(translation.clone())).iter() { Reflect::set(&body, &key, &Reflect::get(&translation, &key)?)?; }
        let data = JsFuture::from(api("/api/studio/auto", &body)).await?;
        let params = get(&data, "settings");
        select("tts-engine")?.set_value(&text(&params, "engine")); select("voice-select")?.set_value("");
        input("voice-path")?.set_value(&text(&params, "voice"));
        select("voice-language")?.set_value(&text(&params, "language"));
        select("voice-emotion")?.set_value(&text(&params, "emotion"));
        select("worker-count")?.set_value(&number(&params, "workers").to_string());
        input("output-path")?.set_value(&text(&params, "out"));
        let sdk = text(&params, "renpy_sdk"); if !sdk.is_empty() { input("renpy-sdk")?.set_value(&sdk); }
        cast::replace_assignments(get(&params, "character_voices").dyn_into::<Object>().ok()); render_voice_options();
        let id = number(&data, "job_id") as u32; remember_job(id);
        project::set_job(object(&[("id", id.into()), ("status", "running".into()), ("stage", "preparing".into()), ("install_engine", get(&params, "install_engine")), ("total", (dialogue::line_count() as u32).into()), ("succeeded", 0.into()), ("failed", 0.into())])?);
        show("synthesis", "Создаём озвучку автоматически", "Голос и папка результата выбраны. Можно оставить студию открытой и дождаться окончания.", false)?;
        navigation::set_navigation_tab("jobs")?; render_job(); JsFuture::from(poll_job(id)).await?;
        Ok::<(), JsValue>(())
    }.await;
    if let Err(error) = result {
        let message = friendly_error(error);
        show("voice", "Автоматический запуск остановлен", &message, true)?;
        if message.contains("SDK") {
            open_manual()?;
            input("renpy-sdk")?.focus()?;
        }
        hidden("auto-retry", false)?;
        notice(&message, "error");
        let tools = ["SDK", "FFmpeg", "renpy.sh"]
            .iter()
            .any(|word| message.contains(word));
        if use_selection && !tools {
            open_manual()?;
            notice(&format!("{message} Проверьте выбранный голос и назначения персонажей, затем повторите запуск."), "error");
        } else if matches!(select("voice-language")?.value().as_str(), "ru" | "en")
            && (tools || ["Piper", "голос"].iter().any(|word| message.contains(word)))
        {
            let intent = if trial {
                JsValue::NULL
            } else if use_selection {
                "selected".into()
            } else {
                "auto".into()
            };
            project::call("agvSetup", "offer", &[intent]).await?;
        }
    }
    Ok(())
}

#[wasm_bindgen]
pub fn auto_job(data: JsValue) -> Result<(), JsValue> {
    let status = text(&data, "status");
    let error = text(&data, "error");
    if get(&data, "text_only").is_truthy() {
        hidden("auto-retry", true)?;
        let (phase, title) = if active(&status) {
            ("dialogue", "Переводим реплики")
        } else if status == "done" {
            ("result", "Перевод готов")
        } else {
            ("result", "Перевод остановлен")
        };
        return show(
            phase,
            title,
            &if error.is_empty() {
                format!(
                    "Переведено: {} из {}.",
                    number(&data, "succeeded"),
                    total(&data)
                )
            } else {
                error
            },
            false,
        );
    }
    if let Some(trial) = get(&data, "trial").as_bool() {
        RETRY_TRIAL.with(|t| t.set(trial));
    }
    let result = get(&data, "result");
    if get(&result, "trial").is_truthy() {
        return show(
            "voice",
            "Пробный дубляж",
            "Послушайте реплики в разделе «Генерация». Полный запуск доступен в панели озвучки.",
            status != "done",
        );
    }
    if active(&status) {
        let stage = text(&data, "stage");
        if status != "cancelling" {
            match stage.as_str() {
                "preparing" => return show("voice", "Проверяем совместимость игры", "До записи проверяем сценарии, идентификаторы реплик и возможность безопасной установки.", false),
                "installing" => {
                    let engine = if text(&data, "install_engine") == "renpy" { "Ren’Py" } else { "Lost Coast" };
                    return show("install", &format!("Устанавливаем озвучку {engine}"), "Сопоставляем реплики и устанавливаем мод отдельной папкой.", false);
                }
                "verifying" => return show("verify", "Проверяем установленную озвучку", "Проверяем контрольные суммы и соответствие реплик текущему сценарию.", false),
                _ => {}
            }
        }
        return show(
            "synthesis",
            if status == "cancelling" {
                "Останавливаем запись…"
            } else {
                "Создаём озвучку"
            },
            &format!(
                "{} из {} реплик готовы. Ошибок: {}.",
                number(&data, "succeeded"),
                total(&data),
                number(&data, "failed")
            ),
            false,
        );
    }
    let installation = get(&result, "installation");
    let install_status = text(&installation, "status");
    if install_status == "disabled" {
        return show(
            "result",
            "Мод отключён",
            &text(&installation, "note"),
            false,
        );
    }
    if status == "done" {
        let checked = text(&get(&installation, "verification"), "status") == "ok";
        let (title, detail) = if install_status == "installed" {
            if checked {
                ("Озвучка установлена и проверена", "Можно запускать игру. Проверка файлов пройдена; звучание можно оценить в игре. Мод можно отключить в результате.".into())
            } else {
                (
                    "Мод установлен — нужна проверка",
                    "Нажмите «Проверить озвучку», чтобы проверить установленные файлы.".into(),
                )
            }
        } else {
            ("Аудиофайлы готовы", format!("Создано {} реплик. Откройте папку результата или прослушайте их в студии. Для этой игры подключение аудио выполняется отдельно.", number(&data, "succeeded")))
        };
        return show("result", title, &detail, false);
    }
    let installed = installation.is_truthy();
    let title = if status == "cancelled" {
        "Задача остановлена"
    } else if installed {
        "Аудио создано — установка требует внимания"
    } else {
        "Нужен повторный запуск"
    };
    let install_error = text(&installation, "error");
    let message = if install_error.is_empty() {
        error
    } else {
        install_error
    };
    let detail = if message.is_empty() {
        format!("Готово {} из {}. Нажмите «Продолжить автоматически»: проверенные файлы будут использованы повторно.", number(&data, "succeeded"), total(&data))
    } else {
        friendly_error(js_sys::Error::new(&message).into())
    };
    show(
        if installed { "install" } else { "synthesis" },
        title,
        &detail,
        status != "cancelled",
    )?;
    hidden("auto-retry", false)
}

#[wasm_bindgen]
pub async fn auto_loaded(context: JsValue) -> Result<(), JsValue> {
    let data = get(&context, "data");
    if !input("auto-mode")?.checked() || get(&get(&context, "restored"), "schema").is_truthy() {
        return show(
            "voice",
            "Игра открыта — настройки доступны",
            &format!(
                "{} реплик. Выберите голос и нажмите «Создать озвучку», когда будете готовы.",
                number(&data, "total")
            ),
            false,
        );
    }
    if !select("dub-direction")?.value().is_empty() {
        return show(
            "voice",
            "Можно послушать пробный дубляж",
            if get(&data, "install_supported").is_truthy() {
                "Проверьте переводчик и голос. После пробы можно установить полный дубляж."
            } else {
                "Проверьте переводчик и голос. Для этой игры будут созданы WAV-файлы для отдельного подключения."
            },
            false,
        );
    }
    auto_start(false, false).await
}

#[wasm_bindgen]
pub async fn auto_restore() -> Result<(), JsValue> {
    let storage = web_sys::window().unwrap().session_storage().ok().flatten();
    let saved = storage
        .and_then(|s| s.get_item("agv-current-job").ok().flatten())
        .and_then(|value| JSON::parse(&value).ok())
        .unwrap_or(JsValue::NULL);
    let saved_project = get(&saved, "project");
    let id = get(&saved, "id");
    if text(&saved_project, "schema") != "anygamevoice-project"
        || get(&saved_project, "path").as_string().is_none()
        || !js_sys::Number::is_integer(&id)
    {
        return Ok(());
    }
    if let Some(sdk) = get(&saved_project, "renpy_sdk").as_string() {
        input("renpy-sdk")?.set_value(&sdk);
    }
    let automatic = get(&saved_project, "automatic").as_bool() != Some(false);
    input("auto-mode")?.set_checked(automatic);
    by_id("manual-settings")?
        .dyn_into::<HtmlDetailsElement>()?
        .set_open(!automatic);
    input("game-path")?.set_value(&text(&saved_project, "path"));
    select("tts-engine")?.set_value(&text(&saved_project, "engine"));
    input("voice-path")?.set_value(&text(&saved_project, "voice"));
    select("voice-select")?.set_value("");
    let language = text(&saved_project, "language");
    select("voice-language")?.set_value(if language.is_empty() { "ru" } else { &language });
    let emotion = text(&saved_project, "emotion");
    select("voice-emotion")?.set_value(if emotion.is_empty() {
        "neutral"
    } else {
        &emotion
    });
    select("worker-count")?.set_value(&number(&saved_project, "workers").max(1).to_string());
    render_voice_options();
    project::load_game(get(&saved_project, "demo").is_truthy(), saved_project).await?;
    if project::game_path().is_empty() {
        return Ok(());
    }
    let id = number(&saved, "id") as u32;
    let result = async {
        let snapshot =
            JsFuture::from(api(&format!("/api/studio/mod/{id}"), &JsValue::UNDEFINED)).await?;
        let game = project::game_path();
        let path = text(&snapshot, "game_path");
        let result_path = text(&get(&snapshot, "result"), "game_path");
        if (!path.is_empty() && path != game)
            || (get(&snapshot, "result").is_truthy() && result_path != game)
        {
            return Err(JsValue::from_str("Сервер перезапущен."));
        }
        project::set_job(snapshot);
        navigation::set_navigation_tab("jobs")?;
        JsFuture::from(poll_job(id)).await?;
        Ok::<(), JsValue>(())
    }
    .await;
    if result.is_err() {
        show("voice", "Проект восстановлен", "Сервер перезапущен. Продолжите автоматически: проверенные аудиофайлы сохранены на диске.", false)?;
        hidden("auto-retry", false)?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn auto_reset() -> Result<(), JsValue> {
    if let Ok(Some(storage)) = web_sys::window().unwrap().session_storage() {
        let _ = storage.remove_item("agv-current-job");
    }
    hidden("auto-retry", true)?;
    hidden("auto-choices", true)?;
    show("folder", "Выберите папку — начнём автоматически", "Для Ren’Py и Lost Coast установим и проверим мод. Для RPG Maker и Godot подготовим аудиофайлы.", false)
}

fn sync() -> Result<(), JsValue> {
    let disabled = occupied();
    for id in [
        "auto-mode",
        "steam-games",
        "auto-retry",
        "renpy-sdk",
        "browse-sdk",
        "help-choose",
        "help-demo",
    ] {
        Reflect::set(by_id(id)?.as_ref(), &"disabled".into(), &disabled.into())?;
    }
    let buttons = doc().query_selector_all("#auto-choices button")?;
    for i in 0..buttons.length() {
        Reflect::set(
            &buttons.get(i).unwrap(),
            &"disabled".into(),
            &disabled.into(),
        )?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn mount_automatic() -> Result<(), JsValue> {
    EVENTS.with(|events| -> Result<(), JsValue> {
        if !events.borrow().is_empty() { return Ok(()); }
        if let Ok(Some(storage)) = web_sys::window().unwrap().local_storage() {
            if let Ok(Some(sdk)) = storage.get_item("agv-renpy-sdk") { input("renpy-sdk")?.set_value(&sdk); }
        }
        let mut listeners = vec![
            Listener::new(by_id("renpy-sdk")?, "change", |_| {
                if let Ok(Some(storage)) = web_sys::window().unwrap().local_storage() { let _ = storage.set_item("agv-renpy-sdk", input("renpy-sdk")?.value().trim()); } Ok(())
            })?,
            Listener::new(doc(), "agv:controls", |_| sync())?,
            Listener::new(by_id("help-button")?, "click", |_| by_id("help-dialog")?.dyn_into::<HtmlDialogElement>()?.show_modal())?,
            Listener::new(by_id("help-demo")?, "click", |_| { by_id("help-dialog")?.dyn_into::<HtmlDialogElement>()?.close(); let _ = open_demo(); Ok(()) })?,
            Listener::new(by_id("auto-retry")?, "click", |_| { spawn(auto_start(!input("auto-mode")?.checked(), RETRY_TRIAL.with(Cell::get))); Ok(()) })?,
            Listener::new(by_id("auto-selected")?, "click", |_| { spawn(auto_start(true, false)); Ok(()) })?,
            Listener::new(by_id("auto-choices")?, "click", |event| {
                if let Some(path) = event.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|e| e.closest("button[data-path]").ok().flatten()).and_then(|e| e.get_attribute("data-path")) {
                    input("game-path")?.set_value(&path); spawn(project::load_game(false, JsValue::UNDEFINED));
                }
                Ok(())
            })?,
        ];
        for id in ["tts-engine", "voice-select", "voice-path", "voice-language", "voice-emotion", "output-path", "worker-count"] {
            listeners.push(Listener::new(by_id(id)?, "change", |_| {
                if player::is_busy() || project::is_loading() || running() { return Ok(()); }
                input("auto-mode")?.set_checked(false); dialogue::update_controls();
                show("voice", "Ручные настройки", "Создайте аудио или, для Ren’Py и Lost Coast, создайте и подключите выбранный голос.", false)
            })?);
        }
        listeners.push(Listener::new(by_id("auto-mode")?, "change", |_| {
            dialogue::update_controls();
            let enabled = input("auto-mode")?.checked();
            by_id("manual-settings")?.dyn_into::<HtmlDetailsElement>()?.set_open(!enabled);
            show("folder", if enabled { "Автоматический режим включён" } else { "Ручной режим" },
                if enabled { "При следующем выборе игры запись запустится сама. Текущие настройки можно сохранить как проект." } else { "Выберите игру, настройте голос и нажмите «Создать озвучку»." }, false)
        })?);
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
