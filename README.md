# laravel-browser-detect

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Laravel Rust counterpart of [`hisorange/browser-detect`](https://github.com/hisorange/browser-detect) by Zsolt Varga:
find out the visitor's browser, platform, rendering engine and device from the `User-Agent`, and whether it is a phone,
a tablet, a desktop, a bot or an app's web view. The core works without the framework.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core does not depend on the framework.

## Installation

```shell
cargo add laravel-browser-detect
```

Use only the core, without Laravel Rust:

```shell
cargo add laravel-browser-detect --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery, so add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_browser_detect::BrowserDetectServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(BrowserDetectServiceProvider);
})
```

The provider registers the config section, the `Parser` singleton, a `web` middleware that detects the browser once
per request, the `browser-detect:parse` command and, with the `minijinja` feature, the template functions.

## Use it in a handler

The `Browser` extractor is the `Browser` facade of the PHP package. It derefs to `Detection` and does not read the
request body:

```rust
use laravel_browser_detect::Browser;

async fn show(browser: Browser) -> String {
    if browser.is_bot() {
        return "Hello, crawler".to_owned();
    }

    if browser.is_mobile() {
        // Send the mobile version of the page.
    }

    format!("{} on {}", browser.browser_name(), browser.platform_name())
}
```

In a handler that takes a `Request`, use `request.browser().await?` (trait `BrowserRequest`). To parse any other
User-Agent (`Browser::parse($agent)` in PHP), resolve the parser:

```rust
use laravel_browser_detect::Parser;

let parser = laravel::resolve::<Parser>().await?;
let result = parser.parse("Opera/9.80 (Windows NT 6.0) Presto/2.12.388 Version/12.14");
```

## Use it in a template

With the `minijinja` feature the provider adds the counterparts of the Blade directives `@mobile`, `@tablet`,
`@desktop` and `@browser('isBot')`:

```html
{% if is_mobile() %}
    <p>This is the MOBILE template!</p>
{% elif is_tablet() %}
    <p>This is the TABLET template!</p>
{% else %}
    <p>This is the DESKTOP template!</p>
{% endif %}

{% if browser("isBot") %}<p>Bots are identified too :)</p>{% endif %}
<p>{{ browser().browserName }} on {{ browser("platformName") }}</p>
{% if is_ie_version(9, operator="<=") %}<p>Please update your browser.</p>{% endif %}
```

| Function | Answer |
| --- | --- |
| `browser()` | The whole result as a map with the PHP keys (`isMobile`, `browserName`, ...). |
| `browser(key)` | One value, by PHP key or `snake_case` (`is_bot`). An unknown key fails the render. |
| `is_mobile()`, `is_tablet()`, `is_desktop()`, `is_bot()`, `is_in_app()` | The device class and flags. |
| `is_chrome()`, `is_firefox()`, `is_opera()`, `is_safari()`, `is_edge()`, `is_ie()` | The browser vendor. |
| `is_windows()`, `is_linux()`, `is_mac()`, `is_android()` | The operating system. |
| `is_ie_version(version, operator="=")` | Compare the Internet Explorer version. |
| `device_type()` | `Mobile`, `Tablet`, `Bot`, `Desktop` or `Unknown`. |

A view function cannot see the request, so the provider's `web` middleware detects the browser first. Pages outside
the `web` group answer "no" to every question.

## Available results

Every method of the PHP `Result` exists in `snake_case`:

| PHP call | Rust method | Type |
| --- | --- | --- |
| `userAgent()` | `user_agent()` | `&str` |
| `isMobile()` / `isTablet()` / `isDesktop()` / `isBot()` | `is_mobile()` ... | `bool` |
| `deviceType()` | `device_type()` | `&str` |
| `browserName()` / `browserFamily()` / `browserVersion()` | `browser_name()` ... | `&str` |
| `browserVersionMajor()` / `Minor()` / `Patch()` | `browser_version_major()` ... | `u32` |
| `browserEngine()` | `browser_engine()` | `&str` |
| `platformName()` / `platformFamily()` / `platformVersion()` | `platform_name()` ... | `&str` |
| `platformVersionMajor()` / `Minor()` / `Patch()` | `platform_version_major()` ... | `u32` |
| `isWindows()` / `isLinux()` / `isMac()` / `isAndroid()` | `is_windows()` ... | `bool` |
| `deviceFamily()` / `deviceModel()` | `device_family()` / `device_model()` | `&str` |
| `isChrome()` / `isFirefox()` / `isOpera()` / `isSafari()` / `isEdge()` / `isIE()` | `is_chrome()` ... | `bool` |
| `isIEVersion($v, $op)` | `is_ie_version(v, op)` | `bool` |
| `isInApp()` | `is_in_app()` | `bool` |
| `toArray()` / `jsonSerialize()` | `to_map()` or `serde_json::to_value(&result)` | JSON |

Values the parser cannot find keep the PHP defaults (`"Unknown"` families, `0` versions). `browser_name()` and
`platform_name()` are empty for an unknown family, as in the PHP package. A bot or a mobile crawler keeps its device
class: `device_type()` checks mobile, tablet, bot, desktop in that order.

Names follow the `uap-core` database (`Mac OS X`, `Mobile Safari`, `IE`, `Edge`), where the PHP package uses
Matomo's names, so a few family strings differ from the original. The flags behave the same.

## Configuration

| Variable | PHP key | Default | Meaning |
| --- | --- | --- | --- |
| `BROWSER_DETECT_CACHE` | | `true` | Keep parsed results in memory. |
| `BROWSER_DETECT_CACHE_INTERVAL` | `cache.interval` | `10080` | Seconds a result stays cached. |
| `BROWSER_DETECT_CACHE_MAX_ENTRIES` | | `10000` | Cache capacity. The cache makes room when it is full, so random User-Agents cannot grow it forever. |
| `BROWSER_DETECT_MAX_HEADER_LENGTH` | `security.max-header-length` | `2048` | Byte length where the User-Agent is cut off. |

To change one field in code, use `config.section_mut::<BrowserDetectConfig>()` in `with_config`. The PHP key
`cache.prefix` has no counterpart: the cache lives in the process, keyed by the User-Agent itself.

## Using the core without the framework

```rust
use laravel_browser_detect::{Parser, ParserConfig};

// One shared parser with the default configuration.
let result = laravel_browser_detect::parse("Mozilla/5.0 (Windows NT 6.1; WOW64; rv:40.0) Gecko/20100101 Firefox/40.1")?;
assert_eq!(result.browser_name(), "Firefox 40.1");

// Your own parser with your own limits.
let parser = Parser::with_config(ParserConfig::new().max_header_length(1024).cache(false))?;
let result = parser.parse("Mozilla/5.0 (iPad; CPU OS 17_2 like Mac OS X) AppleWebKit/605.1.15 Version/17.2 Mobile/15E148 Safari/604.1");
assert!(result.is_tablet());
```

`Detection` is `Serialize` and `Deserialize`, so it can be stored or sent to the browser unchanged. A complete example
is in [`examples/detect.rs`](examples/detect.rs), and a Laravel Rust application in
[`examples/laravel.rs`](examples/laravel.rs).

## The command

```shell
cargo run -- browser-detect:parse "Mozilla/5.0 (Linux; Android 11; Pixel 5) AppleWebKit/537.36 Chrome/120.0.0.0 Mobile Safari/537.36"
```

prints the device type, browser, engine, platform and device the parser finds, to check a report from a visitor.

## Coverage of `hisorange/browser-detect`

| Feature | Status |
| --- | --- |
| Result API (device class, vendors, platforms, versions, engine, device, `isInApp`, `isIEVersion`, `deviceType`) | Done |
| `toArray()` and `jsonSerialize()` | Done (`to_map()`, serde) |
| Standalone parser, `parse($agent)`, `config()` | Done |
| Result cache with interval and a runtime cache | Done in memory (see below) |
| `security.max-header-length` | Done |
| Bot detection and the Prerender rule | Done |
| In-app detection | Done |
| Facade (`Browser::isMobile()`) | Done as the `Browser` extractor and `request.browser()` |
| Blade directives `@mobile`, `@tablet`, `@desktop`, `@browser(..)` | Done as MiniJinja functions |
| Service provider and config | Done (`BROWSER_DETECT_*` variables) |
| `cache.prefix` and persisting results in the application cache | Not done: parsing is a pure computation that takes microseconds, so a shared cache would cost more than it saves |
| Reading `$_SERVER['HTTP_USER_AGENT']` in standalone mode | Not applicable in Rust |
| Pipeline contracts (`StageInterface`, `Payload`) | Not applicable: internal in PHP, not part of the public API here |
| Matomo `device-detector` names for browsers, systems and devices | Replaced by the `uap-core` database; the flags behave the same |

About 90 percent of the PHP package's features are covered.

## Feature flags

| Feature | Default | Effect |
| --- | --- | --- |
| `laravel` | yes | The `integration` module: config, provider, extractor, middleware, command. |
| `minijinja` | yes | The template functions (needs `laravel`). |

## Testing

```shell
cargo test
cargo test --no-default-features
```

The core is covered by pure unit tests and a shared vector file (`tests/vectors.json`); the integration by feature
tests through the framework's own test application.

## Credits and data

Original package: [`hisorange/browser-detect`](https://github.com/hisorange/browser-detect), MIT, by Zsolt Varga. No code
was copied. Browser, system and device names come from the regex database of
[`ua-parser/uap-core`](https://github.com/ua-parser/uap-core) (Apache-2.0, bundled unmodified in `data/`), applied with
the [`uaparser`](https://crates.io/crates/uaparser) crate (MIT). Bots come from the [`isbot`](https://crates.io/crates/isbot)
crate (MIT). See [NOTICE](NOTICE).

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-browser-detect-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
