//! The detection pipeline: the shared, compiled data and the stages that turn a User-Agent into a [`Detection`].
//!
//! The PHP package pipes a payload through five stages (UAParser, MobileDetect, CrawlerDetect, DeviceDetector,
//! BrowserDetect). The Rust version keeps the same order and the same final rules, with these sources:
//!
//! 1. browser, platform and device names and versions from the `uap-core` regex database (`uaparser` crate),
//! 2. the mobile / tablet decision and the rendering engine from the rules in this module,
//! 3. bots from the `isbot` crate's pattern list,
//! 4. the final fix-ups of the PHP `BrowserDetect` stage: one device class, Prerender, vendor flags, in-app.

use std::sync::OnceLock;

use isbot::Bots;
use regex::Regex;
use uaparser::{Parser as _, UserAgentParser};

use crate::detection::Detection;
use crate::error::{Error, Result};
use crate::version::{human_version, leading_int};

/// The compiled detection data, built once per process and shared by every parser.
pub(crate) struct Engine {
    uap: UserAgentParser,
    bots: Bots,
    tablet: Regex,
    mobile: Regex,
    tv: Regex,
    chrome_version: Regex,
    edge_legacy: Regex,
    opera_blink: Regex,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Engine")
    }
}

static ENGINE: OnceLock<std::result::Result<Engine, String>> = OnceLock::new();

/// The shared engine, built on first use.
pub(crate) fn shared() -> Result<&'static Engine> {
    ENGINE
        .get_or_init(|| Engine::build().map_err(|error| error.to_string()))
        .as_ref()
        .map_err(|message| Error::Data(message.clone()))
}

fn regex(pattern: &str) -> Result<Regex> {
    Regex::new(pattern).map_err(|error| Error::Data(format!("rule `{pattern}`: {error}")))
}

/// Tablets: iPad, Android tablets (no `Mobile` token, handled in code), Kindle and Fire, and the common model series.
const TABLET: &str = r"(?i)ipad|tablet|kindle|silk/|playbook|\bkf[a-z]{2,6}\b build|nexus (?:7|9|10)\b|xoom|\bsm-[tx]\d|\bgt-p\d|\bgt-n(?:5|8)\d{3}|\bsch-i(?:800|905)|lenovo[ _]?tab|\btb-\d{3}|mediapad|ideatab|mi pad|\bnook\b|touchpad|windows nt [\d.]+; arm; touch|\bsilk-accelerated";

/// Phones and other handhelds.
const MOBILE: &str = r"(?i)mobile|iphone|ipod|android|blackberry|bb10|windows phone|windows ce|iemobile|opera mini|opera mobi|symbian|symbos|series ?60|\bs60\b|webos|hpwos|\bpalm|nokia|fennec|\bbada\b|tizen|meego|maemo|ucweb|netfront|up\.browser|up\.link|docomo|kddi|softbank|j2me|midp|cldc|blazer|minimo|nintendo (?:3ds|dsi)|crmo|crios";

/// Televisions and consoles are not handhelds: they count as desktop, as in the PHP package.
const TV: &str = r"(?i)smart-?tv|hbbtv|googletv|google tv|appletv|android tv|bravia|crkey|\baft[a-z0-9]+ build|netcast|viera|\broku\b|playstation|xbox|nintendo (?:switch|wii)|web0s|webos.*\btv\b|tizen.*\btv\b";

impl Engine {
    fn build() -> Result<Self> {
        let uap = UserAgentParser::builder()
            .build_from_bytes(include_bytes!("../data/regexes.yaml"))
            .map_err(|error| Error::Data(format!("regexes.yaml: {error}")))?;

        Ok(Self {
            uap,
            bots: Bots::default(),
            tablet: regex(TABLET)?,
            mobile: regex(MOBILE)?,
            tv: regex(TV)?,
            chrome_version: regex(r"(?i)\bchrome/(\d+)")?,
            edge_legacy: regex(r"(?i)\bedge/\d")?,
            opera_blink: regex(r"(?i)\bopr/\d|opera gx|\bopios/")?,
        })
    }

