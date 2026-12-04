//! The framework-free core: vectors, the PHP package's own cases, cache, limits and serialization.

use std::sync::Arc;
use std::time::Duration;

use laravel_browser_detect::{Detection, Error, Parser, ParserConfig, parse};
use serde_json::Value;

const VECTORS: &str = include_str!("vectors.json");

fn parser() -> Parser {
    Parser::new().expect("the bundled data loads")
}

#[test]
fn every_vector_matches_in_full() {
    let vectors: Vec<Value> = serde_json::from_str(VECTORS).expect("vectors.json is valid");
    let parser = parser();

    assert!(vectors.len() >= 30, "keep a broad set of vectors");

    for vector in vectors {
        let agent = vector["userAgent"].as_str().expect("a user agent");
        let found = Value::Object(parser.parse(agent).to_map());

        assert_eq!(found, vector["expect"], "User-Agent: {agent}");
    }
}

// The cases of the PHP package's own test suite (BrowserDetectTest, MobileDetectTest, UAParserTest, ...).

#[test]
fn a_tablet_that_also_looks_like_a_phone_is_a_tablet() {
    let ipad = parser().parse(
        "Mozilla/5.0(iPad; U; CPU iPhone OS 3_2 like Mac OS X; en-us) AppleWebKit/531.21.10 (KHTML, like Gecko) Version/4.0.4 Mobile/7B314 Safari/531.21.",
    );

    assert!(ipad.is_tablet());
    assert!(!ipad.is_mobile());
    assert!(!ipad.is_desktop());
    assert_eq!(ipad.device_family(), "Apple");
    assert_eq!(ipad.device_model(), "iPad");
}

#[test]
fn exactly_one_device_class_is_true() {
    let parser = parser();

    for agent in [
        "",
        "NotGonaMatchMe",
        "Mozilla/5.0 (Linux; Android 11; Pixel 5) AppleWebKit/537.36 Chrome/120.0 Mobile Safari/537.36",
        "Mozilla/5.0 (iPad; CPU OS 17_2 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148 Safari/604.1",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36",
    ] {
        let found = parser.parse(agent);
        let classes = [found.is_mobile(), found.is_tablet(), found.is_desktop()];

        assert_eq!(classes.iter().filter(|class| **class).count(), 1, "{agent}");
    }
}

#[test]
fn an_unknown_agent_is_a_desktop_with_the_php_defaults() {
    let found = parser().parse("NotGonaMatchMe");

    assert!(found.is_desktop());
    assert_eq!(found.device_type(), "Desktop");
    assert_eq!(found.user_agent(), "NotGonaMatchMe");
    assert_eq!(found.browser_family(), "Unknown");
    assert_eq!(found.browser_name(), "");
    assert_eq!(found.browser_engine(), "Unknown");
    assert_eq!(found.platform_family(), "Unknown");
    assert_eq!(found.device_model(), "");
    assert_eq!(found.browser_version_major(), 0);
}

