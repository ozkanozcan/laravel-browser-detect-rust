//! The result of a detection.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{Error, Result};
use crate::version;

/// What the parser found out about one User-Agent: browser, platform, engine and device.
///
/// It is the counterpart of the PHP package's `Result` object, with the same names in `snake_case`
/// (`isMobile()` is [`is_mobile`](Self::is_mobile)). The serialized form uses the PHP keys (`isMobile`,
/// `browserVersionMajor`, ...) so a result can be stored or sent to JavaScript unchanged.
///
/// Values the parser could not find keep the PHP defaults: `"Unknown"` for families and the engine, `0` for version
/// pieces, an empty string for versions and the device model. The two display names (`browser_name`,
/// `platform_name`) are empty when the family is unknown, exactly as in the PHP package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Detection {
    pub(crate) user_agent: String,
    pub(crate) is_mobile: bool,
    pub(crate) is_tablet: bool,
    pub(crate) is_desktop: bool,
    pub(crate) is_bot: bool,
    pub(crate) is_chrome: bool,
    pub(crate) is_firefox: bool,
    pub(crate) is_opera: bool,
    pub(crate) is_safari: bool,
    pub(crate) is_edge: bool,
    pub(crate) is_in_app: bool,
    #[serde(rename = "isIE")]
    pub(crate) is_ie: bool,
    pub(crate) browser_name: String,
    pub(crate) browser_family: String,
    pub(crate) browser_version: String,
    pub(crate) browser_version_major: u32,
    pub(crate) browser_version_minor: u32,
    pub(crate) browser_version_patch: u32,
    pub(crate) browser_engine: String,
    pub(crate) platform_name: String,
    pub(crate) platform_family: String,
    pub(crate) platform_version: String,
    pub(crate) platform_version_major: u32,
    pub(crate) platform_version_minor: u32,
    pub(crate) platform_version_patch: u32,
    pub(crate) is_windows: bool,
    pub(crate) is_linux: bool,
    pub(crate) is_mac: bool,
    pub(crate) is_android: bool,
    pub(crate) device_family: String,
    pub(crate) device_model: String,
}

impl Default for Detection {
    fn default() -> Self {
        let unknown = || "Unknown".to_owned();

        Self {
            user_agent: unknown(),
            is_mobile: false,
            is_tablet: false,
            is_desktop: false,
            is_bot: false,
            is_chrome: false,
            is_firefox: false,
            is_opera: false,
            is_safari: false,
            is_edge: false,
            is_in_app: false,
            is_ie: false,
            browser_name: unknown(),
            browser_family: unknown(),
            browser_version: String::new(),
            browser_version_major: 0,
            browser_version_minor: 0,
            browser_version_patch: 0,
            browser_engine: unknown(),
            platform_name: unknown(),
            platform_family: unknown(),
            platform_version: String::new(),
            platform_version_major: 0,
            platform_version_minor: 0,
            platform_version_patch: 0,
            is_windows: false,
            is_linux: false,
            is_mac: false,
            is_android: false,
            device_family: unknown(),
            device_model: String::new(),
        }
    }
}

