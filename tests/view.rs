//! The MiniJinja template functions.
#![cfg(feature = "minijinja")]

use laravel::axum::http::header::USER_AGENT;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::view::{View, view};
use laravel_browser_detect::BrowserDetectServiceProvider;

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1";
const IPAD: &str = "Mozilla/5.0 (iPad; CPU OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1";
const WINDOWS: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
const IE9: &str = "Mozilla/5.0 (compatible; MSIE 9.0; Windows NT 6.1; Trident/5.0)";
const WEBVIEW: &str = "Mozilla/5.0 (Linux; Android 5.1.1; Nexus 5 Build/LMY48B; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/43.0.2357.65 Mobile Safari/537.36";

async fn page() -> View {
    view("detect::page", ())
}

async fn broken() -> View {
    view("detect::broken", ())
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BrowserDetectServiceProvider);
        })
        .with_views(|views, _| {
            views.namespace("detect", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/page", page);
                route.get("/broken", broken);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn a_phone_sees_the_mobile_branch(app: Application) {
    let html = app.get("/page").header(USER_AGENT.as_str(), IPHONE).await.text();

    assert!(html.contains("MOBILE"), "{html}");
    assert!(html.contains("type=Mobile"), "{html}");
    assert!(html.contains("name=Mobile Safari 17.2"), "{html}");
    assert!(html.contains("platform=iOS 17.2"), "{html}");
    assert!(html.contains("bot=no"), "{html}");
}

#[laravel::test(app = create)]
async fn a_tablet_sees_the_tablet_branch(app: Application) {
    let html = app.get("/page").header(USER_AGENT.as_str(), IPAD).await.text();

    assert!(html.contains("TABLET"), "{html}");
    assert!(html.contains("type=Tablet"), "{html}");
}

#[laravel::test(app = create)]
async fn a_desktop_sees_the_desktop_branch_and_the_flags(app: Application) {
    let html = app.get("/page").header(USER_AGENT.as_str(), WINDOWS).await.text();

    assert!(html.contains("DESKTOP"), "{html}");
    assert!(html.contains("snake=true"), "the snake_case key works: {html}");
    assert!(
        html.contains("chrome=true firefox=false android=false inapp=false"),
        "{html}"
    );
    assert!(html.contains("ie9=no"), "{html}");
}

#[laravel::test(app = create)]
async fn internet_explorer_versions_compare_in_a_template(app: Application) {
    let html = app.get("/page").header(USER_AGENT.as_str(), IE9).await.text();

    assert!(html.contains("ie9=yes"), "{html}");
    assert!(html.contains("ielt=yes"), "{html}");
}

#[laravel::test(app = create)]
async fn the_in_app_flag_is_available(app: Application) {
    let html = app.get("/page").header(USER_AGENT.as_str(), WEBVIEW).await.text();

    assert!(html.contains("inapp=true"), "{html}");
    assert!(html.contains("android=true"), "{html}");
}

#[laravel::test(app = create)]
async fn an_unknown_key_fails_the_render(app: Application) {
    app.get("/broken")
        .header(USER_AGENT.as_str(), WINDOWS)
        .await
        .assert_status(500);
}
