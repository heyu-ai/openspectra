//! OpenSpectra core: change discovery, capability spec discovery, and drift
//! detection, reverse-engineered from the closed-source `spectra` CLI (v3.0.0).

pub mod analyze;
pub mod anchors;
pub mod archive;
pub mod artifact;
pub mod calibration;
pub mod change;
pub mod config;
pub mod decisions;
pub mod demo;
pub mod dormancy;
pub mod drift;
pub mod fingerprint;
mod fsutil;
pub mod git;
pub mod global_config;
pub mod impl_switch;
pub mod init;
pub mod instructions;
mod markdown;
mod names;
mod openspec_md;
pub mod presets;
mod scenario_identity;
pub mod schema;
pub mod scope;
pub mod search;
pub mod show;
pub mod skills;
pub mod spec;
pub mod spec_diff;
pub mod tasks;
pub mod templates;
#[cfg(test)]
pub(crate) mod test_support;
pub mod touched;
pub mod trace;
pub mod update;
pub(crate) mod update_manifest;
pub mod validate;

pub use change::{Change, ChangeMetadata};
pub use config::Config;
pub use drift::{analyze, DriftReport};
pub use validate::{validate_all_active, ValidateReport};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
