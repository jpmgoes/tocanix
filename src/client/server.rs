use super::*;
use anyhow::{Result, ensure};
use std::{fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf, process::Command};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Endpoint {
    pub remote: bool,
    pub host: String,
    pub path: String,
}
impl Default for Endpoint {
    fn default() -> Self {
        Self {
            remote: false,
            host: String::new(),
            path: "tocanix-server".into(),
        }
    }
}
impl Endpoint {
    fn file() -> PathBuf {
        session::data_root().join("desktop-server.json")
    }
    pub fn read() -> Result<Self> {
        let path = Self::file();
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
    fn save(&self) -> Result<()> {
        let path = Self::file();
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(uuid::Uuid::new_v4().to_string());
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&temp)?;
        f.write_all(&serde_json::to_vec(self)?)?;
        f.sync_all()?;
        fs::rename(temp, path)?;
        Ok(())
    }
    pub fn ssh(&self, mode: &str) -> Result<Command> {
        // Only the current or legacy server executable and a fixed mode reach the remote shell.
        ensure!(
            self.remote
                && self.host.len() <= 255
                && self.host.split('@').count() <= 2
                && self.host.split('@').all(|part| !part.is_empty()
                    && !part.starts_with('-')
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)))
                && ["tocanix-server", "camoufox-server"].iter().any(|name| {
                    self.path == *name
                        || (self.path.starts_with('/')
                            && self.path.rsplit('/').next() == Some(*name))
                })
                && self
                    .path
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"/_-.".contains(&b))
                && matches!(mode, "--remote-stdio" | "--cli-json"),
            l::ssh_invalid()
        );
        let mut cmd = Command::new("/usr/bin/ssh");
        cmd.args([
            "-T",
            "-a",
            "-x",
            "-oBatchMode=yes",
            "-oClearAllForwardings=yes",
            "-oStrictHostKeyChecking=yes",
            "-oConnectTimeout=7",
            "-oServerAliveInterval=10",
            "-oServerAliveCountMax=2",
            "--",
            &self.host,
            &self.path,
            mode,
        ]);
        Ok(cmd)
    }
}
pub struct Servers {
    pub visible: bool,
    pub busy: bool,
    pub current: Endpoint,
    pub remote: bool,
    pub host: InputBox,
    pub path: InputBox,
    pub status: Option<(bool, String)>,
}
impl Servers {
    pub fn new(current: Endpoint, failed: bool, w: &mut Window, cx: &mut Cx) -> Self {
        Self {
            visible: failed,
            busy: false,
            remote: current.remote,
            host: field(&current.host, l::ssh_hint(), w, cx),
            path: field(&current.path, "tocanix-server", w, cx),
            current,
            status: None,
        }
    }
    fn draft(&self, cx: &App) -> Endpoint {
        Endpoint {
            remote: self.remote,
            host: text(&self.host, cx),
            path: text(&self.path, cx),
        }
    }
}
pub struct Attempt {
    target: Endpoint,
    apply: bool,
    result: Result<(Arc<ipc::Connection>, Library), String>,
}
impl Desk {
    pub fn connect_to(&mut self, apply: bool, cx: &mut Cx) {
        if self.servers.busy {
            return;
        }
        if !self.pending.is_empty() || self.catalog.items.iter().any(|it| it.job.is_some()) {
            return self.warn(l::server_busy());
        }
        self.servers.busy = true;
        self.servers.status = None;
        let target = self.servers.draft(cx);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = ipc::open(&target).map_err(|e| e.to_string());
            let _ = tx.send(Event::Server(Box::new(Attempt {
                target,
                apply,
                result,
            })));
        });
    }
    pub fn connected(&mut self, attempt: Attempt, w: &mut Window, cx: &mut Cx) {
        let Attempt {
            target,
            apply,
            result,
        } = attempt;
        self.servers.busy = false;
        let (conn, library) = match result {
            Ok(res) => res,
            Err(msg) => {
                self.servers.status = Some((false, msg));
                return;
            }
        };
        if self.servers.draft(cx) != target || !self.servers.visible {
            return;
        }
        if !apply {
            self.servers.status = Some((true, l::server_ok(library.profiles.len())));
            return;
        }
        if target.save().is_err() {
            return self.warn(l::server_write());
        }
        // Discard the old event queue and the old server's view state together.
        self.home(w);
        self.board = Default::default();
        self.cursors = Default::default();
        self.last_tabs.clear();
        self.active.clear();
        self.pending.clear();
        self.logs.rows.clear();
        self.logs.frozen = None;
        self.logs.sync_list(true);
        self.matches = None;
        self.scanning = false;
        self.revision = None;
        (self.tx, self.rx) = mpsc::channel();
        ipc::activate(conn);
        self.read_only = false;
        self.lib = library;
        self.lib.language.activate();
        gpui_component::set_locale(self.lib.language.code());
        theme(self.lib.theme, w, cx);
        self.prev_theme = self.lib.theme;
        self.search.update(cx, |s, cx| {
            s.set_value("", w, cx);
            s.set_placeholder(l::search(), w, cx)
        });
        self.catalog = Catalog::new(w, cx);
        self.filter = 0;
        self.tags.reset();
        self.servers = Servers::new(target, false, w, cx);
        self.servers.visible = true;
        self.servers.status = Some((true, l::server_active(self.lib.profiles.len())));
        self.notice = None;
    }
}
#[cfg(test)]
mod tests {
    use super::Endpoint;
    #[test]
    fn ssh_arguments_are_literal() {
        let base = Endpoint {
            remote: true,
            host: "qa@node-1".into(),
            path: "/opt/app/tocanix-server".into(),
        };
        assert!(base.ssh("--remote-stdio").is_ok());
        assert!(
            Endpoint {
                path: "/opt/app/camoufox-server".into(),
                ..base.clone()
            }
            .ssh("--cli-json")
            .is_ok()
        );
        assert!(
            Endpoint {
                path: "/opt/app/other-tocanix-server".into(),
                ..base.clone()
            }
            .ssh("--cli-json")
            .is_err()
        );
        for host in ["-oProxyCommand=bad", "u@-a", "x\ny", "x;echo", "a b", "@"] {
            assert!(
                Endpoint {
                    host: host.into(),
                    ..base.clone()
                }
                .ssh("--remote-stdio")
                .is_err()
            );
        }
        assert!(
            Endpoint {
                path: "/bin/echo;bad/tocanix-server".into(),
                ..base
            }
            .ssh("--remote-stdio")
            .is_err()
        );
    }
}
