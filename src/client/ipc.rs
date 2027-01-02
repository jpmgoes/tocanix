//! Only the service executable is launched by the desktop. Multiplex requests
//! so a slow browser never holds the UI or another profile's stream hostage.
use super::*;
use anyhow::{Context as _, Result, bail};
use serde::de::DeserializeOwned;
use std::{
    io::BufReader,
    process::{ChildStdin, Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tocanix::shared::protocol::{self, Reply};

type Payload = (Value, Option<::image::RgbaImage>);
enum Message {
    Step(String),
    Done(Result<Payload>),
}
type Pending = Arc<Mutex<HashMap<u64, Sender<Message>>>>;
pub struct Connection {
    events: Mutex<std::collections::VecDeque<session::AgentEvent>>,
    online: AtomicBool,
    favicons: AtomicBool,
    input: Mutex<ChildStdin>,
    pending: Pending,
    sequence: AtomicU64,
}
static SERVICE: Mutex<Option<Arc<Connection>>> = Mutex::new(None);
thread_local! {static BOUND:std::cell::OnceCell<Option<Arc<Connection>>>=const{std::cell::OnceCell::new()};}
fn current() -> Option<Arc<Connection>> {
    BOUND.with(|slot| {
        slot.get()
            .cloned()
            .unwrap_or_else(|| SERVICE.lock().unwrap().clone())
    })
}
// A worker keeps its original endpoint even if the user switches servers.
pub fn worker(job: impl FnOnce() + Send + 'static) {
    let service = current();
    thread::spawn(move || {
        BOUND.with(|slot| {
            let _ = slot.set(service);
        });
        job()
    });
}
pub fn events() -> Vec<session::AgentEvent> {
    current()
        .map(|conn| conn.events.lock().unwrap().drain(..).collect())
        .unwrap_or_default()
}
pub fn supports_favicons() -> bool {
    current().is_some_and(|c| c.favicons.load(Ordering::Acquire))
}
pub fn available() -> bool {
    current().is_some_and(|c| c.online.load(Ordering::Acquire))
}
pub fn activate(c: Arc<Connection>) {
    *SERVICE.lock().unwrap() = Some(c);
}
fn executable() -> Command {
    Command::new(
        std::env::current_exe()
            .expect("app")
            .with_file_name("tocanix-server"),
    )
}
pub fn cli(args: &[String]) {
    use std::os::unix::process::CommandExt;
    if args.first().is_some_and(|arg| arg == "--remote") {
        let send = || -> Result<i32> {
            let mut proc = server::Endpoint::read()?
                .ssh("--cli-json")?
                .stdin(Stdio::piped())
                .spawn()?;
            serde_json::to_writer(proc.stdin.take().unwrap(), &args[1..])?;
            Ok(proc.wait()?.code().unwrap_or(1))
        };
        match send() {
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
    }
    let err = executable().args(args).exec();
    eprintln!("{} {err}", l::service_down());
    std::process::exit(1)
}
pub fn open(target: &server::Endpoint) -> Result<(Arc<Connection>, Library)> {
    let mut cmd = if target.remote {
        target.ssh("--remote-stdio")?
    } else {
        let mut c = executable();
        c.arg("--stdio");
        c
    };
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context(l::service_down())?;
    let input = Mutex::new(child.stdin.take().unwrap());
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let pending = Pending::default();
    let waiters = pending.clone();
    let service = Arc::new(Connection {
        events: Mutex::default(),
        online: AtomicBool::new(true),
        favicons: AtomicBool::new(false),
        input,
        pending,
        sequence: AtomicU64::new(1),
    });
    let reader_service = Arc::downgrade(&service);
    thread::spawn(move || {
        while let Ok(reply) = protocol::read::<Reply>(&mut reader) {
            let (id, result) = match reply {
                Reply::Agent(event) => {
                    if event.valid()
                        && let Some(conn) = reader_service.upgrade()
                    {
                        let mut queue = conn.events.lock().unwrap();
                        if queue.len() >= 256 {
                            queue.pop_front();
                        }
                        queue.push_back(event);
                    }
                    continue;
                }
                Reply::Log(row) => {
                    if reader_service
                        .upgrade()
                        .is_some_and(|s| current().is_some_and(|c| Arc::ptr_eq(&c, &s)))
                    {
                        row.publish();
                    }
                    continue;
                }
                Reply::Step(id, step) => {
                    if let Some(sender) = waiters.lock().unwrap().get(&id) {
                        let _ = sender.send(Message::Step(step));
                    }
                    continue;
                }
                Reply::Failure(id, msg) => (id, Err(anyhow::Error::msg(msg))),
                Reply::Data(id, data) => (id, Ok((data, None))),
                Reply::Jpeg(id, data, n) => {
                    use std::io::Read;
                    if n > 32 * 1024 * 1024 {
                        break;
                    }
                    let mut bytes = vec![0; n];
                    if reader.read_exact(&mut bytes).is_err() {
                        break;
                    }
                    let mut decoder = ::image::ImageReader::with_format(
                        std::io::Cursor::new(bytes),
                        ::image::ImageFormat::Jpeg,
                    );
                    let mut limits = ::image::Limits::default();
                    limits.max_alloc = Some(128 * 1024 * 1024);
                    limits.max_image_width = Some(8192);
                    limits.max_image_height = Some(8192);
                    decoder.limits(limits);
                    let Ok(im) = decoder.decode() else { break };
                    (id, Ok((data, Some(im.into_rgba8()))))
                }
                Reply::Image(id, data, w, h) => {
                    let Ok(image) = protocol::pixels(&mut reader, w, h) else {
                        break;
                    };
                    (id, Ok((data, Some(image))))
                }
            };
            if let Some(sender) = waiters.lock().unwrap().remove(&id) {
                let _ = sender.send(Message::Done(result));
            }
        }
        if let Some(c) = reader_service.upgrade() {
            c.online.store(false, Ordering::Release);
        }
        waiters.lock().unwrap().clear();
        drop(reader);
        let _ = child.wait();
    });
    let hello = exchange_on(&service, Request::Hello, |_| {})
        .context(l::ssh_failed())?
        .0;
    if hello.as_str() != Some(env!("CARGO_PKG_VERSION")) {
        bail!(l::server_version(env!("CARGO_PKG_VERSION")));
    }
    let data = exchange_on(&service, Request::Load, |_| {})?.0;
    service
        .favicons
        .store(data["supports_favicons"] == true, Ordering::Release);
    let lib: Library = serde_json::from_value(data)?;
    anyhow::ensure!(
        lib.theme < 3 && lib.profiles.iter().all(|p| p.color < session::TONES.len()),
        l::read_failed(l::incomplete())
    );
    Ok((service, lib))
}
fn exchange(req: Request, step: impl FnMut(String)) -> Result<Payload> {
    let service = current().context(l::service_down())?;
    exchange_on(&service, req, step)
}
fn exchange_on(
    service: &Connection,
    req: Request,
    mut step: impl FnMut(String),
) -> Result<Payload> {
    if !service.online.load(Ordering::Acquire) {
        bail!(l::service_down())
    }
    let id = service.sequence.fetch_add(1, Ordering::Relaxed);
    let timeout = Duration::from_secs(match &req {
        Request::Manage(..) | Request::Start(_) => 1200,
        Request::Latest(_) | Request::Command(..) => 60,
        Request::Hello => 12,
        Request::Load
        | Request::Package(_)
        | Request::Scan(_)
        | Request::Layout(..)
        | Request::Save(..)
        | Request::Language(_)
        | Request::Theme(_)
        | Request::Mute(_)
        | Request::Defaults(..) => 3,
        _ => 20,
    });
    let (tx, rx) = mpsc::channel();
    service.pending.lock().unwrap().insert(id, tx);
    let result = (|| {
        protocol::write(&mut *service.input.lock().unwrap(), &(id, req), &[])
            .context(l::service_down())?;
        loop {
            match rx.recv_timeout(timeout).context(l::service_down())? {
                Message::Step(msg) => step(msg),
                Message::Done(result) => return result,
            }
        }
    })();
    service.pending.lock().unwrap().remove(&id);
    result
}
pub fn call<T: DeserializeOwned>(req: Request) -> Result<T> {
    Ok(serde_json::from_value(exchange(req, |_| {})?.0)?)
}
pub fn apply(req: Request) -> Result<()> {
    call(req)
}
pub fn manage(e: Engine, job: Job, step: impl FnMut(String)) -> Result<()> {
    exchange(Request::Manage(e, job), step).map(|_| ())
}
pub fn browser_command(
    p: &Profile,
    action: &str,
    params: Value,
    tab: &mut Option<String>,
) -> Result<()> {
    *tab = call(Request::Command(
        p.clone(),
        action.into(),
        params,
        tab.clone(),
    ))?;
    Ok(())
}
pub struct Frame {
    pub pixels: ::image::RgbaImage,
    pub url: String,
    pub tabs: Vec<session::Tab>,
    pub index: usize,
    pub tab: Option<String>,
}
pub fn frame(p: &Profile, tab: &Option<String>) -> Result<Frame> {
    let (data, image) = exchange(Request::Frame(p.clone(), tab.clone()), |_| {})?;
    let (tabs, index): (Vec<session::Tab>, usize) = serde_json::from_value(data)?;
    let Some(active) = tabs.get(index) else {
        bail!(l::no_page())
    };
    Ok(Frame {
        url: active.url.clone(),
        tab: active.tab.clone(),
        pixels: image.context(l::no_image())?,
        tabs,
        index,
    })
}
pub fn thumbnail(p: Profile, tab: String, detailed: bool) -> Result<::image::RgbaImage> {
    exchange(Request::Thumbnail(p, tab, detailed), |_| {})?
        .1
        .context(l::no_image())
}

pub fn addon_frame(p: &Profile, token: &str) -> Result<Option<::image::RgbaImage>> {
    let (data, pixels) = exchange(
        Request::Addon(p.clone(), json!({"op":"frame","token":token})),
        |_| {},
    )?;
    if data["finished"] == true {
        return Ok(None);
    }
    Ok(Some(pixels.context(l::no_image())?))
}
