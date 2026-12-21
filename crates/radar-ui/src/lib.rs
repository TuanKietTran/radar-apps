//! Shared Dioxus UI for Project Radar web and desktop.
//!
//! Pages render view models from the adapter seam in [`model`]; until
//! radar-core lands that is a mock, then a core adapter maps radar-core
//! view models into the same structs. This crate depends on no app or
//! platform crate.

pub mod components;
pub mod model;
pub mod theme;

pub use components::RadarApp;
pub use model::{MockSource, RadarSource, Screen, Snapshot};
