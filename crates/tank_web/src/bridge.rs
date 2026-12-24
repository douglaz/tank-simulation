//! The page's calls into [`App`], with JSON text both ways.

use wasm_bindgen::prelude::*;

use crate::app::{App, Command, Showing};

#[wasm_bindgen]
extern "C" {
    /// `performance.now()`, in milliseconds.
    #[wasm_bindgen(js_namespace = performance)]
    fn now() -> f64;
}

#[wasm_bindgen]
pub struct Bridge(App);

fn invalid(error: serde_json::Error) -> JsValue {
    JsError::new(&error.to_string()).into()
}

#[wasm_bindgen]
impl Bridge {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: String) -> Result<Bridge, JsValue> {
        App::new(seed)
            .map(Self)
            .map_err(|error| JsError::new(&error).into())
    }

    pub fn catalog() -> String {
        App::catalog().to_string()
    }

    pub fn run(&mut self, command: &str) -> Result<(), JsValue> {
        let command: Command = serde_json::from_str(command).map_err(invalid)?;
        self.0.run(command);
        Ok(())
    }

    pub fn tick(&mut self) -> bool {
        self.0.tick(now)
    }

    pub fn rest(&mut self) {
        self.0.rest();
    }

    pub fn clock(&self, side: usize) -> f64 {
        self.0.clock(side)
    }

    pub fn view(&self, showing: &str) -> Result<String, JsValue> {
        let showing: Showing = serde_json::from_str(showing).map_err(invalid)?;
        Ok(self.0.view(&showing).to_string())
    }

    pub fn begin_load(&mut self, bytes: f64) -> Option<u32> {
        self.0.begin_load(bytes)
    }

    pub fn finish_load(&mut self, token: u32, bytes: Vec<u8>) -> Option<bool> {
        self.0.finish_load(token, Ok(bytes))
    }

    pub fn fail_load(&mut self, token: u32, error: String) -> Option<bool> {
        self.0.finish_load(token, Err(error))
    }

    pub fn file(&mut self, csv: bool) -> Option<String> {
        self.0.file(csv)
    }
}
