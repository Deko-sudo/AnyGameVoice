//! Model planning and the first-run wizard. Credentials live only in this session.
mod providers;
mod research;
mod welcome;

use crate::{
    automatic, cast, dialogue,
    dom::{by_id, doc, node, Listener},
    dubbing,
    network::api,
    player,
    project::{self, get, object, text},
    studio,
};
use js_sys::{Array, Object, Reflect};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    future::Future,
};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlDialogElement, HtmlElement, HtmlInputElement, HtmlSelectElement};

#[derive(Default)]
struct Models {
    plan: JsValue,
    report: JsValue,
    references: BTreeMap<String, JsValue>,
    epoch: u64,
    pending: bool,
    preferences: JsValue,
    seen: bool,
    step: String,
    draft: JsValue,
    draft_revision: u64,
    catalog_from_welcome: bool,
    providers: Vec<JsValue>,
    provider_scan: bool,
    custom_probe: bool,
    opencode_login: bool,
    router_connection: bool,
    router_key: String,
    custom_key: Option<(String, String)>,
    rankings: JsValue,
    ranking_pending: bool,
    local_scores: JsValue,
    local_pending: bool,
    results: BTreeMap<String, JsValue>,
    result_order: Vec<String>,
    verified: BTreeSet<(String, String)>,
    listeners: Vec<Listener>,
}
thread_local! { static STATE: RefCell<Models> = RefCell::new(Models::default()); }
fn read<T>(f: impl FnOnce(&Models) -> T) -> T {
    STATE.with(|s| f(&s.borrow()))
}
fn write<T>(f: impl FnOnce(&mut Models) -> T) -> T {
    STATE.with(|s| f(&mut s.borrow_mut()))
}
fn plan() -> JsValue {
    read(|s| s.plan.clone())
}
fn draft() -> JsValue {
    read(|s| s.draft.clone())
}
fn preferences() -> JsValue {
    read(|s| s.preferences.clone())
}
fn step() -> String {
    read(|s| s.step.clone())
}
fn rows(v: &JsValue, k: &str) -> Vec<JsValue> {
    let a = get(v, k);
    if Array::is_array(&a) {
        Array::from(&a).iter().collect()
    } else {
        vec![]
    }
}
fn flag<T: AsRef<JsValue> + ?Sized>(v: &T, k: &str) -> bool {
    get(v.as_ref(), k).is_truthy()
}
fn set<T: AsRef<JsValue> + ?Sized>(v: &T, k: &str, a: impl Into<JsValue>) -> Result<(), JsValue> {
    Reflect::set(v.as_ref(), &k.into(), &a.into()).map(|_| ())
}
fn dv(k: &str, a: impl Into<JsValue>) -> Result<(), JsValue> {
    set(&draft(), k, a)
}
fn v(id: &str) -> String {
    by_id(id)
        .ok()
        .map(|e| text(&e, "value"))
        .unwrap_or_default()
}
fn sv(id: &str, a: &str) -> Result<(), JsValue> {
    set(&by_id(id)?, "value", a)
}
fn txt(id: &str, a: &str) -> Result<(), JsValue> {
    by_id(id)?.set_text_content(Some(a));
    Ok(())
}
fn hide(id: &str, a: bool) -> Result<(), JsValue> {
    set(&by_id(id)?, "hidden", a)
}
fn disabled(id: &str, a: bool) -> Result<(), JsValue> {
    set(&by_id(id)?, "disabled", a)
}
fn checked(id: &str) -> bool {
    by_id(id).is_ok_and(|e| flag(&e, "checked"))
}
fn check(id: &str, a: bool) -> Result<(), JsValue> {
    set(&by_id(id)?, "checked", a)
}
fn clear(id: &str) -> Result<Element, JsValue> {
    let e = by_id(id)?;
    e.set_text_content(None);
    Ok(e)
}
fn focus(id: &str) -> Result<(), JsValue> {
    by_id(id)?.dyn_into::<HtmlElement>()?.focus()
}
fn dialog(id: &str) -> Result<HtmlDialogElement, JsValue> {
    by_id(id)?.dyn_into().map_err(Into::into)
}
fn open() -> bool {
    dialog("welcome-dialog").is_ok_and(|e| e.open())
}
fn new(tag: &str, class: &str, value: &str) -> Result<Element, JsValue> {
    let e = doc().create_element(tag)?;
    e.set_class_name(class);
    if !value.is_empty() {
        e.set_text_content(Some(value));
    }
    Ok(e)
}
fn option(parent: &Element, label: &str, value: &str, off: bool) -> Result<(), JsValue> {
    let o = node(parent, "option", "", label)?;
    set(&o, "value", value)?;
    set(&o, "disabled", off)
}
fn link(parent: &Element, class: &str, label: &str, url: &str) -> Result<Element, JsValue> {
    let e = node(parent, "a", class, label)?;
    e.set_attribute("href", url)?;
    e.set_attribute("target", "_blank")?;
    e.set_attribute("rel", "noopener noreferrer")?;
    Ok(e)
}
fn spawn(f: impl Future<Output = Result<(), JsValue>> + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(e) = f.await {
            web_sys::console::error_1(&e);
        }
    });
}
fn occupied() -> bool {
    player::is_busy() || project::setup_busy() || project::is_loading() || automatic::running()
}
fn fit(v: &JsValue) -> &'static str {
    match text(v, "fit").as_str() {
        "recommended" => "С запасом",
        "tight" => "На пределе",
        "unsupported" => "Не подходит",
        _ => "Нужна проверка",
    }
}
fn research_option(v: &JsValue) -> bool {
    text(v, "fit") == "recommended" && !flag(v, "manual_only")
}
fn voice_option(v: &JsValue) -> bool {
    text(v, "fit") == "recommended" && (flag(v, "installed") || flag(v, "cloning"))
}
fn readiness(v: &JsValue) -> &'static str {
    if flag(v, "launch_verified") {
        "Пробная запись выполнена"
    } else if flag(v, "installed") && text(v, "engine") == "xtts" {
        "Движок установлен · веса требуют проверки"
    } else if flag(v, "installed") {
        "Установлена · запуск не проверен"
    } else {
        "Нужно установить"
    }
}
fn find(v: &JsValue, k: &str, id: &str) -> JsValue {
    rows(v, k)
        .into_iter()
        .find(|r| text(r, "id") == id)
        .unwrap_or(JsValue::UNDEFINED)
}
fn selected_research() -> JsValue {
    find(&plan(), "research", &v("research-model"))
}
fn saved_cloud() -> JsValue {
    let p = preferences();
    let id = text(&p, "cloudProvider");
    let format = text(&get(&p, "custom"), "apiFormat");
    if text(&p, "mode") == "cloud"
        && !text(&p, "cloudResearch").is_empty()
        && (id == "openrouter"
            || (id == "custom" && (format.is_empty() || format == "openai_chat")))
    {
        p
    } else {
        JsValue::NULL
    }
}
fn active_cloud() -> JsValue {
    if v("research-model") == "agv:cloud" {
        saved_cloud()
    } else {
        JsValue::NULL
    }
}
fn cloud_name(p: &JsValue) -> String {
    if text(p, "cloudProvider") == "openrouter" {
        "OpenRouter".into()
    } else {
        let n = text(&get(p, "custom"), "name");
        if n.is_empty() {
            "Свой провайдер".into()
        } else {
            n
        }
    }
}
fn first(a: String, b: impl Into<String>) -> String {
    if a.is_empty() {
        b.into()
    } else {
        a
    }
}
fn number(v: &JsValue, k: &str) -> String {
    let a = get(v, k);
    if a.is_undefined() {
        "undefined".into()
    } else if a.is_null() {
        "null".into()
    } else {
        a.as_string()
            .or_else(|| a.as_f64().map(|n| n.to_string()))
            .unwrap_or_default()
    }
}

