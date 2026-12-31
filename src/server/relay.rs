use crate::{
    locale as l,
    session::{bin, bridge_dir},
};
use anyhow::{Context, Result, ensure};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{fs::MetadataExt, process::CommandExt},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

pub(crate) struct Relay {
    child: Option<Child>,
    pub endpoint: String,
}
impl Relay {
    pub fn start(upstream: &str, socket: &Path) -> Result<Self> {
        let child = Command::new(bin("node")?)
            .current_dir(bridge_dir())
            .args(["--input-type=module", "-e", include_str!("socks.mjs")])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .context(l::relay_failed())?;
        let mut relay = Self {
            child: Some(child),
            endpoint: String::new(),
        };
        let child = relay.child.as_mut().unwrap();
        writeln!(
            child.stdin.as_mut().unwrap(),
            "{}",
            serde_json::json!({"upstream":upstream,"socket":socket})
        )?;
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut port = String::new();
            let _ = BufReader::new(stdout).read_line(&mut port);
            let _ = tx.send(port);
        });
        let port = rx
            .recv_timeout(Duration::from_secs(5))
            .context(l::relay_failed())?
            .trim()
            .parse::<u16>()
            .context(l::relay_failed())?;
        ensure!(port > 0, l::relay_failed());
        relay.endpoint = format!("http://127.0.0.1:{port}");
        Ok(relay)
    }
    pub fn attach(mut self, socket: &Path) -> Result<()> {
        let ino = std::fs::symlink_metadata(socket)?.ino();
        writeln!(self.child.as_mut().unwrap().stdin.take().unwrap(), "{ino}")?;
        let mut child = self.child.take().unwrap();
        thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}
impl Drop for Relay {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
