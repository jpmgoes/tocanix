use camoufox_app::{provider::*, session::*};
use serde_json::json;
#[test]
fn settings_are_typed() {
    for e in ALL {
        assert!(e.settings(e.example()).is_ok());
        for invalid in [
            "--proxy http://localhost",
            "--user-data-dir /tmp",
            "--remote-debugging-port 1",
            "--locale $(date)",
            "--quiet; touch",
            "--timeout 0",
            "--max-connections 200",
            "--viewport 99x99",
            "--slow-mo 30 --slow-mo 1",
        ] {
            assert!(e.settings(invalid).is_err(), "{e:?} {invalid}");
        }
    }
}
#[test]
fn unsupported_combinations_block_launch() {
    for e in ALL {
        let mut p = Profile::new("x", e, Mode::Window, 0);
        assert_eq!(p.validate().is_ok(), e.window());
        p.mode = Mode::Headless;
        p.proxy = "http://localhost:1".into();
        assert_eq!(p.validate().is_ok(), e.proxy());
    }
}
#[test]
#[ignore = "Runs each installed provider in an isolated test directory"]
fn smoke() {
    assert!(std::env::var_os("CAMOUFOX_APP_HOME").is_some());
    let mut failed = vec![];
    for e in ALL.into_iter().chain([Engine::Firefox]) {
        if !installed(e).ready() || e == Engine::CloakBrowser && !licensed() {
            continue;
        }
        let mut p = Profile::new("smoke", e, Mode::Inside, 0);
        p.flags = e.example().to_string();
        let r = (|| -> anyhow::Result<()> {
            start(&p)?;
            let f = frame(&p, None)?;
            assert!(f.pixels.width() > 100);
            interact(&p, "mouse_click", json!({"x":20,"y":20}), None)?;
            interact(&p, "press", json!({"key":"a"}), None)?;
            Ok(())
        })();
        println!("{e:?} {r:?}");
        if p.live() {
            rpc(&p, "close", json!({})).unwrap();
        }
        if r.is_err() {
            failed.push(e);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
#[ignore = "Downloads packages. Requires a fresh disposable test home."]
fn lifecycle() {
    use Engine::*;
    let base = root();
    if std::env::var_os("CF_LIFECYCLE_CHILD").is_none() {
        let temp =
            std::path::Path::new("/tmp").join(format!("cf-lifecycle.{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&temp).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "lifecycle", "--ignored", "--nocapture"])
            .env("CAMOUFOX_APP_HOME", &temp)
            .env("CF_LIFECYCLE_CHILD", "1")
            .status()
            .unwrap();
        assert!(result.success());
        std::fs::remove_dir_all(temp).unwrap();
        return;
    }
    assert_eq!(base.parent(), Some(std::path::Path::new("/tmp")));
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("cf-lifecycle.")
    );
    assert_eq!(std::fs::read_dir(&base).unwrap().count(), 0);
    let _lib = Library::load().unwrap();
    let original = std::fs::read(base.join("profiles.json")).unwrap();
    for e in [Chrome, Camoufox] {
        let before = installed(e).version;
        change(e, true, |_| {}).unwrap();
        assert!(!installed(e).ready());
        restore(e).unwrap();
        assert_eq!(before, installed(e).version);
    }
    let e = BrowserUse;
    e.save_defaults("--slow-mo 250").unwrap();
    assert_eq!(e.options("--slow-mo=10").unwrap()["slow-mo"], 10);
    let mut steps = Vec::new();
    change(e, false, |s| steps.push(s)).unwrap();
    assert!(
        steps
            .iter()
            .any(|step| step == camoufox_app::locale::stage_python_env())
    );
    assert_eq!(
        steps.last().unwrap(),
        camoufox_app::locale::stage_validated()
    );
    let old = installed(e).dir.unwrap();
    assert!(old.exists());
    let guard = lock(e, false).unwrap();
    assert!(change(e, true, |_| {}).is_err());
    drop(guard);
    change(e, false, |s| println!("{s}")).unwrap();
    assert!(!old.exists());
    let new = installed(e).dir.unwrap();
    assert!(new.exists());
    change(e, true, |_| {}).unwrap();
    assert!(!new.exists() && !installed(e).ready());
    assert_eq!(e.defaults(), "--slow-mo 250");
    assert_eq!(original, std::fs::read(base.join("profiles.json")).unwrap());
}

// Keep registry availability independent of the real installer test.
#[test]
#[ignore = "Queries live npm, PyPI and GitHub release metadata"]
fn registry_versions() {
    for e in ALL {
        println!("{} {:?}", e.provider(), latest(e).unwrap().0);
    }
}
