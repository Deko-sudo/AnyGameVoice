//! Shared studio rendering, settings and control availability.
use crate::project::{get, hidden, input, label, object, select, text};
use crate::{
    automatic, cast, dialogue,
    dom::{by_id, doc},
    dubbing, project,
};
use js_sys::{Object, Reflect};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlElement, HtmlInputElement, HtmlOptionElement};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = String)]
    fn js_string(value: &JsValue) -> String;
}

#[wasm_bindgen]
pub fn lookup(id: &str) -> JsValue {
    doc()
        .get_element_by_id(id)
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL)
}

#[wasm_bindgen]
pub fn el(tag: &str, class_name: Option<String>, value: JsValue) -> Result<Element, JsValue> {
    let element = doc().create_element(tag)?;
    if let Some(class_name) = class_name.filter(|class| !class.is_empty()) {
        element.set_class_name(&class_name);
    }
    if !value.is_undefined() {
        Reflect::set(&element, &"textContent".into(), &value)?;
    }
    Ok(element)
}

#[wasm_bindgen]
pub fn icon(name: &str) -> Result<Element, JsValue> {
    let svg = doc().create_element_ns(Some("http://www.w3.org/2000/svg"), "svg")?;
    svg.set_attribute("aria-hidden", "true")?;
    let symbol = doc().create_element_ns(Some("http://www.w3.org/2000/svg"), "use")?;
    symbol.set_attribute("href", &format!("#i-{name}"))?;
    svg.append_child(&symbol)?;
    Ok(svg)
}

#[wasm_bindgen]
pub fn notice(value: JsValue, kind: Option<String>) -> Result<(), JsValue> {
    let kind = kind.unwrap_or_default();
    let notice = by_id("notice")?;
    Reflect::set(&notice, &"textContent".into(), &value)?;
    notice.set_class_name(&format!("notice {kind}"));
    notice
        .dyn_ref::<HtmlElement>()
        .ok_or("Invalid notice element")?
        .set_hidden(!value.is_truthy());
    notice.set_attribute("role", if kind == "error" { "alert" } else { "status" })?;
    Ok(())
}

#[wasm_bindgen]
pub fn friendly_error(error: JsValue) -> String {
    let message = get(&error, "message");
    let message = if message.is_truthy() {
        js_string(&message)
    } else {
        js_string(&error)
    };
    if message == "Failed to fetch" || message.contains("NetworkError") {
        return "Нет связи с локальной студией. Проверьте, что сервер приложения запущен.".into();
    }
    if message.starts_with("No supported dialogue found") {
        return "Поддерживаемые диалоги не найдены. Нужны открытые сценарии .rpy, RPG Maker JSON или Godot .dialogue. Архивы .rpa и .rpyc пока не поддерживаются.".into();
    }
    if message.starts_with("Output conflict:") {
        return "В папке результата уже есть файлы, происхождение или целостность которых не удалось подтвердить. Выберите другую папку результата или переместите существующие файлы, затем повторите запуск.".into();
    }
    if message.contains("not installed") {
        return "Выбранный движок синтеза не установлен. Выберите доступный движок или установите его зависимости.".into();
    }
    let localized = match message.as_str() {
        "Game folder does not exist." => "Папка игры не найдена. Проверьте полный путь.",
        "Choose a Piper .onnx model before generating audio." => {
            "Выберите файл модели Piper (.onnx)."
        }
        "Piper also needs the matching .onnx.json file beside the model." => {
            "Рядом с моделью нужен файл с тем же именем и окончанием .onnx.json."
        }
        "Choose an output folder outside the game folder." => {
            "Укажите папку результата вне каталога игры."
        }
        "A batch is already running. Wait or cancel it first." => {
            "Уже идёт генерация. Дождитесь завершения или остановите её."
        }
        "Synthesis is busy. Wait for the current job." => {
            "Сейчас идёт запись. Дождитесь её завершения."
        }
        _ => return message,
    };
    localized.into()
}

#[wasm_bindgen]
pub fn selected_voice() -> Result<String, JsValue> {
    let voice = select("voice-select")?.value();
    Ok(if voice.is_empty() {
        input("voice-path")?.value().trim().into()
    } else {
        voice
    })
}

#[wasm_bindgen]
pub fn synthesis_params(voice: JsValue) -> Result<JsValue, JsValue> {
    object(&[
        ("engine", select("tts-engine")?.value().into()),
        (
            "voice",
            if voice.is_undefined() {
                selected_voice()?.into()
            } else {
                voice
            },
        ),
        ("emotion", select("voice-emotion")?.value().into()),
        ("language", select("voice-language")?.value().into()),
    ])
}

