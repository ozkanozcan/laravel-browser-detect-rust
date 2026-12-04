//! Browser, platform, engine and device detection for [Laravel Rust](https://laravel.com/rust), the counterpart of
//! `hisorange/browser-detect`.
//!
//! Give it a `User-Agent` and it tells you the browser and its version, the operating system, the rendering engine,
//! the device, and whether the visitor is on a phone, a tablet or a desktop, is a bot, or looks at your page inside
//! an app. The crate has two layers:
//!
//! - The **core** ([`Parser`], [`Detection`], [`ParserConfig`]) does not depend on any framework and compiles with
//!   `--no-default-features`. Names and versions come from the community `uap-core` regex database (bundled), bots
//!   from the `isbot` pattern list, and the mobile / tablet / engine / in-app rules are in this crate.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config section, the
//!   [`BrowserDetectServiceProvider`], the [`Browser`] request extractor, a `web` middleware that keeps one
//!   detection per request, and the `browser-detect:parse` command. With the **`minijinja` feature** the provider
//!   also adds `browser()`, `is_mobile()`, `is_tablet()`, `is_desktop()` and friends to your views.
//!
//! ```
//! let result = laravel_browser_detect::parse(
//!     "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) \
//!      Version/17.2 Mobile/15E148 Safari/604.1",
//! )?;
//!
//! assert!(result.is_mobile() && result.is_safari() && result.is_mac());
//! assert_eq!(result.device_type(), "Mobile");
//! assert_eq!(result.platform_name(), "iOS 17.2");
//! # Ok::<(), laravel_browser_detect::Error>(())
//! ```

mod detection;
mod engine;
mod error;
mod parser;
mod version;

#[cfg(feature = "laravel")]
pub mod integration;

pub use detection::Detection;
pub use error::{Error, Result};
pub use parser::{Parser, ParserConfig, parse};

#[cfg(feature = "laravel")]
pub use integration::{Browser, BrowserDetectConfig, BrowserDetectServiceProvider, BrowserRequest, DetectBrowser};