    /// Run every stage on one (already truncated) User-Agent.
    pub(crate) fn analyze(&self, agent: &str) -> Detection {
        let mut detection = Detection {
            user_agent: agent.to_owned(),
            ..Detection::default()
        };

        let mut is_mobile = false;
        let mut is_tablet = false;

        self.ua_parser_stage(agent, &mut detection);
        self.form_stage(agent, &detection.device_family, &mut is_mobile, &mut is_tablet);

        detection.is_bot = self.bots.is_bot(agent);

        if let Some(engine) = self.engine_of(agent) {
            detection.browser_engine = engine.to_owned();
        }

        finish(agent, &mut detection, is_mobile, is_tablet);

        detection
    }

    /// Browser, platform and device from the `uap-core` database.
    fn ua_parser_stage(&self, agent: &str, detection: &mut Detection) {
        let client = self.uap.parse(agent);

        if client.user_agent.family != "Other" {
            detection.browser_family = client.user_agent.family.to_string();
            detection.browser_version_major = leading_int(client.user_agent.major.as_deref());
            detection.browser_version_minor = leading_int(client.user_agent.minor.as_deref());
            detection.browser_version_patch = leading_int(client.user_agent.patch.as_deref());
        }

        if client.os.family != "Other" {
            detection.platform_family = client.os.family.to_string();
            detection.platform_version_major = leading_int(client.os.major.as_deref());
            detection.platform_version_minor = leading_int(client.os.minor.as_deref());
            detection.platform_version_patch = leading_int(client.os.patch.as_deref());
        }

        // "Generic Smartphone" and "Spider" name a class of devices, not a device.
        if client.device.family != "Other"
            && !client.device.family.starts_with("Generic")
            && client.device.family != "Spider"
        {
            // The brand reads like the PHP package's device family ("Apple"); the family is the fallback.
            let brand = client
                .device
                .brand
                .as_deref()
                .filter(|brand| !brand.is_empty() && !brand.starts_with("Generic"));

            detection.device_family = brand.map_or_else(|| client.device.family.to_string(), str::to_owned);
            detection.device_model = client
                .device
                .model
                .as_deref()
                .filter(|model| !model.is_empty())
                .unwrap_or(&client.device.family)
                .to_owned();
        }
    }

    /// Mobile or tablet, from the User-Agent and the device name.
    fn form_stage(&self, agent: &str, device: &str, is_mobile: &mut bool, is_tablet: &mut bool) {
        if self.tv.is_match(agent) {
            return;
        }

        let device = device.to_ascii_lowercase();
        let android = contains_ci(agent, "android");
        let mobile_token = contains_ci(agent, "mobile");

        // Tablets first, because most tablets also look like phones.
        if self.tablet.is_match(agent)
            || device.contains("ipad")
            || device.contains("tablet")
            || (android && !mobile_token)
        {
            *is_tablet = true;
        } else if self.mobile.is_match(agent) {
            *is_mobile = true;
        }
    }

    /// The rendering engine, from the tokens the browsers announce.
    fn engine_of(&self, agent: &str) -> Option<&'static str> {
        let lower = agent.to_ascii_lowercase();
        let has = |needle: &str| lower.contains(needle);

        // Every browser on iOS has to use WebKit.
        if has("iphone") || has("ipad") || has("ipod") {
            return Some("WebKit");
        }

        if self.edge_legacy.is_match(agent) {
            return Some("EdgeHTML");
        }

        if has("trident/") || has("msie ") || has("iemobile") {
            return Some("Trident");
        }

        if has("presto/") || (has("opera/") && !has("opr/") && !has("chrome")) {
            return Some("Presto");
        }

        if has("goanna/") {
            return Some("Goanna");
        }

        let chromium_like = has("chrome/") || has("chromium/") || self.opera_blink.is_match(agent);

        if chromium_like {
            let old = self
                .chrome_version
                .captures(agent)
                .and_then(|captures| captures.get(1))
                .and_then(|major| major.as_str().parse::<u32>().ok())
                .is_some_and(|major| major < 28);

            return Some(if old { "WebKit" } else { "Blink" });
        }

        if has("applewebkit") {
            return Some("WebKit");
        }

        if has("khtml") {
            return Some("KHTML");
        }

        if has("gecko/") || has("firefox/") {
            return Some("Gecko");
        }

        if has("netfront") {
            return Some("NetFront");
        }

        if has("lynx/") || has("links (") || has("elinks/") || has("w3m/") {
            return Some("Text-based");
        }

        None
    }
}