#[wasm_bindgen]
pub fn settings() -> Result<JsValue, JsValue> {
    let output = object(&[
        ("schema", "anygamevoice-project".into()),
        ("version", 1.into()),
        ("automatic", input("auto-mode")?.checked().into()),
        ("renpy_sdk", input("renpy-sdk")?.value().trim().into()),
        (
            "path",
            if project::game_path().is_empty() {
                input("game-path")?.value().trim().into()
            } else {
                project::game_path().into()
            },
        ),
        ("out", input("output-path")?.value().trim().into()),
    ])?;
    for source in [
        synthesis_params(JsValue::UNDEFINED)?,
        dubbing::dubbing_settings(),
    ] {
        Object::assign(&Object::from(output.clone()), &Object::from(source));
    }
    Reflect::set(&output, &"voice_blend".into(), &project::voice_blend())?;
    Reflect::set(
        &output,
        &"workers".into(),
        &select("worker-count")?
            .value()
            .parse::<f64>()
            .unwrap_or_default()
            .into(),
    )?;
    Reflect::set(
        &output,
        &"character_voices".into(),
        cast::assignments()?.as_ref(),
    )?;
    Reflect::set(&output, &"demo".into(), &cast::is_demo().into())?;
    let models = get(
        web_sys::window()
            .ok_or("Studio window unavailable")?
            .as_ref(),
        "agvModels",
    );
    let snapshot = get(&models, "snapshot");
    let context = if let Some(snapshot) = snapshot.dyn_ref::<js_sys::Function>() {
        snapshot.call0(&models)?
    } else {
        Object::new().into()
    };
    Reflect::set(
        &output,
        &"studio_context".into(),
        &if context.is_truthy() {
            context
        } else {
            Object::new().into()
        },
    )?;
    Ok(output)
}

fn disabled(id: &str, value: bool) -> Result<(), JsValue> {
    Reflect::set(by_id(id)?.as_ref(), &"disabled".into(), &value.into())?;
    Ok(())
}

#[wasm_bindgen]
pub fn update_controls() -> Result<(), JsValue> {
    let occupied = crate::player::is_busy()
        || project::setup_busy()
        || project::is_loading()
        || automatic::running();
    let engine = select("tts-engine")?.value();
    let installed = get(&project::engines(), &engine).is_truthy();
    let needs_voice = matches!(engine.as_str(), "piper" | "xtts");
    let selected = selected_voice()?;
    let roster = cast::roster();
    let has_voice = !selected.is_empty()
        || (roster.length() > 0
            && roster
                .iter()
                .all(|c| !cast::assigned_voice(&text(&c, "name")).is_empty()));
    let automatic = input("auto-mode")?.checked();
    let lines = dialogue::line_count();
    let output = input("output-path")?.value().trim().to_owned();
    label(
        "generate-button-text",
        if automatic {
            "Создать автоматически"
        } else {
            "Создать озвучку"
        },
    )?;
    let generate_disabled = if automatic && lines > 0 && !occupied {
        false
    } else {
        occupied || lines == 0 || !installed || (needs_voice && !has_voice) || output.is_empty()
    };
    disabled("generate-button", generate_disabled)?;
    hidden(
        "auto-selected",
        automatic
            || !matches!(
                project::game_engine().as_str(),
                "renpy" | "source_lostcoast"
            ),
    )?;
    disabled("dub-connect", occupied)?;
    disabled(
        "dub-text",
        occupied || lines == 0 || select("dub-direction")?.value().is_empty() || output.is_empty(),
    )?;
    disabled("dub-trial", generate_disabled)?;
    for id in [
        "dub-direction",
        "dub-provider",
        "dub-model",
        "dub-endpoint",
        "dub-format",
        "dub-key",
    ] {
        disabled(id, occupied)?;
    }
    dubbing::sync_dubbing()?;
    let window = web_sys::window().ok_or("Studio window unavailable")?;
    if let Some(sync) = get(&window, "syncMaterialSelects").dyn_ref::<js_sys::Function>() {
        sync.call0(&window)?;
    }
    disabled("auto-selected", generate_disabled)?;
    disabled(
        "preview-button",
        occupied || !installed || (needs_voice && selected.is_empty()),
    )?;
    for id in [
        "extract-button",
        "browse-game",
        "demo-button",
        "demo-empty",
        "demo-side",
        "new-project",
        "import-project",
        "tts-engine",
        "voice-select",
        "voice-path",
        "voice-language",
        "voice-emotion",
        "output-path",
        "worker-count",
        "game-path",
    ] {
        disabled(id, occupied)?;
    }
    let target = select("dub-direction")?.value();
    if !target.is_empty() {
        select("voice-language")?.set_value(&target);
        disabled("voice-language", true)?;
    }
    let fields = doc().query_selector_all(".character-model input,.character-model select")?;
    for index in 0..fields.length() {
        Reflect::set(
            &fields.get(index).unwrap(),
            &"disabled".into(),
            &occupied.into(),
        )?;
    }
    let buttons = doc().query_selector_all(".play-button")?;
    for index in 0..buttons.length() {
        let button: Element = buttons.get(index).unwrap().dyn_into()?;
        Reflect::set(
            &button,
            &"disabled".into(),
            &(occupied
                || (!installed && button.get_attribute("data-has-audio").as_deref() != Some("1")))
            .into(),
        )?;
    }
    let mod_actions =
        doc().query_selector_all("[data-job-action='verify'],[data-job-action='disable']")?;
    for index in 0..mod_actions.length() {
        Reflect::set(
            &mod_actions.get(index).unwrap(),
            &"disabled".into(),
            &(crate::player::is_busy() || automatic::running()).into(),
        )?;
    }
    disabled("project-json-open", occupied)?;
    disabled(
        "save-project",
        project::game_path().is_empty() || project::is_loading(),
    )?;
    doc().dispatch_event(&web_sys::Event::new("agv:controls")?)?;
    hidden("cancel-button", !automatic::running())?;
    disabled(
        "cancel-button",
        text(&project::current_job(), "status") == "cancelling",
    )?;
    let message = if automatic::running() {
        "Запись выполняется на компьютере".into()
    } else if lines > 0 {
        format!("{lines} реплик · WAV + манифест")
    } else if !project::game_path().is_empty() {
        "Нужны извлечённые реплики".into()
    } else {
        "Откройте игру для начала".into()
    };
    label("generate-label", &message)
}

