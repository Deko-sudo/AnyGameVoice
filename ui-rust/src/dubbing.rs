//! Dubbing controls and request construction using the canonical Rust project state.
use js_sys::{Array, Function, Object, Reflect};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};
use web_sys::{
    Element, Event, EventTarget, HtmlElement, HtmlInputElement, HtmlOptionElement,
    HtmlSelectElement, Url,
};

thread_local! {
    static SOURCE: RefCell<String> = RefCell::new("auto".into());
    static MOUNTED: Cell<bool> = const { Cell::new(false) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

struct Listener {
    target: EventTarget,
    kind: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}
fn win() -> web_sys::Window {
    web_sys::window().expect("window")
}
fn element(id: &str) -> Element {
    win()
        .document()
        .expect("document")
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("missing {id}"))
}
fn select(id: &str) -> HtmlSelectElement {
    element(id).unchecked_into()
}
fn input(id: &str) -> HtmlInputElement {
    element(id).unchecked_into()
}
fn value(id: &str) -> String {
    if element(id).tag_name() == "SELECT" {
        select(id).value()
    } else {
        input(id).value()
    }
}
fn set_value(id: &str, value: &str) {
    if element(id).tag_name() == "SELECT" {
        select(id).set_value(value);
    } else {
        input(id).set_value(value);
    }
}
fn hidden(id: &str, value: bool) {
    element(id)
        .unchecked_into::<HtmlElement>()
        .set_hidden(value);
}
fn get(object: &JsValue, key: &str) -> JsValue {
    Reflect::get(object, &key.into()).unwrap_or(JsValue::UNDEFINED)
}
fn string(object: &JsValue, key: &str) -> String {
    get(object, key).as_string().unwrap_or_default()
}
fn put(object: &Object, key: &str, value: &JsValue) {
    Reflect::set(object, &key.into(), value).expect("set property");
}
fn method(object: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let function = get(object, name);
    if function.is_null() || function.is_undefined() {
        return Ok(JsValue::UNDEFINED);
    }
    let args_array = Array::new();
    for arg in args {
        args_array.push(arg);
    }
    function.dyn_into::<Function>()?.apply(object, &args_array)
}
#[wasm_bindgen]
extern "C" {
    fn generate(trial: bool, text_only: bool) -> js_sys::Promise;
    #[wasm_bindgen(js_name = renderVoiceOptions)]
    fn render_voice_options();
}
fn selected_voice() -> String {
    let selected = value("voice-select");
    if selected.is_empty() {
        value("voice-path").trim().into()
    } else {
        selected
    }
}
fn model(name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    method(&get(&win().into(), "agvModels"), name, args)
}
fn selected_option(id: &str) -> String {
    let select = select(id);
    select
        .options()
        .item(select.selected_index().max(0) as u32)
        .and_then(|item| item.text_content())
        .unwrap_or_default()
}
fn error(message: &str) -> JsValue {
    js_sys::Error::new(message).into()
}

#[wasm_bindgen]
pub fn load_dubbing_languages(languages: JsValue) {
    let entries = Object::entries(&Object::from(languages));
    for id in ["dub-direction", "voice-language"] {
        let select = select(id);
        let saved = select.value();
        select.set_text_content(None);
        if id == "dub-direction" {
            let option =
                HtmlOptionElement::new_with_text_and_value("Озвучить исходный текст", "").unwrap();
            select.add_with_html_option_element(&option).unwrap();
        }
        for entry in entries.iter() {
            let pair = Array::from(&entry);
            let option = HtmlOptionElement::new_with_text_and_value(
                &pair.get(1).as_string().unwrap_or_default(),
                &pair.get(0).as_string().unwrap_or_default(),
            )
            .unwrap();
            select.add_with_html_option_element(&option).unwrap();
        }
        select.set_value(&saved);
    }
}

#[wasm_bindgen]
pub fn set_dubbing(settings: JsValue) -> Result<(), JsValue> {
    let target = string(&settings, "translate_to");
    set_value("dub-direction", &target);
    let source = string(&settings, "source_lang");
    SOURCE.with(|slot| {
        *slot.borrow_mut() = if source.is_empty() {
            "auto".into()
        } else {
            source
        }
    });
    let provider = get(&settings, "provider");
    set_value(
        "dub-provider",
        &provider.as_string().unwrap_or_else(|| "ollama".into()),
    );
    set_value("dub-model", &string(&settings, "translation_model"));
    set_value("dub-endpoint", &string(&settings, "base_url"));
    let format = string(&settings, "api_format");
    set_value(
        "dub-format",
        if format.is_empty() {
            "openai_chat"
        } else {
            &format
        },
    );
    set_value("dub-key", "");
    sync_dubbing()?;
    method(&win().into(), "syncMaterialSelects", &[])?;
    Ok(())
}

#[wasm_bindgen]
pub fn safe_dubbing_endpoint(input: &str) -> String {
    let Ok(url) = Url::new(input) else {
        return String::new();
    };
    if matches!(url.protocol().as_str(), "http:" | "https:")
        && url.username().is_empty()
        && url.password().is_empty()
        && url.search().is_empty()
        && url.hash().is_empty()
    {
        input.into()
    } else {
        String::new()
    }
}

#[wasm_bindgen]
pub fn dubbing_settings() -> JsValue {
    let result = Object::new();
    let target = value("dub-direction");
    if target.is_empty() {
        return result.into();
    }
    let provider = value("dub-provider");
    put(
        &result,
        "source_lang",
        &SOURCE.with(|s| s.borrow().clone()).into(),
    );
    put(&result, "translate_to", &target.into());
    put(&result, "provider", &provider.clone().into());
    put(
        &result,
        "translation_model",
        &value("dub-model").trim().into(),
    );
    put(
        &result,
        "api_format",
        &if provider == "custom" {
            value("dub-format")
        } else {
            "openai_chat".into()
        }
        .into(),
    );
    put(
        &result,
        "base_url",
        &if provider == "custom" {
            safe_dubbing_endpoint(value("dub-endpoint").trim())
        } else {
            String::new()
        }
        .into(),
    );
    result.into()
}

#[wasm_bindgen]
pub fn sync_dubbing() -> Result<(), JsValue> {
    let settings = dubbing_settings();
    let target = string(&settings, "translate_to");
    let provider = string(&settings, "provider");
    hidden("dub-options", target.is_empty());
    model("updateDubbingModels", &[provider.clone().into()])?;
    hidden("dub-custom", provider != "custom");
    hidden("dub-opencode", provider != "opencode");
    hidden(
        "dub-auth",
        matches!(provider.as_str(), "" | "ollama" | "opencode"),
    );
    hidden("dub-text", target.is_empty());
    let path = selected_voice();
    let voices = crate::project::voices();
    let mut voice = path
        .rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("автоподбор")
        .to_string();
    if !target.is_empty() && value("tts-engine") == "piper" {
        let matches = |item: &JsValue| {
            string(item, "engine") == "piper"
                && string(item, "language")
                    .split(['-', '_'])
                    .next()
                    .unwrap_or("")
                    .to_lowercase()
                    == target
        };
        let selected = voices.iter().find(|item| string(item, "path") == path);
        if selected.is_some_and(|item| !matches(&item)) {
            voice.push_str(" · выберите голос для этого языка");
        } else if path.is_empty() {
            voice = if get(&crate::project::engines(), "piper")
                .as_bool()
                .unwrap_or(false)
                && voices.iter().any(|item| matches(&item))
            {
                "доступен для автоподбора"
            } else {
                "нужен голос для дубляжа"
            }
            .into();
        }
    }
    let summary = if target.is_empty() {
        format!("Без перевода · Голос: {voice}")
    } else {
        let model_name = string(&settings, "translation_model");
        format!(
            "Перевод: {} · {} / {} · Голос: {voice}",
            selected_option("dub-direction"),
            if provider.is_empty() {
                "Выберите провайдера"
            } else {
                &provider
            },
            if model_name.is_empty() {
                "Выберите модель"
            } else {
                &model_name
            }
        )
    };
    element("dub-summary").set_text_content(Some(&summary));
    Ok(())
}

#[wasm_bindgen]
pub fn dubbing_request(trial: bool) -> Result<JsValue, JsValue> {
    let settings = dubbing_settings();
    let result: Object = settings.unchecked_into();
    let target = string(&result, "translate_to");
    put(&result, "trial", &trial.into());
    if target.is_empty() {
        return Ok(result.into());
    }
    let provider = string(&result, "provider");
    let model_name = string(&result, "translation_model");
    let base = string(&result, "base_url");
    if provider.is_empty() || model_name.is_empty() {
        return Err(error("Выберите провайдера и укажите модель перевода."));
    }
    if provider == "custom" && base.is_empty() {
        return Err(error("Укажите HTTP(S)-адрес API без ключей и параметров."));
    }
    if provider != "ollama" {
        let count = crate::dialogue::line_count();
        let host = if base.is_empty() {
            selected_option("dub-provider")
        } else {
            base.clone()
        };
        let message = format!("Отправить до {} реплик в {host} для перевода моделью {model_name}? Провайдер может списать оплату.", if trial { count.min(3) } else { count });
        if !win().confirm_with_message(&message)? {
            return Err(error("Облачный перевод отменён."));
        }
    }
    let mut key = String::new();
    if provider != "ollama" && provider != "opencode" {
        key = value("dub-key").trim().to_string();
        if key.is_empty() {
            key = model("translationToken", &[provider.into(), base.into()])?
                .as_string()
                .unwrap_or_default();
        }
    }
    put(&result, "api_key", &key.into());
    put(&result, "language_subdir", &(target != "ru").into());
    Ok(result.into())
}

fn listen(
    id: &'static str,
    kind: &'static str,
    callback: impl FnMut(Event) + 'static,
) -> Result<(), JsValue> {
    let target: EventTarget = element(id).unchecked_into();
    let callback = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
    target.add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())?;
    LISTENERS.with(|listeners| {
        listeners.borrow_mut().push(Listener {
            target,
            kind,
            callback,
        })
    });
    Ok(())
}
fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_1(&error);
    }
}
#[wasm_bindgen]
pub fn mount_dubbing() -> Result<(), JsValue> {
    if MOUNTED.with(Cell::get) {
        return Ok(());
    }
    let result = (|| {
        for id in [
            "dub-direction",
            "dub-provider",
            "dub-model",
            "dub-endpoint",
            "dub-format",
        ] {
            listen(id, "input", move |_| {
                report((|| {
                    if id == "dub-provider" {
                        set_value("dub-model", "");
                        if value("dub-provider") == "opencode" {
                            model("loadDubbingOpenCode", &[])?;
                        }
                    }
                    if id == "dub-provider" || id == "dub-endpoint" {
                        set_value("dub-key", "");
                    }
                    if id == "dub-direction" {
                        let target = value("dub-direction");
                        crate::project::set_preferred_target(Some(target.clone()));
                        if !target.is_empty() {
                            set_value("voice-language", &target);
                            let selected = selected_voice();
                            if input("auto-mode").checked() {
                                if let Some(voice) = crate::project::voices()
                                    .iter()
                                    .find(|voice| string(voice, "path") == selected)
                                {
                                    if string(&voice, "engine") == "piper"
                                        && string(&voice, "language")
                                            .split(['-', '_'])
                                            .next()
                                            .unwrap_or("")
                                            != target
                                    {
                                        set_value("voice-path", "");
                                        set_value("voice-select", "");
                                        render_voice_options();
                                    }
                                }
                            }
                        }
                        model("refreshDubbingVoices", &[])?;
                    }
                    crate::dialogue::update_controls();
                    Ok(())
                })())
            })?;
        }
        listen("dub-connect", "click", |_| {
            report(model("openConnectionPicker", &[]).map(|_| ()))
        })?;
        listen("dub-text", "click", |_| {
            let _ = generate(false, true);
        })?;
        listen("dub-trial", "click", |_| {
            if input("auto-mode").checked() {
                wasm_bindgen_futures::spawn_local(async {
                    report(crate::automatic::auto_start(false, true).await);
                });
            } else {
                let _ = generate(true, false);
            }
        })?;
        sync_dubbing()
    })();
    if result.is_ok() {
        MOUNTED.with(|mounted| mounted.set(true));
    } else {
        LISTENERS.with(|listeners| listeners.borrow_mut().clear());
    }
    result
}
