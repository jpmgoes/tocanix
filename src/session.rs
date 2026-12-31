use crate::activity::{self, Trace};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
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
            Self::Window => "Janela",
            Self::Inside => "Embutido",
            Self::Headless => "Headless",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub engine: Engine,
    pub mode: Mode,
    pub url: String,
    pub proxy: String,
    pub color: usize,
    #[serde(default)]
    pub flags: String,
    #[serde(skip)]
    pub external: bool,
}
impl Profile {
    pub fn new(name: &str, engine: Engine, mode: Mode, color: usize) -> Self {
        Self {
            id: format!("cf-{}", &Uuid::new_v4().simple().to_string()[..16]),
            name: name.into(),
            engine,
            mode,
            color,
            proxy: String::new(),
            url: "about:blank".into(),
            flags: String::new(),
            external: false,
        }
    }
    pub fn key(&self) -> String {
        format!("{}:{}", self.engine.label(), self.id)
    }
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
            !self.name.trim().is_empty() && self.name.chars().count() <= 48,
            "Escolha um nome de 1 a 48 caracteres."
        );
        ensure!(
            self.id.starts_with("cf-")
                && self.id.len() == 19
                && self.id[3..].chars().all(|c| c.is_ascii_hexdigit()),
            "ID inválido."
        );
        ensure!(self.color < 6, "Cor inválida.");
        self.engine.settings(&self.flags)?;
        ensure!(
            self.engine.window() || self.mode != Mode::Window,
            "Este provedor não tem janela nativa."
        );
        ensure!(
            self.proxy.is_empty() || self.engine.proxy(),
            "Este provedor local não aceita proxy. Escolha outro provedor ou limpe o campo."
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
pub fn root() -> PathBuf {
    env::var_os("CAMOUFOX_APP_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").unwrap())
                .join("Library/Application Support/Camoufox App")
        })
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Library {
    #[serde(default)]
    pub muted: bool,
    pub profiles: Vec<Profile>,
    pub theme: usize,
}
impl Library {
    pub fn load() -> Result<Self> {
        fs::create_dir_all(root())?;
        fs::set_permissions(root(), fs::Permissions::from_mode(0o700))?;
        let path = root().join("profiles.json");
        if !path.exists() {
            let lib = Self {
                muted: false,
                theme: 0,
                profiles: vec![
                    Profile::new("Pessoal", Engine::Camoufox, Mode::Inside, 0),
                    Profile::new("Trabalho", Engine::Chrome, Mode::Window, 1),
                    Profile::new("Laboratório", Engine::Firefox, Mode::Headless, 2),
                ],
            };
            lib.save()?;
            return Ok(lib);
        }
        let lib: Self = serde_json::from_slice(&fs::read(path)?)?;
        ensure!(lib.theme < 3, "Tema inválido");
        for p in &lib.profiles {
            p.validate()?;
        }
        Ok(lib)
    }
    pub fn save(&self) -> Result<()> {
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
    let u = Url::parse(&s).context("Endereço inválido.")?;
    ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.username().is_empty()
            && u.password().is_none(),
        "Use HTTP ou HTTPS sem credenciais."
    );
    Ok(u.to_string())
}
fn proxy_url(s: &str) -> Result<()> {
    if s.is_empty() {
        return Ok(());
    }
    let u = Url::parse(s).context("Use http://servidor:porta ou https://servidor:porta.")?;
    ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.path() == "/"
            && u.query().is_none()
            && u.fragment().is_none()
            && !s.contains('@')
            && !s.contains('\\')
            && !s.contains(char::is_whitespace)
            && u.port() != Some(0),
        "Use proxy HTTP(S) sem caminho nem credenciais."
    );
    Ok(())
}
pub fn preflight(proxy: &str) -> Result<()> {
    check_proxy(proxy, None)
}
fn check_proxy(proxy: &str, p: Option<&Profile>) -> Result<()> {
    if proxy.is_empty() {
        return Ok(());
    }
    let mut trace = Trace::begin(p, "Proxy", "curl · CONNECT example.com:443 · HEAD /");
    proxy_url(proxy)?;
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
        .context("Não foi possível testar o proxy.")?;
    if out.stdout.starts_with(b"407:") {
        trace.detail("autenticação exigida");
    } else if !out.status.success() {
        trace.detail(match out.status.code() {
            Some(5 | 6) => "endereço não resolvido",
            Some(7) => "conexão recusada",
            Some(28) => "tempo esgotado",
            Some(60) => "certificado inválido",
            _ => "túnel ou destino indisponível",
        });
    }
    ensure!(
        out.status.success()
            && (out.stdout.starts_with(b"200:2") || out.stdout.starts_with(b"200:3")),
        "Proxy indisponível ou sem acesso HTTPS. A abertura foi bloqueada."
    );
    trace.success();
    Ok(())
}

