//! Reproducible, independently seeded simulation studies.

mod manifest;
mod parameters;
mod run;

pub use manifest::{Manifest, ManifestError};
pub use run::run_experiment;
