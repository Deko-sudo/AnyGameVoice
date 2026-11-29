//! Explicit component installation, progress and continuation of the saved project.
use crate::project::{get, hidden, input, label, object, select, text};
use crate::{
    automatic, cast, dialogue,
    dom::{by_id, doc, node, Listener},
    project,
};
use js_sys::{Array, Object, Promise, Reflect, JSON};
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlButtonElement, HtmlDetailsElement, HtmlDialogElement, HtmlProgressElement};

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
    #[wasm_bindgen(js_name = openDemo)]
    fn open_demo() -> Promise;
}
struct Setup {
    plan: JsValue,
    params: JsValue,
    task: JsValue,
    resume: JsValue,
    revision: u64,
    epoch: u64,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            plan: JsValue::NULL,
            params: JsValue::NULL,
            task: JsValue::NULL,
            resume: JsValue::NULL,
            revision: 0,
            epoch: 0,
        }
    }
}
thread_local! {
    static SETUP: RefCell<Setup> = RefCell::new(Setup::default());
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}
fn spawn(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    spawn_local(async {
        if let Err(error) = task.await {
            web_sys::console::error_1(&error);
        }
    });
}
fn dialog() -> Result<HtmlDialogElement, JsValue> {
    by_id("setup-dialog")?.dyn_into().map_err(Into::into)
}
fn button(id: &str) -> Result<HtmlButtonElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn components(plan: &JsValue) -> Array {
    let rows = get(plan, "components");
    if Array::is_array(&rows) {
        Array::from(&rows)
    } else {
        Array::new()
    }
}
fn needed(plan: &JsValue) -> bool {
    components(plan)
        .iter()
        .any(|c| get(&c, "needed").is_truthy())
}
fn decimal(value: f64) -> String {
    js_sys::Number::from(value)
        .to_fixed(1)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "0.0".into())
}
fn number(value: &JsValue, key: &str) -> f64 {
    get(value, key).as_f64().unwrap_or_default()
}
fn task_id(context: &JsValue) -> String {
    let id = get(context, "id");
    let id = id
        .as_string()
        .or_else(|| id.as_f64().map(|n| n.to_string()))
        .unwrap_or_default();
    js_sys::encode_uri_component(&id)
        .as_string()
        .unwrap_or_default()
}
fn bytes(value: f64) -> String {
    format!("{} МБ", decimal(value / 1048576.0))
}
fn sync() -> Result<(), JsValue> {
    let (task, plan) = SETUP.with(|s| (s.borrow().task.is_truthy(), s.borrow().plan.clone()));
    button("setup-button")?.set_disabled(
        crate::player::is_busy()
            || project::setup_busy()
            || project::is_loading()
            || automatic::running(),
    );
    select("setup-language")?.set_disabled(task);
    button("setup-install")?
        .set_disabled(task || !get(&plan, "supported").is_truthy() || !needed(&plan));
    button("setup-manual")?.set_disabled(task);
    hidden("setup-cancel", !task)
}
fn render_plan(plan: &JsValue) -> Result<(), JsValue> {
    let list = by_id("setup-list")?;
    list.set_text_content(None);
    for component in components(plan).iter() {
        let row = node(&list, "article", "setup-component", "")?;
        node(&row, "strong", "", &text(&component, "name"))?;
        let missing = get(&component, "needed").is_truthy();
        node(
            &row,
            "span",
            "setup-state",
            if missing {
                "Нужно установить"
            } else {
                "Уже установлено"
            },
        )?;
        if missing {
            let prefix = if get(&component, "estimated").is_truthy() {
                "Около "
            } else {
                ""
            };
            node(
                &row,
                "p",
                "",
                &format!(
                    "{prefix}{} · {}",
                    bytes(number(&component, "download_bytes")),
                    text(&component, "license")
                ),
            )?;
        }
        node(&row, "p", "field-hint", &text(&component, "note"))?;
        let link = node(&row, "a", "text-link", "Источник и лицензия")?;
        link.set_attribute("href", &text(&component, "source"))?;
        link.set_attribute("target", "_blank")?;
        link.set_attribute("rel", "noopener noreferrer")?;
    }
    let reason = text(plan, "reason");
    let summary = if !reason.is_empty() {
        reason
    } else if get(plan, "ready").is_truthy() {
        "Все необходимые компоненты уже доступны.".into()
    } else {
        format!(
            "Потребуется скачать примерно {}. Размер Python-зависимостей может отличаться.",
            bytes(number(plan, "download_bytes"))
        )
    };
    label("setup-summary", &summary)?;
    label("setup-status", &text(plan, "note"))?;
    sync()
}
async fn load_plan() -> Result<(), JsValue> {
    let engine = project::game_engine();
    let params = object(&[
        ("language", select("setup-language")?.value().into()),
        (
            "engine",
            if matches!(
                engine.as_str(),
                "renpy" | "source_lostcoast" | "rpgmaker" | "godot"
            ) {
                engine
            } else {
                "renpy".into()
            }
            .into(),
        ),
        ("sdk", input("renpy-sdk")?.value().trim().into()),
    ])?;
    let revision = SETUP.with(|s| {
        let mut s = s.borrow_mut();
        s.revision += 1;
        s.plan = JsValue::NULL;
        s.params = params.clone();
        s.revision
    });
    sync()?;
    label("setup-status", "Проверяем установленные компоненты…")?;
    let result = JsFuture::from(api("/api/studio/setup/plan", &params)).await;
    if SETUP.with(|s| s.borrow().revision != revision) {
        return Ok(());
    }
    match result {
        Ok(plan) => {
            SETUP.with(|s| s.borrow_mut().plan = plan.clone());
            render_plan(&plan)?;
        }
        Err(error) => label("setup-status", &friendly_error(error))?,
    }
    Ok(())
}

