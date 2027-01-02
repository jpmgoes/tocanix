use crate::activity::{self, Trace};
use crate::locale as l;
use crate::shared::protocol;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::{
        fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
        net::UnixStream,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use url::Url;
use uuid::Uuid;

pub use crate::shared::{Engine, Library, Mode, Profile, TONES, Tab, address, parse_color};
#[path = "favicons.rs"]
pub mod favicons;
#[path = "shortcuts.rs"]
mod shortcuts;
impl Profile {
    fn socket(&self) -> PathBuf {
        if self.engine == Engine::Camoufox {
            PathBuf::from(format!("/tmp/camoufox-cli-{}.sock", self.id))
        } else {
            root().join(format!("{}-{}.sock", self.id, self.engine.label()))
        }
    }
    pub fn live(&self) -> bool {
        let path = self.socket();
        if !owned_socket(&path) {
            return false;
        }
        if self.engine != Engine::Camoufox {
            return UnixStream::connect(path).is_ok();
        }
        // The CLI daemon uses half-open sockets. Connecting just to probe it
        // leaks connections, while a command would reset its idle timeout.
        let pid_file = path.with_extension("pid");
        if !fs::symlink_metadata(&pid_file)
            .is_ok_and(|m| m.is_file() && m.len() < 24 && m.uid() == unsafe { libc::geteuid() })
        {
            return false;
        }
        fs::read_to_string(pid_file)
            .ok()
            .and_then(|s| s.trim().parse::<i32>().ok())
            .is_some_and(|pid| pid > 1 && unsafe { libc::kill(pid, 0) } == 0)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.name.trim().is_empty()
                && self.name.chars().count() <= 48
                && !self.name.contains(char::is_control),
            l::name_invalid()
        );
        ensure!(
            self.id.starts_with("cf-")
                && self.id.len() == 19
                && self.id[3..].chars().all(|c| c.is_ascii_hexdigit()),
            l::id_invalid()
        );
        ensure!(
            self.group.chars().count() <= 48
                && self.note.chars().count() <= 240
                && !self.group.contains(char::is_control)
                && !self.note.contains(char::is_control),
            l::metadata_invalid()
        );
        ensure!(
            self.labels().len() <= 12
                && self.tags.len() <= 12
                && self.tags.iter().all(|t| !t.is_empty()
                    && t.chars().count() <= 48
                    && !t.contains(char::is_control)),
            l::tag_invalid()
        );
        ensure!(self.color < TONES.len(), l::color_invalid());
        if let Some(ref color) = self.custom_color {
            parse_color(color)?;
        }
        self.engine.settings(&self.flags)?;
        ensure!(
            self.engine.window() || self.mode != Mode::Window,
            l::window_invalid()
        );
        ensure!(
            self.proxy.is_empty() || self.engine.proxy(),
            l::proxy_unsupported()
        );
        address(&self.url)?;
        proxy_url(&self.proxy)?;
        Ok(())
    }
}
fn owned_socket(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| m.file_type().is_socket() && m.uid() == unsafe { libc::geteuid() })
}
pub fn discover() -> Vec<Profile> {
    let mut profiles = vec![];
    for entry in fs::read_dir("/tmp").into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_prefix("camoufox-cli-"))
            .and_then(|s| s.strip_suffix(".sock"))
        else {
            continue;
        };
        let mut p = Profile::new(id, Engine::Camoufox, Mode::Inside, 0);
        p.id = id.into();
        p.external = true;
        if p.live() {
            profiles.push(p);
        }
    }
    profiles.sort_by_key(|p| p.id.clone());
    profiles
}
/// Avoid serializing the whole library and probing one socket per dormant
/// profile on every poll. Only live sockets are candidates for a connection.
pub fn scan(previous: Option<protocol::Revision>) -> Result<protocol::Snapshot> {
    use std::{collections::HashMap, sync::Mutex};
    struct Cache {
        revision: protocol::Revision,
        profiles: Vec<Profile>,
        by_id: HashMap<String, usize>,
    }
    static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
    let mut locked = CACHE.lock().unwrap();
    let root = root();
    let meta = fs::metadata(root.join("profiles.json"))?;
    let revision = (meta.ino(), meta.ctime(), meta.ctime_nsec(), meta.len());
    if locked
        .as_ref()
        .is_none_or(|cache| cache.revision != revision)
    {
        let profiles = Library::read()?.profiles;
        let by_id = profiles
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.clone(), i))
            .collect();
        *locked = Some(Cache {
            revision,
            profiles,
            by_id,
        });
    }
    let cache = locked.as_ref().unwrap();
    let mut live = vec![];
    let mut external = discover();
    external.retain(|p| {
        if let Some(&i) = cache.by_id.get(&p.id)
            && cache.profiles[i].engine == Engine::Camoufox
        {
            live.push(i);
            return false;
        }
        true
    });
    for entry in fs::read_dir(&root)?.flatten() {
        let filename = entry.file_name();
        let Some(name) = filename.to_str().filter(|n| n.ends_with(".sock")) else {
            continue;
        };
        // Saved profile IDs have the fixed form cf-<16 hex digits>.
        let Some(&i) = name.get(..19).and_then(|id| cache.by_id.get(id)) else {
            continue;
        };
        let p = &cache.profiles[i];
        if p.engine != Engine::Camoufox && p.socket() == entry.path() && p.live() {
            live.push(i);
        }
    }
    live.sort_unstable();
    let running = live
        .into_iter()
        .map(|i| cache.profiles[i].clone())
        .chain(external)
        .collect();
    Ok(protocol::Snapshot {
        revision,
        running,
        changed: (previous != Some(revision)).then(|| cache.profiles.clone()),
    })
}

