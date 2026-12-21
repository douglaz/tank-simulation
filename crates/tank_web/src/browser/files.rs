use std::{cell::RefCell, rc::Rc};

use eframe::egui::Context;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Blob, BlobPropertyBag, Event, HtmlAnchorElement, HtmlInputElement, Url};

use crate::file_load::FileLoad;

const MAX_SAVE_BYTES: usize = 1024 * 1024;

pub struct Files {
    input: HtmlInputElement,
    incoming: Rc<RefCell<FileLoad>>,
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
        let incoming = Rc::new(RefCell::new(FileLoad::default()));
        let change = Closure::new({
            let input = input.clone();
            let incoming = incoming.clone();
            move |_event: Event| {
                let Some(file) = input.files().and_then(|files| files.get(0)) else {
                    return;
                };
                input.set_value("");
                let generation = incoming.borrow_mut().supersede();
                if file.size() > MAX_SAVE_BYTES as f64 {
                    incoming
                        .borrow_mut()
                        .complete(generation, Err("Save file is larger than 1 MiB.".into()));
                    ctx.request_repaint();
                    return;
                }
                let incoming = incoming.clone();
                let ctx = ctx.clone();
                spawn_local(async move {
                    if !incoming.borrow().is_current(generation) {
                        return;
                    }
                    let buffer = JsFuture::from(file.array_buffer()).await;
                    if !incoming.borrow().is_current(generation) {
                        return;
                    }
                    let result = buffer.map_err(browser_error).and_then(|buffer| {
                        String::from_utf8(js_sys::Uint8Array::new(&buffer).to_vec())
                            .map_err(|_| "Save file must contain UTF-8 JSON.".into())
                    });
                    if incoming.borrow_mut().complete(generation, result) {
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

    pub fn supersede(&self) {
        self.incoming.borrow_mut().supersede();
    }

    pub fn take(&self, ctx: &Context) -> Option<Result<String, String>> {
        let (now, primary_down) = ctx.input(|input| (input.time, input.pointer.primary_down()));
        self.incoming
            .borrow_mut()
            .take(now, primary_down, |delay| ctx.request_repaint_after(delay))
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = self
            .input
            .remove_event_listener_with_callback("change", self.change.as_ref().unchecked_ref());
    }
}

pub fn download(contents: &str, name: &str, mime: &str) -> Result<(), String> {
    if contents.len() > MAX_SAVE_BYTES {
        return Err("Download exceeds the browser's 1 MiB file limit.".into());
    }
    let document = web_sys::window().unwrap().document().unwrap();
    let anchor = document
        .create_element("a")
        .map_err(browser_error)?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Could not create download link")?;
    let contents = js_sys::Array::of1(&JsValue::from_str(contents));
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let blob =
        Blob::new_with_str_sequence_and_options(&contents, &options).map_err(browser_error)?;
    let url = Url::create_object_url_with_blob(&blob).map_err(browser_error)?;
    anchor.set_href(&url);
    anchor.set_download(name);
    anchor.click();
    Url::revoke_object_url(&url).map_err(browser_error)
}

fn browser_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
