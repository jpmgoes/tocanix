use camoufox_app::session::*;
use serde_json::json;
use std::{process::Command, thread, time::Duration};

#[test]
fn validation() {
    for s in [
        "socks4://localhost:9000",
        "socks5://localhost",
        "socks5://localhost:0",
        "socks5://a:b@localhost:1080",
        "ssh://host:22",
        "https://test:x@host",
        "127.0.0.1",
        "http://test/path",
    ] {
        let mut p = Profile::new("Teste", Engine::Chrome, Mode::Headless, 0);
        p.proxy = s.into();
        assert!(p.validate().is_err());
    }
    assert!(address("file:///tmp/x").is_err());
    assert_eq!(address("example.com").unwrap(), "https://example.com/");
}
#[test]
fn proxy_blocks_all_engines() {
    for engine in [Engine::Camoufox, Engine::Chrome, Engine::Firefox] {
        let mut p = Profile::new("Teste", engine, Mode::Headless, 0);
        p.proxy = "http://127.0.0.1:1".into();
        assert!(
            start(&p)
                .unwrap_err()
                .to_string()
                .contains("Proxy indisponível")
        );
        assert!(!p.live());
    }
}
struct Running(Profile);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = rpc(&self.0, "close", json!({"force":true}));
    }
}
#[test]
#[ignore]
fn simultaneous() {
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let mut open = vec![];
    for engine in [Engine::Camoufox, Engine::Chrome, Engine::Firefox] {
        let p = Profile::new("Teste", engine, Mode::Inside, 0);
        println!("starting {engine:?}");
        start(&p).unwrap();
        open.push(Running(p.clone()));
        assert!(p.live());
        if engine == Engine::Camoufox {
            assert!(discover().iter().any(|q| q.id == p.id));
        }
        let f = frame(&p, None).unwrap();
        println!("frame {}×{}", f.pixels.width(), f.pixels.height());
        assert!(f.pixels.width() > 100);
        interact(&p, "mouse_click", json!({"x":50,"y":50}), None).unwrap();
        interact(&p, "press", json!({"key":"a"}), None).unwrap();
    }
    assert!(open.iter().all(|x| x.0.live()));
}
#[test]
#[ignore]
fn external() {
    let mut p = Profile::new("Externo", Engine::Camoufox, Mode::Headless, 0);
    p.external = true;
    let output = Command::new("camoufox-cli")
        .args([
            "--session",
            &p.id,
            "--tab",
            "extra",
            "--json",
            "open",
            "about:blank",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let q = discover().into_iter().find(|q| q.id == p.id).unwrap();
    let f = frame(&q, None).unwrap();
    assert_eq!(f.tab.as_deref(), Some("extra"));
    interact(&q, "close", json!({}), Some("extra")).unwrap();
    thread::sleep(Duration::from_secs(2));
    assert!(!q.live());
}

#[test]
fn rejects_a_responsive_proxy_that_denies_connect() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0; 1024];
        let count = stream.read(&mut buf).unwrap();
        assert!(buf[..count].starts_with(b"CONNECT example.com:443"));
        stream
            .write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 0\r\n\r\n")
            .unwrap();
    });
    assert!(preflight(&url).is_err());
    server.join().unwrap();
}

#[test]
#[ignore]
fn isolated_and_persistent() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while rx.try_recv().is_err() {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(Duration::from_millis(20));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut buf = [0; 2048];
            if stream.read(&mut buf).unwrap_or(0) > 0 {
                let _=stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
            }
        }
    });
    let mut first = Profile::new("A", Engine::Camoufox, Mode::Headless, 0);
    let mut second = Profile::new("B", Engine::Camoufox, Mode::Headless, 1);
    first.url = url.clone();
    second.url = url;
    let read = |p: &Profile| {
        rpc(
            p,
            "eval",
            json!({"expression":"localStorage.getItem('profile_test')"}),
        )
        .unwrap()["result"]
            .clone()
    };
    start(&first).unwrap();
    let a = Running(first.clone());
    rpc(
        &first,
        "eval",
        json!({"expression":"localStorage.setItem('profile_test','A')"}),
    )
    .unwrap();
    start(&second).unwrap();
    let _b = Running(second.clone());
    assert!(read(&second).is_null());
    assert_eq!(read(&first), "A");
    drop(a);
    thread::sleep(Duration::from_secs(2));
    start(&first).unwrap();
    let _a = Running(first.clone());
    assert_eq!(read(&first), "A");
    tx.send(()).unwrap();
    server.join().unwrap();
}

#[test]
fn socks5_validates_and_fails_closed() {
    for scheme in ["socks5", "socks5h"] {
        let mut p = Profile::new("Test", Engine::Camoufox, Mode::Inside, 0);
        p.proxy = format!("{scheme}://127.0.0.1:1");
        p.validate().unwrap();
        assert!(preflight(&p.proxy).is_err());
        assert!(start(&p).is_err());
        assert!(!p.live());
    }
}
#[test]
#[ignore = "Requires an explicit disposable home and a SOCKS5 proxy"]
fn socks5_browser() {
    let Some(proxy) = std::env::var("CAMOUFOX_TEST_SOCKS").ok() else {
        return;
    };
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    assert!(proxy.starts_with("socks5://"));
    preflight(&proxy).unwrap();
    let mut p = Profile::new("Test", Engine::Camoufox, Mode::Inside, 0);
    p.proxy = proxy;
    p.url = "https://example.com/".into();
    let running = Running(p);
    start(&running.0).unwrap();
    let screen = frame(&running.0, None).unwrap();
    assert!(screen.tabs[screen.index].title.contains("Example Domain"));
}

#[test]
#[ignore = "Uses a disposable Camoufox session"]
fn popup_has_its_own_live_preview() {
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let p = Profile::new("Preview", Engine::Camoufox, Mode::Inside, 0);
    start(&p).unwrap();
    let _guard = Running(p.clone());
    rpc(&p,"eval",json!({"expression":r#"(()=>{document.body.innerHTML='<a style="position:fixed;inset:0" href="about:blank" target="_blank">Open</a>'})()"#})).unwrap();
    rpc(&p, "mouse_click", json!({"x":80,"y":60})).unwrap();
    for _ in 0..30 {
        if list_tabs(&p, None).unwrap().len() > 1 {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let mut external = p.clone();
    external.external = true;
    let before = preview_tabs(&external, None).unwrap();
    assert_eq!(before.len(), 2);
    assert!(before[1].tab.is_none());
    let after = preview_tabs(&p, None).unwrap();
    assert_eq!(after.len(), 2);
    assert!(after[0].active);
    assert_ne!(after[0].tab, after[1].tab);
    assert!(thumbnail(&p, after[1].tab.as_deref().unwrap(), true).is_ok());
    assert_eq!(preview_tabs(&p, None).unwrap()[1].tab, after[1].tab);
}