pub use crate::shared::data_root as root;
impl Library {
    // Lock a stable sibling: profiles.json is atomically replaced on every write.
    fn lock() -> Result<fs::File> {
        fs::create_dir_all(root())?;
        fs::set_permissions(root(), fs::Permissions::from_mode(0o700))?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .open(root().join("profiles.lock"))?;
        lock.lock()?;
        Ok(lock)
    }
    pub fn load() -> Result<Self> {
        let _guard = Self::lock()?;
        Self::load_locked()
    }
    fn load_locked() -> Result<Self> {
        let path = root().join("profiles.json");
        if !path.try_exists()? {
            let lib = Self {
                language: l::current(),
                muted: false,
                theme: 0,
                profiles: vec![
                    Profile::new(l::personal(), Engine::Camoufox, Mode::Inside, 0),
                    Profile::new(l::work(), Engine::Chrome, Mode::Window, 1),
                    Profile::new(l::lab(), Engine::Firefox, Mode::Headless, 2),
                ],
            };
            lib.write_locked()?;
            return Ok(lib);
        }
        Self::read()
    }
    pub fn read() -> Result<Self> {
        let lib: Self = serde_json::from_slice(&fs::read(root().join("profiles.json"))?)?;
        ensure!(lib.theme < 3, l::theme_invalid());
        for p in &lib.profiles {
            ensure!(!p.external, l::owned_terminal());
            p.validate()?;
        }
        Ok(lib)
    }
    // All writers re-read the current library under the same lock. A stale
    // window changing a preference must not overwrite profiles added by a CLI.
    pub fn update(change: impl FnOnce(&mut Self) -> Result<()>) -> Result<Self> {
        let _guard = Self::lock()?;
        let mut current = Self::load_locked()?;
        change(&mut current)?;
        current.write_locked()?;
        Ok(current)
    }
    pub fn put(&mut self, p: Profile, expected: Option<&Profile>) -> Result<()> {
        p.validate()?;
        ensure!(!p.external, l::owned_terminal());
        ensure!(
            !self
                .profiles
                .iter()
                .any(|q| q.id != p.id && q.name.to_lowercase() == p.name.to_lowercase()),
            l::duplicate_name()
        );
        let old = self.profiles.iter_mut().find(|q| q.id == p.id);
        ensure!(old.as_deref() == expected, l::profile_changed());
        if let Some(old) = old {
            ensure!(!old.live(), l::active_edit());
            *old = p;
        } else {
            self.profiles.push(p);
        }
        Ok(())
    }
    fn write_locked(&self) -> Result<()> {
        let tmp = root().join(format!("{}.tmp", Uuid::new_v4()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .mode(0o600)
            .write(true)
            .open(&tmp)?;
        f.write_all(&serde_json::to_vec_pretty(self)?)?;
        f.sync_all()?;
        fs::rename(tmp, root().join("profiles.json"))?;
        Ok(())
    }
}
fn proxy_url(s: &str) -> Result<()> {
    if s.is_empty() {
        return Ok(());
    }
    let u = Url::parse(s).context(l::proxy_format())?;
    let socks = matches!(u.scheme(), "socks5" | "socks5h");
    ensure!(
        (matches!(u.scheme(), "http" | "https") || socks)
            && u.has_host()
            && matches!(u.path(), "" | "/")
            && u.query().is_none()
            && u.fragment().is_none()
            && !s.contains('@')
            && !s.contains('\\')
            && !s.contains(char::is_whitespace)
            && !s.contains(char::is_control)
            && u.port() != Some(0)
            && (!socks || u.port().is_some())
            && s.split_once("://")
                .is_some_and(|(scheme, host)| scheme == u.scheme()
                    && !host.starts_with('/')
                    && !host.trim_end_matches('/').contains('/')),
        l::proxy_invalid()
    );
    Ok(())
}
fn socks_upstream(proxy: &str) -> Option<String> {
    proxy
        .strip_prefix("socks5://")
        .or_else(|| proxy.strip_prefix("socks5h://"))
        .map(|host| format!("socks5h://{host}"))
}
pub fn preflight(proxy: &str) -> Result<()> {
    check_proxy(proxy, None)
}
fn check_proxy(proxy: &str, p: Option<&Profile>) -> Result<()> {
    if proxy.is_empty() {
        return Ok(());
    }
    proxy_url(proxy)?;
    let socks = socks_upstream(proxy);
    let mut trace = Trace::begin(
        p,
        l::proxy(),
        if socks.is_some() {
            "curl · SOCKS5 · HEAD example.com"
        } else {
            "curl · CONNECT example.com:443 · HEAD /"
        },
    );
    let proxy = socks.as_deref().unwrap_or(proxy);
    let out = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "-s",
            "--noproxy",
            "",
            "--proxy",
            proxy,
            "--connect-timeout",
            "4",
            "--max-time",
            "8",
            "--head",
            "--fail",
            "-o",
            "/dev/null",
            "-w",
            "%{http_connect}:%{http_code}",
            "https://example.com/",
        ])
        .output()
        .context(l::proxy_failed())?;
    if out.stdout.starts_with(b"407:") {
        trace.detail(l::auth_required());
    } else if !out.status.success() {
        trace.detail(match out.status.code() {
            Some(5 | 6) => l::unresolved(),
            Some(7) => l::refused(),
            Some(28) => l::timed_out(),
            Some(60) => l::bad_certificate(),
            _ => l::tunnel_failed(),
        });
    }
    ensure!(
        out.status.success()
            && if socks.is_some() {
                out.stdout.starts_with(b"000:2") || out.stdout.starts_with(b"000:3")
            } else {
                out.stdout.starts_with(b"200:2") || out.stdout.starts_with(b"200:3")
            },
        l::proxy_blocked()
    );
    trace.success();
    Ok(())
}

