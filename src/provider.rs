//! A slot belongs to one provider. Only the atomic selection file is mutable
//! during upgrades, so a failed download never replaces a working install.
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
            Camoufox => "Camoufox CLI",
            Chrome | Firefox => "Playwright",
            BrowserUse => "Browser Use",
            Crawl4AI => "Crawl4AI",
            Obscura => "Obscura",
            CloakBrowser => "CloakBrowser",
            Skyvern => "Skyvern",
        }
    }
    pub fn browser(self) -> &'static str {
        match self {
            Camoufox | Firefox => "Firefox",
            Chrome | BrowserUse | Skyvern => "Chrome",
            Crawl4AI | CloakBrowser => "Chromium",
            Obscura => "Obscura",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Camoufox => "Camoufox",
            Chrome => "Chrome",
            Firefox => "Firefox",
            BrowserUse => "BrowserUse",
            _ => self.provider(),
        }
    }
    pub fn display(self) -> &'static str {
        match self {
            Camoufox => "Firefox · Camoufox",
            Chrome => "Chrome · Playwright",
            Firefox => "Firefox · Playwright",
            BrowserUse => "Chrome · Browser Use",
            Crawl4AI => "Chromium · Crawl4AI",
            CloakBrowser => "Chromium · CloakBrowser",
            Obscura => "Obscura · CDP",
            Skyvern => "Chrome · Skyvern",
        }
    }
    pub fn proxy(self) -> bool {
        !matches!(self, BrowserUse | Skyvern)
    }
    pub fn window(self) -> bool {
        self != Obscura
    }
    pub fn about(self) -> &'static str {
        match self {
            Camoufox => {
                "Firefox pelo camoufox-cli. Detecta sessões do terminal. Tempo ocioso em segundos e idioma por perfil."
            }
            Chrome | Firefox => {
                "Chrome instalado no Mac ou Firefox do Playwright. O pacote gerenciado inclui o Firefox. Atraso em milissegundos."
            }
            BrowserUse => {
                "Inicializador local do Browser Use com Chrome do Mac. Sem agente de IA, nuvem ou proxy local. Tamanho em pixels."
            }
            Crawl4AI => {
                "Chromium próprio via BrowserManager. Sessões persistentes com tamanho de página e opção de bloquear downloads."
            }
            Obscura => {
                "Motor headless em Rust via CDP. Sem janela nativa. A prévia é experimental e alguns sites podem renderizar de forma diferente."
            }
            CloakBrowser => {
                "SDK local para Chromium. O motor é baixado no primeiro uso e requer uma licença do fornecedor. O cache da licença é externo."
            }
            Skyvern => {
                "Inicializador local do pacote Skyvern com Chrome do Mac. Sem nuvem, API paga ou proxy local. O subperfil fica na pasta isolada."
            }
        }
    }
    pub fn example(self) -> &'static str {
        match self {
            Camoufox => "--timeout 3600 --locale pt-BR",
            Chrome | Firefox => "--slow-mo 50 --locale pt-BR --color-scheme dark",
            BrowserUse => "--viewport 1280x800 --slow-mo 50",
            Crawl4AI => "--viewport 1280x800 --accept-downloads false",
            Obscura => "--max-connections 8 --quiet",
            CloakBrowser => "--locale pt-BR --slow-mo 50",
            Skyvern => "--profile-directory Default --slow-mo 50",
        }
    }
    pub fn reference(self) -> &'static str {
        match self {
            Camoufox => "--timeout 60–86400  ·  --locale pt-BR ou en-US",
            Chrome | Firefox => {
                "--slow-mo 0–1000  ·  --locale pt-BR  ·  --color-scheme dark ou light"
            }
            BrowserUse => "--viewport 480x320 a 2560x1600  ·  --slow-mo 0–1000 ms",
            Crawl4AI => "--viewport 480x320 a 2560x1600  ·  --accept-downloads true ou false",
            Obscura => "--max-connections 1–64  ·  --quiet reduz mensagens do motor",
            CloakBrowser => "--locale pt-BR ou en-US  ·  --slow-mo 0–1000 ms",
            Skyvern => "--profile-directory Default ou nome simples  ·  --slow-mo 0–1000 ms",
        }
    }
    pub fn settings(self, flags: &str) -> Result<Value> {
        ensure!(flags.len() <= 240, "Use até 240 caracteres nas opções.");
        let mut args = flags.split_whitespace();
        let mut values = json!({});
        while let Some(token) = args.next() {
            let (k, inline) = token
                .split_once('=')
                .map_or((token, None), |(a, b)| (a, Some(b)));
            ensure!(
                self.example().split_whitespace().any(|x| x == k) && k.starts_with("--"),
                "Opção fora da lista permitida para {}.",
                self.provider()
            );
            let key = &k[2..];
            ensure!(values.get(key).is_none(), "Opção repetida.");
            if k == "--quiet" {
                ensure!(inline.is_none(), "--quiet não recebe valor.");
                values[key] = json!(true);
                continue;
            }
            let val = inline
                .or_else(|| args.next())
                .context("Falta o valor de uma opção.")?;
            let num = |s: &str, lo, hi| -> Result<u32> {
                s.parse::<u32>()
                    .ok()
                    .filter(|n| (lo..=hi).contains(n))
                    .context("Número fora da faixa permitida.")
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
                    let (a, b) = val
                        .split_once('x')
                        .context("Tamanho esperado em largura x altura, sem espaços.")?;
                    json!({"width":num(a,480,2560)?,"height":num(b,320,1600)?})
                }
                _ => bail!("Valor inválido para {k}."),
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
            "Terminal",
        ),
        Chrome | Firefox => (
            session::bridge_dir().join("node_modules/playwright-core/package.json"),
            "Incluído",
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
        origin: "Do app",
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
        .args(["-q", "-fsS", "--max-time", "16", "--retry", "1", &url])
        .output()?;
    ensure!(
        out.status.success(),
        "Não foi possível consultar a versão de {}.",
        e.provider()
    );
    let j: Value = serde_json::from_slice(&out.stdout)?;
    let mut digest = "";
    let raw = match e {
        BrowserUse | Crawl4AI | Skyvern => j["info"]["version"].as_str(),
        Obscura => {
            let name = format!("obscura-{}-macos.tar.gz", env::consts::ARCH);
            digest = j["assets"]
                .as_array()
                .and_then(|a| a.iter().find(|a| a["name"] == name))
                .and_then(|a| a["digest"].as_str())
                .context("Binário do Obscura sem SHA-256 para este Mac.")?;
            j["tag_name"].as_str()
        }
        _ => j["version"].as_str(),
    }
    .context("Versão não encontrada.")?
    .trim_start_matches('v');
    ensure!(
        !raw.is_empty() && raw.len() < 64 && raw.split('.').all(|p| p.parse::<u32>().is_ok()),
        "Versão não estável."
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
    .context("O provedor está ocupado.")?;
    Ok(file)
}
pub fn change(e: Engine, remove: bool, mut report: impl FnMut(String)) -> Result<()> {
    let _guard = lock(e, true)?;
    let lib = Library::load()?;
    ensure!(
        !lib.profiles
            .iter()
            .any(|p| p.engine.group() == e.group() && p.live()),
        "Encerre as sessões deste provedor antes de alterá-lo."
    );
    let current = installed(e);
    let trace = Trace::begin(
        None,
        e.provider(),
        if remove {
            "Remover do app"
        } else {
            "Instalar em pasta isolada"
        },
    );
    let next = if remove {
        Selection::default()
    } else {
        report("Consultando versão".into());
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
            let mut last = String::from("Preparando pacote");
            for line in BufReader::new(child.stdout.take().unwrap())
                .lines()
                .map_while(Result::ok)
            {
                activity::note(None, e.provider(), &line);
                report(line.clone());
                last = line;
            }
            ensure!(
                child.wait()?.success(),
                "Falha na etapa “{last}”. Verifique a rede e os requisitos."
            );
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
        fs::remove_dir_all(dir)
            .context("Pacote desativado, mas a pasta anterior ficou no disco.")?;
    }
    trace.success();
    Ok(())
}
pub fn restore(e: Engine) -> Result<()> {
    let _guard = lock(e, true)?;
    ensure!(
        !installed(e).ready() && fallback(e).is_some(),
        "Instalação de origem indisponível."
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
