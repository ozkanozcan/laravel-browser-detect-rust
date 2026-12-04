//! The Laravel Rust integration: provider, config, extractor, request helper, middleware and the command.
#![cfg(feature = "laravel")]

use laravel::axum::http::header::USER_AGENT;
use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::testing::prelude::*;
use laravel_browser_detect::{Browser, BrowserDetectConfig, BrowserDetectServiceProvider, BrowserRequest, Parser};

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1";
const WINDOWS: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub async fn extractor(browser: Browser) -> String {
    format!(
        "{}|{}|{}",
        browser.device_type(),
        browser.browser_name(),
        browser.platform_name()
    )
}

pub async fn helper(request: Request) -> laravel::Result<String> {
    let browser = request.browser().await?;

    Ok(format!("mobile={} bot={}", browser.is_mobile(), browser.is_bot()))
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BrowserDetectServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/extractor", extractor);
                route.get("/helper", helper);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_parser_is_resolved_from_the_container(app: Application) {
    let parser = app.resolve::<Parser>().await;

    assert!(parser.parse(WINDOWS).is_chrome());
    assert_eq!(parser.config().get_max_header_length(), 2048);
}

#[laravel::test]
async fn the_extractor_detects_the_requests_user_agent() {
    let app = create();

    app.get("/extractor")
        .header(USER_AGENT.as_str(), IPHONE)
        .await
        .assert_ok()
        .assert_see("Mobile|Mobile Safari 17.2|iOS 17.2");
    app.get("/extractor")
        .header(USER_AGENT.as_str(), WINDOWS)
        .await
        .assert_ok()
        .assert_see("Desktop|Chrome 120|Windows 10");
}

#[laravel::test]
async fn the_request_helper_detects_too() {
    let app = create();

    app.get("/helper")
        .header(USER_AGENT.as_str(), IPHONE)
        .await
        .assert_ok()
        .assert_see("mobile=true bot=false");
    app.get("/helper")
        .header(
            USER_AGENT.as_str(),
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
        )
        .await
        .assert_ok()
        .assert_see("bot=true");
}

#[laravel::test]
async fn a_request_without_a_user_agent_is_an_unknown_desktop() {
    let app = create();

    app.get("/extractor").await.assert_ok().assert_see("Desktop||");
}

#[laravel::test]
async fn the_header_limit_comes_from_the_environment() {
    let app = configure().with_env("BROWSER_DETECT_MAX_HEADER_LENGTH", "10").create();
    let parser = app.resolve::<Parser>().await;

    assert_eq!(parser.config().get_max_header_length(), 10);
    assert_eq!(parser.parse(WINDOWS).user_agent(), "Mozilla/5.");
}

#[laravel::test]
async fn the_cache_comes_from_the_environment() {
    let app = configure()
        .with_env("BROWSER_DETECT_CACHE", "false")
        .with_env("BROWSER_DETECT_CACHE_INTERVAL", "60")
        .with_env("BROWSER_DETECT_CACHE_MAX_ENTRIES", "5")
        .create();
    let parser = app.resolve::<Parser>().await;

    assert!(!parser.config().get_cache());
    assert_eq!(parser.config().get_cache_interval().as_secs(), 60);
    assert_eq!(parser.config().get_cache_max_entries(), 5);
}

#[laravel::test(app = create)]
async fn the_config_section_has_the_documented_defaults(app: Application) {
    let settings = app.config().section::<BrowserDetectConfig>().clone();

    assert!(settings.cache);
    assert_eq!(settings.cache_interval.as_secs(), 10_080);
    assert_eq!(settings.cache_max_entries, 10_000);
    assert_eq!(settings.max_header_length, 2048);
}

#[laravel::test(app = create)]
async fn the_parse_command_prints_what_it_found(app: Application) {
    app.command(&format!("browser-detect:parse \"{IPHONE}\""))
        .await
        .assert_successful()
        .assert_output_contains("Mobile Safari 17.2")
        .assert_output_contains("iOS 17.2")
        .assert_output_contains("WebKit");
}
