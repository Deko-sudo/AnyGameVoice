//! The local JSON API transport and its structured errors.
use crate::project::get;
use js_sys::{Array, Object, Reflect, JSON};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;
use web_sys::{RequestInit, Response};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = String)]
    fn js_string(value: &JsValue) -> String;
}

#[wasm_bindgen]
pub async fn response_error(response: Response) -> Result<JsValue, JsValue> {
    let detail = match response.json() {
        Ok(promise) => JsFuture::from(promise)
            .await
            .ok()
            .map(|body| get(&body, "detail"))
            .unwrap_or(JsValue::UNDEFINED),
        Err(_) => JsValue::UNDEFINED,
    };
    let detail = if Array::is_array(&detail) {
        let messages = Array::from(&detail)
            .iter()
            .map(|issue| {
                let loc = get(&issue, "loc");
                let loc = if Array::is_array(&loc) {
                    Array::from(&loc)
                } else {
                    Array::new()
                };
                let field = loc.get(loc.length().saturating_sub(1));
                if field.as_string().as_deref() == Some("strength") {
                    "Сила переноса тембра (strength) должна быть числом от 0 до 1.".into()
                } else {
                    let field = if field.is_truthy() {
                        js_string(&field)
                    } else {
                        "Поле".into()
                    };
                    format!("{field}: {}", js_string(&get(&issue, "msg")))
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
        JsValue::from_str(&messages)
    } else {
        detail
    };
    let message = detail
        .as_string()
        .unwrap_or_else(|| format!("Ошибка запроса ({}).", response.status()));
    let error = js_sys::Error::new(&message);
    Reflect::set(&error, &"status".into(), &response.status().into())?;
    Err(error.into())
}

#[wasm_bindgen]
pub async fn api(path: &str, body: JsValue) -> Result<JsValue, JsValue> {
    let window = web_sys::window().ok_or("Studio window unavailable")?;
    let fetch = if body.is_undefined() {
        window.fetch_with_str(path)
    } else {
        let request = RequestInit::new();
        request.set_method("POST");
        let headers = Object::new();
        Reflect::set(&headers, &"Content-Type".into(), &"application/json".into())?;
        request.set_headers(&headers);
        request.set_body(JSON::stringify(&body)?.as_ref());
        window.fetch_with_str_and_init(path, &request)
    };
    let response = JsFuture::from(fetch).await?.dyn_into::<Response>()?;
    if !response.ok() {
        return response_error(response).await;
    }
    JsFuture::from(response.json()?).await
}
