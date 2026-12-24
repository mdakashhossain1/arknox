//! Where a request came from, and the little of it a row keeps: the network part of the
//! address, the country and the kind of browser. The address and the browser's own text stay
//! out.

use std::{
    future::{ready, Future},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use axum::{
    extract::FromRequestParts,
    http::{header::USER_AGENT, request::Parts},
};
use loco_rs::{
    app::AppContext,
    prelude::{cookie::CookieJar, Error},
    Result,
};
use serde::Serialize;
use ts_rs::TS;

use super::sign_ins::{cookie_name, is_token};
use crate::{initializers::rate_limit::recorded_address, settings::Settings};

#[derive(Debug, Clone, Default)]
pub struct Place {
    pub network: Option<String>,
    /// ISO 3166 alpha-2, from the trusted proxy's header.
    pub country: Option<String>,
    pub device: Option<Device>,
}

/// A browser and its system, each one word of a fixed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
pub struct Device {
    pub browser: &'static str,
    pub system: &'static str,
}

const OTHER: &str = "other";
/// What a browser's text holds, the word kept for it and its name. The first match counts:
/// most browsers also name Chrome and Safari.
const BROWSERS: [(&str, &str, &str); 11] = [
    ("Edg", "edge", "Edge"),
    ("OPR/", "opera", "Opera"),
    ("OPT/", "opera", "Opera"),
    ("SamsungBrowser", "samsung", "Samsung Internet"),
    ("Firefox", "firefox", "Firefox"),
    ("FxiOS", "firefox", "Firefox"),
    ("CriOS", "chrome", "Chrome"),
    ("Chrome", "chrome", "Chrome"),
    ("Chromium", "chrome", "Chrome"),
    ("Android", OTHER, ""),
    ("Safari", "safari", "Safari"),
];
const SYSTEMS: [(&str, &str, &str); 8] = [
    ("iPhone", "ios", "iOS"),
    ("iPad", "ios", "iOS"),
    ("Android", "android", "Android"),
    ("Windows", "windows", "Windows"),
    ("CrOS", "chromeos", "ChromeOS"),
    ("Macintosh", "macos", "macOS"),
    ("Mac OS X", "macos", "macOS"),
    ("Linux", "linux", "Linux"),
];

impl Device {
    fn read(text: &str) -> Self {
        let word = |list: &[(&str, &'static str, &str)]| {
            list.iter()
                .find(|(part, ..)| text.contains(part))
                .map_or(OTHER, |(_, word, _)| word)
        };
        Self {
            browser: word(&BROWSERS),
            system: word(&SYSTEMS),
        }
    }

    /// Reads what [`Self::stored`] wrote.
    #[must_use]
    pub fn parse(stored: &str) -> Option<Self> {
        let (browser, system) = stored.split_once('/')?;
        let known = |list: &[(&str, &'static str, &str)], wanted: &str| {
            list.iter()
                .map(|(_, word, _)| *word)
                .chain([OTHER])
                .find(|word| *word == wanted)
        };
        Some(Self {
            browser: known(&BROWSERS, browser)?,
            system: known(&SYSTEMS, system)?,
        })
    }

    #[must_use]
    pub fn stored(self) -> String {
        format!("{}/{}", self.browser, self.system)
    }

    /// `Chrome, Windows`: product names, the same in every language. Empty when neither is
    /// known.
    #[must_use]
    pub fn label(self) -> String {
        let name = |list: &[(&str, &str, &'static str)], wanted: &str| {
            list.iter()
                .find(|(_, word, name)| *word == wanted && !name.is_empty())
                .map(|(.., name)| *name)
        };
        [name(&BROWSERS, self.browser), name(&SYSTEMS, self.system)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// A request's address, what a row keeps of it, and the device cookie if it sent a usable one.
#[derive(Debug, Clone, Default)]
pub struct Origin {
    pub ip: Option<String>,
    pub place: Place,
    pub(super) cookie: Option<String>,
}

impl FromRequestParts<AppContext> for Origin {
    type Rejection = Error;

    fn from_request_parts(
        parts: &mut Parts,
        ctx: &AppContext,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(Self::read(ctx, parts))
    }
}

impl Origin {
    /// # Errors
    ///
    /// When the settings are malformed.
    pub fn read(ctx: &AppContext, parts: &Parts) -> Result<Self> {
        let ip = recorded_address(ctx, parts)?;
        let header = |name: &str| {
            parts
                .headers
                .get(name)
                .and_then(|value| value.to_str().ok())
        };
        let settings = Settings::load(&ctx.config)?;
        Ok(Self {
            place: Place {
                network: ip.as_deref().and_then(network),
                country: settings
                    .client_country_header()
                    .and_then(header)
                    .and_then(country),
                device: header(USER_AGENT.as_str()).map(Device::read),
            },
            cookie: CookieJar::from_headers(&parts.headers)
                .get(cookie_name(ctx))
                .map(|cookie| cookie.value().to_owned())
                .filter(|token| is_token(token)),
            ip,
        })
    }
}

/// The network part of an address: an IPv4 /24 or an IPv6 /48.
#[must_use]
pub fn network(ip: &str) -> Option<String> {
    Some(match ip.parse::<IpAddr>().ok()?.to_canonical() {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            format!("{}/24", Ipv4Addr::new(a, b, c, 0))
        }
        IpAddr::V6(v6) => {
            let [a, b, c, ..] = v6.segments();
            format!("{}/48", Ipv6Addr::new(a, b, c, 0, 0, 0, 0, 0))
        }
    })
}

/// An ISO 3166 code as the proxy names it. Cloudflare sends `XX` for unknown and `T1` for Tor.
fn country(value: &str) -> Option<String> {
    let code = value.trim();
    (code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_uppercase()) && code != "XX")
        .then(|| code.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_network_part_of_an_address_is_kept() {
        let kept = |ip| network(ip).unwrap();
        assert_eq!(kept("203.0.113.77"), "203.0.113.0/24");
        assert_eq!(kept("::ffff:203.0.113.77"), "203.0.113.0/24");
        assert_eq!(kept("2001:db8:1:2:3:4:5:6"), "2001:db8:1::/48");
        assert_eq!(network("not an address"), None);
    }

    #[test]
    fn a_country_is_two_capital_letters_the_proxy_knows() {
        assert_eq!(country("DE").as_deref(), Some("DE"));
        for unknown in ["XX", "T1", "", "de", "DEU", "D "] {
            assert_eq!(country(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn a_browser_is_kept_as_two_words_of_a_fixed_list() {
        for (text, stored, label) in [
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                "chrome/windows",
                "Chrome, Windows",
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
                "edge/windows",
                "Edge, Windows",
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1",
                "safari/ios",
                "Safari, iOS",
            ),
            (
                "Mozilla/5.0 (Linux; Android 14; SM-S921B) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/27.0 Chrome/125.0.0.0 Mobile Safari/537.36",
                "samsung/android",
                "Samsung Internet, Android",
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:133.0) Gecko/20100101 Firefox/133.0",
                "firefox/macos",
                "Firefox, macOS",
            ),
            ("curl/8.5.0 my@mail.example", "other/other", ""),
        ] {
            let device = Device::read(text);
            assert_eq!(device.stored(), stored);
            assert_eq!(device.label(), label);
            assert_eq!(Device::parse(stored), Some(device));
        }
        assert_eq!(Device::parse("my browser/windows"), None);
    }
}