#[wasm_bindgen]
pub async fn setup_offer(next: JsValue, manual: bool) -> Result<(), JsValue> {
    if SETUP.with(|s| s.borrow().task.is_truthy()) {
        if !dialog()?.open() {
            dialog()?.show_modal()?;
        }
        return Ok(());
    }
    let language = select("voice-language")?.value();
    if next.as_string().as_deref() == Some("auto") && !matches!(language.as_str(), "ru" | "en") {
        return Ok(());
    }
    SETUP.with(|s| s.borrow_mut().resume = next);
    select("setup-language")?.set_value(if matches!(language.as_str(), "ru" | "en") {
        &language
    } else {
        "ru"
    });
    load_plan().await?;
    let show = SETUP.with(|s| {
        let s = s.borrow();
        manual || (get(&s.plan, "supported").is_truthy() && needed(&s.plan))
    });
    if show && !dialog()?.open() {
        dialog()?.show_modal()?;
    }
    Ok(())
}
fn save_task(context: &JsValue) {
    let _ = (|| -> Result<(), JsValue> {
        if let Some(storage) = web_sys::window().unwrap().session_storage()? {
            storage.set_item(
                "agv-component-setup",
                &JSON::stringify(context)?.as_string().unwrap_or_default(),
            )?;
        }
        Ok(())
    })();
}
fn release_task(finish: bool) {
    SETUP.with(|s| {
        let mut s = s.borrow_mut();
        s.task = JsValue::NULL;
        s.epoch += 1;
    });
    project::set_setup_busy(false);
    if finish {
        if let Ok(Some(storage)) = web_sys::window().unwrap().session_storage() {
            let _ = storage.remove_item("agv-component-setup");
        }
    }
}
fn controls() -> Result<(), JsValue> {
    dialogue::update_controls();
    sync()
}
fn restore_fields(saved: &JsValue) -> Result<(), JsValue> {
    input("auto-mode")?.set_checked(get(saved, "automatic").as_bool() != Some(false));
    select("tts-engine")?.set_value(&text(saved, "engine"));
    select("voice-select")?.set_value("");
    input("voice-path")?.set_value(&text(saved, "voice"));
    let language = text(saved, "language");
    select("voice-language")?.set_value(if language.is_empty() { "ru" } else { &language });
    let emotion = text(saved, "emotion");
    select("voice-emotion")?.set_value(if emotion.is_empty() {
        "neutral"
    } else {
        &emotion
    });
    select("worker-count")?.set_value(&number(saved, "workers").max(1.0).to_string());
    Ok(())
}
async fn complete(data: &JsValue, context: &JsValue) -> Result<(), JsValue> {
    let result = get(data, "result");
    let sdk = text(&result, "sdk");
    if !sdk.is_empty() {
        input("renpy-sdk")?.set_value(&sdk);
        input("renpy-sdk")?.dispatch_event(&web_sys::Event::new("change")?)?;
    }
    JsFuture::from(refresh_voices()).await?;
    load_plan().await?;
    label(
        "setup-status",
        &format!(
            "Компоненты готовы. Пробная запись {} с выполнена.",
            decimal(number(&result, "preview_duration"))
        ),
    )?;
    notice(
        "Компоненты установлены и проверены пробной записью.",
        "success",
    );
    controls()?;
    let resume = text(context, "resume");
    if resume.is_empty() {
        release_task(true);
        return controls();
    }
    dialog()?.close();
    if resume == "demo" {
        release_task(true);
        controls()?;
        JsFuture::from(open_demo()).await?;
        return Ok(());
    }
    let saved = get(context, "project");
    let path = text(&saved, "path");
    if !project::game_path().is_empty() && !path.is_empty() && project::game_path() != path {
        release_task(true);
        controls()?;
        notice(
            "Подготовка завершена. Откройте исходный проект и повторите запуск.",
            "error",
        );
        return Ok(());
    }
    if project::game_path().is_empty() && !path.is_empty() {
        restore_fields(&saved)?;
        input("game-path")?.set_value(&path);
        // Preserve the recovery record while project restoration awaits the backend.
        release_task(false);
        controls()?;
        project::load_game(get(&saved, "demo").is_truthy(), saved.clone()).await?;
    } else if resume == "selected" && saved.is_truthy() {
        restore_fields(&saved)?;
        input("auto-mode")?.set_checked(false);
        input("output-path")?.set_value(&text(&saved, "out"));
        cast::replace_assignments(get(&saved, "character_voices").dyn_into::<Object>().ok());
        let blend = get(&saved, "voice_blend");
        project::set_voice_blend(if blend.is_truthy() {
            blend
        } else {
            project::default_voice_blend()
        });
        render_voice_options();
    }
    if !path.is_empty() && project::game_path() != path {
        release_task(true);
        controls()?;
        notice(
            "Проект не восстановлен. Откройте его и повторите запуск.",
            "error",
        );
        return Ok(());
    }
    release_task(true);
    controls()?;
    if !project::game_path().is_empty() && (resume == "selected" || input("auto-mode")?.checked()) {
        automatic::auto_start(resume == "selected", false).await?;
    }
    Ok(())
}
async fn delay(ms: i32) -> Result<(), JsValue> {
    JsFuture::from(Promise::new(&mut |resolve, reject| {
        if let Err(error) = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
        {
            let _ = reject.call1(&JsValue::UNDEFINED, &error);
        }
    }))
    .await?;
    Ok(())
}
async fn poll() -> Result<(), JsValue> {
    let epoch = SETUP.with(|s| s.borrow().epoch);
    loop {
        let context = SETUP.with(|s| s.borrow().task.clone());
        if !context.is_truthy() || SETUP.with(|s| s.borrow().epoch != epoch) {
            return Ok(());
        }
        let id = task_id(&context);
        let result =
            JsFuture::from(api(&format!("/api/studio/setup/{id}"), &JsValue::UNDEFINED)).await;
        if SETUP.with(|s| s.borrow().epoch != epoch) {
            return Ok(());
        }
        match result {
            Ok(data) => {
                let error = text(&data, "error");
                let stage = text(&data, "stage");
                let stage_label = match stage.as_str() {
                    "preparing" => "Подготавливаем компоненты",
                    "runtime" => "Устанавливаем изолированное окружение",
                    "downloading" => "Загружаем голос",
                    "sdk" => "Подготавливаем SDK",
                    "testing" => "Проверяем пробной записью",
                    _ => "Подготовка",
                };
                let component = text(&data, "component");
                let mut status_label = stage_label.to_string();
                if !component.is_empty() {
                    status_label.push_str(&format!(" · {component}"));
                }
                let total = number(&data, "total");
                if total != 0.0 {
                    status_label.push_str(&format!(
                        " · {} из {}",
                        bytes(number(&data, "received")),
                        bytes(total)
                    ));
                }
                label(
                    "setup-status",
                    if error.is_empty() {
                        &status_label
                    } else {
                        &error
                    },
                )?;
                let progress = by_id("setup-progress")?.dyn_into::<HtmlProgressElement>()?;
                progress.set_hidden(false);
                if total != 0.0 {
                    progress.set_max(total);
                    progress.set_value(number(&data, "received"));
                } else {
                    progress.remove_attribute("value")?;
                }
                let status = text(&data, "status");
                button("setup-cancel")?.set_disabled(status == "cancelling");
                if matches!(status.as_str(), "running" | "cancelling") {
                    delay(750).await?;
                    continue;
                }
                progress.set_hidden(true);
                if status == "done" {
                    if let Err(error) = complete(&data, &context).await {
                        if SETUP.with(|s| s.borrow().task.is_truthy()) {
                            label(
                                "setup-status",
                                &format!("{} Повторим проверку состояния.", friendly_error(error)),
                            )?;
                            delay(3000).await?;
                            continue;
                        }
                        release_task(true);
                        controls()?;
                        label("setup-status", &friendly_error(error))?;
                    }
                } else {
                    release_task(true);
                    notice(
                        if error.is_empty() {
                            "Подготовка остановлена. Проверенные компоненты сохранены."
                        } else {
                            &error
                        },
                        if status == "failed" { "error" } else { "" },
                    );
                }
                return controls();
            }
            Err(error) => {
                if number(&error, "status") == 404.0 {
                    release_task(true);
                    controls()?;
                    label("setup-status", "Сервер перезапущен. Откройте подготовку повторно: завершённые загрузки сохранены.")?;
                    return Ok(());
                }
                label(
                    "setup-status",
                    &format!("{} Повторим проверку состояния.", friendly_error(error)),
                )?;
                delay(3000).await?;
            }
        }
    }
}
async fn install() -> Result<(), JsValue> {
    let (plan, params, resume, task) = SETUP.with(|s| {
        let s = s.borrow();
        (
            s.plan.clone(),
            s.params.clone(),
            s.resume.clone(),
            s.task.is_truthy(),
        )
    });
    if !plan.is_truthy() || task || button("setup-install")?.disabled() {
        return Ok(());
    }
    button("setup-install")?.set_disabled(true);
    let result = async {
        let body = Object::assign(&Object::new(), &Object::from(params.clone()));
        let selected = Array::new();
        for component in components(&plan)
            .iter()
            .filter(|c| get(c, "needed").is_truthy())
        {
            selected.push(&get(&component, "id"));
        }
        Reflect::set(&body, &"components".into(), &selected)?;
        Reflect::set(&body, &"allow_downloads".into(), &true.into())?;
        let response = JsFuture::from(api("/api/studio/setup", &body)).await?;
        let context = object(&[
            ("id", get(&response, "task_id")),
            ("resume", resume),
            ("params", params),
            ("plan", plan),
            (
                "project",
                if project::game_path().is_empty() {
                    JsValue::NULL
                } else {
                    settings()
                },
            ),
        ])?;
        save_task(&context);
        SETUP.with(|s| {
            let mut s = s.borrow_mut();
            s.task = context;
            s.epoch += 1;
        });
        project::set_setup_busy(true);
        controls()?;
        poll().await
    }
    .await;
    if let Err(error) = result {
        label("setup-status", &friendly_error(error))?;
        sync()?;
    }
    Ok(())
}
async fn cancel() -> Result<(), JsValue> {
    let context = SETUP.with(|s| s.borrow().task.clone());
    if !context.is_truthy() {
        return Ok(());
    }
    button("setup-cancel")?.set_disabled(true);
    if let Err(error) = JsFuture::from(api(
        &format!("/api/studio/setup/{}/cancel", task_id(&context)),
        &Object::new(),
    ))
    .await
    {
        label("setup-status", &friendly_error(error))?;
        button("setup-cancel")?.set_disabled(false);
    }
    Ok(())
}