#[test]
fn prerender_is_a_bot_on_desktop_and_on_mobile() {
    let parser = parser();

    let desktop = parser.parse(
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/W.X.Y.Z Safari/537.36 Prerender (+https://github.com/prerender/prerender)",
    );

    assert!(desktop.is_bot() && desktop.is_desktop() && !desktop.is_mobile() && !desktop.is_tablet());

    let mobile = parser.parse(
        "Mozilla/5.0 (Linux; Android 11; Pixel 5) AppleWebKit/537.36 (KHTML, like Gecko)Chrome/W.X.Y.Z Mobile Safari/537.36 Prerender (+https://github.com/prerender/prerender)",
    );

    assert!(mobile.is_bot() && mobile.is_mobile() && !mobile.is_desktop() && !mobile.is_tablet());
}

#[test]
fn in_app_rules_follow_the_php_package() {
    let parser = parser();

    for agent in [
        "WebView",
        "Mozilla/5.0 (iPhone; CPU iPhone OS 10_0_1 like Mac OS X) AppleWebKit/602.1.32 (KHTML, like Gecko) Mobile/14A403 Twitter for iPhone",
        "Mozilla/5.0 (iPhone; CPU iPhone OS 10_1_1 like Mac OS X) AppleWebKit/602.2.14 (KHTML, like Gecko) Mobile/14B100 MicroMessenger/6.3.30 NetType/WIFI Language/en",
        "Mozilla/5.0 (iPhone; CPU iPhone OS 9_3_5 like Mac OS X) AppleWebKit/601.1.46 (KHTML, like Gecko) Version/9.0 Mobile/13G36",
        "Mozilla/5.0 (Linux; Android 5.1.1; Nexus 5 Build/LMY48B; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/43.0.2357.65 Mobile Safari/537.36",
    ] {
        assert!(parser.parse(agent).is_in_app(), "{agent}");
    }

    for agent in [
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1",
        "Mozilla/5.0 (Linux; Android 11; Pixel 5) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36",
    ] {
        assert!(!parser.parse(agent).is_in_app(), "{agent}");
    }
}

#[test]
fn versions_are_split_and_readable() {
    let found = parser()
        .parse("Mozilla/5.0 (Windows NT 6.1) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/41.0.2228.0 Safari/537.36");

    assert_eq!(found.browser_family(), "Chrome");
    assert_eq!(found.browser_version_major(), 41);
    assert_eq!(found.browser_version_minor(), 0);
    assert_eq!(found.browser_version_patch(), 2228);
    assert_eq!(found.browser_version(), "41.0.2228");
    assert_eq!(found.browser_name(), "Chrome 41.0.2228");

    let firefox = parser().parse("Mozilla/5.0 (Windows NT 6.1; WOW64; rv:40.0) Gecko/20100101 Firefox/40.1");

    assert_eq!(firefox.browser_version(), "40.1");
    assert_eq!(firefox.browser_name(), "Firefox 40.1");
    assert_eq!(firefox.platform_name(), "Windows 7");
}

#[test]
fn internet_explorer_versions_compare() {
    let ie = parser().parse("Mozilla/5.0 (compatible; MSIE 9.0; Windows NT 6.1; Trident/5.0)");

    assert!(ie.is_ie());
    assert!(ie.is_ie_version(9, "="));
    assert!(ie.is_ie_version(9, "=="));
    assert!(ie.is_ie_version(10, "<"));
    assert!(ie.is_ie_version(8, ">="));
    assert!(!ie.is_ie_version(9, "<"));
    assert!(!ie.is_ie_version(9, "unknown-operator"));

    let chrome = parser().parse("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36");

    assert!(!chrome.is_ie_version(120, "="), "only Internet Explorer answers");
}

#[test]
fn vendor_flags_follow_the_family_precedence() {
    let parser = parser();

    assert!(
        parser
            .parse("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36")
            .is_chrome()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Windows NT 10.0; rv:120.0) Gecko/20100101 Firefox/120.0")
            .is_firefox()
    );
    assert!(
        parser
            .parse("Opera/9.80 (Windows NT 6.0) Presto/2.12.388 Version/12.14")
            .is_opera()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17.1 Safari/605.1.15")
            .is_safari()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0")
            .is_edge()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/51.0.2704.79 Safari/537.36 Edge/14.14931")
            .is_edge()
    );
}

#[test]
fn platform_flags_cover_the_usual_systems() {
    let parser = parser();

    assert!(
        parser
            .parse("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36")
            .is_windows()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Linux; Android 11; Pixel 5) Chrome/120.0.0.0 Mobile Safari/537.36")
            .is_android()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1.15")
            .is_mac()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 Safari/604.1")
            .is_mac()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:109.0) Gecko/20100101 Firefox/118.0")
            .is_linux()
    );
    assert!(
        parser
            .parse("Mozilla/5.0 (X11; Fedora; Linux x86_64; rv:109.0) Gecko/20100101 Firefox/118.0")
            .is_linux()
    );
}

#[test]
fn bots_are_found_and_keep_a_device_class() {
    let parser = parser();

    let google = parser.parse("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)");

    assert!(google.is_bot());
    assert_eq!(google.device_type(), "Bot");

    let mobile = parser.parse("Mozilla/5.0 (Linux; Android 6.0.1; Nexus 5X Build/MMB29P) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/W.X.Y.Z Mobile Safari/537.36 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)");

    assert!(mobile.is_bot() && mobile.is_mobile());
    assert_eq!(
        mobile.device_type(),
        "Mobile",
        "mobile is checked before bot, as in PHP"
    );
    assert!(
        !parser
            .parse("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36")
            .is_bot()
    );
}

#[test]
fn engines_are_named_from_the_tokens_browsers_send() {
    let parser = parser();
    let engine = |agent: &str| parser.parse(agent).browser_engine().to_owned();

    assert_eq!(
        engine("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/120.0.0.0 Safari/537.36"),
        "Blink"
    );
    assert_eq!(
        engine("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/20.0.1132.57 Safari/536.11"),
        "WebKit"
    );
    assert_eq!(
        engine("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17.1 Safari/605.1.15"),
        "WebKit"
    );
    assert_eq!(
        engine("Mozilla/5.0 (Windows NT 10.0; rv:120.0) Gecko/20100101 Firefox/120.0"),
        "Gecko"
    );
    assert_eq!(
        engine("Mozilla/5.0 (Windows NT 6.1; WOW64; Trident/7.0; rv:11.0) like Gecko"),
        "Trident"
    );
    assert_eq!(
        engine("Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/51.0 Safari/537.36 Edge/14.14931"),
        "EdgeHTML"
    );
    assert_eq!(
        engine("Opera/9.80 (Windows NT 6.0) Presto/2.12.388 Version/12.14"),
        "Presto"
    );
    assert_eq!(
        engine(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 CriOS/120.0 Mobile/15E148 Safari/604.1"
        ),
        "WebKit"
    );
    assert_eq!(engine("NotGonaMatchMe"), "Unknown");
}

