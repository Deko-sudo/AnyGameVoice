//! Preview requests, playback and object URL lifetime.
use crate::{
    cast, dialogue,
    dom::{by_id, Listener},
};
use js_sys::{Object, Promise, Reflect, JSON};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Blob, HtmlAudioElement, HtmlButtonElement, HtmlElement, HtmlSelectElement, HtmlTextAreaElement,
    RequestInit, Response, Url,
};

#[wasm_bindgen]
extern "C" {
    fn notice(text: &str, kind: &str);
    #[wasm_bindgen(js_name = friendlyError)]
    fn friendly_error(error: JsValue) -> String;
    #[wasm_bindgen(js_name = selectedVoice)]
    fn selected_voice() -> String;
    #[wasm_bindgen(js_name = synthesisParams)]
    fn synthesis_params(voice: &str) -> Object;
    fn settings() -> JsValue;
    #[wasm_bindgen(js_name = responseError)]
    fn response_error(response: &Response) -> Promise;
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static AUDIO_URL: RefCell<Option<String>> = const { RefCell::new(None) };
    static EVENTS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
}

#[wasm_bindgen]
pub fn is_busy() -> bool {
    BUSY.with(Cell::get)
}
#[wasm_bindgen]
pub fn set_busy(value: bool) {
    BUSY.with(|busy| busy.set(value));
}

fn get(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &key.into()).unwrap_or(JsValue::UNDEFINED)
}
fn text(value: &JsValue, key: &str) -> String {
    get(value, key).as_string().unwrap_or_default()
}

async fn play_audio(url: &str, label: &str, revoke: bool) -> Result<(), JsValue> {
    let previous =
        AUDIO_URL.with(|slot| slot.replace(if revoke { Some(url.into()) } else { None }));
    if let Some(previous) = previous {
        Url::revoke_object_url(&previous)?;
    }
    let player = by_id("audio")?.dyn_into::<HtmlAudioElement>()?;
    player.set_src(url);
    by_id("audio-label")?.set_text_content(Some(label));
    by_id("audio-player")?
        .dyn_into::<HtmlElement>()?
        .set_hidden(false);
    let playback = player.play().map(JsFuture::from);
    let played = match playback {
        Ok(promise) => promise.await.is_ok(),
        Err(_) => false,
    };
    if !played {
        notice(
            "Запись готова. Нажмите воспроизведение в аудиоплеере.",
            "success",
        );
    }
    Ok(())
}

async fn synthesize(line: &JsValue, message: &str, label: &str) -> Result<(), JsValue> {
    let assigned = cast::assigned_voice(&text(line, "speaker"));
    let voice = if assigned.is_empty() {
        selected_voice()
    } else {
        assigned
    };
    let body = synthesis_params(&voice);
    Reflect::set(
        &body,
        &"voice_blend".into(),
        &get(&settings(), "voice_blend"),
    )?;
    Reflect::set(&body, &"text".into(), &message.into())?;
    let headers = Object::new();
    Reflect::set(&headers, &"Content-Type".into(), &"application/json".into())?;
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_headers(&headers);
    request.set_body(JSON::stringify(&body)?.as_ref());
    let window = web_sys::window().ok_or("Studio window unavailable")?;
    let response = JsFuture::from(window.fetch_with_str_and_init("/api/studio/preview", &request))
        .await?
        .dyn_into::<Response>()?;
    if !response.ok() {
        JsFuture::from(response_error(&response)).await?;
    }
    let engine = by_id("tts-engine")?
        .dyn_into::<HtmlSelectElement>()?
        .value();
    let models = get(&window, "agvModels");
    if let Some(verify) = get(&models, "markVerified").dyn_ref::<js_sys::Function>() {
        verify.call2(&models, &engine.into(), &voice.into())?;
    }
    let blob = JsFuture::from(response.blob()?).await?.dyn_into::<Blob>()?;
    let url = Url::create_object_url_with_blob(&blob)?;
    notice("Пробная запись готова.", "success");
    play_audio(&url, label, true).await
}

#[wasm_bindgen]
pub async fn preview_audio(line: JsValue, force_synthesis: bool) -> Result<(), JsValue> {
    if by_id("extract-button")?
        .dyn_into::<HtmlButtonElement>()?
        .disabled()
    {
        return Ok(());
    }
    let has_line = line.is_truthy();
    let label = if has_line {
        cast::speaker_name(&text(&line, "speaker"))
    } else {
        "Пробная запись".into()
    };
    if has_line && !force_synthesis {
        if let Some(path) = dialogue::audio_path(&line) {
            return play_audio(&path, &label, false).await;
        }
    }
    let message = if has_line {
        text(&line, "text")
    } else {
        by_id("preview-text")?
            .dyn_into::<HtmlTextAreaElement>()?
            .value()
            .trim()
            .into()
    };
    if message.is_empty() {
        notice("Добавьте текст пробной записи.", "");
        return Ok(());
    }
    set_busy(true);
    dialogue::update_controls();
    notice(
        "Создаём пробную запись. Первый запуск модели может занять больше времени.",
        "",
    );
    let outcome = synthesize(&line, &message, &label).await;
    if let Err(error) = outcome {
        notice(&friendly_error(error), "error");
    }
    set_busy(false);
    dialogue::update_controls();
    Ok(())
}

pub(crate) fn launch_preview(line: JsValue, force: bool) {
    spawn_local(async move {
        if let Err(error) = preview_audio(line, force).await {
            web_sys::console::error_1(&error);
        }
    });
}

#[wasm_bindgen]
pub fn mount_player() -> Result<(), JsValue> {
    EVENTS.with(|events| {
        if !events.borrow().is_empty() {
            return Ok(());
        }
        let listener = Listener::new(by_id("preview-button")?, "click", |_| {
            launch_preview(JsValue::UNDEFINED, false);
            Ok(())
        })?;
        events.borrow_mut().push(listener);
        Ok(())
    })
}
