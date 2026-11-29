//! Dialogue data, result matching and the paged project table.
use crate::dom::{by_id, doc, node, Listener};
use js_sys::{Array, JsString, Reflect, JSON};
use std::{cell::RefCell, collections::HashMap};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlButtonElement, HtmlElement, HtmlInputElement, HtmlSelectElement};

const PAGE_SIZE: usize = 6;

#[wasm_bindgen]
extern "C" {
    pub(crate) fn icon(name: &str) -> Element;

    #[wasm_bindgen(js_name = updateControls)]
    pub(crate) fn update_controls();
}

fn field(row: &JsValue, name: &str) -> JsValue {
    Reflect::get(row, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn string(row: &JsValue, name: &str) -> String {
    field(row, name).as_string().unwrap_or_default()
}

fn key(row: &JsValue, text: JsValue) -> String {
    let parts = Array::of4(
        &field(row, "source_file"),
        &field(row, "line_no"),
        &field(row, "speaker"),
        &text,
    );
    JSON::stringify(&parts)
        .expect("serializable dialogue identity")
        .into()
}

fn lowercase(text: &str) -> String {
    JsString::from(text).to_locale_lower_case(None).into()
}

struct Line {
    original: JsValue,
    key: String,
    speaker: String,
    text: String,
    location: String,
    search: String,
}

impl Line {
    fn new(row: JsValue) -> Self {
        let speaker = string(&row, "speaker");
        let text = string(&row, "text");
        let file = string(&row, "source_file");
        let number = field(&row, "line_no");
        let number = if number.is_truthy() {
            number
                .as_string()
                .or_else(|| number.as_f64().map(|n| n.to_string()))
                .unwrap_or_default()
        } else {
            "—".into()
        };
        Self {
            key: key(&row, field(&row, "text")),
            search: lowercase(&format!("{text} {speaker} {file}")),
            location: format!("{file}:{number}"),
            text,
            speaker,
            original: row,
        }
    }
}

struct Output {
    original: JsValue,
    status: String,
}

#[derive(Default)]
struct Dialogue {
    lines: Vec<Line>,
    results: HashMap<String, Output>,
    job_id: u32,
    page: usize,
    ready_only: bool,
}

thread_local! {
    static TABLE: RefCell<Dialogue> = RefCell::new(Dialogue::default());
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

#[wasm_bindgen]
pub fn replace_lines(rows: Array) {
    let lines = rows.iter().map(Line::new).collect();
    TABLE.with(|table| {
        *table.borrow_mut() = Dialogue {
            lines,
            ..Default::default()
        }
    });
}

#[wasm_bindgen]
pub fn line_count() -> usize {
    TABLE.with(|table| table.borrow().lines.len())
}

#[wasm_bindgen]
pub fn first_speaker_line(name: &str) -> JsValue {
    TABLE.with(|table| {
        table
            .borrow()
            .lines
            .iter()
            .find(|line| line.speaker == name)
            .map(|line| line.original.clone())
            .unwrap_or(JsValue::UNDEFINED)
    })
}

#[wasm_bindgen]
pub fn preview_text() -> String {
    TABLE.with(|table| {
        let table = table.borrow();
        table
            .lines
            .iter()
            .find(|line| line.speaker != "narrator")
            .filter(|line| !line.text.is_empty())
            .or_else(|| table.lines.first())
            .map(|line| line.text.clone())
            .unwrap_or_default()
    })
}

#[wasm_bindgen]
pub fn replace_results(rows: Array, job_id: u32) {
    let results = rows
        .iter()
        .map(|row| {
            let original_text = field(&field(&row, "metadata"), "original_text");
            let text = if original_text.is_null() || original_text.is_undefined() {
                field(&row, "text")
            } else {
                original_text
            };
            (
                key(&row, text),
                Output {
                    status: string(&row, "status"),
                    original: row,
                },
            )
        })
        .collect();
    TABLE.with(|table| {
        let mut table = table.borrow_mut();
        table.results = results;
        table.job_id = job_id;
    });
}

#[wasm_bindgen]
pub fn result_for(line: JsValue) -> JsValue {
    TABLE.with(|table| {
        table
            .borrow()
            .results
            .get(&key(&line, field(&line, "text")))
            .map(|result| result.original.clone())
            .unwrap_or(JsValue::UNDEFINED)
    })
}

fn render_row(
    body: &Element,
    index: usize,
    line: &Line,
    result: Option<&Output>,
) -> Result<(), JsValue> {
    let row = node(body, "tr", "", "")?;
    node(&row, "td", "line-number", &format!("{:02}", index + 1))?;
    node(&row, "td", "speaker-cell", "")?
        .append_child(crate::cast::speaker_badge(&line.speaker)?.as_ref())?;
    let text = node(&row, "td", "line-text", &line.text)?;
    if let Some(result) = result {
        let lang = string(&field(&result.original, "metadata"), "translated_to");
        if !lang.is_empty() {
            let translated = node(
                &text,
                "div",
                "translated-line",
                &string(&result.original, "text"),
            )?;
            translated.set_attribute("lang", &lang)?;
            translated.set_attribute("dir", "auto")?;
        }
    }
    node(&text, "span", "line-source", &line.location)?;
    let status = result
        .map(|r| r.status.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("pending");
    let label = match status {
        "translated" => "Переведено",
        "done" => "Готово",
        "failed" => "Ошибка",
        "cancelled" => "Остановлена",
        "running" => "Запись",
        _ => "К генерации",
    };
    let cell = node(&row, "td", "", "")?;
    let badge = node(&cell, "span", &format!("line-state {status}"), "")?;
    node(&badge, "i", "", "")?;
    badge.append_with_str_1(label)?;
    if let Some(result) = result {
        let error = string(&result.original, "error");
        if !error.is_empty() {
            badge.set_attribute("title", &error)?;
        }
    }
    let cell = node(&row, "td", "", "")?;
    if status != "translated" {
        let play: HtmlButtonElement = node(&cell, "button", "play-button", "")?.dyn_into()?;
        play.set_type("button");
        play.set_attribute("data-has-audio", if status == "done" { "1" } else { "" })?;
        play.set_attribute("data-line-index", &index.to_string())?;
        play.set_attribute("aria-label", &format!("Прослушать реплику {}", index + 1))?;
        play.set_title(if status == "done" {
            "Прослушать готовое аудио"
        } else {
            "Создать пробную запись"
        });
        play.append_child(&icon("play"))?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn render_lines() -> Result<(), JsValue> {
    let search = by_id("line-search")?
        .dyn_into::<HtmlInputElement>()?
        .value();
    let query = lowercase(search.trim());
    let speaker = by_id("speaker-filter")?
        .dyn_into::<HtmlSelectElement>()?
        .value();
    TABLE.with(|table| -> Result<(), JsValue> {
        let mut table = table.borrow_mut();
        let mut ready_count = 0;
        let mut indices = Vec::new();
        for (index, line) in table.lines.iter().enumerate() {
            let ready = table
                .results
                .get(&line.key)
                .is_some_and(|r| r.status == "done");
            ready_count += usize::from(ready);
            if (!table.ready_only || ready)
                && (speaker.is_empty() || line.speaker == speaker)
                && line.search.contains(&query)
            {
                indices.push(index);
            }
        }
        let total = indices.len();
        table.page = table.page.min(total.saturating_sub(1) / PAGE_SIZE);
        let start = table.page * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(total);
        let body = by_id("dialogue-body")?;
        let next = doc().create_element("tbody")?;
        for &index in &indices[start..end] {
            let line = &table.lines[index];
            render_row(&next, index, line, table.results.get(&line.key))?;
        }
        body.set_text_content(None);
        while let Some(row) = next.first_child() {
            body.append_child(&row)?;
        }
        by_id("no-matches")?
            .dyn_into::<HtmlElement>()?
            .set_hidden(total != 0);
        let label = if total == 0 {
            "0 реплик".into()
        } else {
            format!("{}–{end} из {total} реплик", start + 1)
        };
        by_id("page-label")?.set_text_content(Some(&label));
        by_id("previous-page")?
            .dyn_into::<HtmlButtonElement>()?
            .set_disabled(start == 0);
        by_id("next-page")?
            .dyn_into::<HtmlButtonElement>()?
            .set_disabled(end == total);
        by_id("ready-count")?.set_text_content(Some(&ready_count.to_string()));
        Ok(())
    })?;
    update_controls();
    Ok(())
}

#[wasm_bindgen]
pub fn set_view(view: &str) -> Result<(), JsValue> {
    TABLE.with(|table| {
        let mut table = table.borrow_mut();
        table.ready_only = view == "ready";
        table.page = 0;
    });
    let buttons = doc().query_selector_all("[data-view]")?;
    for i in 0..buttons.length() {
        let button: Element = buttons.get(i).unwrap().dyn_into()?;
        button.class_list().toggle_with_force(
            "selected",
            button.get_attribute("data-view").as_deref() == Some(view),
        )?;
    }
    render_lines()
}

#[wasm_bindgen]
pub fn mount_dialogue() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let mut listeners = Vec::new();
        let views = doc().query_selector_all("[data-view]")?;
        for i in 0..views.length() {
            let button: Element = views.get(i).unwrap().dyn_into()?;
            let view = button.get_attribute("data-view").unwrap_or_default();
            listeners.push(Listener::new(button, "click", move |_| set_view(&view))?);
        }
        for id in [
            "line-search",
            "speaker-filter",
            "previous-page",
            "next-page",
        ] {
            let event = if id.ends_with("-page") {
                "click"
            } else {
                "input"
            };
            listeners.push(Listener::new(by_id(id)?, event, move |_| {
                TABLE.with(|table| {
                    let mut table = table.borrow_mut();
                    table.page = match id {
                        "previous-page" => table.page.saturating_sub(1),
                        "next-page" => table.page + 1,
                        _ => 0,
                    };
                });
                render_lines()
            })?);
        }
        listeners.push(Listener::new(by_id("dialogue-body")?, "click", |event| {
            let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return Ok(());
            };
            if let Some(button) = target.closest("button[data-line-index]")? {
                if let Some(index) = button
                    .get_attribute("data-line-index")
                    .and_then(|n| n.parse::<usize>().ok())
                {
                    let line =
                        TABLE.with(|t| t.borrow().lines.get(index).map(|l| l.original.clone()));
                    if let Some(line) = line {
                        crate::player::launch_preview(line, false);
                    }
                }
            }
            Ok(())
        })?);
        *events.borrow_mut() = listeners;
        Ok(())
    })
}

pub(crate) fn audio_path(line: &JsValue) -> Option<String> {
    TABLE.with(|table| {
        let table = table.borrow();
        table
            .results
            .get(&key(line, field(line, "text")))
            .filter(|output| output.status == "done")
            .map(|output| {
                format!(
                    "/api/studio/mod/{}/audio/{}",
                    table.job_id,
                    string(&output.original, "id")
                )
            })
    })
}
