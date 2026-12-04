use std::time::Duration;

use ::laravel::config::Section;
use ::laravel::time::ExactDuration;

use crate::parser::ParserConfig;

/// The `browser_detect` configuration section, read from the environment (`config/browser-detect.php`).
///
/// Override single fields in `src/app.rs` with `config.section_mut::<BrowserDetectConfig>().cache = false`.
///
/// | PHP key | Environment variable |
/// | --- | --- |
/// | `cache.interval` | `BROWSER_DETECT_CACHE_INTERVAL` |
/// | `security.max-header-length` | `BROWSER_DETECT_MAX_HEADER_LENGTH` |
#[derive(Debug, Clone, Section)]
pub struct BrowserDetectConfig {
    /// Keep parsed results in memory. Turn it off to parse every request again.
    #[env("BROWSER_DETECT_CACHE", default = true)]
    pub cache: bool,
    /// How long a result stays cached.
    #[env("BROWSER_DETECT_CACHE_INTERVAL", seconds, default = 10080)]
    pub cache_interval: ExactDuration,
    /// How many results the cache holds before it makes room.
    #[env("BROWSER_DETECT_CACHE_MAX_ENTRIES", default = 10000)]
    pub cache_max_entries: u64,
    /// Byte length where the User-Agent is cut off. A longer header is an attack, not a browser.
    #[env("BROWSER_DETECT_MAX_HEADER_LENGTH", default = 2048)]
    pub max_header_length: u64,
}

impl BrowserDetectConfig {
    /// The parser configuration for these settings.
    #[must_use]
    pub fn parser_config(&self) -> ParserConfig {
        let interval: Duration = *self.cache_interval;

        ParserConfig::new()
            .cache(self.cache)
            .cache_interval(interval)
            .cache_max_entries(usize::try_from(self.cache_max_entries).unwrap_or(usize::MAX))
            .max_header_length(usize::try_from(self.max_header_length).unwrap_or(usize::MAX))
    }
}