pub(crate) fn bin(name: &str) -> Result<PathBuf> {
    // The DMG includes a matched Node/npm pair. Source builds still use PATH.
    if name == "node" && cfg!(target_os = "macos") {
        let node = bridge_dir().join("runtime/bin/node");
        if node.is_file() {
            return Ok(node);
        }
    }
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute() && !p.ends_with("shims"))
        .collect();
    let home = PathBuf::from(env::var_os("HOME").unwrap());
    let mut versions: Vec<_> = fs::read_dir(home.join(".asdf/installs/nodejs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("bin"))
        .collect();
    versions.sort();
    dirs.extend(versions.into_iter().rev());
    dirs.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    dirs.iter()
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .with_context(|| l::install_required(name))
}
pub(crate) fn bridge_dir() -> PathBuf {
    let bundled = env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("../Resources");
    if bundled.join("node_modules/playwright-core").is_dir() {
        bundled
    } else {
        env!("CARGO_MANIFEST_DIR").into()
    }
}
// Native permission prompts and toolbar popups live outside page captures.
// Keep the same persistent data and proxy without changing launch preferences.
pub fn extension_window(mut p: Profile) -> Result<Profile> {
    ensure!(!p.external, l::owned_terminal());
    ensure!(!p.proxy_pending, l::connection_needed());
    p.validate()?;
    p.url = p
        .engine
        .extension_store()
        .context(l::window_invalid())?
        .to_owned();
    p.mode = Mode::Window;
    Ok(p)
}
pub fn start(p: &Profile) -> Result<()> {
    start_local(p, false)
}
pub fn start_local(p: &Profile, desktop: bool) -> Result<()> {
    ensure!(!p.external, l::owned_terminal());
    ensure!(!p.proxy_pending, l::connection_needed());
    p.validate()?;
    let _guard = crate::provider::lock(p.engine, false)?;
    let install = crate::provider::installed(p.engine);
    ensure!(install.ready(), l::download_required(p.engine.provider()));
    let options = p.engine.options(&p.flags)?;
    if p.engine == Engine::CloakBrowser {
        ensure!(crate::provider::licensed(), l::activate_required());
    }
    if matches!(
        p.engine,
        Engine::Chrome | Engine::BrowserUse | Engine::Skyvern
    ) {
        ensure!(
            if cfg!(target_os = "macos") {
                PathBuf::from("/Applications/Google Chrome.app").is_dir()
            } else {
                Path::new("/opt/google/chrome/chrome").is_file()
            },
            l::install_chrome()
        );
    }
    ensure!(!p.live(), l::already_open());
    let relay = if let Some(upstream) = socks_upstream(&p.proxy) {
        let trace = Trace::begin(Some(p), l::proxy(), l::relay_start());
        let relay = crate::relay::Relay::start(&upstream, &p.socket())?;
        trace.success();
        Some(relay)
    } else {
        None
    };
    let effective_proxy = relay
        .as_ref()
        .map(|r| r.endpoint.as_str())
        .unwrap_or(&p.proxy);
    check_proxy(effective_proxy, Some(p))?;
    let dir = root().join("data").join(&p.id).join(p.engine.label());
    fs::create_dir_all(&dir)?;
    let python = matches!(
        p.engine,
        Engine::BrowserUse | Engine::Skyvern | Engine::Crawl4AI
    );
    let mut cmd = if python {
        let mut command = Command::new(install.dir.as_ref().unwrap().join("venv/bin/python"));
        command
            .args(["-I", "-c", include_str!("bridge.py")])
            .env("DO_NOT_TRACK", "1")
            .env("ANONYMIZED_TELEMETRY", "false")
            .env("NO_PROXY", "127.0.0.1,localhost")
            .env("CRAWL4_AI_BASE_DIRECTORY", &dir);
        command
    } else {
        Command::new(bin("node")?)
    };
    if let Some(base) = &install.dir {
        cmd.env("PLAYWRIGHT_BROWSERS_PATH", base.join("browsers"));
    }
    cmd.stderr(Stdio::null()).process_group(0);
    let panel = (desktop && p.embedded_extensions()).then(|| panel_socket(p));
    if p.engine == Engine::Camoufox && panel.is_none() {
        if let Some(slot) = &install.dir {
            cmd.env("HOME", slot.join("home"))
                .arg(slot.join("node_modules/camoufox-cli/dist/cli.js"));
        } else {
            cmd.arg(bin("camoufox-cli")?);
        }
        if let Some(locale) = options["locale"].as_str() {
            cmd.args(["--locale", locale]);
        }
        let timeout = options["timeout"].as_u64().unwrap_or(86400).to_string();
        cmd.env("CAMOUFOX_CLI_CONFIG", root().join("app-defaults.json"))
            .args([
                "--json",
                "--session",
                &p.id,
                "--timeout",
                &timeout,
                "--no-geoip",
                "--persistent",
            ])
            .arg(&dir);
        if p.mode == Mode::Window {
            cmd.arg("--headed");
        }
        if !p.proxy.is_empty() {
            cmd.args(["--proxy", effective_proxy]);
        }
        cmd.args(["open", "about:blank"]);
        let trace = Trace::begin(Some(p), "CLI", activity::cli_command(&cmd));
        let result = cmd.output()?;
        let ok =
            serde_json::from_slice::<Value>(&result.stdout).is_ok_and(|v| v["success"] == true);
        if !ok {
            if p.live() {
                let _ = rpc(p, "close", json!({}));
            }
            bail!(l::camoufox_failed());
        }
        trace.success();
    } else {
        let trace = Trace::begin(
            Some(p),
            p.engine.provider(),
            format!(
                "{} · {} · {}",
                match p.engine {
                    Engine::BrowserUse => "LocalBrowser.start",
                    Engine::Skyvern => "launch_chrome_with_cdp",
                    Engine::Crawl4AI => "BrowserManager.start",
                    Engine::Obscura => "obscura serve",
                    _ => "launchPersistentContext",
                },
                p.mode.label(),
                options
                    .as_object()
                    .unwrap()
                    .keys()
                    .map(|k| format!("--{k}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        );
        let socket = p.socket();
        if owned_socket(&socket) {
            fs::remove_file(&socket)?;
        }
        let base = if p.engine == Engine::Obscura {
            bridge_dir()
        } else {
            install.dir.clone().unwrap_or_else(bridge_dir)
        };
        if !python {
            if let Some(socket) = &panel {
                if owned_socket(socket) {
                    fs::remove_file(socket)?;
                }
                if p.engine == Engine::Camoufox
                    && let Some(slot) = &install.dir
                {
                    cmd.env("HOME", slot.join("home"));
                }
            }
            cmd.args([
                "-e",
                concat!(
                    include_str!("addon-panel.cjs"),
                    "\n",
                    include_str!("bridge.cjs")
                ),
            ]);
        }
        let cli = if p.engine == Engine::Camoufox {
            Some(match &install.dir {
                Some(dir) => dir.join("node_modules/camoufox-cli/dist"),
                None => bin("camoufox-cli")?
                    .canonicalize()?
                    .parent()
                    .context(l::panel_unavailable())?
                    .to_owned(),
            })
        } else {
            None
        };
        let mut child = cmd
            .current_dir(base)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        let config = json!({"cli":cli,"panel":panel,"id":p.id,"clipboard":include_str!("clipboard.js"),"pageIcon":include_str!("page-icon.js"),"inspect":include_str!("inspect.js"),"install":install.dir,"options":options,"socket":socket,"dir":dir,"engine":p.engine,"mode":p.mode,"proxy":effective_proxy});
        child
            .stdin
            .take()
            .unwrap()
            .write_all(config.to_string().as_bytes())?;
        let t = Instant::now();
        while !p.live() {
            if child.try_wait()?.is_some() {
                bail!(l::start_failed(p.engine.label()))
            }
            if t.elapsed()
                > Duration::from_secs(if p.engine == Engine::CloakBrowser {
                    600
                } else {
                    65
                })
            {
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGTERM);
                }
                let _ = child.wait();
                bail!(l::start_timeout())
            }
            thread::sleep(Duration::from_millis(75));
        }
        trace.success();
        thread::spawn(move || {
            let _ = child.wait();
        });
    }
    if let Some(relay) = relay
        && let Err(e) = relay.attach(&p.socket())
    {
        let _ = rpc(p, "close", json!({"force":true}));
        return Err(e.context(l::relay_failed()));
    }
    if p.url != "about:blank" {
        let result = rpc(p, "open", json!({"url":address(&p.url)?}));
        if result.is_err() && !p.proxy.is_empty() && check_proxy(&p.proxy, Some(p)).is_err() {
            let _ = rpc(p, "close", json!({}));
            bail!(l::proxy_lost());
        }
        result.context(l::start_page_failed())?;
    } else {
        shortcuts::show(p, None)?;
    }
    Ok(())
}
pub fn navigate(p: &Profile, url: &str) -> Result<()> {
    check_proxy(&p.proxy, Some(p))?;
    rpc(p, "open", json!({"url":address(url)?}))?;
    Ok(())
}
pub fn rpc(p: &Profile, action: &str, params: Value) -> Result<Value> {
    request(p, action, params, None)
}
pub fn query(p: &Profile, action: &str, params: Value, tab: &str) -> Result<Value> {
    request(p, action, params, Some(tab))
}
fn request(p: &Profile, action: &str, params: Value, tab: Option<&str>) -> Result<Value> {
    let trace = (!matches!(
        action,
        "tabs" | "screenshot" | "mouse_move" | "eval" | "clipboard" | "favicons"
    ))
    .then(|| {
        Trace::begin(
            Some(p),
            activity::provider(p),
            format!("IPC · {}", activity::operation(action)),
        )
    });
    let sock = p.socket();
    ensure!(owned_socket(&sock), l::session_closed());
    let mut stream = UnixStream::connect(sock).context(l::session_disconnected())?;
    stream.set_read_timeout(Some(Duration::from_secs(if action == "open" {
        35
    } else {
        8
    })))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    writeln!(
        stream,
        "{}",
        json!({"id":"app","action":action,"params":params,"tab":tab})
    )?;
    let mut line = String::new();
    BufReader::new(stream.take(48 * 1024 * 1024)).read_line(&mut line)?;
    let v: Value = serde_json::from_str(&line).context(l::incomplete())?;
    ensure!(v["success"] == true, l::browser_error());
    if let Some(trace) = trace {
        trace.success();
    }
    Ok(v["data"].clone())
}
fn panel_socket(p: &Profile) -> PathBuf {
    root().join(format!("{}.ext", p.id))
}
pub fn addon(p: &Profile, params: Value) -> Result<Value> {
    p.validate()?;
    ensure!(p.embedded_extensions() && p.live(), l::panel_unavailable());
    let path = panel_socket(p);
    ensure!(owned_socket(&path), l::panel_restart());
    let mut socket = UnixStream::connect(path).context(l::panel_restart())?;
    socket.set_read_timeout(Some(Duration::from_secs(12)))?;
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    ensure!(params.to_string().len() < 65535, l::clipboard_large());
    writeln!(socket, "{params}")?;
    let mut line = String::new();
    BufReader::new(socket.take(32 * 1024 * 1024)).read_line(&mut line)?;
    let mut data: Value = serde_json::from_str(&line).context(l::panel_unavailable())?;
    ensure!(data["success"] == true, l::panel_unavailable());
    Ok(data["data"].take())
}
pub fn panel_pixels(data: &Value) -> Result<image::RgbaImage> {
    let bytes = STANDARD.decode(data["base64"].as_str().context(l::no_image())?)?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    Ok(reader.decode()?.into_rgba8())
}
// The host clipboard is accessed by the desktop only. This operation edits
// the selected page and never stores, logs, or echoes pasted text.
pub fn clipboard(p: &Profile, tab: Option<&str>, params: Value) -> Result<Option<String>> {
    let op = params["op"].as_str().context(l::browser_error())?;
    let copy = matches!(op, "copy" | "cut");
    ensure!(
        matches!(op, "copy" | "cut" | "select" | "paste" | "range"),
        l::browser_error()
    );
    ensure!(
        params["text"].as_str().unwrap_or_default().len() <= 1024 * 1024,
        l::clipboard_large()
    );
    let result = if p.engine == Engine::Camoufox {
        let expression = format!("({})({params})", include_str!("clipboard.js"));
        request(p, "eval", json!({"expression":expression}), tab)?
    } else {
        request(p, "clipboard", params, tab)?
    };
    Ok(result["result"]
        .as_str()
        .filter(|s| copy && !s.is_empty() && s.len() <= 4 * 1024 * 1024)
        .map(str::to_owned))
}

pub fn list_tabs(p: &Profile, selected: Option<&str>) -> Result<Vec<Tab>> {
    let mut data = request(p, "tabs", json!({}), selected)?;
    serde_json::from_value(data["tabs"].take()).context(l::no_tab())
}
// Popups opened by a page are initially anonymous in Camoufox CLI. A
// unique handle makes them addressable by subsequent screenshot requests.
// Never bring a tab forward in a native window or take over an external CLI.
pub fn preview_tabs(p: &Profile, selected: Option<&str>) -> Result<Vec<Tab>> {
    let tabs = list_tabs(p, selected)?;
    if p.engine != Engine::Camoufox || p.mode == Mode::Window || p.external {
        return Ok(tabs);
    }
    let mut refreshed = None;
    for t in tabs.iter().filter(|t| t.tab.is_none()).take(4) {
        // Page indices may change between calls. Recheck before adopting.
        let current = list_tabs(p, selected)?;
        if !current
            .get(t.index)
            .is_some_and(|q| q.tab.is_none() && q.url == t.url)
        {
            return Ok(current);
        }
        let name = fresh_name();
        if request(p, "switch", json!({"index":t.index}), Some(&name)).is_err() {
            break;
        }
        refreshed = Some(list_tabs(p, selected)?);
    }
    Ok(refreshed.unwrap_or(tabs))
}

fn fresh_name() -> String {
    format!("app-{}", Uuid::new_v4().simple())
}

pub fn browser_command(
    p: &Profile,
    action: &str,
    params: Value,
    selected: &mut Option<String>,
) -> Result<()> {
    if action == "shortcut" {
        return shortcuts::update(p, selected.as_deref(), params);
    }
    if p.engine == Engine::Camoufox
        && !p.external
        && action == "reload"
        && list_tabs(p, selected.as_deref())?
            .iter()
            .any(|t| t.active && t.url == "about:blank" && t.title == l::tab_new())
    {
        return shortcuts::show(p, selected.as_deref());
    }
    // Native history includes links clicked inside a page. The CLI's own
    // back/forward history only covers URLs opened by its navigation commands.
    if p.engine == Engine::Camoufox && matches!(action, "back" | "forward") {
        let expression = if action == "back" {
            "history.back()"
        } else {
            "history.forward()"
        };
        let trace = Trace::begin(
            Some(p),
            activity::provider(p),
            format!("IPC · {}", activity::operation(action)),
        );
        request(
            p,
            "eval",
            json!({"expression":expression}),
            selected.as_deref(),
        )?;
        trace.success();
        return Ok(());
    }
    if p.engine != Engine::Camoufox || !matches!(action, "switch" | "new_tab" | "close_tab") {
        return interact(p, action, params, selected.as_deref());
    }
    // Camoufox CLI has named page owners. Never reuse the previous owner's
    // name for another page: that would erase its history and abandon the tab.
    if action == "new_tab" {
        let name = fresh_name();
        request(p, "open", json!({"url":"about:blank"}), Some(&name))?;
        *selected = Some(name);
        shortcuts::show(p, selected.as_deref())?;
        return Ok(());
    }
    let mut tabs = list_tabs(p, selected.as_deref())?;
    let index = tabs
        .iter()
        .position(|q| match params["tab"].as_str() {
            Some(name) => q.tab.as_deref() == Some(name),
            None => q.tab.is_none() && Some(q.index as u64) == params["index"].as_u64(),
        })
        .context(l::tab_gone())?;
    let owner = tabs[index].tab.clone().unwrap_or_else(fresh_name);
    if tabs[index].tab.is_none() || (action == "switch" && p.mode == Mode::Window) {
        request(p, "switch", json!({"index":index}), Some(&owner))?;
    }
    if action == "switch" {
        *selected = Some(owner);
        return Ok(());
    }
    let active = tabs[index].active;
    tabs.remove(index);
    // Keep the session alive when the last page is closed. Adopt unowned
    // popups first, since the CLI shuts down when the last named tab closes.
    if tabs.is_empty() {
        let name = fresh_name();
        request(p, "open", json!({"url":"about:blank"}), Some(&name))?;
        *selected = Some(name);
        shortcuts::show(p, selected.as_deref())?;
    } else if active || tabs.iter().all(|t| t.tab.is_none()) {
        let next = &tabs[index.min(tabs.len() - 1)];
        let name = next.tab.clone().unwrap_or_else(fresh_name);
        if next.tab.is_none() || p.mode == Mode::Window {
            request(p, "switch", json!({"index":next.index}), Some(&name))?;
        }
        *selected = Some(name);
    }
    request(p, "close", json!({}), Some(&owner))?;
    Ok(())
}

// Only numeric coordinates enter the fixed hit-test expression. No page
// content or pointer coordinates are recorded by the activity console.
pub fn pointer_move(p: &Profile, tab: Option<&str>, x: u32, y: u32) -> Result<String> {
    let cursor = if p.engine == Engine::Camoufox {
        let expression = format!(
            r#"(()=>{{
          const x={x},y={y},el=document.elementFromPoint(x,y);
          if(!el)return "default";
          const opts={{clientX:x,clientY:y,bubbles:true}};
          el.dispatchEvent(new MouseEvent("mousemove",opts));
          const cursor=getComputedStyle(el).cursor;
          return cursor==="auto"&&(el.isContentEditable||el.matches("input,textarea"))?"text":cursor;
        }})()"#
        );
        request(p, "eval", json!({"expression":expression}), tab)?["result"].take()
    } else {
        request(p, "mouse_move", json!({"x":x,"y":y}), tab)?["cursor"].take()
    };
    Ok(cursor
        .as_str()
        .unwrap_or_default()
        .chars()
        .take(40)
        .collect())
}