fn sync_controls() -> Result<(), JsValue> {
    let busy = occupied();
    let pending = read(|s| s.pending);
    let no_game = project::game_path().is_empty();
    for id in [
        "research-model",
        "research-title-input",
        "research-search",
        "research-source-url",
        "research-source-text",
        "research-key",
        "reference-character",
        "reference-actor",
        "reference-path",
        "reference-protected",
    ] {
        disabled(id, busy || pending || no_game)?;
    }
    disabled("choose-models", busy || pending || !plan().is_truthy())?;
    for id in ["refresh-model-plan", "models-setup"] {
        disabled(id, busy || pending)?;
    }
    disabled("welcome-open", busy)?;
    disabled("welcome-catalog", !plan().is_truthy() || pending)?;
    let selected = selected_research();
    let ready =
        active_cloud().is_truthy() || (flag(&selected, "installed") && research_option(&selected));
    disabled("run-research", busy || pending || no_game || !ready)?;
    disabled(
        "apply-reference",
        busy || pending || cast::roster().length() == 0,
    )?;
    for (selector, models) in [
        (".research-sample,.cast-finding button", false),
        ("#model-picker input", true),
    ] {
        let nodes = doc().query_selector_all(selector)?;
        for n in 0..nodes.length() {
            if let Some(e) = nodes.item(n) {
                let off = busy
                    || (models
                        && (pending
                            || get(&get(&e, "dataset"), "unavailable")
                                .as_string()
                                .as_deref()
                                == Some("1")));
                set(&e, "disabled", off)?;
            }
        }
    }
    Ok(())
}
fn research_description() -> Result<(), JsValue> {
    let config = active_cloud();
    hide("research-key-field", !config.is_truthy())?;
    if config.is_truthy() {
        txt(
            "recommended-research",
            &first(
                text(&config, "cloudModelName"),
                text(&config, "cloudResearch"),
            ),
        )?;
        txt("recommended-research-note", &cloud_name(&config))?;
        txt("research-model-help",&format!("При запуске {} получит название игры, выдержки из источников и несколько текстовых реплик.",cloud_name(&config)))?;
        txt("research-state", "Проверьте название игры и источники.")?;
        return sync_controls();
    }
    let item = selected_research();
    if !item.is_truthy() {
        let p = preferences();
        let cloud = text(&p, "mode") == "cloud";
        let suggested = find(&plan(), "research", &text(&plan(), "suggested_research"));
        let label = providers::CLOUD_MODELS
            .iter()
            .find(|(id, _)| *id == text(&p, "cloudResearch"))
            .map(|(_, s)| *s)
            .unwrap_or("Облачная LLM");
        txt(
            "recommended-research",
            &if cloud {
                first(text(&p, "cloudModelName"), label)
            } else {
                first(text(&suggested, "name"), "Нет подходящей локальной модели")
            },
        )?;
        txt(
            "recommended-research-note",
            &if cloud {
                "Провайдер сохранён · облачный запуск ещё не подключён".into()
            } else if suggested.is_truthy() {
                format!("Рекомендация · {}", readiness(&suggested))
            } else {
                String::new()
            },
        )?;
        txt(
            "research-model-help",
            if cloud {
                "Облачный выбор сохранён в «Первый запуск». Здесь можно вручную выбрать локальную модель."
            } else {
                "Выберите модель, когда понадобится исследование."
            },
        )?;
        txt(
            "research-state",
            if cloud {
                "Облачное исследование ещё не подключено."
            } else {
                "Модель исследования пока не выбрана."
            },
        )?;
    } else {
        txt("recommended-research", &text(&item, "name"))?;
        txt(
            "recommended-research-note",
            &format!("{} · {}", fit(&item), readiness(&item)),
        )?;
        let installed = flag(&item, "installed");
        let install = if installed {
            "Модель хранится локально.".into()
        } else {
            format!(
                "Для установки: {}.",
                first(text(&item, "install_command"), "см. карту модели")
            )
        };
        txt(
            "research-model-help",
            &format!(
                "{} {install} Лицензия: {}",
                text(&item, "reason"),
                text(&item, "license")
            ),
        )?;
        txt(
            "research-state",
            if installed && research_option(&item) {
                "Готово к исследованию. Сначала проверьте название игры и источники."
            } else if !installed {
                "Для исследования нужно установить выбранную модель в Ollama, затем нажать «Обновить подбор»."
            } else {
                "Выбранная модель требует проверки. Автоматический запуск отключён."
            },
        )?;
    }
    sync_controls()
}
fn apply_tts(item: &JsValue, allow: bool) -> Result<(), JsValue> {
    if text(item, "fit") != "recommended" || (!flag(item, "installed") && !allow) {
        return Ok(());
    }
    if v("tts-engine") != text(item, "engine") {
        cast::replace_assignments(None);
    }
    sv("tts-engine", &text(item, "engine"))?;
    sv("voice-select", "")?;
    sv("voice-path", &text(item, "voice"))?;
    sv("worker-count", "1")?;
    studio::render_voice_options()?;
    txt("recommended-voice", &text(item, "name"))?;
    txt(
        "recommended-voice-note",
        if flag(item, "cloning") {
            if flag(item, "installed") {
                "Нужен образец актёра для каждого персонажа"
            } else {
                "Сначала установите XTTS и назначьте образец актёра"
            }
        } else {
            "Обычный голос, без клонирования"
        },
    )
}
fn choose_voice(id: &str) -> Result<(), JsValue> {
    let item = find(&plan(), "tts", id);
    if !id.is_empty() && !voice_option(&item) {
        return Ok(());
    }
    if !id.is_empty() {
        studio::preserve_manual_choice()?;
        if v("tts-engine") != text(&item, "engine")
            || (!flag(&item, "cloning") && studio::selected_voice()? != text(&item, "voice"))
        {
            apply_tts(&item, flag(&item, "cloning"))?;
        }
    } else if !checked("auto-mode") {
        check("auto-mode", true)?;
        by_id("auto-mode")?.dispatch_event(&web_sys::Event::new("change")?)?;
    }
    Ok(())
}
fn render_research_options(use_preferences: bool) -> Result<(), JsValue> {
    update_dubbing_models(&v("dub-provider"))?;
    let old = if use_preferences {
        String::new()
    } else {
        v("research-model")
    };
    let p = preferences();
    let config = saved_cloud();
    let parent = clear("research-model")?;
    option(&parent, "Выберите модель исследования", "", false)?;
    if config.is_truthy() {
        option(
            &parent,
            &format!(
                "{} · {}",
                first(
                    text(&config, "cloudModelName"),
                    text(&config, "cloudResearch")
                ),
                cloud_name(&config)
            ),
            "agv:cloud",
            false,
        )?;
    }
    for item in rows(&plan(), "research") {
        option(
            &parent,
            &format!(
                "{} · {} · {}",
                text(&item, "name"),
                fit(&item),
                if flag(&item, "installed") {
                    "установлена"
                } else {
                    "нужно установить"
                }
            ),
            &text(&item, "id"),
            !research_option(&item),
        )?;
    }
    let requested = first(
        old,
        if config.is_truthy() {
            "agv:cloud".into()
        } else if text(&p, "mode") == "local" {
            text(&p, "research")
        } else {
            String::new()
        },
    );
    let value = if (config.is_truthy() && requested == "agv:cloud")
        || research_option(&find(&plan(), "research", &requested))
    {
        requested
    } else if p.is_truthy() {
        String::new()
    } else {
        first(
            text(&plan(), "selected_research"),
            text(&plan(), "suggested_research"),
        )
    };
    sv("research-model", &value)
}
fn candidate(item: &JsValue, role: &str) -> Result<Element, JsValue> {
    let label = new(
        "label",
        &format!("model-candidate fit-{}", text(item, "fit")),
        "",
    )?;
    let radio = node(&label, "input", "", "")?;
    radio.set_attribute("type", "radio")?;
    radio.set_attribute("name", &format!("model-{role}"))?;
    radio.set_attribute("value", &text(item, "id"))?;
    let off = if role == "tts" {
        !flag(item, "installed") || text(item, "fit") != "recommended"
    } else {
        !research_option(item)
    };
    radio.set_attribute("data-unavailable", if off { "1" } else { "0" })?;
    let selected = if read(|s| s.catalog_from_welcome) {
        text(&draft(), if role == "tts" { "voice" } else { "research" }) == text(item, "id")
    } else if role == "tts" {
        v("tts-engine") == text(item, "engine")
            && (if !text(item, "voice").is_empty() {
                studio::selected_voice()? == text(item, "voice")
            } else {
                text(item, "engine") == "xtts"
            })
    } else {
        v("research-model") == text(item, "id")
    };
    set(&radio, "checked", selected)?;
    let body = node(&label, "span", "model-candidate-body", "")?;
    node(&body, "strong", "", &text(item, "name"))?;
    node(
        &body,
        "span",
        "model-fit-label",
        &format!("{} · {}", fit(item), readiness(item)),
    )?;
    node(
        &body,
        "small",
        "",
        &format!(
            "{}{}",
            text(item, "class"),
            if get(item, "memory_gb").is_null() || get(item, "memory_gb").is_undefined() {
                String::new()
            } else {
                format!(" · ≈ {} ГБ RAM", number(item, "memory_gb"))
            }
        ),
    )?;
    node(&body, "small", "", &text(item, "reason"))?;
    node(
        &body,
        "small",
        "",
        &format!("Лицензия: {}", text(item, "license")),
    )?;
    if !flag(item, "installed") && !text(item, "install_command").is_empty() {
        node(
            &body,
            "code",
            "model-install-command",
            &text(item, "install_command"),
        )?;
    }
    if text(item, "source").starts_with("https://huggingface.co/") {
        link(
            &body,
            "text-link",
            "Официальная карточка на Hugging Face",
            &text(item, "source"),
        )?;
    }
    Ok(label)
}
fn current_voice_name() -> Result<String, JsValue> {
    let selected = studio::selected_voice()?;
    let name = project::voices()
        .iter()
        .find(|i| text(i, "path") == selected)
        .map(|i| text(&i, "name"))
        .unwrap_or_default();
    if !name.is_empty() {
        return Ok(name);
    }
    if !selected.is_empty() {
        return Ok(selected);
    }
    let select = by_id("tts-engine")?.dyn_into::<HtmlSelectElement>()?;
    Ok(select
        .options()
        .item(select.selected_index().max(0) as u32)
        .and_then(|e| e.text_content())
        .unwrap_or_default())
}
fn render_plan(autoselect: bool) -> Result<(), JsValue> {
    let p = plan();
    let hw = get(&p, "hardware");
    let available = get(&hw, "available_ram_gb");
    let memory = if available.is_null() || available.is_undefined() {
        format!("RAM {} ГБ", number(&hw, "ram_gb"))
    } else {
        format!(
            "RAM {} ГБ, свободно {} ГБ",
            number(&hw, "ram_gb"),
            number(&hw, "available_ram_gb")
        )
    };
    txt(
        "machine-summary",
        &format!(
            "{} потоков · {memory} · {}{}",
            number(&hw, "cpu_count"),
            text(&hw, "gpu"),
            if flag(&hw, "vram_gb") {
                format!(" · VRAM {} ГБ", number(&hw, "vram_gb"))
            } else {
                String::new()
            }
        ),
    )?;
    txt(
        "model-class",
        &format!("Рекомендуемый класс: {}", number(&p, "research_class")),
    )?;
    txt(
        "model-upper",
        &format!(
            "Предел по общему объёму RAM: {}; свободной памяти может не хватить.{}",
            number(&p, "upper_class"),
            if flag(&p, "gpu_research_class") {
                format!(
                    " Потенциал GPU: {}; ускорение не проверено.",
                    text(&p, "gpu_research_class")
                )
            } else {
                " GPU-ускорение не проверено.".into()
            }
        ),
    )?;
    txt("model-estimate-note", &text(&p, "note"))?;
    render_research_options(false)?;
    let tts = get(&p, "selected_tts");
    if autoselect && tts.is_truthy() {
        apply_tts(&tts, false)?;
    } else {
        let selected = studio::selected_voice()?;
        let xtts = !checked("auto-mode") && v("tts-engine") == "xtts";
        txt(
            "recommended-voice",
            &if !selected.is_empty() || xtts {
                current_voice_name()?
            } else {
                first(text(&tts, "name"), "Голос не установлен")
            },
        )?;
        txt(
            "recommended-voice-note",
            if !selected.is_empty() {
                "Текущий выбор сохранён · проверьте пробной записью"
            } else if xtts {
                if flag(&project::engines(), "xtts") {
                    "Назначьте WAV-образец персонажу"
                } else {
                    "Сначала установите XTTS и назначьте образец актёра"
                }
            } else if tts.is_truthy() {
                "Доступный обычный голос · без клонирования"
            } else {
                "Откройте подготовку компонентов"
            },
        )?;
    }
    let old = v("research-search");
    let parent = clear("research-search")?;
    option(&parent, "Мой источник · без интернет-поиска", "none", false)?;
    let searches = rows(&p, "searches");
    for item in &searches {
        option(
            &parent,
            &format!(
                "{}{}",
                text(item, "name"),
                if flag(item, "available") {
                    ""
                } else {
                    " · нужен API-ключ"
                }
            ),
            &text(item, "id"),
            !flag(item, "available"),
        )?;
    }
    let selected = if searches
        .iter()
        .any(|i| text(i, "id") == old && flag(i, "available"))
    {
        old
    } else {
        searches
            .iter()
            .find(|i| flag(i, "available"))
            .map(|i| text(i, "id"))
            .unwrap_or_else(|| "none".into())
    };
    sv("research-search", &selected)?;
    set(&by_id("provided-source")?, "open", selected == "none")?;
    for (key, id) in [
        ("tts", "tts-model-candidates"),
        ("research", "research-model-candidates"),
    ] {
        let parent = clear(id)?;
        for item in rows(&p, key) {
            parent.append_child(&candidate(&item, key)?.into())?;
        }
    }
    research_description()
}
async fn refresh(autoselect: bool) -> Result<(), JsValue> {
    let epoch = write(|s| {
        s.epoch += 1;
        s.pending = true;
        s.epoch
    });
    let game = project::game_path();
    hide("model-overview", false)?;
    txt(
        "machine-summary",
        "Проверяем свободную память, локальные голоса и Ollama…",
    )?;
    sync_controls()?;
    let result = async {
        let data = api(
            "/api/studio/models/plan",
            object(&[("language", v("voice-language").into())])?,
        )
        .await?;
        if epoch != read(|s| s.epoch) || game != project::game_path() {
            return Ok(());
        }
        write(|s| s.plan = data.clone());
        let p = preferences();
        if game.is_empty()
            && !occupied()
            && !text(&p, "voice").is_empty()
            && studio::selected_voice()?.is_empty()
        {
            choose_voice(&text(&p, "voice"))?;
        }
        for item in rows(&data, "tts") {
            set(
                &item,
                "launch_verified",
                read(|s| {
                    s.verified
                        .contains(&(text(&item, "engine"), text(&item, "voice")))
                }),
            )?;
        }
        render_plan(autoselect)
    }
    .await;
    if epoch == read(|s| s.epoch) {
        if let Err(e) = result {
            txt(
                "machine-summary",
                &format!("Подбор не завершён: {}", studio::friendly_error(e)),
            )?;
        }
        write(|s| s.pending = false);
        if open() {
            if text(&draft(), "mode") == "local"
                && text(&draft(), "research").is_empty()
                && !text(&plan(), "selected_research").is_empty()
            {
                dv("research", text(&plan(), "selected_research"))?;
            }
            welcome::render()?;
        }
        sync_controls()?;
    }
    Ok(())
}