#[wasm_bindgen]
pub fn render_studio_characters() -> Result<(), JsValue> {
    cast::render_characters(project::voices())
}

#[wasm_bindgen]
pub fn render_voice_options() -> Result<(), JsValue> {
    let selected = selected_voice()?;
    let engine = select("tts-engine")?.value();
    let choices = select("voice-select")?;
    choices.set_text_content(None);
    choices.add_with_html_option_element(&HtmlOptionElement::new_with_text_and_value(
        "Указать путь к модели",
        "",
    )?)?;
    let voices = project::voices();
    for voice in voices.iter().filter(|v| text(v, "engine") == engine) {
        let language = text(&voice, "language");
        let name = text(&voice, "name");
        let name = if language.is_empty() {
            name
        } else {
            format!("{name} · {language}")
        };
        choices.add_with_html_option_element(&HtmlOptionElement::new_with_text_and_value(
            &name,
            &text(&voice, "path"),
        )?)?;
    }
    let found = voices
        .iter()
        .any(|v| text(&v, "path") == selected && text(&v, "engine") == engine);
    choices.set_value(if found { &selected } else { "" });
    input("voice-path")?.set_value(&selected);
    input("voice-path")?.set_hidden(!choices.value().is_empty());
    let hint = if get(&project::engines(), &engine).is_truthy() {
        "Движок доступен на этом компьютере; модель проверяется пробной записью."
    } else {
        match engine.as_str() {
            "piper" => "Piper не установлен. Установите piper-tts перед генерацией.",
            "xtts" => {
                "XTTS не установлен. Назначить образцы можно сейчас; для синтеза нужен движок."
            }
            "silero" => "Silero не установлен.",
            "bark" => "Bark не установлен.",
            _ => "",
        }
    };
    label("engine-hint", hint)?;
    let (hint, placeholder) = match engine.as_str() {
        "piper" => (
            "Нужны .onnx и .onnx.json рядом. Модели из папки models/ появятся в списке.",
            "/путь/к/голосу.onnx",
        ),
        "xtts" => (
            "Укажите WAV-образец голоса для клонирования.",
            "/путь/к/образцу.wav",
        ),
        "silero" => (
            "Текущий адаптер Silero использует английскую модель. Голос: en_0.",
            "en_0",
        ),
        _ => (
            "Укажите пресет Bark или оставьте поле пустым.",
            "v2/en_speaker_6",
        ),
    };
    label("voice-hint", hint)?;
    input("voice-path")?.set_placeholder(placeholder);
    if engine == "silero" && select("dub-direction")?.value().is_empty() {
        select("voice-language")?.set_value("en");
    }
    render_studio_characters()?;
    update_controls()
}

