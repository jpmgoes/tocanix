//! Local service, also the standalone CLI. Only --stdio starts the IPC loop.
mod agents;
mod cli;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    io,
    sync::{Arc, Mutex, mpsc},
    thread,
};
use tocanix::{
    activity, locale as l, provider,
    session::{self, Library, Profile},
    shared::protocol::{self, Job, Reply, Request},
};

fn emit(reply: Reply, bytes: &[u8]) {
    if protocol::write(&mut io::stdout().lock(), &reply, bytes).is_err() {
        std::process::exit(1);
    }
}
static REMOTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn image(id: u64, data: Value, pixels: image::RgbaImage) -> Result<()> {
    ensure!(pixels.len() <= 96 * 1024 * 1024, l::no_image());
    if REMOTE.load(std::sync::atomic::Ordering::Relaxed) {
        let rgb = image::DynamicImage::ImageRgba8(pixels).into_rgb8();
        let mut jpeg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82).encode_image(&rgb)?;
        ensure!(jpeg.len() <= 32 * 1024 * 1024, l::no_image());
        emit(Reply::Jpeg(id, data, jpeg.len()), &jpeg);
        return Ok(());
    }
    emit(
        Reply::Image(id, data, pixels.width(), pixels.height()),
        &pixels,
    );
    Ok(())
}
fn profile_ok(p: &Profile) -> Result<()> {
    ensure!(
        !p.id.is_empty()
            && !p.id.contains(['/', '\0'])
            && (p.engine == session::Engine::Camoufox || !p.external),
        l::id_invalid()
    );
    if !p.external {
        p.validate()?;
    }
    Ok(())
}
fn dispatch(id: u64, req: Request) -> Result<()> {
    use Request::*;
    match &req {
        Command(p, ..)
        | Clipboard(p, ..)
        | Pointer(p, ..)
        | Frame(p, ..)
        | Tabs(p, ..)
        | Thumbnail(p, ..)
        | Stop(p) => profile_ok(p)?,
        _ => {}
    }
    let result = match req {
        Hello => json!(env!("CARGO_PKG_VERSION")),
        Load => {
            let lib = Library::load()?;
            lib.language.activate();
            let mut data = json!(lib);
            data["supports_favicons"] = json!(true);
            data
        }
        Scan(revision) => json!(session::scan(revision)?),
        Save(p, expected) => json!(Library::update(
            |lib| lib.put(p, expected.as_ref().as_ref())
        )?),
        Layout(key, grid) => {
            Library::update(|lib| {
                lib.profiles
                    .iter_mut()
                    .find(|p| p.key() == key)
                    .context(l::profile_changed())?
                    .tab_grid = grid;
                Ok(())
            })?;
            Value::Null
        }
        Mute(m) => {
            Library::update(|lib| {
                lib.muted = m;
                Ok(())
            })?;
            Value::Null
        }
        Language(lang) => {
            Library::update(|lib| {
                lib.language = lang;
                Ok(())
            })?;
            lang.activate();
            Value::Null
        }
        Theme(t) => {
            ensure!(t < 3, l::theme_invalid());
            Library::update(|lib| {
                lib.theme = t;
                Ok(())
            })?;
            Value::Null
        }
        Package(e) => json!(protocol::Package {
            installed: provider::installed(e),
            defaults: e.defaults(),
            licensed: provider::licensed(),
            restore: provider::can_restore(e)
        }),
        Latest(e) => json!(provider::latest(e)?.0),
        Manage(e, job) => {
            match job {
                Job::Restore => provider::restore(e)?,
                _ => provider::change(e, matches!(job, Job::Remove), |step| {
                    emit(Reply::Step(id, step), &[])
                })?,
            }
            Value::Null
        }
        Defaults(e, flags) => {
            e.save_defaults(&flags)?;
            Value::Null
        }
        Addon(p, params) => {
            ensure!(
                !REMOTE.load(std::sync::atomic::Ordering::Relaxed),
                l::panel_unavailable()
            );
            profile_ok(&p)?;
            let data = session::addon(&p, params)?;
            if data["base64"].is_string() {
                return image(id, Value::Null, session::panel_pixels(&data)?);
            }
            data
        }
        Extensions(p) => {
            ensure!(
                !REMOTE.load(std::sync::atomic::Ordering::Relaxed),
                l::window_invalid()
            );
            let lib = Library::read()?;
            ensure!(lib.profiles.contains(&p), l::profile_changed());
            session::start(&session::extension_window(p)?)?;
            Value::Null
        }
        Start(p) => {
            let lib = Library::read()?;
            ensure!(lib.profiles.contains(&p), l::profile_changed());
            session::start_local(&p, !REMOTE.load(std::sync::atomic::Ordering::Relaxed))?;
            Value::Null
        }
        Stop(p) => {
            ensure!(!p.external, l::owned_terminal());
            session::rpc(&p, "close", json!({"force":true}))?;
            Value::Null
        }
        Check(proxy) => {
            session::preflight(&proxy)?;
            Value::Null
        }
        Command(p, action, params, mut selected) => {
            ensure!(
                matches!(
                    action.as_str(),
                    "new_tab"
                        | "close_tab"
                        | "switch"
                        | "open"
                        | "back"
                        | "forward"
                        | "reload"
                        | "shortcut"
                        | "press"
                        | "scroll"
                        | "mouse_click"
                        | "mouse_up"
                        | "mouse_down"
                ),
                l::browser_error()
            );
            if action == "open" {
                session::address(params["url"].as_str().context(l::address_invalid())?)?;
            }
            session::browser_command(&p, &action, params, &mut selected)?;
            json!(selected)
        }
        Clipboard(p, tab, params) => json!(session::clipboard(&p, tab.as_deref(), params)?),
        Pointer(p, tab, x, y) => json!(session::pointer_move(&p, tab.as_deref(), x, y)?),
        Favicons(p, urls) => json!(session::favicons::lookup(&p, urls)?),
        Frame(p, tab) => {
            let frame = session::frame(&p, tab.as_deref())?;
            return image(id, json!((frame.tabs, frame.index)), frame.pixels);
        }
        Tabs(p, tab) => json!(session::preview_tabs(&p, tab.as_deref())?),
        Thumbnail(p, tab, detailed) => {
            return image(id, Value::Null, session::thumbnail(&p, &tab, detailed)?);
        }
    };
    emit(Reply::Data(id, result), &[]);
    Ok(())
}
fn serve() {
    let _listener = agents::listen().ok();
    let logs = activity::listen();
    thread::spawn(move || {
        for mut row in logs {
            row.id |= 1 << 63;
            emit(Reply::Log(row), &[]);
        }
    });
    // Keep package operations and image capture off the control path.
    fn pool(size: usize) -> mpsc::SyncSender<(u64, Request)> {
        let (tx, rx) = mpsc::sync_channel(64);
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..size {
            let rx = rx.clone();
            thread::spawn(move || {
                loop {
                    let Ok((id, req)) = rx.lock().unwrap().recv() else {
                        break;
                    };
                    if let Err(err) = dispatch(id, req) {
                        emit(Reply::Failure(id, err.to_string()), &[]);
                    }
                }
            });
        }
        tx
    }
    let normal = pool(4);
    let slow = pool(8);
    let previews = pool(5);
    let mut input = io::stdin().lock();
    while let Ok((id, req)) = protocol::read::<(u64, Request)>(&mut input) {
        let queue = match req {
            Request::Manage(..)
            | Request::Favicons(..)
            | Request::Latest(..)
            | Request::Extensions(_)
            | Request::Addon(..)
            | Request::Start(_)
            | Request::Check(_)
            | Request::Clipboard(..)
            | Request::Command(..) => &slow,
            Request::Frame(..) | Request::Thumbnail(..) | Request::Tabs(..) => &previews,
            _ => &normal,
        };
        if queue.try_send((id, req)).is_err() {
            emit(Reply::Failure(id, l::timed_out().into()), &[]);
        }
    }
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--cli-json"] {
        use std::io::Read;
        let Ok(argv) = serde_json::from_reader::<_, Vec<String>>(io::stdin().take(65536)) else {
            std::process::exit(2)
        };
        cli::run(&argv)
    } else if args == ["--remote-stdio"] {
        REMOTE.store(true, std::sync::atomic::Ordering::Relaxed);
        serve()
    } else if args == ["--stdio"] {
        serve()
    } else {
        cli::run(&args)
    }
}
