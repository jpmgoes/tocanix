//! A slot belongs to one provider. Only the atomic selection file is mutable
//! during upgrades, so a failed download never replaces a working install.
use crate::locale as l;
use crate::{
    activity::{self, Trace},
    session::{self, Engine, Library, root},
};
use Engine::*;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use uuid::Uuid;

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
    pub fn folder(self) -> PathBuf {
        root().join("providers").join(self.package())
    }
    pub fn defaults(self) -> String {
        fs::read_to_string(self.folder().join("options.txt")).unwrap_or_default()
    }
    pub fn save_defaults(self, flags: &str) -> Result<()> {
        self.settings(flags)?;
        atomic(&self.folder(), "options.txt", flags.as_bytes())
    }
    pub fn options(self, flags: &str) -> Result<Value> {
        let mut config = self.settings(&self.defaults())?;
        for (k, v) in self.settings(flags)?.as_object().unwrap() {
            config[k] = v.clone();
        }
        Ok(config)
    }
}
fn atomic(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
    fs::create_dir_all(dir)?;
    let temp = dir.join(Uuid::new_v4().to_string());
    fs::write(&temp, data)?;
    fs::rename(temp, dir.join(name))?;
    Ok(())
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
struct Selection {
    slot: Option<Uuid>,
    version: String,
}
#[derive(Clone, Default, Debug)]
pub struct Installed {
    pub version: String,
    pub origin: &'static str,
    pub dir: Option<PathBuf>,
}
impl Installed {
    pub fn ready(&self) -> bool {
        !self.version.is_empty()
    }
}
fn fallback(e: Engine) -> Option<Installed> {
    let (file, origin) = match e {
        Camoufox => (
            session::bin("camoufox-cli")
                .ok()?
                .canonicalize()
                .ok()?
                .parent()?
                .parent()?
                .join("package.json"),
            l::terminal(),
        ),
        Chrome | Firefox => (
            session::bridge_dir().join("node_modules/playwright-core/package.json"),
            l::included(),
        ),
        _ => return None,
    };
    let pkg: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    Some(Installed {
        version: pkg["version"].as_str()?.to_string(),
        origin,
        dir: None,
    })
}
pub fn installed(e: Engine) -> Installed {
    let path = e.folder().join("current.json");
    if !path.exists() {
        return fallback(e).unwrap_or_default();
    }
    let Ok(s) = serde_json::from_slice::<Selection>(&fs::read(path).unwrap_or_default()) else {
        return Installed::default();
    };
    let Some(id) = s.slot else {
        return Installed::default();
    };
    let dir = e.folder().join(format!("slot-{id}"));
    let ok = match e {
        BrowserUse | Crawl4AI | Skyvern => dir.join("venv/bin/python").is_file(),
        Obscura => dir.join("obscura").is_file(),
        _ => dir
            .join("node_modules")
            .join(e.package())
            .join("package.json")
            .is_file(),
    };
    if !ok {
        return Installed::default();
    }
    Installed {
        version: s.version,
        origin: l::managed(),
        dir: Some(dir),
    }
}
pub fn latest(e: Engine) -> Result<(String, String)> {
    let pkg = e.package();
    let url = match e {
        BrowserUse | Crawl4AI | Skyvern => format!("https://pypi.org/pypi/{pkg}/json"),
        Obscura => "https://api.github.com/repos/h4ckf0r0day/obscura/releases/latest".into(),
        _ => format!("https://registry.npmjs.org/{pkg}/latest"),
    };
    let out = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "-sSL",
            "--proto-redir",
            "=https",
            "--max-time",
            "16",
            "--retry",
            "1",
            "--write-out",
            "\n%{http_code}",
            &url,
        ])
        .output()?;
    ensure!(out.status.success(), l::version_failed(e.provider()));
    let mut response = out.stdout.rsplitn(2, |byte| *byte == b'\n');
    let status = response.next().unwrap_or_default();
    if e == Obscura && matches!(status, b"403" | b"429") {
        bail!(l::github_limit());
    }
    ensure!(status == b"200", l::version_failed(e.provider()));
    let j: Value = serde_json::from_slice(response.next().unwrap_or_default())
        .with_context(|| l::version_failed(e.provider()))?;
    let mut digest = "";
    let raw = match e {
        BrowserUse | Crawl4AI | Skyvern => j["info"]["version"].as_str(),
        Obscura => {
            let name = format!("obscura-{}-macos.tar.gz", env::consts::ARCH);
            digest = j["assets"]
                .as_array()
                .and_then(|a| a.iter().find(|a| a["name"] == name))
                .and_then(|a| a["digest"].as_str())
                .context(l::no_digest())?;
            j["tag_name"].as_str()
        }
        _ => j["version"].as_str(),
    }
    .context(l::version_missing())?
    .trim_start_matches('v');
    ensure!(
        !raw.is_empty() && raw.len() < 64 && raw.split('.').all(|p| p.parse::<u32>().is_ok()),
        l::not_stable()
    );
    Ok((raw.into(), digest.into()))
}
pub fn lock(e: Engine, exclusive: bool) -> Result<fs::File> {
    fs::create_dir_all(e.folder())?;
    let file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .read(true)
        .truncate(false)
        .open(e.folder().join("lock"))?;
    if exclusive {
        file.try_lock()
    } else {
        file.try_lock_shared()
    }
    .context(l::locked())?;
    Ok(file)
}
pub fn change(e: Engine, remove: bool, mut report: impl FnMut(String)) -> Result<()> {
    let _guard = lock(e, true)?;
    let lib = Library::load()?;
    ensure!(
        !lib.profiles
            .iter()
            .any(|p| p.engine.group() == e.group() && p.live()),
        l::busy_provider()
    );
    let current = installed(e);
    let trace = Trace::begin(
        None,
        e.provider(),
        if remove {
            l::remove_app()
        } else {
            l::install_private()
        },
    );
    let next = if remove {
        Selection::default()
    } else {
        report(l::query_version().into());
        let (version, digest) = latest(e)?;
        let id = Uuid::new_v4();
        let dir = e.folder().join(format!("slot-{id}"));
        fs::create_dir(&dir)?;
        let result = (|| -> Result<()> {
            let node = session::bin("node")?;
            let mut paths = vec![
                node.parent().unwrap().to_owned(),
                PathBuf::from(env::var_os("HOME").unwrap()).join(".local/bin"),
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/local/bin"),
            ];
            paths.extend(
                env::split_paths(&env::var_os("PATH").unwrap_or_default())
                    .filter(|p| p.is_absolute()),
            );
            let mut child = Command::new(node)
                .args([
                    "-e",
                    include_str!("install.cjs"),
                    e.package(),
                    &version,
                    &digest,
                ])
                .current_dir(&dir)
                .env("PATH", env::join_paths(paths)?)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?;
            let mut last = String::from(l::prepare_package());
            for line in BufReader::new(child.stdout.take().unwrap())
                .lines()
                .map_while(Result::ok)
            {
                let line = match line.as_str() {
                    "download_package" => l::stage_download_package(e.package(), &version),
                    "digest" => l::stage_digest().to_owned(),
                    "database" => l::stage_database().to_owned(),
                    "camoufox_engine" => l::stage_camoufox_engine().to_owned(),
                    "clone_engine" => l::stage_clone_engine().to_owned(),
                    "firefox_engine" => l::stage_firefox_engine().to_owned(),
                    "cloak_sdk" => l::stage_cloak_sdk().to_owned(),
                    "python_env" => l::stage_python_env().to_owned(),
                    "dependencies" => l::stage_dependencies().to_owned(),
                    "chromium_engine" => l::stage_chromium_engine().to_owned(),
                    "validate_launcher" => l::stage_validate_launcher().to_owned(),
                    "validated" => l::stage_validated().to_owned(),
                    "dependency_missing" => l::stage_dependency_missing().to_owned(),
                    "timeout" => l::stage_timeout().to_owned(),
                    _ => continue,
                };
                activity::note(None, e.provider(), &line);
                report(line.clone());
                last = line;
            }
            ensure!(child.wait()?.success(), l::stage_failed(last));
            Ok(())
        })();
        if let Err(err) = result {
            let _ = fs::remove_dir_all(&dir);
            return Err(err);
        }
        Selection {
            slot: Some(id),
            version,
        }
    };
    atomic(&e.folder(), "current.json", &serde_json::to_vec(&next)?)?;
    if let Some(dir) = current.dir {
        fs::remove_dir_all(dir).context(l::leftover())?;
    }
    trace.success();
    Ok(())
}
pub fn restore(e: Engine) -> Result<()> {
    let _guard = lock(e, true)?;
    ensure!(
        !installed(e).ready() && fallback(e).is_some(),
        l::origin_missing()
    );
    fs::remove_file(e.folder().join("current.json"))?;
    Ok(())
}
pub fn can_restore(e: Engine) -> bool {
    fallback(e).is_some()
}

pub fn licensed() -> bool {
    env::var_os("CLOAKBROWSER_LICENSE_KEY").is_some()
        || env::var_os("CLOAKBROWSER_CACHE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap()).join(".cloakbrowser"))
            .join("license.key")
            .is_file()
}
