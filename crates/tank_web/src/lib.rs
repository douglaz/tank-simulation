//! Browser interface for the local simulation engine.

pub mod action;
pub mod compare;
pub mod history;
pub mod model;
pub mod scene;

#[cfg(any(target_arch = "wasm32", test))]
pub mod drawing;
#[cfg(any(target_arch = "wasm32", test))]
mod file_load;

#[cfg(target_arch = "wasm32")]
mod browser;
