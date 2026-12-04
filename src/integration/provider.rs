use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::BrowserDetectConfig;
use crate::integration::request::DetectBrowser;
use crate::parser::Parser;

/// Registers the `browser_detect` config section, the [`Parser`] singleton, the `web` middleware that detects the
/// browser once per request, the `browser-detect:parse` command and, with the `minijinja` feature, the template
/// functions.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_browser_detect::BrowserDetectServiceProvider);
/// })
/// ```
///
/// Resolve the parser anywhere with `laravel::resolve::<Parser>().await?` or `Inject<Parser>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrowserDetectServiceProvider;

impl ServiceProvider for BrowserDetectServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<BrowserDetectConfig>();

            Ok(Parser::with_config(settings.parser_config())?)
        });

        app.middleware().web(|web| {
            web.append(DetectBrowser);
        });

        app.discover(env!("CARGO_CRATE_NAME"));

        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::integration::view::install);
    }
}