#[wasm_bindgen]
pub fn preserve_manual_choice() -> Result<(), JsValue> {
    let automatic: HtmlInputElement = input("auto-mode")?;
    if automatic.checked() {
        automatic.set_checked(false);
        automatic.dispatch_event(&web_sys::Event::new("change")?)?;
    }
    Ok(())
}

#[wasm_bindgen]
pub async fn refresh_voices() -> Result<(), JsValue> {
    let data = crate::network::api("/api/studio/voices", JsValue::UNDEFINED).await?;
    project::set_voices(js_sys::Array::from(&get(&data, "voices")));
    project::set_engines(get(&data, "engines"));
    dubbing::load_dubbing_languages(get(&data, "translation_languages"));
    render_voice_options()
}

fn model_call(method: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let models = get(
        web_sys::window()
            .ok_or("Studio window unavailable")?
            .as_ref(),
        "agvModels",
    );
    let function = get(&models, method);
    if let Some(function) = function.dyn_ref::<js_sys::Function>() {
        let parameters = js_sys::Array::new();
        for argument in args {
            parameters.push(argument);
        }
        function.apply(&models, &parameters)
    } else {
        Ok(JsValue::UNDEFINED)
    }
}
fn occupied() -> bool {
    automatic::running()
        || crate::player::is_busy()
        || project::setup_busy()
        || project::is_loading()
}

#[wasm_bindgen]
pub fn reset_project() -> Result<(), JsValue> {
    if occupied() {
        return Ok(());
    }
    model_call("reset", &[])?;
    automatic::auto_reset()?;
    project::set_voice_blend(project::default_voice_blend());
    project::set_preferred_target(None);
    let defaults = Object::from(object(&[("translate_to", "ru".into())])?);
    Object::assign(
        &defaults,
        &Object::from(model_call("translationDefaults", &[])?),
    );
    dubbing::set_dubbing(defaults.into())?;
    project::invalidate_project();
    dialogue::replace_lines(js_sys::Array::new());
    cast::set_roster(js_sys::Array::new(), false);
    cast::replace_assignments(None);
    project::set_game_path(String::new());
    project::set_game_engine(String::new());
    crate::jobs::clear_job();
    label("project-title", "Начните новую историю.")?;
    label("heading-kicker", "ВАША ИГРА. ВАШИ ГОЛОСА.")?;
    label(
        "project-description",
        "Превратите игровые диалоги в озвучку — на своём компьютере.",
    )?;
    label("crumb", "Новый проект")?;
    let badge = by_id("engine-badge")?;
    badge.set_text_content(None);
    badge.append_child(icon("wave")?.as_ref())?;
    crate::dom::node(&badge, "span", "", "Аудиостудия")?;
    for id in [
        "stat-lines",
        "stat-characters",
        "stat-files",
        "nav-lines",
        "nav-characters",
    ] {
        label(id, "—")?;
    }
    for id in ["game-path", "output-path", "line-search"] {
        input(id)?.set_value("");
    }
    label("project-state", "Ожидает игру")?;
    label("dialogue-caption", "Здесь начинается озвучка")?;
    for id in [
        "table-wrap",
        "table-toolbar",
        "table-footer",
        "mini-progress",
        "job-indicator",
        "audio-player",
    ] {
        hidden(id, true)?;
    }
    by_id("audio")?
        .dyn_into::<web_sys::HtmlAudioElement>()?
        .pause()?;
    hidden("empty-state", false)?;
    notice("".into(), None)?;
    render_studio_characters()?;
    crate::jobs::render_job()?;
    dialogue::set_view("all")?;
    crate::navigation::set_navigation_tab("dialogue")?;
    update_controls()?;
    input("game-path")?.focus()?;
    Ok(())
}

#[wasm_bindgen]
pub async fn open_demo() -> Result<(), JsValue> {
    if occupied() {
        return Ok(());
    }
    let sdk = js_sys::encode_uri_component(input("renpy-sdk")?.value().trim())
        .as_string()
        .unwrap_or_default();
    let outcome = async {
        let data =
            crate::network::api(&format!("/api/studio/demo?sdk={sdk}"), JsValue::UNDEFINED).await?;
        input("game-path")?.set_value(&text(&data, "path"));
        project::load_game(true, object(&[("out", get(&data, "out"))])?).await
    }
    .await;
    if let Err(error) = outcome {
        let message = friendly_error(error);
        notice(message.clone().into(), Some("error".into()))?;
        if message.contains("SDK") {
            launch(crate::setup::setup_offer("demo".into(), false));
        }
    }
    Ok(())
}

