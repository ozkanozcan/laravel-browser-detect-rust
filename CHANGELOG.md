# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-03

### Added

- Framework-free core: `Parser`, `ParserConfig` and `Detection`, the counterpart of `hisorange/browser-detect`'s
  `Parser` and `Result`. Browser family, name, version and version pieces, rendering engine, platform family, name,
  version and pieces, device brand and model, `is_mobile`, `is_tablet`, `is_desktop`, `is_bot`, `is_in_app`, the vendor
  flags (`is_chrome`, `is_firefox`, `is_opera`, `is_safari`, `is_edge`, `is_ie`), the platform flags (`is_windows`,
  `is_linux`, `is_mac`, `is_android`), `is_ie_version`, `device_type` and `get(key)`. The result serializes with the PHP
  keys (`toArray()`).
- Names and versions from the bundled `uap-core` regex database, bots from the `isbot` pattern list, and fresh rules
  for tablets and phones, engines and in-app browsers. Prerender is a bot; exactly one of mobile, tablet and desktop
  is true.
- In-memory result cache with an interval (`cache.interval`), a capacity limit and an off switch, and the User-Agent
  length limit (`security.max-header-length`).
- `parse(agent)` for standalone use with a shared parser.
- `laravel` feature: `BrowserDetectServiceProvider`, the `BrowserDetectConfig` section (`BROWSER_DETECT_*`), the
  `Browser` request extractor, `request.browser()`, the `DetectBrowser` `web` middleware (one detection per request)
  and the `browser-detect:parse` command.
- `minijinja` feature: the template counterparts of the Blade directives, `browser()`, `browser(key)`, `is_mobile()`,
  `is_tablet()`, `is_desktop()`, `is_bot()`, the vendor and platform flags, `is_ie_version()` and `device_type()`.
