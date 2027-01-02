pub mod protocol;
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentEvent {
    pub profile: String,
    pub tab: String,
    pub name: String,
    pub color: u32,
    pub point: Option<[f32; 2]>,
    pub action: String,
}
impl AgentEvent {
    pub fn valid(&self) -> bool {
        self.profile.len() <= 120
            && !self.tab.is_empty()
            && self.tab.len() <= 160
            && !self.name.trim().is_empty()
            && self.name.chars().count() <= 24
            && self
                .name
                .chars()
                .all(|c| c.is_alphanumeric() || " _-.".contains(c))
            && self.color <= 0xffffff
            && self
                .point
                .is_none_or(|v| v.into_iter().all(|n| (0.0..=1.0).contains(&n)))
            && matches!(
                self.action.as_str(),
                "move" | "click" | "type" | "scroll" | "press" | "open" | "release" | "inspect"
            )
    }
}
use crate::locale as l;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use url::Url;
use uuid::Uuid;
pub const TONES: [u32; 6] = [0xff9262, 0x8aaeff, 0xb294ff, 0x5bc6a5, 0xed85a2, 0xeabc59];

/// Keep the original storage in place on upgrades. Managed environments and
/// browser data can contain absolute paths, so moving them would break sessions.
pub fn data_root() -> PathBuf {
    use std::env;
    env::var_os("TOCANIX_HOME")
        .or_else(|| env::var_os("CAMOUFOX_APP_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = PathBuf::from(env::var_os("HOME").expect("HOME"));
            let (base, legacy) = if cfg!(target_os = "macos") {
                (
                    home.join("Library/Application Support/Tocanix"),
                    home.join("Library/Application Support/Camoufox App"),
                )
            } else {
                (
                    home.join(".local/share/tocanix"),
                    home.join(".local/share/camoufox-app"),
                )
            };
            if !base.exists() && legacy.is_dir() {
                legacy
            } else {
                base
            }
        })
}

