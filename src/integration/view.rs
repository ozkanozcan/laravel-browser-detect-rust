//! The template functions, behind the `minijinja` feature.
//!
//! A view function cannot see the request, so the `web` middleware [`DetectBrowser`](super::DetectBrowser) detects
//! the browser first and keeps it as a hidden context value. The functions read it back. Outside the `web` group
//! (or before the middleware ran) every question answers "no", like a visitor nothing is known about.

use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::detection::Detection;
use crate::integration::request::KEY;

fn recall() -> Detection {
    ::laravel::context::get_hidden::<Detection>(KEY).unwrap_or_default()
}

fn failed(error: &crate::Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}

/// Adds the template counterparts of the PHP package's Blade directives:
///
/// ```text
/// {% if is_mobile() %}<p>MOBILE</p>{% elif is_tablet() %}<p>TABLET</p>{% else %}<p>DESKTOP</p>{% endif %}
/// {% if browser("isBot") %}Bots are identified too{% endif %}
/// {{ browser().browserName }} on {{ browser("platformName") }}
/// {% if is_ie_version(9, "<=") %}Please update your browser{% endif %}
/// ```
///
/// - `browser()` is the whole result as a map with the PHP keys, `browser(key)` one value (PHP key or `snake_case`);
///   an unknown key is an error, as calling a missing method is in PHP.
/// - `is_mobile()`, `is_tablet()`, `is_desktop()`, `is_bot()`, `is_chrome()`, `is_firefox()`, `is_opera()`,
///   `is_safari()`, `is_edge()`, `is_ie()`, `is_in_app()`, `is_windows()`, `is_linux()`, `is_mac()`, `is_android()`
///   answer a boolean.
/// - `is_ie_version(version, operator="=")` compares the Internet Explorer version.
/// - `device_type()` is `Mobile`, `Tablet`, `Bot`, `Desktop` or `Unknown`.
pub(crate) fn install(environment: &mut Environment<'static>) {
    environment.add_function("browser", |key: Option<String>| match key {
        None => Ok(Value::from_serialize(recall())),
        Some(key) => recall()
            .get(&key)
            .map(Value::from_serialize)
            .map_err(|error| failed(&error)),
    });

    environment.add_function("device_type", || recall().device_type());

    environment.add_function("is_ie_version", |version: u32, kwargs: Kwargs| {
        let operator = kwargs
            .get::<Option<String>>("operator")?
            .unwrap_or_else(|| "=".to_owned());

        kwargs.assert_all_used()?;

        Ok::<_, ViewError>(recall().is_ie_version(version, &operator))
    });

    macro_rules! flags {
        ($($name:literal => $method:ident),* $(,)?) => {
            $(environment.add_function($name, || recall().$method());)*
        };
    }

    flags! {
        "is_mobile" => is_mobile,
        "is_tablet" => is_tablet,
        "is_desktop" => is_desktop,
        "is_bot" => is_bot,
        "is_chrome" => is_chrome,
        "is_firefox" => is_firefox,
        "is_opera" => is_opera,
        "is_safari" => is_safari,
        "is_edge" => is_edge,
        "is_ie" => is_ie,
        "is_in_app" => is_in_app,
        "is_windows" => is_windows,
        "is_linux" => is_linux,
        "is_mac" => is_mac,
        "is_android" => is_android,
    }
}