#[test]
fn televisions_and_consoles_are_not_handhelds() {
    let parser = parser();

    let tv = parser.parse("Mozilla/5.0 (SMART-TV; Linux; Tizen 5.0) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/2.2 Chrome/63.0.3239.84 TV Safari/537.36");

    assert!(tv.is_desktop() && !tv.is_mobile() && !tv.is_tablet());
}

// The cache and the limits.

#[test]
fn a_result_is_parsed_once_and_shared() {
    let parser = parser();
    let first = parser.parse("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0.0.0 Safari/537.36");
    let second = parser.parse("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0.0.0 Safari/537.36");

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(parser.cached(), 1);

    parser.clear_cache();
    assert_eq!(parser.cached(), 0);
}

#[test]
fn the_cache_can_be_turned_off() {
    let parser = Parser::with_config(ParserConfig::new().cache(false)).expect("builds");
    let first = parser.parse("Mozilla/5.0 Firefox/120.0");
    let second = parser.parse("Mozilla/5.0 Firefox/120.0");

    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(first, second);
    assert_eq!(parser.cached(), 0);
}

#[test]
fn an_expired_entry_is_parsed_again() {
    let parser = Parser::with_config(ParserConfig::new().cache_interval(Duration::ZERO)).expect("builds");
    let first = parser.parse("Mozilla/5.0 Firefox/120.0");
    let second = parser.parse("Mozilla/5.0 Firefox/120.0");

    assert!(!Arc::ptr_eq(&first, &second));
}

#[test]
fn the_cache_never_grows_past_its_limit() {
    let parser = Parser::with_config(ParserConfig::new().cache_max_entries(3)).expect("builds");

    for index in 0..20 {
        let _ = parser.parse(&format!("Mozilla/5.0 Firefox/{index}.0"));
        assert!(parser.cached() <= 3);
    }
}

#[test]
fn a_long_header_is_cut_at_the_configured_length() {
    let short = Parser::with_config(ParserConfig::new().max_header_length(16)).expect("builds");
    let found = short.parse("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0.0.0");

    assert_eq!(found.user_agent(), "Mozilla/5.0 (Win");

    assert_eq!(self::parser().parse(&"a".repeat(5000)).user_agent().len(), 2048);
}

#[test]
fn the_limit_never_splits_a_multibyte_character() {
    let parser = Parser::with_config(ParserConfig::new().max_header_length(5)).expect("builds");

    assert_eq!(parser.parse("aaaa\u{e9}").user_agent(), "aaaa");
}

#[test]
fn the_defaults_are_the_php_defaults() {
    let config = ParserConfig::new();

    assert!(config.get_cache());
    assert_eq!(config.get_cache_interval(), Duration::from_secs(10_080));
    assert_eq!(config.get_max_header_length(), 2048);
    assert_eq!(parser().config(), &config);
}

#[test]
fn the_standalone_function_uses_a_shared_parser() {
    let first = parse("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0.0.0 Safari/537.36").expect("parses");
    let second = parse("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0.0.0 Safari/537.36").expect("parses");

    assert!(first.is_chrome());
    assert!(Arc::ptr_eq(&first, &second));
}

// Serialization and the key accessor.

#[test]
fn the_result_serializes_with_the_php_keys() {
    let found = parser().parse("Mozilla/5.0 (Windows NT 6.1; WOW64; rv:40.0) Gecko/20100101 Firefox/40.1");
    let value = serde_json::to_value(&*found).expect("serializes");

    for key in [
        "userAgent",
        "isMobile",
        "isTablet",
        "isDesktop",
        "isBot",
        "isChrome",
        "isFirefox",
        "isOpera",
        "isSafari",
        "isEdge",
        "isInApp",
        "isIE",
        "browserName",
        "browserFamily",
        "browserVersion",
        "browserVersionMajor",
        "browserVersionMinor",
        "browserVersionPatch",
        "browserEngine",
        "platformName",
        "platformFamily",
        "platformVersion",
        "platformVersionMajor",
        "platformVersionMinor",
        "platformVersionPatch",
        "isWindows",
        "isLinux",
        "isMac",
        "isAndroid",
        "deviceFamily",
        "deviceModel",
    ] {
        assert!(value.get(key).is_some(), "missing {key}");
    }

    let back: Detection = serde_json::from_value(value).expect("deserializes");

    assert_eq!(back, *found);
}

#[test]
fn a_value_is_read_by_key() {
    let found = parser().parse("Mozilla/5.0 (Windows NT 6.1; WOW64; rv:40.0) Gecko/20100101 Firefox/40.1");

    assert_eq!(found.get("isFirefox").expect("known key"), true);
    assert_eq!(found.get("browser_name").expect("snake case"), "Firefox 40.1");
    assert_eq!(found.get("browserVersionMajor").expect("number"), 40);
    assert_eq!(
        found.get("BadMethod"),
        Err(Error::UnknownKey("BadMethod".to_owned())),
        "like PHP's BadMethodCallException"
    );
}