pub struct Frame {
    pub pixels: image::RgbaImage,
    pub url: String,
    pub tabs: Vec<Tab>,
    pub index: usize,
    pub tab: Option<String>,
}
pub fn frame(p: &Profile, selected: Option<&str>) -> Result<Frame> {
    let mut tabs = list_tabs(p, selected)?;
    ensure!(!tabs.is_empty(), l::no_page());
    let index = tabs
        .iter()
        .position(|t| t.active)
        .or_else(|| tabs.iter().position(|t| t.tab.is_some()))
        .unwrap_or(0);
    let active = &mut tabs[index];
    if p.engine == Engine::Camoufox && active.tab.is_none() {
        let name = fresh_name();
        request(p, "switch", json!({"index":index}), Some(&name))?;
        active.tab = Some(name);
    }
    active.active = true;
    let tab = active.tab.clone();
    let url = active.url.clone();
    let shot = request(p, "screenshot", json!({}), tab.as_deref())?;
    let raw = STANDARD.decode(shot["base64"].as_str().context(l::no_image())?)?;
    let pixels = image::load_from_memory(&raw)?.into_rgba8();
    Ok(Frame {
        pixels,
        url,
        tabs,
        index,
        tab,
    })
}
// Address an existing tab directly. Never switch focus to take a preview.
pub fn thumbnail(p: &Profile, tab: &str, detailed: bool) -> Result<image::RgbaImage> {
    let shot = request(
        p,
        "screenshot",
        json!({"preview":true,"tab":tab}),
        Some(tab),
    )?;
    if p.engine != Engine::Camoufox {
        // Old adapters ignore the requested tab. Do not silently duplicate the active frame.
        ensure!(shot["tab"].as_str() == Some(tab), l::unavailable_preview());
    }
    let raw = STANDARD.decode(shot["base64"].as_str().context(l::no_image())?)?;
    let pixels = image::load_from_memory(&raw)?;
    let (w, h) = if detailed { (1024, 640) } else { (560, 350) };
    if pixels.width() <= w && pixels.height() <= h {
        return Ok(pixels.into_rgba8());
    }
    Ok(pixels.thumbnail(w, h).into_rgba8())
}

