//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Parser`], [`crate::Detection`]) never depends on it.

mod command;
mod config;
mod provider;
mod request;
#[cfg(feature = "minijinja")]
mod view;

pub use config::BrowserDetectConfig;
pub use provider::BrowserDetectServiceProvider;
pub use request::{Browser, BrowserRequest, DetectBrowser, detect_request};