fn launch(task: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    wasm_bindgen_futures::spawn_local(async {
        if let Err(error) = task.await {
            let _ = notice(friendly_error(error).into(), Some("error".into()));
        }
    });
}
async fn scan_hardware() -> Result<(), JsValue> {
    let path = input("game-path")?.value().trim().to_owned();
    if path.is_empty() {
        return notice("Сначала укажите папку игры.".into(), Some("error".into()));
    }
    disabled("scan-hardware", true)?;
    let result = crate::network::api("/api/studio/scan", object(&[("path", path.into())])?).await;
    match result {
        Ok(data) => {
            let hw = get(&data, "hardware");
            label(
                "hardware-result",
                &format!(
                    "{} ГБ RAM · {} потоков · GPU: {}. Рекомендован {}.",
                    js_string(&get(&hw, "ram_gb")),
                    js_string(&get(&hw, "cpu_count")),
                    js_string(&get(&hw, "gpu")),
                    js_string(&get(&get(&data, "recommend"), "engine"))
                ),
            )?;
        }
        Err(error) => notice(friendly_error(error).into(), Some("error".into()))?,
    }
    disabled("scan-hardware", false)
}

#[wasm_bindgen]
pub async fn initialize_studio() -> Result<(), JsValue> {
    let result = async {
        crate::network::api("/api/studio/health", JsValue::UNDEFINED).await?;
        label("connection-label", "Работает на вашем ПК")?;
        refresh_voices().await?;
        automatic::auto_restore().await?;
        crate::setup::setup_restore().await?;
        model_call("welcomeOnStartup", &[])?;
        Ok::<(), JsValue>(())
    }
    .await;
    if let Err(error) = result {
        by_id("connection-dot")?.class_list().add_1("offline")?;
        label("connection-label", "Нет связи со студией")?;
        notice(friendly_error(error).into(), Some("error".into()))?;
    }
    update_controls()
}

thread_local! { static EVENTS: std::cell::RefCell<Vec<crate::dom::Listener>> = const { std::cell::RefCell::new(Vec::new()) }; }

#[wasm_bindgen]
pub fn mount_studio() -> Result<(), JsValue> {
    use crate::dom::Listener;
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let mut listeners = Vec::new();
        for id in ["demo-button", "demo-empty", "demo-side"] {
            listeners.push(Listener::new(by_id(id)?, "click", |_| {
                launch(open_demo());
                Ok(())
            })?);
        }
        listeners.push(Listener::new(by_id("tts-engine")?, "change", |_| {
            cast::replace_assignments(None);
            select("voice-select")?.set_value("");
            input("voice-path")?.set_value("");
            render_voice_options()
        })?);
        listeners.push(Listener::new(by_id("voice-select")?, "change", |_| {
            let selected = select("voice-select")?.value();
            input("voice-path")?.set_hidden(!selected.is_empty());
            if !selected.is_empty() {
                input("voice-path")?.set_value(&selected);
            }
            let path = selected_voice()?;
            if let Some(voice) = project::voices()
                .iter()
                .find(|voice| text(voice, "path") == path)
            {
                let language = text(&voice, "language")
                    .split(['_', '-'])
                    .next()
                    .unwrap_or("")
                    .to_owned();
                let select = select("voice-language")?;
                let options = select.options();
                let found = (0..options.length()).any(|index| {
                    options
                        .item(index)
                        .and_then(|option| option.dyn_into::<HtmlOptionElement>().ok())
                        .is_some_and(|option| option.value() == language)
                });
                if !language.is_empty() && found {
                    select.set_value(&language);
                }
            }
            update_controls()
        })?);
        for id in [
            "voice-path",
            "output-path",
            "voice-language",
            "voice-emotion",
        ] {
            listeners.push(Listener::new(by_id(id)?, "input", |_| update_controls())?);
        }
        listeners.push(Listener::new(by_id("new-project")?, "click", |_| {
            reset_project()
        })?);
        listeners.push(Listener::new(by_id("scan-hardware")?, "click", |_| {
            launch(scan_hardware());
            Ok(())
        })?);
        *events.borrow_mut() = listeners;
        Ok(())
    })
}
