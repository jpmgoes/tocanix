use camoufox_app::{
    provider::{self, ALL},
    session::*,
};
use serde_json::json;

#[test]
fn badges_preserve_other_flags_and_values() {
    for e in ALL {
        let mut input = String::new();
        for k in e.allowed_flags() {
            input = e.toggle_flag(&input, k);
            assert!(e.flag_value(&input, k).is_some());
            e.settings(&input).unwrap();
        }
        assert_eq!(
            e.settings(&input).unwrap(),
            e.settings(e.example()).unwrap()
        );
        for k in e.allowed_flags() {
            input = e.toggle_flag(&input, k);
        }
        assert!(input.is_empty());
    }
    assert_eq!(
        Engine::Chrome.toggle_flag("--locale=fr-FR --slow-mo 14", "--slow-mo"),
        "--locale=fr-FR"
    );
    assert_eq!(
        Engine::Chrome.toggle_flag("--locale --color-scheme dark", "--locale"),
        "--color-scheme dark"
    );
    assert_eq!(
        Engine::Chrome.toggle_flag("--locale en-US", "--proxy"),
        "--locale en-US"
    );
}
struct Running(Profile);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = rpc(&self.0, "close", json!({"force":true}));
    }
}

#[test]
#[ignore = "Starts the available providers with disposable profiles"]
fn tab_lifecycle() {
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let mut failed = vec![];
    for engine in ALL.into_iter().chain([Engine::Firefox]) {
        if !provider::installed(engine).ready()
            || engine == Engine::CloakBrowser && !provider::licensed()
        {
            continue;
        }
        let result = (|| -> anyhow::Result<()> {
            let running = Running(Profile::new("test", engine, Mode::Inside, 0));
            let p = &running.0;
            start(p)?;
            let first = frame(p, None)?;
            let mut active = first.tab.clone();
            let n = first.tabs.len();
            let target = first.tabs[first.index].target();
            browser_command(p, "new_tab", json!({}), &mut active)?;
            let second = frame(p, active.as_deref())?;
            anyhow::ensure!(
                second.tabs.len() == n + 1 && second.tab != first.tab,
                "new tab"
            );
            let next = second.tabs[second.index].target();
            browser_command(p, "switch", target.clone(), &mut active)?;
            let switched = frame(p, active.as_deref())?;
            anyhow::ensure!(switched.tab == first.tab, "switch");
            pointer_move(p, switched.tab.as_deref(), 22, 24)?;
            browser_command(p, "close_tab", next, &mut active)?;
            let back = frame(p, active.as_deref())?;
            anyhow::ensure!(
                back.tabs.len() == n && back.tab == first.tab,
                "close background"
            );
            browser_command(p, "close_tab", target, &mut active)?;
            let blank = frame(p, active.as_deref())?;
            anyhow::ensure!(!blank.tabs.is_empty() && blank.tab != first.tab, "last tab");
            Ok(())
        })();
        println!("{engine:?} {result:?}");
        if result.is_err() {
            failed.push(engine);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
#[ignore = "Checks real browser hit testing on a local page"]
fn cursors_and_input() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
        time::Duration,
    };
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let (stop, rx) = std::sync::mpsc::channel::<()>();
    let server = thread::spawn(move || {
        while matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) {
            if let Ok((mut conn, _)) = listener.accept() {
                conn.set_read_timeout(Some(Duration::from_millis(500)))
                    .unwrap();
                let mut buf = [0; 1024];
                let _ = conn.read(&mut buf);
                let html = r#"<!doctype html><title>Ready</title><button style="position:absolute;inset:0 auto auto 0;width:100px;height:100px;cursor:pointer" onclick="location.hash='clicked';document.title='Clicked'">Click</button><input style="position:absolute;left:120px;top:0;width:150px;height:100px;cursor:text">"#;
                let _ = write!(
                    conn,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html.len(),
                    html
                );
            } else {
                thread::sleep(Duration::from_millis(8));
            }
        }
    });
    for engine in [Engine::Camoufox, Engine::Chrome, Engine::Firefox] {
        let mut profile = Profile::new("cursor", engine, Mode::Inside, 0);
        profile.url = url.clone();
        let running = Running(profile);
        let p = &running.0;
        start(p).unwrap();
        let screen = frame(p, None).unwrap();
        let name = screen.tab.as_deref();
        assert_eq!(
            pointer_move(p, name, 40, 40).unwrap(),
            "pointer",
            "{engine:?}"
        );
        assert_eq!(
            pointer_move(p, name, 185, 40).unwrap(),
            "text",
            "{engine:?}"
        );
        let click = json!({"x":40,"y":40,"count":1});
        if engine == Engine::Camoufox {
            interact(p, "mouse_click", click, name).unwrap();
        } else {
            interact(p, "mouse_down", click.clone(), name).unwrap();
            interact(p, "mouse_up", click, name).unwrap();
        }
        let updated = frame(p, name).unwrap();
        assert_eq!(updated.tabs[updated.index].title, "Clicked", "{engine:?}");
        assert!(updated.url.ends_with("#clicked"));
        let mut current = updated.tab.clone();
        browser_command(p, "new_tab", json!({}), &mut current).unwrap();
        browser_command(
            p,
            "switch",
            updated.tabs[updated.index].target(),
            &mut current,
        )
        .unwrap();
        browser_command(p, "back", json!({}), &mut current).unwrap();
        let mut previous = frame(p, current.as_deref()).unwrap();
        for _ in 0..10 {
            if previous.url == url {
                break;
            }
            thread::sleep(Duration::from_millis(50));
            previous = frame(p, current.as_deref()).unwrap();
        }
        assert_eq!(previous.url, url, "{engine:?} back");
    }
    stop.send(()).unwrap();
    server.join().unwrap();
}
