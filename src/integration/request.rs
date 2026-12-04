use std::ops::Deref;
use std::sync::Arc;

use ::laravel::axum::extract::FromRequestParts;
use ::laravel::axum::http::header::USER_AGENT;
use ::laravel::axum::http::request::Parts;
use ::laravel::http::{Middleware, Next, Request, Response};

use crate::detection::Detection;
use crate::parser::Parser;

/// Where the middleware keeps the request's detection for the view functions.
pub(crate) const KEY: &str = "laravel_browser_detect.detection";

/// Detect the browser of a request. Cached per User-Agent by the container's [`Parser`].
///
/// A request without a `User-Agent` header (or one that is not visible ASCII) is parsed as an empty string: an
/// unknown desktop, as in the PHP package.
///
/// # Errors
///
/// Fails when the [`Parser`] cannot be resolved from the container, for example because the provider is not
/// registered.
pub async fn detect_request(request: &Request) -> ::laravel::Result<Arc<Detection>> {
    detect_header(request.header(USER_AGENT)).await
}

async fn detect_header(agent: Option<&str>) -> ::laravel::Result<Arc<Detection>> {
    let parser = ::laravel::resolve::<Parser>().await?;

    Ok(parser.parse(agent.unwrap_or_default()))
}

/// Adds [`browser`](BrowserRequest::browser) to [`Request`].
pub trait BrowserRequest {
    /// The detection of the request's browser, see [`detect_request`].
    fn browser(&self) -> impl Future<Output = ::laravel::Result<Arc<Detection>>> + Send;
}

impl BrowserRequest for Request {
    fn browser(&self) -> impl Future<Output = ::laravel::Result<Arc<Detection>>> + Send {
        detect_request(self)
    }
}

/// A handler argument holding the [`Detection`] of the request: the facade of the PHP package.
///
/// ```ignore
/// async fn show(browser: Browser) -> String {
///     if browser.is_mobile() { "phone".into() } else { "not a phone".into() }
/// }
/// ```
///
/// It derefs to [`Detection`] and does not read the request body.
#[derive(Debug, Clone)]
pub struct Browser(pub Arc<Detection>);

impl Deref for Browser {
    type Target = Detection;

    fn deref(&self) -> &Detection {
        &self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Browser {
    type Rejection = ::laravel::Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> ::laravel::Result<Self> {
        let agent = parts.headers.get(USER_AGENT).and_then(|value| value.to_str().ok());

        Ok(Self(detect_header(agent).await?))
    }
}

/// `web` middleware that detects the browser once per request and keeps the result for the rest of it.
///
/// The service provider adds it. A template function cannot see the request, so the functions read the detection
/// this middleware stored (`laravel::context`). Handlers and extractors do not need it.
#[derive(Debug, Clone, Copy, Default)]
pub struct DetectBrowser;

impl Middleware for DetectBrowser {
    async fn handle(&self, request: Request, next: Next) -> ::laravel::Result<Response> {
        let detection = detect_request(&request).await?;

        ::laravel::context::add_hidden(KEY, &*detection);

        Ok(next.run(request).await)
    }
}
