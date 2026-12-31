use camoufox_app::shared::{
    protocol::{self, Reply, Request},
    *,
};
use serde_json::{Value, json};
use std::{
    io::BufReader,
    path::PathBuf,
    process::{Child, ChildStdout, Command, Stdio},
};

struct Service {
    child: Child,
    reader: BufReader<ChildStdout>,
    dir: PathBuf,
    logs: usize,
    agents: Vec<AgentEvent>,
}
impl Service {
    fn new() -> Self {
        let dir = PathBuf::from("/tmp").join(format!("srv-{}", uuid::Uuid::new_v4()));
        let mut child = Command::new(env!("CARGO_BIN_EXE_camoufox-server"))
            .env("CAMOUFOX_APP_HOME", &dir)
            .arg("--stdio")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            reader,
            dir,
            logs: 0,
            agents: vec![],
        }
    }
    fn call(&mut self, request: Request) -> (Value, Option<image::RgbaImage>) {
        protocol::write(self.child.stdin.as_mut().unwrap(), &(1, request), &[]).unwrap();
        loop {
            match protocol::read(&mut self.reader).unwrap() {
                Reply::Log(_) => self.logs += 1,
                Reply::Agent(e) => self.agents.push(e),
                Reply::Data(1, value) => return (value, None),
                Reply::Image(1, value, w, h) => {
                    return (
                        value,
                        Some(protocol::pixels(&mut self.reader, w, h).unwrap()),
                    );
                }
                Reply::Failure(_, msg) => panic!("{msg}"),
                _ => panic!("Unexpected reply"),
            }
        }
    }
    fn scan(&mut self, revision: Option<protocol::Revision>) -> protocol::Snapshot {
        serde_json::from_value(self.call(Request::Scan(revision)).0).unwrap()
    }
    fn library(&mut self) -> Library {
        serde_json::from_value(self.call(Request::Load).0).unwrap()
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
#[test]
fn unchanged_scans_skip_the_library_but_observe_session_changes() {
    use std::os::unix::net::UnixListener;
    let mut service = Service::new();
    let profile = service.library().profiles[2].clone();
    let first = service.scan(None);
    assert_eq!(first.changed.unwrap().len(), 3);
    let token = Some(first.revision);
    let socket =
        UnixListener::bind(service.dir.join(format!("{}-Firefox.sock", profile.id))).unwrap();
    let active = service.scan(token);
    assert!(active.changed.is_none());
    assert!(active.running.contains(&profile));
    drop(socket);
    let stopped = service.scan(token);
    assert!(stopped.changed.is_none());
    assert!(!stopped.running.contains(&profile));
    let output = Command::new(env!("CARGO_BIN_EXE_camoufox-server"))
        .env("CAMOUFOX_APP_HOME", &service.dir)
        .args(["profile", "create", "--name", "New from CLI"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let changed = service.scan(token);
    assert_ne!(first.revision, changed.revision);
    assert_eq!(
        changed.changed.unwrap().last().unwrap().name,
        "New from CLI"
    );
    assert!(service.scan(Some(changed.revision)).changed.is_none());
}

#[test]
fn layout_is_per_profile_and_preserves_cli_writes() {
    let mut s = Service::new();
    let first = s.library().profiles[0].clone();
    assert!(!first.tab_grid);
    let output = Command::new(env!("CARGO_BIN_EXE_camoufox-server"))
        .env("CAMOUFOX_APP_HOME", &s.dir)
        .args(["profile", "create", "--name", "test", "--layout", "grid"])
        .output()
        .unwrap();
    assert!(output.status.success());
    s.call(Request::Layout(first.key(), true));
    let lib = s.library();
    assert_eq!(lib.profiles.len(), 4);
    assert_eq!(
        lib.profiles.iter().map(|p| p.tab_grid).collect::<Vec<_>>(),
        [true, false, false, true]
    );
    s.call(Request::Layout(first.key(), false));
    assert_eq!(s.library().profiles[0], first);
}
#[test]
#[ignore = "Uses real browsers with disposable data"]
fn independent_thumbnails_do_not_change_selection() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            thread::spawn(move || {
                let mut b = [0; 1024];
                let _ = stream.read(&mut b);
                let color = if b.starts_with(b"GET /a ") {
                    "red"
                } else {
                    "blue"
                };
                let html = format!("<title>{color}</title><body style='background:{color}'>");
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html.len(),
                    html
                );
            });
        }
    });
    let mut s = Service::new();
    for engine in [Engine::Camoufox, Engine::Chrome, Engine::Firefox] {
        let mut p = Profile::new(&format!("{engine:?}"), engine, Mode::Inside, 1);
        p.url = format!("{url}/a");
        s.library();
        s.call(Request::Save(p.clone(), Box::new(None)));
        s.call(Request::Start(p.clone()));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert!(s.scan(None).running.contains(&p));
            let (meta, frame) = s.call(Request::Frame(p.clone(), None));
            assert!(frame.is_some());
            let first = meta[0][meta[1].as_u64().unwrap() as usize]["tab"]
                .as_str()
                .unwrap()
                .to_owned();
            let current = serde_json::from_value(
                s.call(Request::Command(
                    p.clone(),
                    "new_tab".into(),
                    json!({}),
                    Some(first.clone()),
                ))
                .0,
            )
            .unwrap();
            s.call(Request::Command(
                p.clone(),
                "open".into(),
                json!({"url":format!("{url}/b")}),
                current,
            ));
            let (data, _) = s.call(Request::Tabs(p.clone(), None));
            let tabs: Vec<Tab> = serde_json::from_value(data).unwrap();
            let second = tabs
                .iter()
                .find(|t| t.title == "blue")
                .unwrap()
                .tab
                .clone()
                .unwrap();
            let agent = |tab: &str, action: &[&str]| {
                Command::new(env!("CARGO_BIN_EXE_camoufox-server"))
                    .env("CAMOUFOX_APP_HOME", &s.dir)
                    .args(["agent", &p.id, tab, "Luna", "#BC70FF"])
                    .args(action)
                    .output()
                    .unwrap()
            };
            let moved = agent(&first, &["move", "40", "60"]);
            assert!(moved.status.success(), "{engine:?} {:?}", moved.stderr);
            let info = agent(&second, &["inspect"]);
            assert_eq!(
                serde_json::from_slice::<Value>(&info.stdout).unwrap()["title"],
                "blue"
            );
            assert!(
                !agent("missing-tab", &["click", "20", "30"])
                    .status
                    .success()
            );
            assert!(!agent(&first, &["click", "99999", "30"]).status.success());
            for (name, channel) in [(&first, 0), (&second, 2)] {
                let im = s
                    .call(Request::Thumbnail(p.clone(), name.clone(), channel == 0))
                    .1
                    .unwrap();
                let max_width = if channel == 0 { 1024 } else { 560 };
                assert!(im.width() <= max_width);
                if channel == 0 {
                    assert!(im.width() > 560);
                }
                let px = im.get_pixel(im.width() / 2, im.height() / 2);
                assert!(
                    px[channel] > 230 && px[2 - channel] < 25,
                    "{engine:?} {px:?}"
                );
            }
            let (after, _) = s.call(Request::Tabs(p.clone(), Some(second.clone())));
            let tabs: Vec<Tab> = serde_json::from_value(after).unwrap();
            assert_eq!(
                tabs.iter().find(|t| t.active).unwrap().tab.as_ref(),
                Some(&second)
            );
            assert!(s.logs > 0);
            assert_eq!(s.agents.len(), 1);
            let event = s.agents.pop().unwrap();
            assert_eq!(event.profile, p.key());
            assert_eq!(event.tab, first);
            assert_eq!(event.name, "Luna");
            assert_eq!(event.action, "move");
            assert_eq!(event.color, 0xbc70ff);
            assert!(event.point.unwrap().iter().all(|n| *n > 0.0 && *n < 1.0));
        }));
        s.call(Request::Stop(p));
        if let Err(e) = result {
            std::panic::resume_unwind(e);
        }
    }
}

#[test]
fn remote_transport_negotiates_server_version() {
    let mut s = Service::new();
    let (version, _) = s.call(Request::Hello);
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}