#[wasm_bindgen]
pub fn update_dubbing_models(provider: &str) -> Result<(), JsValue> {
    let models = if provider == "ollama" {
        rows(&plan(), "research")
            .into_iter()
            .filter(|i| flag(i, "installed") && !flag(i, "manual_only"))
            .collect()
    } else {
        rows(&providers::result(provider), "models")
    };
    let parent = clear("dub-model-list")?;
    for i in models {
        option(
            &parent,
            &first(text(&i, "name"), text(&i, "id")),
            &text(&i, "id"),
            false,
        )?;
    }
    Ok(())
}
#[wasm_bindgen]
pub fn translation_defaults() -> Result<JsValue, JsValue> {
    let p = preferences();
    let id = text(&p, "cloudProvider");
    if text(&p, "mode") != "cloud" {
        return object(&[
            ("provider", "ollama".into()),
            ("translation_model", text(&p, "research").into()),
        ]);
    }
    if id.starts_with("oc:") {
        return object(&[
            ("provider", "opencode".into()),
            ("translation_model", text(&p, "cloudResearch").into()),
        ]);
    }
    if !["openrouter", "custom"].contains(&id.as_str()) {
        return object(&[("provider", "".into()), ("translation_model", "".into())]);
    }
    object(&[
        ("provider", id.clone().into()),
        ("translation_model", text(&p, "cloudResearch").into()),
        (
            "base_url",
            if id == "custom" {
                text(&get(&p, "custom"), "baseUrl")
            } else {
                String::new()
            }
            .into(),
        ),
        (
            "api_format",
            if id == "custom" {
                first(text(&get(&p, "custom"), "apiFormat"), "openai_chat")
            } else {
                "openai_chat".into()
            }
            .into(),
        ),
    ])
}
#[wasm_bindgen]
pub fn translation_token(provider: &str, endpoint: &str) -> String {
    read(|s| {
        if provider == "openrouter" {
            s.router_key.clone()
        } else if provider == "custom" {
            s.custom_key
                .as_ref()
                .filter(|(url, _)| url == endpoint)
                .map(|(_, key)| key.clone())
                .unwrap_or_default()
        } else {
            String::new()
        }
    })
}
#[wasm_bindgen]
pub async fn load_dubbing_opencode() -> Result<(), JsValue> {
    if let Ok(data) = api(
        "/api/studio/cloud/providers/opencode/inspect",
        Object::new().into(),
    )
    .await
    {
        write(|s| s.results.insert("opencode".into(), data));
        if v("dub-provider") == "opencode" {
            update_dubbing_models("opencode")?;
        }
    }
    Ok(())
}
#[wasm_bindgen]
pub fn refresh_dubbing_voices() {
    if !project::game_path().is_empty() {
        let auto = checked("auto-mode")
            && v("tts-engine") == "piper"
            && studio::selected_voice().unwrap_or_default().is_empty();
        spawn(refresh(auto));
    }
}
#[wasm_bindgen]
pub fn open_connection_picker() -> Result<(), JsValue> {
    welcome::open_welcome()
}
#[wasm_bindgen]
pub fn welcome_on_startup() -> Result<(), JsValue> {
    let search = web_sys::window().unwrap().location().search()?;
    let preview = search
        .trim_start_matches('?')
        .split('&')
        .any(|p| p == "welcome=1");
    if preview || (!read(|s| s.seen) && project::game_path().is_empty()) {
        welcome::open_welcome()?;
    }
    Ok(())
}
#[wasm_bindgen]
pub fn models_snapshot() -> Result<JsValue, JsValue> {
    let references = Object::new();
    for (name, value) in read(|s| s.references.clone()) {
        js_sys::Object::define_property(
            &references,
            &name.into(),
            &object(&[("value", value), ("enumerable", true.into())])?.unchecked_into(),
        );
    }
    object(&[
        ("title", v("research-title-input").into()),
        ("model", v("research-model").into()),
        ("references", references.into()),
    ])
}
#[wasm_bindgen]
pub fn mark_model_verified(engine: String, voice: String) -> Result<(), JsValue> {
    write(|s| s.verified.insert((engine.clone(), voice.clone())));
    if let Some(i) = rows(&plan(), "tts")
        .into_iter()
        .find(|i| text(i, "engine") == engine && text(i, "voice") == voice)
    {
        set(&i, "launch_verified", true)?;
    }
    if engine == v("tts-engine") && voice == studio::selected_voice()? {
        txt(
            "recommended-voice-note",
            "Пробная запись выполнена на этом компьютере",
        )?;
    }
    Ok(())
}
#[wasm_bindgen]
pub fn reset_models() -> Result<(), JsValue> {
    write(|s| {
        s.epoch += 1;
        s.pending = false;
        s.report = JsValue::NULL;
        s.references.clear();
    });
    research::render_report()?;
    for id in [
        "research-title-input",
        "research-source-url",
        "research-source-text",
        "reference-actor",
        "reference-path",
    ] {
        sv(id, "")?;
    }
    option(
        &clear("reference-character")?,
        "Нужны извлечённые персонажи",
        "",
        false,
    )?;
    option(
        &clear("research-model")?,
        "Сначала откройте игру",
        "",
        false,
    )?;
    txt("reference-state", "")?;
    txt("research-state", "Откройте игру, чтобы подобрать модель.")?;
    empty_state(false)?;
    Ok(())
}
fn empty_state(no_lines: bool) -> Result<(), JsValue> {
    let e = by_id("empty-state")?;
    if let Some(h) = e.query_selector("h3")? {
        h.set_text_content(Some(if no_lines {
            "Для этой игры нужен адаптер диалогов"
        } else {
            "У каждой истории есть голос"
        }));
    }
    if let Some(p) = e.query_selector("p")? {
        p.set_text_content(Some(if no_lines{"Модели подобраны. Исследование дубляжа доступно в разделе «Исследование»; озвучка начнётся после извлечения реплик."}else{"Откройте папку игры. Мы найдём диалоги и соберём персонажей в одном месте."}));
    }
    hide("demo-empty", no_lines)
}
#[wasm_bindgen]
pub async fn models_on_game_loaded(context: JsValue) -> Result<(), JsValue> {
    let restored = get(&context, "restored");
    let saved = get(&restored, "studio_context");
    write(|s| {
        s.plan = JsValue::NULL;
        s.report = JsValue::NULL;
        s.references.clear();
    });
    research::render_report()?;
    for id in [
        "recommended-voice",
        "recommended-research",
        "model-class",
        "model-upper",
        "recommended-voice-note",
        "recommended-research-note",
        "model-estimate-note",
    ] {
        txt(id, "")?;
    }
    option(&clear("research-model")?, "Подбираем модель…", "", false)?;
    let refs = get(&saved, "references");
    for ch in cast::roster().iter() {
        let name = text(&ch, "name");
        let entry = get(&refs, &name);
        if get(&entry, "actor").is_string()
            && get(&entry, "path").is_string()
            && cast::assigned_voice(&name) == text(&entry, "path")
        {
            let entry = object(&[
                ("actor", truncate(&text(&entry, "actor"), 120).into()),
                ("path", get(&entry, "path")),
                (
                    "duration",
                    get(&entry, "duration").as_f64().unwrap_or(0.0).into(),
                ),
            ])?;
            write(|s| s.references.insert(name, entry));
        }
    }
    for id in [
        "research-source-url",
        "research-source-text",
        "reference-path",
        "reference-actor",
    ] {
        sv(id, "")?;
    }
    let title = if get(&saved, "title").is_string() {
        truncate(&text(&saved, "title"), 200)
    } else {
        text(&context, "name")
    };
    sv("research-title-input", &title)?;
    let parent = clear("reference-character")?;
    for ch in cast::roster().iter() {
        let name = text(&ch, "name");
        option(&parent, &cast::speaker_name(&name), &name, false)?;
    }
    txt(
        "reference-state",
        if cast::roster().length() > 0 {
            "Образец хранится локально. Назначение выбирает XTTS."
        } else {
            "Сначала нужен адаптер извлечения диалогов этой игры."
        },
    )?;
    check("reference-protected", false)?;
    hide("empty-state", dialogue::line_count() > 0)?;
    empty_state(dialogue::line_count() == 0)?;
    refresh(!flag(&restored, "schema") && checked("auto-mode")).await?;
    let saved = text(&saved, "model");
    if research_option(&find(&plan(), "research", &saved)) {
        sv("research-model", &saved)?;
        research_description()?;
    }
    Ok(())
}
fn truncate(s: &str, n: usize) -> String {
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<_>>())
}
#[wasm_bindgen]
pub fn mount_models() -> Result<(), JsValue> {
    if read(|s| !s.listeners.is_empty()) {
        return Ok(());
    }
    if let Some(storage) = web_sys::window().unwrap().local_storage().ok().flatten() {
        let saved = storage
            .get_item("agv-start-models-v1")
            .ok()
            .flatten()
            .and_then(|s| js_sys::JSON::parse(&s).ok());
        if let Some(p) =
            saved.filter(|p| get(p, "voice").is_string() && get(p, "research").is_string())
        {
            write(|s| s.preferences = p);
        }
        write(|s| {
            s.seen = storage
                .get_item("agv-welcome-seen-v3")
                .ok()
                .flatten()
                .as_deref()
                == Some("1")
        });
    }
    let mut listeners = welcome::listeners()?;
    listeners.extend(research::listeners()?);
    listeners.push(Listener::new(doc(), "agv:controls", |_| sync_controls())?);
    for id in ["refresh-model-plan", "welcome-refresh"] {
        listeners.push(Listener::new(by_id(id)?, "click", |_| {
            spawn(refresh(false));
            Ok(())
        })?);
    }
    listeners.push(Listener::new(by_id("choose-models")?, "click", |_| {
        if plan().is_truthy() {
            render_plan(false)?;
            let d = dialog("model-picker")?;
            d.set_return_value("");
            d.show_modal()?;
        }
        Ok(())
    })?);
    listeners.push(Listener::new(by_id("models-setup")?, "click", |_| {
        dialog("model-picker")?.close_with_return_value("setup");
        spawn(async {
            crate::setup::setup_offer(JsValue::NULL, true)
                .await
                .map(|_| ())
        });
        Ok(())
    })?);
    listeners.push(Listener::new(by_id("model-picker")?, "close", |_| {
        let resume =
            read(|s| s.catalog_from_welcome) && dialog("model-picker")?.return_value() != "setup";
        write(|s| s.catalog_from_welcome = false);
        if resume {
            let d = dialog("welcome-dialog")?;
            d.set_return_value("");
            welcome::render()?;
            d.show_modal()?;
            focus("welcome-title")?;
        } else {
            focus("choose-models")?;
        }
        Ok(())
    })?);
    listeners.push(Listener::new(by_id("model-picker")?, "change", |e| {
        let Some(input) = e
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        else {
            return Ok(());
        };
        let role = match input.name().as_str() {
            "model-tts" => "tts",
            "model-research" => "research",
            _ => return Ok(()),
        };
        if read(|s| s.catalog_from_welcome) {
            return dv(
                if role == "tts" { "voice" } else { "research" },
                input.value(),
            );
        }
        if role == "tts" {
            if checked("auto-mode") {
                check("auto-mode", false)?;
                by_id("auto-mode")?.dispatch_event(&web_sys::Event::new("change")?)?;
            }
            apply_tts(&find(&plan(), role, &input.value()), false)?;
        } else {
            sv("research-model", &input.value())?;
            research_description()?;
        }
        Ok(())
    })?);
    listeners.push(Listener::new(by_id("research-model")?, "change", |_| {
        research_description()
    })?);
    listeners.push(Listener::new(by_id("research-search")?, "change", |_| {
        set(
            &by_id("provided-source")?,
            "open",
            v("research-search") == "none",
        )
    })?);
    for id in ["tts-engine", "voice-select", "voice-path"] {
        listeners.push(Listener::new(by_id(id)?, "change", |_| {
            if !project::game_path().is_empty() {
                txt("recommended-voice", &current_voice_name()?)?;
                txt(
                    "recommended-voice-note",
                    "Ваш выбор · фактический запуск проверяется пробной записью",
                )?;
            }
            Ok(())
        })?);
    }
    listeners.push(Listener::new(by_id("voice-language")?, "change", |_| {
        if !project::game_path().is_empty() {
            spawn(refresh(false));
        }
        Ok(())
    })?);
    let links = by_id("cloud-model-links")?;
    for (id, label) in providers::CLOUD_MODELS {
        if links.has_child_nodes() {
            links.append_child(&doc().create_text_node(" · "))?;
        }
        link(&links, "", label, &format!("https://openrouter.ai/{id}"))?;
    }
    write(|s| s.listeners = listeners);
    let defaults = translation_defaults()?;
    set(&defaults, "translate_to", v("dub-direction"))?;
    dubbing::set_dubbing(defaults)?;
    sync_controls()?;
    spawn(refresh(false));
    Ok(())
}
