//! Local profile commands. Never initialize a window or launch a browser here.
use anyhow::{Result, bail, ensure};
use camoufox_app::{
    locale as l,
    session::{self, Engine, Library, Mode, Profile, TONES},
};
use serde_json::{Value, json};
use std::collections::HashMap;

const ENGINES: [(&str, Engine); 8] = [
    ("camoufox", Engine::Camoufox),
    ("chrome", Engine::Chrome),
    ("firefox", Engine::Firefox),
    ("browser-use", Engine::BrowserUse),
    ("crawl4ai", Engine::Crawl4AI),
    ("obscura", Engine::Obscura),
    ("cloakbrowser", Engine::CloakBrowser),
    ("skyvern", Engine::Skyvern),
];
const MODES: [(&str, Mode); 3] = [
    ("inside", Mode::Inside),
    ("window", Mode::Window),
    ("headless", Mode::Headless),
];
fn describe(profile: &Profile) -> Value {
    let engine = ENGINES
        .iter()
        .find(|(_, e)| *e == profile.engine)
        .unwrap()
        .0;
    let mode = MODES.iter().find(|(_, m)| *m == profile.mode).unwrap().0;
    // Avoid leaking addresses, flags and proxy details to agent logs.
    json!({"id":profile.id,"name":profile.name,"group":profile.group,"tags":profile.labels(),"engine":engine,"mode":mode,"layout":if profile.tab_grid{"grid"}else{"tabs"},
        "color":format!("#{:06X}",profile.tone()),"running":profile.live(),"connection":if profile.proxy_pending{"pending"}else{profile.proxy.split_once("://").map(|v|v.0).unwrap_or("direct")}})
}
fn command(args: &[String]) -> Result<Value> {
    let [group, action, args @ ..] = args else {
        bail!(l::cli_usage())
    };
    if group == "agent" {
        return super::agents::run(action, args);
    }
    ensure!(group == "profile", l::cli_usage());
    if action == "list" {
        ensure!(args.is_empty(), l::cli_usage());
        let lib = Library::load()?;
        return Ok(json!({"profiles":lib.profiles.iter().map(describe).collect::<Vec<_>>()}));
    }
    ensure!(action == "create", l::cli_usage());
    let mut opts = HashMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (key, val) = if let Some(pair) = arg.split_once('=') {
            pair
        } else {
            (
                arg.as_str(),
                args.next()
                    .ok_or_else(|| anyhow::anyhow!(l::cli_option()))?
                    .as_str(),
            )
        };
        ensure!(
            matches!(
                key,
                "--name"
                    | "--engine"
                    | "--mode"
                    | "--layout"
                    | "--url"
                    | "--flags"
                    | "--color"
                    | "--proxy"
                    | "--tags"
                    | "--group"
                    | "--note"
            ) && (key == "--flags" || !val.starts_with("--"))
                && opts.insert(key, val.trim()).is_none(),
            l::cli_option()
        );
    }
    let get = |k: &str| opts.get(k).copied().unwrap_or_default();
    let engine = ENGINES
        .iter()
        .find(|(s, _)| s.eq_ignore_ascii_case(opts.get("--engine").unwrap_or(&"camoufox")))
        .ok_or_else(|| anyhow::anyhow!(l::cli_engine()))?
        .1;
    let mode = MODES
        .iter()
        .find(|(s, _)| s.eq_ignore_ascii_case(opts.get("--mode").unwrap_or(&"inside")))
        .ok_or_else(|| anyhow::anyhow!(l::cli_mode()))?
        .1;
    let mut p = Profile::new(get("--name"), engine, mode, 0);
    p.tab_grid = match opts.get("--layout").copied().unwrap_or("tabs") {
        "tabs" => false,
        "grid" => true,
        _ => bail!(l::layout_invalid()),
    };
    p.url = session::address(get("--url"))?;
    p.group = get("--group").into();
    p.note = get("--note").into();
    if let Some(csv) = opts.get("--tags") {
        let mut labels = p.labels();
        labels.extend(csv.split(',').map(str::to_owned));
        p.set_tags(labels)?;
    }
    if get("--proxy") == "pending" {
        p.proxy_pending = true;
    } else {
        p.proxy = get("--proxy").to_owned();
    }
    p.flags = get("--flags").to_owned();
    if let Some(value) = opts.get("--color") {
        p.custom_color = Some(format!("#{:06X}", session::parse_color(value)?));
    }
    p.validate()?;
    Library::update(|lib| {
        p.color = lib.profiles.len() % TONES.len();
        lib.put(p.clone(), None)
    })?;
    Ok(json!({"profile":describe(&p)}))
}
pub fn run(args: &[String]) {
    if let Ok(lib) = Library::read() {
        lib.language.activate();
    }
    match args {
        [flag] if flag == "--version" || flag == "-V" => println!("{}", env!("CARGO_PKG_VERSION")),
        [.., flag] if flag == "--help" || flag == "-h" => {
            println!("{}", l::agent_usage());
            println!(
                "{}\n\ncamoufox-app profile list\ncamoufox-app profile create --name \"{}\" --color '#29B3A3'\n\n{}\n  --engine {}\n  --mode {}\n  --layout tabs | grid\n  --color '#RRGGBB'\n  --url https://example.org\n  --tags \"Lab,QA\"\n  --group Lab\n  --note QA\n  --proxy socks5://127.0.0.1:1080 | http://… | https://… | pending\n  --flags '--locale pt-BR'",
                l::cli_help(),
                l::cli_example(),
                l::cli_options(),
                ENGINES.map(|e| e.0).join(" | "),
                MODES.map(|e| e.0).join(" | ")
            );
        }
        _ => match command(args) {
            Ok(value) => println!("{value}"),
            Err(e) => {
                eprintln!("{}", json!({"error":e.to_string()}));
                std::process::exit(1);
            }
        },
    }
}