pub fn parse_color(value: &str) -> Result<u32> {
    let digits = value.strip_prefix('#').unwrap_or(value);
    ensure!(
        digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()),
        l::color_hint()
    );
    Ok(u32::from_str_radix(digits, 16)?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Engine {
    Camoufox,
    Chrome,
    Firefox,
    BrowserUse,
    Crawl4AI,
    Obscura,
    CloakBrowser,
    Skyvern,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Window,
    Inside,
    Headless,
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Window => l::window(),
            Self::Inside => l::embedded(),
            Self::Headless => l::headless(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub engine: Engine,
    pub mode: Mode,
    pub url: String,
    pub proxy: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proxy_pending: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tab_grid: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disable_extension_panel: bool,
    pub color: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_color: Option<String>,
    #[serde(default)]
    pub flags: String,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub external: bool,
}
impl Profile {
    pub fn new(name: &str, engine: Engine, mode: Mode, color: usize) -> Self {
        Self {
            id: format!("cf-{}", &Uuid::new_v4().simple().to_string()[..16]),
            name: name.into(),
            group: String::new(),
            note: String::new(),
            tags: vec![],
            engine,
            mode,
            color,
            custom_color: None,
            proxy: String::new(),
            proxy_pending: false,
            tab_grid: false,
            disable_extension_panel: false,
            url: "about:blank".into(),
            flags: String::new(),
            external: false,
        }
    }
    pub fn embedded_extensions(&self) -> bool {
        !self.external
            && self.mode != Mode::Window
            && !self.disable_extension_panel
            && self.engine.extension_store().is_some()
    }
    pub fn legacy_label(&self) -> bool {
        self.group.eq_ignore_ascii_case("Crash") && self.note.trim().eq_ignore_ascii_case("spk")
    }
    pub fn labels(&self) -> Vec<String> {
        let mut out = vec![];
        for s in std::iter::once(self.group.as_str())
            .chain(self.legacy_label().then_some("SPK"))
            .chain(self.tags.iter().map(String::as_str))
        {
            let name = s.trim();
            if !name.is_empty()
                && !out
                    .iter()
                    .any(|s: &String| s.to_lowercase() == name.to_lowercase())
            {
                out.push(name.to_owned());
            }
        }
        out
    }
    pub fn set_tags(&mut self, tags: Vec<String>) -> Result<()> {
        let mut next = Vec::new();
        for tag in tags {
            let s = tag.trim();
            if s.is_empty()
                || next
                    .iter()
                    .any(|other: &String| other.to_lowercase() == s.to_lowercase())
            {
                continue;
            }
            ensure!(
                s.chars().count() <= 48 && !s.contains(char::is_control) && next.len() < 12,
                l::tag_invalid()
            );
            next.push(s.to_owned());
        }
        if self.legacy_label() {
            self.note.clear();
        }
        if !self.group.is_empty() {
            if let Some(i) = next
                .iter()
                .position(|s| s.eq_ignore_ascii_case(&self.group))
            {
                self.group = next.remove(i);
            } else {
                self.group.clear();
            }
        }
        self.tags = next;
        Ok(())
    }
    pub fn tone(&self) -> u32 {
        self.custom_color
            .as_deref()
            .and_then(|s| parse_color(s).ok())
            .unwrap_or_else(|| TONES[self.color])
    }
    pub fn key(&self) -> String {
        format!("{}:{}", self.engine.label(), self.id)
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Library {
    #[serde(default)]
    pub language: l::Language,
    #[serde(default)]
    pub muted: bool,
    pub profiles: Vec<Profile>,
    pub theme: usize,
}
pub fn address(input: &str) -> Result<String> {
    let s = input.trim();
    if s.is_empty() || s == "about:blank" {
        return Ok("about:blank".into());
    }
    let s = if s.contains("://") {
        s.to_owned()
    } else {
        format!("https://{s}")
    };
    let u = Url::parse(&s).context(l::address_invalid())?;
    ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.username().is_empty()
            && u.password().is_none(),
        l::address_format()
    );
    Ok(u.to_string())
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tab {
    pub index: usize,
    pub tab: Option<String>,
    pub active: bool,
    pub url: String,
    #[serde(default)]
    pub title: String,
}
impl Tab {
    pub fn caption(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.chars().take(100).collect();
        }
        Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_else(|| l::tab_new().to_owned())
    }
    pub fn target(&self) -> Value {
        json!({"index":self.index,"tab":self.tab})
    }
}

use Engine::*;
pub const ALL: [Engine; 7] = [
    Camoufox,
    Chrome,
    BrowserUse,
    Crawl4AI,
    Obscura,
    CloakBrowser,
    Skyvern,
];

impl Engine {
    pub fn group(self) -> Self {
        if self == Firefox { Chrome } else { self }
    }
    pub fn index(self) -> usize {
        ALL.iter().position(|e| *e == self.group()).unwrap()
    }
    pub fn package(self) -> &'static str {
        match self {
            Camoufox => "camoufox-cli",
            Chrome | Firefox => "playwright-core",
            BrowserUse => "browser-use",
            Crawl4AI => "crawl4ai",
            Obscura => "obscura",
            CloakBrowser => "cloakbrowser",
            Skyvern => "skyvern",
        }
    }
    pub fn provider(self) -> &'static str {
        match self {
            Camoufox => l::camoufox_cli(),
            Chrome | Firefox => l::playwright(),
            BrowserUse => l::browser_use(),
            Crawl4AI => l::crawl(),
            Obscura => l::obscura(),
            CloakBrowser => l::cloak(),
            Skyvern => l::skyvern(),
        }
    }
    pub fn browser(self) -> &'static str {
        match self {
            Camoufox | Firefox => l::firefox(),
            Chrome | BrowserUse | Skyvern => l::chrome(),
            Crawl4AI | CloakBrowser => l::chromium(),
            Obscura => l::obscura(),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Camoufox => "Camoufox",
            Chrome => "Chrome",
            Firefox => "Firefox",
            BrowserUse => "BrowserUse",
            Crawl4AI => "Crawl4AI",
            Obscura => "Obscura",
            CloakBrowser => "CloakBrowser",
            Skyvern => "Skyvern",
        }
    }
    pub fn display(self) -> &'static str {
        match self {
            Camoufox => l::display_camoufox(),
            Chrome => l::display_chrome(),
            Firefox => l::display_firefox(),
            BrowserUse => l::display_browser_use(),
            Crawl4AI => l::display_crawl(),
            CloakBrowser => l::display_cloak(),
            Obscura => l::display_obscura(),
            Skyvern => l::display_skyvern(),
        }
    }
    pub fn proxy(self) -> bool {
        !matches!(self, BrowserUse | Skyvern)
    }
    pub fn extension_store(self) -> Option<&'static str> {
        match self {
            Self::Camoufox | Self::Firefox => {
                Some("https://addons.mozilla.org/firefox/extensions/")
            }
            Self::Chrome => Some("https://chromewebstore.google.com/category/extensions"),
            _ => None,
        }
    }
    pub fn window(self) -> bool {
        self != Obscura
    }
    pub fn tip(self) -> &'static str {
        match self {
            Camoufox => l::tip_camoufox(),
            Chrome | Firefox => l::tip_playwright(),
            BrowserUse => l::tip_browser_use(),
            Crawl4AI => l::tip_crawl(),
            Obscura => l::tip_obscura(),
            CloakBrowser => l::tip_cloak(),
            Skyvern => l::tip_skyvern(),
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Camoufox => l::about_camoufox(),
            Chrome | Firefox => l::about_playwright(),
            BrowserUse => l::about_browser_use(),
            Crawl4AI => l::about_crawl(),
            Obscura => l::about_obscura(),
            CloakBrowser => l::about_cloak(),
            Skyvern => l::about_skyvern(),
        }
    }
    pub fn example(self) -> &'static str {
        match self {
            Camoufox => l::example_camoufox(),
            Chrome | Firefox => l::example_playwright(),
            BrowserUse => l::example_browser_use(),
            Crawl4AI => l::example_crawl(),
            Obscura => l::example_obscura(),
            CloakBrowser => l::example_cloak(),
            Skyvern => l::example_skyvern(),
        }
    }
    // Translations may change examples, never the permitted command-line options.
    pub fn flag_value<'a>(self, input: &'a str, name: &str) -> Option<&'a str> {
        let mut parts = input.split_whitespace().peekable();
        while let Some(part) = parts.next() {
            if let Some((key, value)) = part.split_once('=') {
                if key == name {
                    return Some(value);
                }
            } else if part == name {
                return Some(if name == "--quiet" {
                    ""
                } else {
                    parts.next().filter(|v| !v.starts_with("--")).unwrap_or("")
                });
            }
        }
        None
    }
    pub fn toggle_flag(self, input: &str, name: &str) -> String {
        if !self.allowed_flags().contains(&name) {
            return input.to_owned();
        }
        if self.flag_value(input, name).is_none() {
            let value = self.flag_value(self.example(), name).unwrap_or("");
            return format!("{} {name} {value}", input.trim()).trim().to_owned();
        }
        let mut parts = input.split_whitespace().peekable();
        let mut result = vec![];
        while let Some(part) = parts.next() {
            if part == name {
                if name != "--quiet" && parts.peek().is_some_and(|w| !w.starts_with("--")) {
                    parts.next();
                }
            } else if part.split_once('=').is_none_or(|(k, _)| k != name) {
                result.push(part);
            }
        }
        result.join(" ")
    }
    pub fn allowed_flags(self) -> &'static [&'static str] {
        match self {
            Camoufox => &["--timeout", "--locale"],
            Chrome | Firefox => &["--slow-mo", "--locale", "--color-scheme"],
            BrowserUse => &["--viewport", "--slow-mo"],
            Crawl4AI => &["--viewport", "--accept-downloads"],
            Obscura => &["--max-connections", "--quiet"],
            CloakBrowser => &["--locale", "--slow-mo"],
            Skyvern => &["--profile-directory", "--slow-mo"],
        }
    }
    pub fn reference(self) -> &'static str {
        match self {
            Camoufox => l::flags_camoufox(),
            Chrome | Firefox => l::flags_playwright(),
            BrowserUse => l::flags_browser_use(),
            Crawl4AI => l::flags_crawl(),
            Obscura => l::flags_obscura(),
            CloakBrowser => l::flags_cloak(),
            Skyvern => l::flags_skyvern(),
        }
    }
    pub fn settings(self, flags: &str) -> Result<Value> {
        ensure!(flags.len() <= 240, l::flags_length());
        let mut args = flags.split_whitespace();
        let mut values = json!({});
        while let Some(token) = args.next() {
            let (k, inline) = token
                .split_once('=')
                .map_or((token, None), |(a, b)| (a, Some(b)));
            ensure!(
                self.allowed_flags().contains(&k) && k.starts_with("--"),
                l::flag_invalid(self.provider())
            );
            let key = &k[2..];
            ensure!(values.get(key).is_none(), l::repeated_flag());
            if k == "--quiet" {
                ensure!(inline.is_none(), l::quiet_value());
                values[key] = json!(true);
                continue;
            }
            let val = inline.or_else(|| args.next()).context(l::missing_value())?;
            let num = |s: &str, lo, hi| -> Result<u32> {
                s.parse::<u32>()
                    .ok()
                    .filter(|n| (lo..=hi).contains(n))
                    .context(l::range())
            };
            values[key] = match key {
                "timeout" => json!(num(val, 60, 86400)?),
                "max-connections" => json!(num(val, 1, 64)?),
                "slow-mo" => json!(num(val, 0, 1000)?),
                "locale"
                    if val.len() <= 24
                        && val.split('-').all(|s| {
                            (2..=8).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic())
                        }) =>
                {
                    json!(val)
                }
                "profile-directory"
                    if val.len() <= 32
                        && val.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
                {
                    json!(val)
                }
                "color-scheme" if matches!(val, "light" | "dark") => json!(val),
                "accept-downloads" if matches!(val, "true" | "false") => json!(val == "true"),
                "viewport" => {
                    let (a, b) = val.split_once('x').context(l::dimensions())?;
                    json!({"width":num(a,480,2560)?,"height":num(b,320,1600)?})
                }
                _ => bail!(l::invalid_value(k)),
            };
        }
        Ok(values)
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub version: String,
    pub origin: String,
    pub dir: Option<PathBuf>,
}
impl Installed {
    pub fn ready(&self) -> bool {
        !self.version.is_empty()
    }
}