/// The final stage of the PHP package (`BrowserDetect`): one device class, Prerender, vendor flags, display names.
fn finish(agent: &str, detection: &mut Detection, is_mobile: bool, is_tablet: bool) {
    // Exactly one of mobile, tablet and desktop. A tablet that also looks like a phone is a tablet.
    detection.is_tablet = is_tablet;
    detection.is_mobile = is_mobile && !is_tablet;
    detection.is_desktop = !is_mobile && !is_tablet;

    // Prerender is a headless desktop Chrome, or a mobile one when it announces Android.
    if contains_ci(agent, "prerender") {
        detection.is_bot = true;
        detection.is_mobile = contains_ci(agent, "android");
        detection.is_tablet = false;
        detection.is_desktop = !detection.is_mobile;
    }

    let family = detection.browser_family.to_ascii_lowercase();
    let known = detection.browser_family != "Unknown";

    if known {
        // The same precedence as the PHP chain: the first vendor that matches wins.
        if family.contains("chrom") {
            detection.is_chrome = true;
        } else if family.contains("firefox") {
            detection.is_firefox = true;
        } else if family.contains("opera") {
            detection.is_opera = true;
        } else if family.contains("safari") {
            detection.is_safari = true;
        } else if is_internet_explorer(&family) {
            detection.is_ie = true;
        } else if family.contains("edge") {
            detection.is_edge = true;
        }

        detection.browser_version = human_version(
            detection.browser_version_major,
            detection.browser_version_minor,
            detection.browser_version_patch,
        );
        detection.browser_name = format!("{} {}", detection.browser_family, detection.browser_version)
            .trim()
            .to_owned();
    } else {
        detection.browser_name = String::new();
    }

    let platform = detection.platform_family.to_ascii_lowercase();

    if detection.platform_family != "Unknown" {
        detection.platform_version = human_version(
            detection.platform_version_major,
            detection.platform_version_minor,
            detection.platform_version_patch,
        );
        detection.platform_name = format!("{} {}", detection.platform_family, detection.platform_version)
            .trim()
            .to_owned();

        if platform.contains("windows") {
            detection.is_windows = true;
        } else if platform.contains("android") {
            detection.is_android = true;
        } else if platform.contains("mac") || platform.contains("ios") {
            detection.is_mac = true;
        } else if is_linux(&platform) {
            detection.is_linux = true;
        }
    } else {
        detection.platform_name = String::new();
    }

    detection.is_in_app = is_in_app(agent);
}

/// IE, IE Mobile, Internet Explorer, anything Trident: whole words, so `Safari` or `Mobile Safari` never match.
fn is_internet_explorer(family: &str) -> bool {
    family == "ie" || family.starts_with("ie ") || family.contains("explorer") || family.contains("trident")
}

/// Linux and the distributions the `uap-core` database names on their own.
fn is_linux(platform: &str) -> bool {
    const DISTRIBUTIONS: [&str; 14] = [
        "linux",
        "ubuntu",
        "debian",
        "fedora",
        "red hat",
        "centos",
        "mint",
        "arch",
        "gentoo",
        "suse",
        "slackware",
        "chrome os",
        "mandriva",
        "kubuntu",
    ];

    DISTRIBUTIONS.iter().any(|name| platform.contains(name))
}

/// Whether the page is rendered inside an application.
///
/// The rules of `hisorange/browser-detect` (itself based on `detect-inapp`): a WebView, Twitter, WeChat, an iOS
/// device without `Safari/` after it, an Android build with `wv`.
fn is_in_app(agent: &str) -> bool {
    let lower = agent.to_ascii_lowercase();

    if ["webview", "twitter", "micromessenger"]
        .iter()
        .any(|token| lower.contains(token))
    {
        return true;
    }

    // `(iPhone|iPod|iPad)(?!.*Safari/)`: some occurrence of an iOS device token with no `safari/` after it. The last
    // occurrence has the shortest tail, so it is the only one worth checking.
    let last_ios = ["iphone", "ipod", "ipad"]
        .iter()
        .filter_map(|token| lower.rfind(token).map(|at| at + token.len()))
        .max();

    if let Some(end) = last_ios
        && !lower[end..].contains("safari/")
    {
        return true;
    }

    // `Android.*wv`
    lower
        .find("android")
        .is_some_and(|at| lower[at + "android".len()..].contains("wv"))
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_ascii_lowercase().contains(needle)
}