pub fn interact(p: &Profile, action: &str, params: Value, tab: Option<&str>) -> Result<()> {
    if action == "open" {
        check_proxy(&p.proxy, Some(p))?;
    }
    request(p, action, params, tab)?;
    Ok(())
}

#[cfg(test)]
mod preferences {
    use super::*;
    #[test]
    fn extension_window_is_ephemeral_and_keeps_proxy() {
        for engine in [Engine::Camoufox, Engine::Firefox, Engine::Chrome] {
            let mut p = Profile::new("Test", engine, Mode::Inside, 0);
            p.proxy = "socks5://localhost:1080".to_string();
            let win = extension_window(p.clone()).unwrap();
            assert_eq!(win.mode, Mode::Window);
            assert_eq!(win.key(), p.key());
            assert_eq!(win.proxy, p.proxy);
            assert_eq!(win.url, engine.extension_store().unwrap());
            assert_eq!(p.mode, Mode::Inside);
            assert_ne!(win.url, p.url);
        }
    }
    #[test]
    fn extension_window_respects_profile_restrictions() {
        let mut p = Profile::new("Test", Engine::Camoufox, Mode::Inside, 0);
        p.external = true;
        assert!(extension_window(p.clone()).is_err());
        p.external = false;
        p.proxy_pending = true;
        assert!(extension_window(p.clone()).is_err());
        p.proxy_pending = false;
        p.engine = Engine::Obscura;
        assert!(extension_window(p).is_err());
    }
    #[test]
    fn old_libraries_keep_sound_enabled_and_mute_round_trips() {
        let mut lib: Library = serde_json::from_str(r#"{"profiles":[],"theme":2}"#).unwrap();
        assert!(!lib.muted);
        lib.muted = true;
        let loaded: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
        assert!(loaded.muted);
        assert_eq!(loaded.theme, 2);
    }
}
