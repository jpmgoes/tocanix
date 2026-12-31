//! Agent events are best-effort datagrams to attached dashboards. No cursor
//! history, keys, addresses, or page data are written to the event channel.
use anyhow::{Context, Result, bail, ensure};
use camoufox_app::{
    locale as l,
    session::{self, Engine, Library, Profile},
    shared::{AgentEvent, protocol::Reply},
};
use serde_json::{Value, json};
use std::{fs, os::unix::net::UnixDatagram, path::PathBuf, thread, time::Duration};

pub struct Listener(PathBuf);
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
pub fn listen() -> Result<Listener> {
    let dir = session::root();
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let path = dir.join(format!("cursor-{}.sock", std::process::id()));
    if path.exists() {
        fs::remove_file(&path)?;
    }
    let socket = UnixDatagram::bind(&path)?;
    thread::spawn(move || {
        let mut data = [0u8; 2048];
        while let Ok(n) = socket.recv(&mut data) {
            if let Ok(e) = serde_json::from_slice::<AgentEvent>(&data[..n])
                && e.valid()
            {
                super::emit(Reply::Agent(e), &[]);
            }
        }
    });
    Ok(Listener(path))
}
fn publish(event: AgentEvent) {
    let Ok(sock) = UnixDatagram::unbound() else {
        return;
    };
    let _ = sock.set_nonblocking(true);
    let Ok(data) = serde_json::to_vec(&event) else {
        return;
    };
    for file in fs::read_dir(session::root())
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = file.file_name();
        let Some(pid) = name
            .to_str()
            .and_then(|s| s.strip_prefix("cursor-"))
            .and_then(|s| s.strip_suffix(".sock"))
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if pid > 1 {
            let _ = sock.send_to(&data, file.path());
        }
    }
}
fn dispatch(p: &Profile, tab: &str, op: &str, params: Value) -> Result<Value> {
    if p.engine == Engine::Camoufox {
        match op {
            "inspect" => Ok(session::query(
                p,
                "eval",
                json!({"expression":include_str!("inspect.js")}),
                tab,
            )?["result"]
                .take()),
            "move" => {
                session::pointer_move(
                    p,
                    Some(tab),
                    params["x"].as_u64().unwrap() as u32,
                    params["y"].as_u64().unwrap() as u32,
                )?;
                Ok(Value::Null)
            }
            "click" => session::query(p, "mouse_click", params, tab),
            _ => session::query(p, op, params, tab),
        }
    } else {
        // A legacy bridge rejects this operation instead of acting on the front tab.
        session::query(p, "agent", json!({"tab":tab,"op":op,"args":params}), tab)
    }
}

pub fn run(id: &str, args: &[String]) -> Result<Value> {
    let lib = Library::load()?;
    let p = lib
        .profiles
        .iter()
        .find(|p| p.id == id)
        .context(l::id_invalid())?;
    ensure!(p.live(), l::session_closed());
    if args == ["tabs"] {
        return Ok(
            json!({"tabs":session::preview_tabs(p,None)?.iter().map(|t|json!({"tab":t.tab,"index":t.index,"active":t.active})).collect::<Vec<_>>()}),
        );
    }
    if args == ["new"] {
        let mut tab = None;
        if p.engine == Engine::Camoufox {
            session::browser_command(p, "new_tab", json!({}), &mut tab)?;
        } else {
            tab = session::rpc(p, "agent_new", json!({}))?["tab"]
                .as_str()
                .map(str::to_owned);
        }
        return Ok(json!({"tab":tab.context(l::tab_gone())?}));
    }
    let [tab, name, color, op, rest @ ..] = args else {
        bail!(l::agent_usage())
    };
    let mut event = AgentEvent {
        profile: p.key(),
        tab: tab.clone(),
        name: name.clone(),
        color: session::parse_color(color)?,
        point: None,
        action: op.clone(),
    };
    ensure!(event.valid(), l::agent_usage());
    ensure!(
        session::list_tabs(p, Some(tab))?
            .iter()
            .any(|q| q.tab.as_deref() == Some(tab)),
        l::tab_gone()
    );
    match (op.as_str(), rest) {
        ("inspect", []) => return dispatch(p, tab, op, json!({})),
        ("move" | "click", [x, y]) => {
            let x = x.parse::<u32>().context(l::agent_usage())?;
            let y = y.parse::<u32>().context(l::agent_usage())?;
            let view = dispatch(p, tab, "inspect", json!({}))?;
            let w = view["width"].as_u64().context(l::no_page())?;
            let h = view["height"].as_u64().context(l::no_page())?;
            ensure!((x as u64) < w && (y as u64) < h, l::agent_usage());
            event.point = Some([x as f32 / w as f32, y as f32 / h as f32]);
            dispatch(p, tab, op, json!({"x":x,"y":y}))?;
        }
        ("open", [url]) => {
            session::preflight(&p.proxy)?;
            dispatch(p, tab, op, json!({"url":session::address(url)?}))?;
        }
        ("type", [s]) => {
            ensure!(
                !s.is_empty() && s.chars().count() <= 256 && !s.contains(char::is_control),
                l::agent_usage()
            );
            if p.engine == Engine::Camoufox {
                for ch in s.chars() {
                    dispatch(p, tab, "press", json!({"key":ch.to_string()}))?;
                    thread::sleep(Duration::from_millis(35));
                }
            } else {
                dispatch(p, tab, "type", json!({"text":s}))?;
            }
        }
        ("press", [key]) => {
            ensure!(
                key.len() <= 48 && !key.contains(char::is_control),
                l::agent_usage()
            );
            dispatch(p, tab, op, json!({"key":key}))?;
        }
        ("scroll", [amount]) => {
            let n = amount.parse::<i32>().context(l::agent_usage())?;
            ensure!((-4000..=4000).contains(&n), l::agent_usage());
            dispatch(
                p,
                tab,
                op,
                json!({"amount":n.abs(),"direction":if n<0{"up"}else{"down"}}),
            )?;
        }
        ("release", []) => {}
        _ => bail!(l::agent_usage()),
    }
    publish(event);
    Ok(json!({"ok":true,"tab":tab,"action":op}))
}
