//! Reproducible, independently seeded simulation studies.

mod manifest;
mod metrics;
mod parameters;
mod report;
mod run;

pub use manifest::{Manifest, ManifestError};
pub use run::run_experiment;
