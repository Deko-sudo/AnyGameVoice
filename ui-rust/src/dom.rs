use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Document, Element, Event, EventTarget};

pub(crate) fn doc() -> Document {
    web_sys::window().unwrap().document().unwrap()
}
pub(crate) fn by_id(id: &str) -> Result<Element, JsValue> {
    doc()
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("Missing #{id}")))
}

pub(crate) fn node(
    parent: &Element,
    tag: &str,
    class: &str,
    text: &str,
) -> Result<Element, JsValue> {
    let child = doc().create_element(tag)?;
    if !class.is_empty() {
        child.set_class_name(class);
    }
    if !text.is_empty() {
        child.set_text_content(Some(text));
    }
    parent.append_child(&child)?;
    Ok(child)
}

pub(crate) struct Listener {
    element: EventTarget,
    kind: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .element
            .remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}

impl Listener {
    pub(crate) fn new(
        element: impl Into<EventTarget>,
        kind: &'static str,
        handle: impl Fn(Event) -> Result<(), JsValue> + 'static,
    ) -> Result<Self, JsValue> {
        let element = element.into();
        let callback = Closure::wrap(Box::new(move |event| {
            if let Err(e) = handle(event) {
                web_sys::console::error_1(&e);
            }
        }) as Box<dyn FnMut(Event)>);
        element.add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())?;
        Ok(Self {
            element,
            kind,
            callback,
        })
    }
}

pub(crate) async fn delay(ms: i32) -> Result<(), JsValue> {
    use js_sys::Promise;
    use wasm_bindgen_futures::JsFuture;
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
