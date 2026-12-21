use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use eframe::egui::Context;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Blob, BlobPropertyBag, Event, HtmlAnchorElement, HtmlInputElement, Url};

type FileResult = Result<String, String>;

pub struct Files {
    input: HtmlInputElement,
    incoming: Rc<RefCell<Option<FileResult>>>,
    change: Closure<dyn FnMut(Event)>,
}

impl Files {
    pub fn new(ctx: Context) -> Result<Self, String> {
        let input = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("tank-file")
            .and_then(|element| element.dyn_into::<HtmlInputElement>().ok())
            .ok_or("Missing save file input")?;
        let incoming = Rc::new(RefCell::new(None));
        let read_number = Rc::new(Cell::new(0u64));
        let change = Closure::new({
            let input = input.clone();
            let incoming = incoming.clone();
            move |_event: Event| {
                let Some(file) = input.files().and_then(|files| files.get(0)) else {
                    return;
                };
                input.set_value("");
                let current = read_number.get() + 1;
                read_number.set(current);
                let read_number = read_number.clone();
                let incoming = incoming.clone();
                let ctx = ctx.clone();
                spawn_local(async move {
                    let result = JsFuture::from(file.array_buffer())
                        .await
                        .map_err(browser_error)
                        .and_then(|buffer| {
                            String::from_utf8(js_sys::Uint8Array::new(&buffer).to_vec())
                                .map_err(|_| "Save file must contain UTF-8 JSON.".into())
                        });
                    if read_number.get() == current {
                        *incoming.borrow_mut() = Some(result);
                        ctx.request_repaint();
                    }
                });
            }
        });
        input
            .add_event_listener_with_callback("change", change.as_ref().unchecked_ref())
            .map_err(browser_error)?;
        Ok(Self {
            input,
            incoming,
            change,
        })
    }

    pub fn pick(&self) {
        self.input.click();
    }

    pub fn take(&self) -> Option<FileResult> {
        self.incoming.borrow_mut().take()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = self
            .input
            .remove_event_listener_with_callback("change", self.change.as_ref().unchecked_ref());
    }
}

pub fn download(json: &str) -> Result<(), String> {
    let document = web_sys::window().unwrap().document().unwrap();
    let anchor = document
        .create_element("a")
        .map_err(browser_error)?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Could not create download link")?;
    let contents = js_sys::Array::of1(&JsValue::from_str(json));
    let mime = BlobPropertyBag::new();
    mime.set_type("application/json");
    let blob = Blob::new_with_str_sequence_and_options(&contents, &mime).map_err(browser_error)?;
    let url = Url::create_object_url_with_blob(&blob).map_err(browser_error)?;
    anchor.set_href(&url);
    anchor.set_download("tank-save.json");
    anchor.click();
    Url::revoke_object_url(&url).map_err(browser_error)
}

fn browser_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