pub(crate) fn bin(name: &str) -> Result<PathBuf> {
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
        .with_context(|| format!("Instale {name} para continuar."))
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
pub fn start(p: &Profile) -> Result<()> {
    ensure!(!p.external, "Esta sessão pertence ao terminal.");
    p.validate()?;
    let _guard = crate::provider::lock(p.engine, false)?;
    let install = crate::provider::installed(p.engine);
    ensure!(
        install.ready(),
        "Baixe {} na seção Provedores antes de abrir.",
        p.engine.provider()
    );
    let options = p.engine.options(&p.flags)?;
    if p.engine == Engine::CloakBrowser {
        ensure!(
            crate::provider::licensed(),
            "CloakBrowser requer ativação. Em Provedores, copie o comando de login."
        );
    }
    if matches!(
        p.engine,
        Engine::Chrome | Engine::BrowserUse | Engine::Skyvern
    ) {
        ensure!(
            PathBuf::from("/Applications/Google Chrome.app").is_dir(),
            "Instale o Google Chrome no Mac."
        );
    }
    check_proxy(&p.proxy, Some(p))?;
    ensure!(!p.live(), "A sessão já foi aberta em outro lugar.");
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
    if p.engine == Engine::Camoufox {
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
            cmd.args(["--proxy", &p.proxy]);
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
            bail!("Falha ao iniciar o Camoufox. Verifique camoufox-cli install e o perfil.");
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
            cmd.args(["-e", include_str!("bridge.cjs")]);
        }
        let mut child = cmd
            .current_dir(base)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        let config = json!({"install":install.dir,"options":options,"socket":socket,"dir":dir,"engine":p.engine,"mode":p.mode,"proxy":p.proxy});
        child
            .stdin
            .take()
            .unwrap()
            .write_all(config.to_string().as_bytes())?;
        let t = Instant::now();
        while !p.live() {
            if child.try_wait()?.is_some() {
                bail!(
                    "Falha ao iniciar {}. Verifique a instalação e o perfil.",
                    p.engine.label()
                )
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
                bail!("O navegador demorou para iniciar.")
            }
            thread::sleep(Duration::from_millis(75));
        }
        trace.success();
        thread::spawn(move || {
            let _ = child.wait();
        });
    }
    if p.url != "about:blank" {
        let result = rpc(p, "open", json!({"url":address(&p.url)?}));
        if result.is_err() && !p.proxy.is_empty() && check_proxy(&p.proxy, Some(p)).is_err() {
            let _ = rpc(p, "close", json!({}));
            bail!("O proxy parou de responder. A sessão foi encerrada.");
        }
        result.context("Perfil iniciado, mas a página inicial não carregou.")?;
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
fn request(p: &Profile, action: &str, params: Value, tab: Option<&str>) -> Result<Value> {
    let trace = (!matches!(action, "tabs" | "screenshot")).then(|| {
        Trace::begin(
            Some(p),
            activity::provider(p),
            format!("IPC · {}", activity::operation(action)),
        )
    });
    let sock = p.socket();
    ensure!(owned_socket(&sock), "Sessão encerrada.");
    let mut stream = UnixStream::connect(sock).context("Sessão desconectada.")?;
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
    let v: Value = serde_json::from_str(&line).context("Resposta incompleta do navegador.")?;
    ensure!(
        v["success"] == true,
        "O navegador não conseguiu concluir a operação."
    );
    if let Some(trace) = trace {
        trace.success();
    }
    Ok(v["data"].clone())
}
pub struct Frame {
    pub pixels: image::RgbaImage,
    pub url: String,
    pub tabs: usize,
    pub index: usize,
    pub tab: Option<String>,
}
pub fn frame(p: &Profile, selected: Option<&str>) -> Result<Frame> {
    let data = request(p, "tabs", json!({}), selected)?;
    let tabs = data["tabs"].as_array().context("Nenhuma aba disponível.")?;
    let active = tabs
        .iter()
        .find(|t| t["active"] == true)
        .or_else(|| tabs.first())
        .context("A sessão está sem páginas.")?;
    let tab = active["tab"].as_str().or(selected).map(String::from);
    let shot = request(p, "screenshot", json!({}), tab.as_deref())?;
    let raw = STANDARD.decode(shot["base64"].as_str().context("Sem imagem.")?)?;
    let pixels = image::load_from_memory(&raw)?.into_rgba8();
    Ok(Frame {
        pixels,
        url: active["url"].as_str().unwrap_or("").into(),
        tabs: tabs.len(),
        index: active["index"].as_u64().unwrap_or(0) as usize,
        tab,
    })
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
    fn old_libraries_keep_sound_enabled_and_mute_round_trips() {
        let mut lib: Library = serde_json::from_str(r#"{"profiles":[],"theme":2}"#).unwrap();
        assert!(!lib.muted);
        lib.muted = true;
        let loaded: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
        assert!(loaded.muted);
        assert_eq!(loaded.theme, 2);
    }
}