#[cfg(test)]
mod extension_preferences {
    use super::*;

    #[test]
    fn old_profiles_default_to_the_embedded_panel_and_persist_opt_out() {
        let mut p = Profile::new("QA", Engine::Camoufox, Mode::Inside, 0);
        let v = serde_json::to_value(&p).unwrap();
        assert!(v.get("disable_extension_panel").is_none());
        assert!(
            serde_json::from_value::<Profile>(v)
                .unwrap()
                .embedded_extensions()
        );
        p.disable_extension_panel = true;
        let saved = serde_json::to_vec(&p).unwrap();
        assert!(
            !serde_json::from_slice::<Profile>(&saved)
                .unwrap()
                .embedded_extensions()
        );
    }

    #[test]
    fn only_supported_embedded_profiles_use_the_panel() {
        for engine in [Engine::Chrome, Engine::Firefox, Engine::Camoufox] {
            let mut p = Profile::new("QA", engine, Mode::Inside, 0);
            assert!(p.embedded_extensions());
            p.mode = Mode::Window;
            assert!(!p.embedded_extensions());
            p.mode = Mode::Inside;
            p.external = true;
            assert!(!p.embedded_extensions());
        }
        for engine in [
            Engine::BrowserUse,
            Engine::Crawl4AI,
            Engine::Skyvern,
            Engine::Obscura,
            Engine::CloakBrowser,
        ] {
            assert!(!Profile::new("QA", engine, Mode::Inside, 0).embedded_extensions());
        }
    }
}
