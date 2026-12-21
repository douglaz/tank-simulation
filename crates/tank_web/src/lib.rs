//! Browser interface for the local simulation engine.

pub mod action;
pub mod history;
pub mod model;

#[cfg(target_arch = "wasm32")]
mod browser;