#[wasm_bindgen]
pub async fn setup_restore() -> Result<(), JsValue> {
    let saved = web_sys::window()
        .unwrap()
        .session_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item("agv-component-setup").ok().flatten())
        .and_then(|v| JSON::parse(&v).ok())
        .unwrap_or(JsValue::NULL);
    if !get(&saved, "id").is_truthy() {
        return Ok(());
    }
    let result = async {
        let data = JsFuture::from(api(
            &format!("/api/studio/setup/{}", task_id(&saved)),
            &JsValue::UNDEFINED,
        ))
        .await?;
        let params = get(&saved, "params");
        let language = text(&params, "language");
        let result_language = text(&get(&data, "result"), "language");
        select("setup-language")?.set_value(if !language.is_empty() {
            &language
        } else if !result_language.is_empty() {
            &result_language
        } else {
            "ru"
        });
        let plan = get(&saved, "plan");
        if plan.is_truthy() {
            SETUP.with(|s| {
                let mut s = s.borrow_mut();
                s.plan = plan.clone();
                s.params = params;
            });
            render_plan(&plan)?;
        }
        SETUP.with(|s| {
            let mut s = s.borrow_mut();
            s.task = saved;
            s.epoch += 1;
        });
        project::set_setup_busy(true);
        controls()?;
        dialog()?.show_modal()?;
        poll().await
    }
    .await;
    if result.is_err() {
        release_task(true);
        controls()?;
        notice("Сервер перезапущен. Откройте «Подготовить приложение» повторно: завершённые загрузки сохранены.", "");
    }
    Ok(())
}

#[wasm_bindgen]
pub fn mount_setup() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let listeners = vec![
            Listener::new(by_id("setup-button")?, "click", |_| {
                spawn(setup_offer(JsValue::NULL, true));
                Ok(())
            })?,
            Listener::new(by_id("setup-language")?, "change", |_| {
                spawn(load_plan());
                Ok(())
            })?,
            Listener::new(by_id("setup-install")?, "click", |_| {
                spawn(install());
                Ok(())
            })?,
            Listener::new(by_id("setup-cancel")?, "click", |_| {
                spawn(cancel());
                Ok(())
            })?,
            Listener::new(by_id("setup-manual")?, "click", |_| {
                dialog()?.close();
                by_id("manual-settings")?
                    .dyn_into::<HtmlDetailsElement>()?
                    .set_open(true);
                input("renpy-sdk")?.focus()?;
                Ok(())
            })?,
            Listener::new(doc(), "agv:controls", |_| sync())?,
        ];
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
