//! Browser interface for the local simulation engine.

pub mod action;
pub mod app;
pub mod compare;
pub mod history;
pub mod model;
pub mod quick;
mod readings;
pub mod scene;
pub mod setup;

#[cfg(target_arch = "wasm32")]
mod bridge;
