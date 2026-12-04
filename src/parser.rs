//! The parser: configuration, the result cache and the entry points.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use crate::detection::Detection;
use crate::engine::{self, Engine};
use crate::error::Result;

/// How the parser behaves. The defaults are the defaults of the PHP package's `config/browser-detect.php`.
///
/// ```
/// use std::time::Duration;
/// use laravel_browser_detect::ParserConfig;
///
/// let config = ParserConfig::new().cache_interval(Duration::from_secs(86_400)).max_header_length(1024);
///
/// assert_eq!(config.get_max_header_length(), 1024);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserConfig {
    cache: bool,
    cache_interval: Duration,
    cache_max_entries: usize,
    max_header_length: usize,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            cache: true,
            cache_interval: Duration::from_secs(10_080),
            cache_max_entries: 10_000,
            max_header_length: 2048,
        }
    }
}

impl ParserConfig {
    /// The default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Turn the result cache on or off. On by default.
    #[must_use]
    pub const fn cache(mut self, enabled: bool) -> Self {
        self.cache = enabled;
        self
    }

    /// How long a cached result is kept (`cache.interval`, 10080 seconds by default).
    #[must_use]
    pub const fn cache_interval(mut self, interval: Duration) -> Self {
        self.cache_interval = interval;
        self
    }

    /// How many results the cache holds before it makes room (10000 by default). The PHP cache is unbounded; a
    /// long running Rust process must not let a flood of random User-Agents grow it forever.
    #[must_use]
    pub const fn cache_max_entries(mut self, entries: usize) -> Self {
        self.cache_max_entries = entries;
        self
    }

    /// Byte length where the User-Agent is cut off (`security.max-header-length`, 2048 by default). Longer headers
    /// are an attack, not a browser.
    #[must_use]
    pub const fn max_header_length(mut self, bytes: usize) -> Self {
        self.max_header_length = bytes;
        self
    }

    /// Whether the cache is on.
    #[must_use]
    pub const fn get_cache(&self) -> bool {
        self.cache
    }

    /// How long a cached result is kept.
    #[must_use]
    pub const fn get_cache_interval(&self) -> Duration {
        self.cache_interval
    }

    /// The cache capacity.
    #[must_use]
    pub const fn get_cache_max_entries(&self) -> usize {
        self.cache_max_entries
    }

    /// The User-Agent length limit in bytes.
    #[must_use]
    pub const fn get_max_header_length(&self) -> usize {
        self.max_header_length
    }
}

type Entries = HashMap<String, (Instant, Arc<Detection>)>;

/// Detects browser, platform, engine and device from a User-Agent. Cheap to share: wrap it in an [`Arc`] or resolve
/// it from the container.
///
/// A User-Agent is parsed once; the result is kept in memory for the configured interval (the PHP package's runtime
/// cache and `cache.interval`). Parsing never fails.
///
/// ```
/// use laravel_browser_detect::Parser;
///
/// let parser = Parser::new()?;
/// let result = parser.parse("Mozilla/5.0 (Windows NT 6.1; WOW64; rv:40.0) Gecko/20100101 Firefox/40.1");
///
/// assert!(result.is_firefox() && result.is_desktop() && result.is_windows());
/// assert_eq!(result.browser_name(), "Firefox 40.1");
/// assert_eq!(result.browser_engine(), "Gecko");
/// # Ok::<(), laravel_browser_detect::Error>(())
/// ```
#[derive(Debug)]
pub struct Parser {
    engine: &'static Engine,
    config: ParserConfig,
    entries: Mutex<Entries>,
}

impl Parser {
    /// A parser with the default configuration.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Data`] when the bundled detection data cannot be loaded.
    pub fn new() -> Result<Self> {
        Self::with_config(ParserConfig::default())
    }

    /// A parser with your configuration.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Data`] when the bundled detection data cannot be loaded.
    pub fn with_config(config: ParserConfig) -> Result<Self> {
        Ok(Self {
            engine: engine::shared()?,
            config,
            entries: Mutex::new(HashMap::new()),
        })
    }

    /// The applied configuration (`config()`).
    #[must_use]
    pub const fn config(&self) -> &ParserConfig {
        &self.config
    }

    /// Parse a User-Agent (`parse()`). The agent is cut at [`ParserConfig::max_header_length`] bytes first.
    #[must_use]
    pub fn parse(&self, agent: &str) -> Arc<Detection> {
        let agent = truncate(agent, self.config.max_header_length);

        if !self.config.cache || self.config.cache_max_entries == 0 {
            return Arc::new(self.engine.analyze(agent));
        }

        let now = Instant::now();

        if let Some((expires, found)) = self.lock().get(agent)
            && *expires > now
        {
            return Arc::clone(found);
        }

        // Parse outside the lock: a slow first parse must not block the other requests.
        let result = Arc::new(self.engine.analyze(agent));
        let mut entries = self.lock();

        if entries.len() >= self.config.cache_max_entries {
            entries.retain(|_, (expires, _)| *expires > now);

            if entries.len() >= self.config.cache_max_entries {
                entries.clear();
            }
        }

        entries.insert(
            agent.to_owned(),
            (now + self.config.cache_interval, Arc::clone(&result)),
        );

        result
    }

    /// Forget every cached result.
    pub fn clear_cache(&self) {
        self.lock().clear();
    }

    /// How many results are cached right now, expired ones included.
    #[must_use]
    pub fn cached(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Cut a string at `max` bytes without splitting a character.
fn truncate(agent: &str, max: usize) -> &str {
    if agent.len() <= max {
        return agent;
    }

    let mut end = max;

    while !agent.is_char_boundary(end) {
        end -= 1;
    }

    &agent[..end]
}

static DEFAULT: OnceLock<std::result::Result<Parser, crate::Error>> = OnceLock::new();

/// Parse a User-Agent with a shared parser that has the default configuration. This is the standalone mode of the PHP
/// package (`Parser::isMobile()` as a static call), without a framework and without setting anything up.
///
/// # Errors
///
/// [`crate::Error::Data`] when the bundled detection data cannot be loaded.
pub fn parse(agent: &str) -> Result<Arc<Detection>> {
    DEFAULT
        .get_or_init(Parser::new)
        .as_ref()
        .map(|parser| parser.parse(agent))
        .map_err(Clone::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation_never_splits_a_character() {
        assert_eq!(truncate("abc", 8), "abc");
        assert_eq!(truncate("abcdef", 3), "abc");
        assert_eq!(truncate("aéb", 2), "a");
    }
}