macro_rules! getters {
    ($($(#[$doc:meta])* $name:ident: bool;)*) => {
        $($(#[$doc])* #[must_use] pub const fn $name(&self) -> bool { self.$name })*
    };
    ($($(#[$doc:meta])* $name:ident: u32;)*) => {
        $($(#[$doc])* #[must_use] pub const fn $name(&self) -> u32 { self.$name })*
    };
    ($($(#[$doc:meta])* $name:ident: str;)*) => {
        $($(#[$doc])* #[must_use] pub fn $name(&self) -> &str { &self.$name })*
    };
}

impl Detection {
    getters! {
        /// Is this a mobile device (phone). Exactly one of mobile, tablet and desktop is true.
        is_mobile: bool;
        /// Is this a tablet.
        is_tablet: bool;
        /// Is this a desktop computer. Anything that is neither mobile nor a tablet counts as desktop.
        is_desktop: bool;
        /// Is this a crawler or bot. A bot also has one of the device flags.
        is_bot: bool;
        /// Is this a Chrome or Chromium based browser by family name (`Chrome`, `Chrome Mobile`, `Chromium`).
        is_chrome: bool;
        /// Is this a Firefox browser.
        is_firefox: bool;
        /// Is this an Opera browser.
        is_opera: bool;
        /// Is this a Safari browser.
        is_safari: bool;
        /// Is this a Microsoft Edge browser.
        is_edge: bool;
        /// Is the page rendered inside an application, such as an Android WebView or an iOS app.
        is_in_app: bool;
        /// Is this some kind of Internet Explorer (or Trident).
        is_ie: bool;
        /// Is this a Windows operating system.
        is_windows: bool;
        /// Is this a Linux based operating system.
        is_linux: bool;
        /// Is this an iOS or Mac operating system.
        is_mac: bool;
        /// Is this an Android operating system.
        is_android: bool;
    }

    getters! {
        /// The major version of the browser.
        browser_version_major: u32;
        /// The minor version of the browser.
        browser_version_minor: u32;
        /// The patch version of the browser.
        browser_version_patch: u32;
        /// The major version of the operating system.
        platform_version_major: u32;
        /// The minor version of the operating system.
        platform_version_minor: u32;
        /// The patch version of the operating system.
        platform_version_patch: u32;
    }

    getters! {
        /// The User-Agent that was parsed, after the length limit was applied.
        user_agent: str;
        /// The human friendly browser name with its version, such as `Firefox 40.1`.
        browser_name: str;
        /// The browser vendor, such as `Chrome`, `Firefox`, `Opera`.
        browser_family: str;
        /// The human friendly browser version without trailing zero pieces, such as `63` or `40.1`.
        browser_version: str;
        /// The rendering engine: `Blink`, `WebKit`, `Gecko`, `Trident`, `EdgeHTML`, `Presto`, ...
        browser_engine: str;
        /// The human friendly operating system name with its version, such as `Windows 10`.
        platform_name: str;
        /// The operating system family, such as `Windows`, `Mac OS X`, `Android`.
        platform_family: str;
        /// The human friendly operating system version.
        platform_version: str;
        /// The device brand, such as `Apple` or `Samsung`.
        device_family: str;
        /// The device model, such as `iPad` or `SM-G960F`.
        device_model: str;
    }

    /// `Mobile`, `Tablet`, `Bot`, `Desktop`, or `Unknown`, checked in this order (a mobile crawler is `Mobile`).
    #[must_use]
    pub const fn device_type(&self) -> &'static str {
        if self.is_mobile {
            "Mobile"
        } else if self.is_tablet {
            "Tablet"
        } else if self.is_bot {
            "Bot"
        } else if self.is_desktop {
            "Desktop"
        } else {
            "Unknown"
        }
    }

    /// Compare the Internet Explorer version: `true` when this is IE and its version satisfies `operator`
    /// (`=`, `==`, `<`, `<=`, `>`, `>=`, `!=`, `<>`, or `eq`, `lt`, `le`, `gt`, `ge`, `ne`). An unknown operator is
    /// `false`.
    ///
    /// ```
    /// let ie = laravel_browser_detect::parse("Mozilla/5.0 (Windows NT 6.1; WOW64; Trident/7.0; rv:11.0) like Gecko")?;
    ///
    /// assert!(ie.is_ie_version(11, "="));
    /// assert!(ie.is_ie_version(9, ">"));
    /// assert!(!ie.is_ie_version(11, "<"));
    /// # Ok::<(), laravel_browser_detect::Error>(())
    /// ```
    #[must_use]
    pub fn is_ie_version(&self, version: u32, operator: &str) -> bool {
        self.is_ie && version::satisfies(version::compare(&self.browser_version, &version.to_string()), operator)
    }

    /// The result as a JSON object with the PHP keys (`toArray()`).
    #[must_use]
    pub fn to_map(&self) -> Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        }
    }

    /// Read one value by its PHP key (`isBot`, `browserName`) or its `snake_case` form (`is_bot`, `browser_name`).
    /// This is what the Blade directive `@browser('isBot')` calls.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownKey`] when the result has no such key.
    pub fn get(&self, key: &str) -> Result<Value> {
        self.to_map()
            .remove(&camel_case(key))
            .ok_or_else(|| Error::UnknownKey(key.to_owned()))
    }
}

/// `is_in_app` to `isInApp`, `is_ie` to `isIE`; PHP keys pass through.
fn camel_case(key: &str) -> String {
    if !key.contains('_') {
        return key.to_owned();
    }

    let mut out = String::with_capacity(key.len());
    let mut upper = false;

    for c in key.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }

    if out == "isIe" { "isIE".to_owned() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_result_has_the_php_defaults() {
        let value = serde_json::to_value(Detection::default()).expect("serializes");

        assert_eq!(value["userAgent"], "Unknown");
        assert_eq!(value["browserFamily"], "Unknown");
        assert_eq!(value["browserVersion"], "");
        assert_eq!(value["browserEngine"], "Unknown");
        assert_eq!(value["deviceModel"], "");
        assert_eq!(value["isIE"], false);
        assert_eq!(value.as_object().expect("an object").len(), 31);
    }

    #[test]
    fn keys_are_read_in_both_spellings() {
        let detection = Detection {
            is_ie: true,
            is_in_app: true,
            ..Detection::default()
        };

        assert_eq!(detection.get("isIE").expect("php key"), true);
        assert_eq!(detection.get("is_ie").expect("snake key"), true);
        assert_eq!(detection.get("is_in_app").expect("snake key"), true);
        assert_eq!(detection.get("browser_version_major").expect("snake key"), 0);
        assert_eq!(detection.get("nope"), Err(Error::UnknownKey("nope".to_owned())));
    }

    #[test]
    fn the_device_type_follows_the_php_order() {
        let mut detection = Detection::default();
        assert_eq!(detection.device_type(), "Unknown");

        detection.is_desktop = true;
        assert_eq!(detection.device_type(), "Desktop");

        detection.is_bot = true;
        assert_eq!(detection.device_type(), "Bot");

        detection.is_mobile = true;
        assert_eq!(detection.device_type(), "Mobile");
    }

    #[test]
    fn a_stored_result_round_trips() {
        let detection = Detection {
            browser_family: "Chrome".to_owned(),
            is_chrome: true,
            ..Detection::default()
        };

        let json = serde_json::to_string(&detection).expect("serializes");
        let back: Detection = serde_json::from_str(&json).expect("deserializes");

        assert_eq!(back, detection);
    }
}
