//! Background job polling, results and mod actions.
use crate::project::{get, hidden, input, label, object, text};
use crate::{
    automatic, cast, dialogue,
    dom::{by_id, delay, node, Listener},
    dubbing, navigation, network, player, project, project_io, studio,
};
use js_sys::{Array, Object, Reflect};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlAudioElement, HtmlButtonElement, HtmlProgressElement};

thread_local! {
    static EPOCH: Cell<u64> = const { Cell::new(0) };
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}
fn number(value: &JsValue, key: &str) -> usize {
    get(value, key).as_f64().unwrap_or_default() as usize
}
fn active(status: &str) -> bool {
    matches!(status, "running" | "queued" | "cancelling")
}
fn name(status: &str) -> &str {
    match status {
        "running" => "Идёт генерация",
        "queued" => "В очереди",
        "cancelling" => "Останавливаем запись",
        "done" => "Озвучка создана",
        "partial" => "Часть реплик требует внимания",
        "failed" => "Генерация не завершена",
        "cancelled" => "Генерация остановлена",
        other => other,
    }
}
fn announce(message: &str, kind: &str) -> Result<(), JsValue> {
    studio::notice(message.into(), Some(kind.into()))
}
fn report(error: JsValue) {
    let _ = announce(&studio::friendly_error(error), "error");
}
fn spawn(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    spawn_local(async {
        if let Err(error) = task.await {
            report(error);
        }
    });
}
fn action(
    parent: &Element,
    class: &str,
    text: &str,
    action: &str,
) -> Result<HtmlButtonElement, JsValue> {
    let button: HtmlButtonElement = node(parent, "button", class, text)?.dyn_into()?;
    button.set_attribute("data-job-action", action)?;
    Ok(button)
}
fn error_node(parent: &Element, tag: &str, message: &str) -> Result<(), JsValue> {
    node(
        parent,
        tag,
        "notice error",
        &studio::friendly_error(js_sys::Error::new(message).into()),
    )?;
    Ok(())
}
fn render_result(box_: &Element, job: &JsValue, result: &JsValue) -> Result<(), JsValue> {
    let lines = Array::from(&get(result, "lines"));
    let trial = get(result, "trial").is_truthy();
    let text_only = get(job, "text_only").is_truthy();
    let id = number(job, "id");
    if trial {
        node(box_, "h3", "", "Пробный дубляж")?;
        node(box_, "p", "field-hint", "Сравните перевод с оригиналом и послушайте запись. Для нового варианта выберите другую модель перевода или другой голос.")?;
        for row in lines.iter() {
            let original = text(&get(&row, "metadata"), "original_text");
            let translated = text(&row, "text");
            node(
                box_,
                "p",
                "",
                if original.is_empty() {
                    &translated
                } else {
                    &original
                },
            )?;
            if !original.is_empty() {
                node(box_, "p", "", &translated)?;
            }
            if text(&row, "status") == "done" {
                let audio: HtmlAudioElement = node(box_, "audio", "", "")?.dyn_into()?;
                audio.set_controls(true);
                audio.set_preload("none");
                audio.set_attribute("aria-label", &format!("Запись: {translated}"))?;
                audio.set_src(&format!("/api/studio/mod/{id}/audio/{}", text(&row, "id")));
            }
        }
    }
    let installation = get(result, "installation");
    let location = node(box_, "details", "job-location", "")?;
    node(&location, "summary", "", "Где сохранены файлы")?;
    node(&location, "p", "job-path", &text(result, "out"))?;
    let install_path = text(&installation, "path");
    if !install_path.is_empty() {
        node(&location, "p", "job-path", &install_path)?;
    }
    let failures = lines
        .iter()
        .filter(|row| text(row, "status") == "failed")
        .take(20)
        .collect::<Vec<_>>();
    if !failures.is_empty() {
        let errors = node(box_, "ul", "job-errors", "")?;
        for row in failures {
            node(
                &errors,
                "li",
                "",
                &format!(
                    "{} · {}: {}",
                    cast::speaker_name(&text(&row, "speaker")),
                    text(&row, "source_file"),
                    text(&row, "error")
                ),
            )?;
        }
    }
    let installed = text(&installation, "status");
    let installed_name = if text(&installation, "engine") == "renpy" {
        "Ren’Py"
    } else {
        "Lost Coast"
    };
    if !trial && !text_only {
        let help = if installed == "installed" {
            if text(&get(&installation, "verification"), "status") == "ok" {
                format!("Озвучка {installed_name} установлена и проверена. Перезапустите игру. Исходные файлы сохранены.")
            } else {
                "Мод установлен, но проверка не подтверждена. Нажмите «Проверить озвучку».".into()
            }
        } else if installed == "disabled" {
            text(&installation, "note")
        } else {
            "WAV-файлы и отчёт сохранены. Для этой игры подключение аудио выполняется отдельно."
                .into()
        };
        node(box_, "p", "job-help", &help)?;
    }
    let error = text(&installation, "error");
    if !error.is_empty() {
        error_node(box_, "p", &error)?;
    }
    if installed == "installed" {
        action(
            box_,
            "button primary",
            &format!("Запустить {installed_name}"),
            "launch",
        )?;
        action(box_, "button secondary", "Проверить озвучку", "verify")?
            .set_disabled(player::is_busy() || automatic::running());
        action(box_, "text-link", "Отключить озвучку", "disable")?;
    }
    action(
        box_,
        "button secondary",
        "Открыть папку результата",
        "open-folder",
    )?;
    let actions = node(box_, "div", "job-result-actions", "")?;
    action(&actions, "button secondary", "Скачать манифест", "download")?
        .prepend_with_node_1(studio::icon("download")?.as_ref())?;
    if text_only {
        action(&actions, "button secondary", "Посмотреть перевод", "read")?;
    } else if number(job, "succeeded") > 0 {
        action(&actions, "button secondary", "К готовым репликам", "listen")?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn render_job() -> Result<(), JsValue> {
    let job = project::current_job();
    if job.is_truthy() {
        automatic::auto_job(job.clone())?;
    }
    let box_ = by_id("jobs-content")?;
    box_.set_text_content(None);
    if !job.is_truthy() {
        let empty = node(&box_, "div", "job-empty", "")?;
        node(&empty, "h3", "", "Студия готова к записи")?;
        node(&empty, "p", "", "Выберите модель голоса и папку результата. Готовые реплики будут доступны для прослушивания.")?;
        return Ok(());
    }
    let status = text(&job, "status");
    let text_only = get(&job, "text_only").is_truthy();
    let heading = if text_only && status == "done" {
        "Перевод готов"
    } else if text_only && status == "running" {
        "Переводим реплики"
    } else {
        name(&status)
    };
    node(&box_, "h3", "job-status-heading", heading)?;
    let succeeded = number(&job, "succeeded");
    let failed = number(&job, "failed");
    let processed = succeeded + failed;
    let total = number(&job, "total");
    let cached = number(&job, "cached");
    let summary = if total > 0 {
        format!(
            "{succeeded} из {total} реплик готовы · Ошибок: {failed}{}",
            if cached > 0 {
                format!(" · Из кэша: {cached}")
            } else {
                String::new()
            }
        )
    } else if active(&status) {
        "Проверяем модель и сценарии…".into()
    } else {
        "Запись не началась.".into()
    };
    node(&box_, "p", "job-summary", &summary)?;
    if automatic::running() {
        let progress: HtmlProgressElement =
            node(&box_, "progress", "job-content-progress", "")?.dyn_into()?;
        progress.set_max(total.max(1) as f64);
        if total > 0 {
            progress.set_value(processed as f64);
        } else {
            progress.remove_attribute("value")?;
        }
        progress.set_attribute("aria-label", "Готовность реплик")?;
        node(
            &box_,
            "p",
            "job-help",
            if status == "cancelling" {
                "Остановимся после текущих реплик. Готовое аудио сохранится."
            } else {
                "Можно перейти к другим разделам. После остановки повторный запуск использует готовые файлы."
            },
        )?;
    }
    let error = text(&job, "error");
    if !error.is_empty() {
        error_node(&box_, "div", &error)?;
    }
    let result = get(&job, "result");
    if result.is_truthy() {
        render_result(&box_, &job, &result)?;
    }
    hidden("mini-progress", false)?;
    let progress = by_id("progress")?.dyn_into::<HtmlProgressElement>()?;
    progress.set_max(total.max(1) as f64);
    if total > 0 {
        progress.set_value(processed as f64);
    } else if active(&status) {
        progress.remove_attribute("value")?;
    } else {
        progress.set_value(0.0);
    }
    label(
        "progress-label",
        &if total > 0 {
            format!(
                "{succeeded}/{total} готовы{}",
                if failed > 0 {
                    format!(" · {failed} ошибок")
                } else {
                    String::new()
                }
            )
        } else {
            name(&status).into()
        },
    )?;
    label(
        "project-state",
        if text_only {
            heading
        } else if automatic::running() {
            "Идёт запись"
        } else if status == "done" {
            "Аудио готово"
        } else {
            "Диалоги извлечены"
        },
    )?;
    hidden("job-indicator", !automatic::running())?;
    studio::update_controls()
}

fn current(id: u32, epoch: u64) -> bool {
    number(&project::current_job(), "id") == id as usize && EPOCH.with(Cell::get) == epoch
}
fn schedule(id: u32, epoch: u64, ms: i32) {
    spawn(async move {
        delay(ms).await?;
        if current(id, epoch) {
            poll_once(id, epoch).await?;
        }
        Ok(())
    });
}
async fn poll_once(id: u32, epoch: u64) -> Result<(), JsValue> {
    let response = network::api(&format!("/api/studio/mod/{id}"), JsValue::UNDEFINED).await;
    if !current(id, epoch) {
        return Ok(());
    }
    match response {
        Ok(job) => {
            project::set_job(job.clone());
            let result = get(&job, "result");
            let rows = get(&result, "lines");
            dialogue::replace_results(
                if Array::is_array(&rows) {
                    Array::from(&rows)
                } else {
                    Array::new()
                },
                id,
            );
            render_job()?;
            dialogue::render_lines()?;
            let status = text(&job, "status");
            if active(&status) {
                schedule(id, epoch, 1000);
            } else if get(&job, "text_only").is_truthy() && status == "done" {
                announce(
                    "Перевод сохранён. Откройте «Диалоги», чтобы прочитать реплики.",
                    "success",
                )?;
            } else {
                let error = text(&job, "error");
                let message = if status == "done" {
                    if text(
                        &get(&get(&result, "installation"), "verification"),
                        "status",
                    ) == "ok"
                    {
                        "Озвучка установлена и проверена. Можно запускать игру.".into()
                    } else {
                        "Аудиофайлы созданы. Готовые реплики можно прослушать в таблице.".into()
                    }
                } else if !error.is_empty() {
                    studio::friendly_error(js_sys::Error::new(&error).into())
                } else {
                    name(&status).into()
                };
                announce(
                    &message,
                    if status == "done" {
                        "success"
                    } else if matches!(status.as_str(), "failed" | "partial") {
                        "error"
                    } else {
                        ""
                    },
                )?;
            }
        }
        Err(error) => {
            announce(
                &format!(
                    "{} Повторим проверку статуса через несколько секунд.",
                    studio::friendly_error(error)
                ),
                "error",
            )?;
            schedule(id, epoch, 4000);
        }
    }
    Ok(())
}
#[wasm_bindgen]
pub async fn poll_job(id: u32) -> Result<(), JsValue> {
    let epoch = EPOCH.with(|epoch| {
        epoch.set(epoch.get() + 1);
        epoch.get()
    });
    poll_once(id, epoch).await
}
#[wasm_bindgen]
pub fn clear_job() {
    EPOCH.with(|epoch| epoch.set(epoch.get() + 1));
    project::set_job(JsValue::NULL);
}

#[wasm_bindgen]
pub async fn generate(trial: bool, text_only: bool) -> Result<(), JsValue> {
    if by_id(if text_only {
        "dub-text"
    } else {
        "generate-button"
    })?
    .dyn_into::<HtmlButtonElement>()?
    .disabled()
    {
        return Ok(());
    }
    player::set_busy(true);
    studio::update_controls()?;
    announce("Подготавливаем генерацию…", "")?;
    let result = async {
        let body = Object::assign(
            &Object::from(studio::settings()?),
            &Object::from(dubbing::dubbing_request(trial)?),
        );
        Reflect::set(&body, &"text_only".into(), &text_only.into())?;
        let response = network::api("/api/studio/mod", body.into()).await?;
        let id = number(&response, "job_id") as u32;
        project::set_job(object(&[
            ("id", id.into()),
            ("text_only", text_only.into()),
            ("status", "running".into()),
            ("total", 0.into()),
            ("succeeded", 0.into()),
            ("failed", 0.into()),
        ])?);
        automatic::remember_job(id);
        navigation::set_navigation_tab("jobs")?;
        render_job()?;
        poll_job(id).await
    }
    .await;
    if let Err(error) = result {
        report(error);
    }
    player::set_busy(false);
    studio::update_controls()
}

async fn result_action(button: HtmlButtonElement) -> Result<(), JsValue> {
    let action = button.get_attribute("data-job-action").unwrap_or_default();
    let job = project::current_job();
    let result = get(&job, "result");
    match action.as_str() {
        "download" => return project_io::download_json(result, "anygamevoice.json"),
        "read" | "listen" => {
            dialogue::set_view(if action == "read" { "all" } else { "ready" })?;
            return navigation::set_navigation_tab("dialogue");
        }
        _ => {}
    }
    let locking = matches!(action.as_str(), "verify" | "disable");
    if locking && (player::is_busy() || automatic::running()) {
        return Ok(());
    }
    if locking {
        player::set_busy(true);
        studio::update_controls()?;
    }
    button.set_disabled(true);
    let id = number(&job, "id");
    let response = network::api(
        &format!("/api/studio/mod/{id}/{action}"),
        Object::new().into(),
    )
    .await;
    let outcome = async {
        match response {
            Ok(response) => {
                match action.as_str() {
                    "launch" => announce(&text(&response, "note"), "success")?,
                    "verify" => {
                        let installation = get(&response, "installation");
                        Reflect::set(&result, &"installation".into(), &installation)?;
                        Reflect::set(&job, &"status".into(), &get(&response, "status"))?;
                        Reflect::set(&result, &"status".into(), &get(&response, "status"))?;
                        render_job()?;
                        let error = text(&installation, "error");
                        announce(
                            if error.is_empty() {
                                "Проверка мода пройдена. Файлы соответствуют сценарию."
                            } else {
                                &error
                            },
                            if error.is_empty() { "success" } else { "error" },
                        )?;
                    }
                    "disable" => {
                        Reflect::set(&result, &"installation".into(), &response)?;
                        render_job()?;
                        announce(&text(&response, "note"), "success")?;
                    }
                    _ => {}
                }
                Ok(())
            }
            Err(error) => {
                report(error);
                Ok(())
            }
        }
    }
    .await;
    if let Err(error) = outcome {
        report(error);
    }
    if locking {
        player::set_busy(false);
        studio::update_controls()?;
    }
    button.set_disabled(false);
    Ok(())
}
async fn cancel() -> Result<(), JsValue> {
    let job = project::current_job();
    let id = number(&job, "id");
    network::api(
        &format!("/api/studio/mod/{id}/cancel"),
        Object::new().into(),
    )
    .await?;
    if number(&project::current_job(), "id") == id {
        Reflect::set(&job, &"status".into(), &"cancelling".into())?;
        render_job()?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn mount_jobs() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let listeners = vec![
            Listener::new(by_id("generate-button")?, "click", |_| {
                if input("auto-mode")?.checked() {
                    spawn(automatic::auto_start(false, false));
                } else {
                    spawn(generate(false, false));
                }
                Ok(())
            })?,
            Listener::new(by_id("cancel-button")?, "click", |_| {
                spawn(cancel());
                Ok(())
            })?,
            Listener::new(by_id("jobs-content")?, "click", |event| {
                if let Some(button) = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .and_then(|target| target.closest("button[data-job-action]").ok().flatten())
                {
                    spawn(result_action(button.dyn_into()?));
                }
                Ok(())
            })?,
        ];
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
