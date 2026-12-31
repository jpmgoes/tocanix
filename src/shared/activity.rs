use crate::locale as l;
// Only structured descriptions cross this boundary. Browser payloads, stderr,
// user input, credentials, screenshots and addresses stay out of the console.
use crate::shared::{Engine, Profile};
use std::{
    process::Command,
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::Instant,
};

static SINK: OnceLock<SyncSender<Entry>> = OnceLock::new();
static SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, PartialEq)]
pub enum Status {
    Info,
    Running,
    Ok(u128),
    Error(u128),
}
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct Entry {
    pub id: u64,
    pub time: String,
    pub source: String,
    pub session: String,
    pub message: String,
    pub status: Status,
}
pub fn listen() -> Receiver<Entry> {
    let (tx, rx) = mpsc::sync_channel(1024);
    SINK.set(tx).expect("one activity console per application");
    rx
}
impl Entry {
    pub fn line(&self) -> String {
        format!(
            "{}  {}  {}  {}  {}",
            self.time,
            self.source,
            self.session,
            self.message,
            self.result()
        )
    }
    pub fn result(&self) -> String {
        match self.status {
            Status::Info => "".into(),
            Status::Running => l::executing().into(),
            Status::Ok(ms) => l::success(ms),
            Status::Error(ms) => l::failure(ms),
        }
    }
    pub fn publish(&self) {
        if let Some(sender) = SINK.get() {
            let _ = sender.try_send(self.clone());
        }
    }
}
fn entry(p: Option<&Profile>, source: &'static str, description: String, status: Status) -> Entry {
    let session = p
        .map(|p| {
            if p.external {
                use std::hash::{DefaultHasher, Hash, Hasher};
                let mut code = DefaultHasher::new();
                p.id.hash(&mut code);
                format!("Ext. {:04X}", code.finish() & 0xffff)
            } else {
                p.id.clone()
            }
        })
        .unwrap_or_default();
    Entry {
        id: SEQ.fetch_add(1, Ordering::Relaxed),
        time: chrono::Local::now().format("%H:%M:%S").to_string(),
        source: source.into(),
        session,
        message: description,
        status,
    }
}
pub fn note(p: Option<&Profile>, source: &'static str, description: impl Into<String>) {
    entry(p, source, description.into(), Status::Info).publish();
}
pub fn provider(p: &Profile) -> &'static str {
    if p.engine == Engine::Camoufox {
        "CLI"
    } else {
        p.engine.provider()
    }
}
// Format the actual argv, with a strict allowlist for printable values.
pub fn cli_command(cmd: &Command) -> String {
    let mut out = vec!["camoufox-cli".to_owned()];
    let mut previous = String::new();
    for arg in cmd.get_args().skip(1) {
        let arg = arg.to_string_lossy();
        let shown = match previous.as_str() {
            "--persistent" => l::hidden_profile(),
            "--proxy" => l::hidden(),
            "--session" => "<id>",
            _ => match arg.as_ref() {
                "--session" | "--persistent" | "--proxy" | "--headed" | "--json" | "--locale"
                | "--timeout" | "86400" | "--no-geoip" | "open" | "about:blank" => arg.as_ref(),
                _ => l::hidden(),
            },
        };
        out.push(shown.to_string());
        previous = arg.into_owned();
    }
    out.join(" ")
}
pub fn operation(action: &str) -> &'static str {
    match action {
        "press" => l::press_hidden(),
        "open" => l::open_hidden(),
        "mouse_click" => "mouse_click",
        "mouse_down" => "mouse_down",
        "mouse_up" => "mouse_up",
        "new_tab" => l::tab_new(),
        "close_tab" => l::tab_close(),
        "back" => "back",
        "forward" => "forward",
        "reload" => "reload",
        "scroll" => "scroll",
        "close" => "close",
        "switch" => "switch",
        "tabs" => "tabs",
        "screenshot" => "screenshot",
        _ => l::command(),
    }
}
pub struct Trace {
    item: Entry,
    started: Instant,
}
impl Trace {
    pub fn begin(p: Option<&Profile>, source: &'static str, message: impl Into<String>) -> Self {
        let item = entry(p, source, message.into(), Status::Running);
        item.publish();
        Self {
            item,
            started: Instant::now(),
        }
    }
    pub fn detail(&mut self, info: &'static str) {
        self.item.message.push_str(" · ");
        self.item.message.push_str(info);
    }
    pub fn success(mut self) {
        self.item.status = Status::Ok(self.started.elapsed().as_millis());
    }
}
impl Drop for Trace {
    fn drop(&mut self) {
        if self.item.status == Status::Running {
            self.item.status = Status::Error(self.started.elapsed().as_millis());
        }
        self.item.publish();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redacts_cli_and_payloads() {
        let mut cmd = Command::new("node");
        cmd.args([
            "/private/cli.js",
            "--json",
            "--session",
            "hidden",
            "--proxy",
            "http://private:8080",
            "--persistent",
            "/my/data",
            "open",
            "https://private/token",
        ]);
        let line = cli_command(&cmd);
        assert_eq!(
            line,
            "camoufox-cli --json --session <id> --proxy <oculto> --persistent <perfil> open <oculto>"
        );
        assert_eq!(operation("untrusted"), "comando");
    }
    #[test]
    fn tracks_result_on_the_same_row() {
        let rx = listen();
        let op = Trace::begin(None, "CLI", "open");
        op.success();
        let start = rx.recv().unwrap();
        let stop = rx.recv().unwrap();
        assert_eq!(start.id, stop.id);
        assert!(matches!(stop.status, Status::Ok(_)));
        drop(Trace::begin(None, "Proxy", "test"));
        assert_eq!(rx.recv().unwrap().status, Status::Running);
        assert!(matches!(rx.recv().unwrap().status, Status::Error(_)));
    }
}
