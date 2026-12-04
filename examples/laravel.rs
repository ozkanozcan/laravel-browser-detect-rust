//! A Laravel Rust application that greets visitors by browser, with the template functions.
//!
//! ```shell
//! cargo run --example laravel
//! ```

use std::process::ExitCode;

use laravel::Application;
use laravel::view::Html;
use laravel_browser_detect::{Browser, BrowserDetectServiceProvider};

async fn welcome(browser: Browser) -> Html {
    Html::raw(format!(
        "<p>{} on {} ({})</p>",
        browser.browser_name(),
        browser.platform_name(),
        browser.device_type()
    ))
}

fn main() -> ExitCode {
    Application::configure()
        .with_providers(|providers| {
            providers.add(BrowserDetectServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", welcome);
            });
        })
        .run()
}
