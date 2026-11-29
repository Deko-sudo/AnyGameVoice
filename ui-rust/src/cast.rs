//! Character voice assignments belong to the project, including actors with custom model paths.
use crate::dialogue::{first_speaker_line, icon, update_controls};
use crate::dom::{by_id, doc, node, Listener};
use js_sys::{Array, JsString, Object, Reflect};
use std::cell::RefCell;
use std::collections::BTreeMap;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, Event, HtmlInputElement, HtmlOptionElement, HtmlSelectElement};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = preserveManualChoice)]
    fn manual_choice();
}

#[derive(Default)]
struct Cast {
    roster: Array,
    demo: bool,
    assignments: BTreeMap<String, String>,
}
thread_local! {
    static CAST: RefCell<Cast> = RefCell::new(Cast::default());
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

fn string(object: &JsValue, field: &str) -> String {
    Reflect::get(object, &field.into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

#[wasm_bindgen]
pub fn set_roster(characters: Array, demo: bool) {
    CAST.with(|slot| {
        let mut cast = slot.borrow_mut();
        cast.roster = characters;
        cast.demo = demo;
    });
}

#[wasm_bindgen]
pub fn is_demo() -> bool {
    CAST.with(|slot| slot.borrow().demo)
}

#[wasm_bindgen]
pub fn roster() -> Array {
    CAST.with(|slot| slot.borrow().roster.clone())
}

#[wasm_bindgen]
pub fn replace_assignments(values: Option<Object>) {
    let mut assignments = BTreeMap::new();
    if let Some(values) = values {
        for entry in Object::entries(&values).iter() {
            let pair = Array::from(&entry);
            if let (Some(name), Some(voice)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
                assignments.insert(name, voice);
            }
        }
    }
    CAST.with(|slot| slot.borrow_mut().assignments = assignments);
}

#[wasm_bindgen]
pub fn assigned_voice(speaker: &str) -> String {
    CAST.with(|slot| {
        slot.borrow()
            .assignments
            .get(speaker)
            .cloned()
            .unwrap_or_default()
    })
}

#[wasm_bindgen]
pub fn assign_voice(speaker: String, voice: String) {
    CAST.with(|slot| slot.borrow_mut().assignments.insert(speaker, voice));
}

#[wasm_bindgen]
pub fn assignments() -> Result<Object, JsValue> {
    // fromEntries also preserves speaker names such as "__proto__" as own keys.
    let rows = Array::new();
    CAST.with(|slot| {
        for (speaker, voice) in &slot.borrow().assignments {
            rows.push(&Array::of2(&speaker.into(), &voice.into()));
        }
    });
    Object::from_entries(&rows)
}

#[wasm_bindgen]
pub fn speaker_name(speaker: &str) -> String {
    let demo = is_demo();
    match speaker {
        "narrator" => "Рассказчик",
        "mira" if demo => "Мира",
        "lev" if demo => "Лев",
        name => name,
    }
    .into()
}

fn initial(parent: &Element, label: &str, index: usize) -> Result<(), JsValue> {
    let span = node(
        parent,
        "span",
        &format!("speaker-initial tone-{}", index % 3),
        "",
    )?;
    // Match the existing browser string slicing, including supplementary characters.
    let first = JsString::from(label).slice(0, 1).to_upper_case();
    Reflect::set(&span, &"textContent".into(), &first)?;
    Ok(())
}

pub(crate) fn speaker_badge(speaker: &str) -> Result<Element, JsValue> {
    let label = speaker_name(speaker);
    let badge = doc().create_element("span")?;
    badge.set_class_name("speaker-name");
    let index = roster()
        .iter()
        .position(|actor| string(&actor, "name") == speaker)
        .unwrap_or(0);
    initial(&badge, &label, index)?;
    node(&badge, "span", "", &label)?;
    Ok(badge)
}

fn option(select: &HtmlSelectElement, label: &str, value: &str) -> Result<(), JsValue> {
    let option = HtmlOptionElement::new_with_text_and_value(label, value)?;
    select.add_with_html_option_element(&option)
}

#[wasm_bindgen]
pub fn render_characters(voices: Array) -> Result<(), JsValue> {
    let list = by_id("characters-list")?;
    let roster = roster();
    list.set_text_content(None);
    if roster.length() == 0 {
        node(&list, "p", "muted", "Сначала откройте игру с диалогами.")?;
        return Ok(());
    }
    let engine = by_id("tts-engine")?
        .dyn_into::<HtmlSelectElement>()?
        .value();
    for (index, actor) in roster.iter().enumerate() {
        let speaker = string(&actor, "name");
        let label = speaker_name(&speaker);
        let count = Reflect::get(&actor, &"count".into())?
            .as_f64()
            .unwrap_or_default();
        let row = node(&list, "div", "character-row", "")?;
        row.set_attribute("data-speaker", &speaker)?;
        let identity = node(&row, "div", "character-identity", "")?;
        initial(&identity, &label, index)?;
        let name = node(&identity, "div", "", "")?;
        node(&name, "strong", "", &label)?;
        node(&name, "small", "", &format!("{count} реплик"))?;
        let model = node(&row, "div", "character-model", "")?;
        let select: HtmlSelectElement = node(&model, "select", "", "")?.dyn_into()?;
        select.set_attribute("aria-label", &format!("Голос: {label}"))?;
        option(&select, "Основной голос", "")?;
        for voice in voices.iter().filter(|v| string(v, "engine") == engine) {
            option(&select, &string(&voice, "name"), &string(&voice, "path"))?;
        }
        option(&select, "Другой путь…", "__custom")?;
        let assigned = assigned_voice(&speaker);
        let known = voices.iter().any(|v| string(&v, "path") == assigned);
        select.set_value(if known || assigned.is_empty() {
            &assigned
        } else {
            "__custom"
        });
        let input: HtmlInputElement = node(&model, "input", "", "")?.dyn_into()?;
        input.set_type("text");
        input.set_value(&assigned);
        input.set_placeholder("/путь/к/модели");
        input.set_attribute("aria-label", &format!("Путь голоса: {label}"))?;
        input.set_hidden(select.value() != "__custom");
        let button = node(&row, "button", "play-button", "")?;
        button.set_attribute("aria-label", &format!("Прослушать голос: {label}"))?;
        button.append_child(&icon("play"))?;
    }
    Ok(())
}

fn changed(event: Event) -> Result<(), JsValue> {
    let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return Ok(());
    };
    let Some(row) = target.closest("[data-speaker]")? else {
        return Ok(());
    };
    let Some(speaker) = row.get_attribute("data-speaker") else {
        return Ok(());
    };
    let input = row
        .query_selector("input")?
        .ok_or("Missing voice path")?
        .dyn_into::<HtmlInputElement>()?;
    let voice = if let Some(select) = target.dyn_ref::<HtmlSelectElement>() {
        let value = select.value();
        input.set_hidden(value != "__custom");
        if value == "__custom" {
            input.value().trim().to_owned()
        } else {
            value
        }
    } else if target.is_instance_of::<HtmlInputElement>() {
        input.value().trim().to_owned()
    } else {
        return Ok(());
    };
    assign_voice(speaker, voice);
    manual_choice();
    update_controls();
    Ok(())
}

#[wasm_bindgen]
pub fn mount_cast() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let list = by_id("characters-list")?;
        let listeners = vec![
            Listener::new(list.clone(), "change", changed)?,
            Listener::new(list, "click", |event| {
                let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                    return Ok(());
                };
                if let Some(button) = target.closest("button.play-button")? {
                    if let Some(speaker) = button
                        .closest("[data-speaker]")?
                        .and_then(|row| row.get_attribute("data-speaker"))
                    {
                        crate::player::launch_preview(first_speaker_line(&speaker), true);
                    }
                }
                Ok(())
            })?,
        ];
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
