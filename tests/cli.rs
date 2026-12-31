use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output, Stdio},
};
use tocanix::session::{Library, TONES};
struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("cf-{}", uuid::Uuid::new_v4())))
    }
    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tocanix"));
        cmd.env("TOCANIX_HOME", &self.0).arg("profile");
        cmd
    }
    fn library(&self) -> Library {
        serde_json::from_slice(&fs::read(self.0.join("profiles.json")).unwrap()).unwrap()
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn success(result: Output) -> Value {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
#[test]
fn persistent_profile_and_private_output() {
    let env = Sandbox::new();
    let result = success(
        env.command()
            .args([
                "create",
                "--name",
                "  Projeto Novo  ",
                "--engine",
                "firefox",
                "--mode",
                "headless",
                "--color",
                "#0034bb",
                "--url",
                "example.org/test",
                "--flags",
                "--locale pt-BR",
                "--proxy",
                "http://localhost:8123",
            ])
            .output()
            .unwrap(),
    );
    let list = success(env.command().arg("list").output().unwrap());
    assert_eq!(list["profiles"][3], result["profile"]);
    assert_eq!(list["profiles"][0]["color"], format!("#{:06X}", TONES[0]));
    assert!(!list.to_string().contains("example.org"));
    assert!(!list.to_string().contains("localhost"));
    let lib = env.library();
    let p = &lib.profiles[3];
    assert_eq!(p.name, "Projeto Novo");
    assert_eq!(p.tone(), 0x0034bb);
    assert_eq!(p.url, "https://example.org/test");
    assert_eq!(result["profile"]["mode"], "headless");
    assert_eq!(result["profile"]["color"], "#0034BB");
    assert_eq!(result["profile"]["running"], false);
    assert_eq!(p.flags, "--locale pt-BR");
    for args in [
        vec!["--name", "projeto novo"],
        vec!["--name", "bad", "--color", "wrong!"],
        vec!["--name", "bad", "--mode", "bad"],
        vec!["--name", "bad", "--url", "file:///tmp"],
        vec!["--engine", "chrome"],
        vec!["--name", "bad", "--engine", "invalid"],
        vec!["--name", "bad", "--name", "two"],
    ] {
        let result = env.command().arg("create").args(args).output().unwrap();
        assert!(!result.status.success());
        assert!(serde_json::from_slice::<Value>(&result.stderr).unwrap()["error"].is_string());
    }
    assert_eq!(env.library().profiles, lib.profiles);
}
#[test]
fn simultaneous_cli_writers_preserve_every_profile() {
    let env = Sandbox::new();
    let jobs: Vec<_> = (0..8)
        .map(|i| {
            env.command()
                .args(["create", "--name", &format!("agent {i}"), "--color=000000"])
                .stdout(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for job in jobs {
        success(job.wait_with_output().unwrap());
    }
    let lib = env.library();
    assert_eq!(lib.profiles.len(), 11);
    for i in 0..8 {
        assert!(
            lib.profiles
                .iter()
                .any(|p| p.name == format!("agent {i}") && p.tone() == 0)
        );
    }
}
#[test]
fn invalid_file_is_preserved() {
    let env = Sandbox::new();
    fs::create_dir(&env.0).unwrap();
    let path = env.0.join("profiles.json");
    fs::write(&path, b"broken").unwrap();
    let result = env
        .command()
        .args(["create", "--name", "test"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read(path).unwrap(), b"broken");
}
#[test]
fn pending_profile_never_opens_directly() {
    let env = Sandbox::new();
    let result = success(
        env.command()
            .args([
                "create", "--name", "Pending", "--group", "Lab", "--note", "Test", "--proxy",
                "pending",
            ])
            .output()
            .unwrap(),
    );
    assert_eq!(result["profile"]["connection"], "pending");
    let p = env.library().profiles.pop().unwrap();
    assert_eq!(p.group, "Lab");
    assert_eq!(p.note, "Test");
    assert!(tocanix::session::start(&p).is_err());
    assert!(!p.live());
}

#[test]
fn tags_are_editable_deduplicated_and_preserve_notes() {
    let env = Sandbox::new();
    let r = success(
        env.command()
            .args([
                "create",
                "--name",
                "Tags",
                "--group",
                "Crash",
                "--tags",
                "  SPK,crash,QA,spk",
                "--note",
                "test note",
            ])
            .output()
            .unwrap(),
    );
    assert_eq!(
        r["profile"]["tags"],
        serde_json::json!(["Crash", "SPK", "QA"])
    );
    let mut p = env.library().profiles.pop().unwrap();
    p.set_tags(vec!["QA".into()]).unwrap();
    assert!(p.group.is_empty());
    assert_eq!(p.note, "test note");
    p.note = "spk".into();
    p.group = "Crash".into();
    assert_eq!(p.labels(), ["Crash", "SPK", "QA"]);
    p.set_tags(vec!["Crash".into()]).unwrap();
    assert_eq!(p.labels(), ["Crash"]);
    assert!(p.set_tags(vec!["z".repeat(49)]).is_err());
}

#[test]
fn previous_library_remains_readable_and_new_override_wins() {
    let home = Sandbox::new();
    let old = home.0.join(if cfg!(target_os = "macos") {
        "Library/Application Support/Camoufox App"
    } else {
        ".local/share/camoufox-app"
    });
    let mut create = home.command();
    create
        .env_remove("TOCANIX_HOME")
        .env("CAMOUFOX_APP_HOME", &old);
    success(
        create
            .args(["create", "--name", "Upgrade QA"])
            .output()
            .unwrap(),
    );
    let original = fs::read(old.join("profiles.json")).unwrap();
    let mut list = home.command();
    list.env_remove("TOCANIX_HOME")
        .env_remove("CAMOUFOX_APP_HOME")
        .env("HOME", &home.0)
        .arg("list");
    assert!(
        success(list.output().unwrap())
            .to_string()
            .contains("Upgrade QA")
    );
    let fresh = home.0.join("fresh");
    list.env("TOCANIX_HOME", &fresh)
        .env("CAMOUFOX_APP_HOME", &old);
    assert!(
        !success(list.output().unwrap())
            .to_string()
            .contains("Upgrade QA")
    );
    assert!(fresh.join("profiles.json").exists());
    assert_eq!(original, fs::read(old.join("profiles.json")).unwrap());
}
