//! Only the service executable is launched by the desktop. Multiplex requests
//! so a slow browser never holds the UI or another profile's stream hostage.
use super::*;
use anyhow::{Context as _, Result, bail};
use camoufox_app::shared::protocol::{self, Reply};
use serde::de::DeserializeOwned;
use std::{
    io::BufReader,
    process::{ChildStdin, Command, Stdio},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

type Payload = (Value, Option<::image::RgbaImage>);
enum Message {
    Step(String),
    Done(Result<Payload>),
}
type Pending = Arc<Mutex<HashMap<u64, Sender<Message>>>>;
struct Connection {
    input: Mutex<ChildStdin>,
    pending: Pending,
    sequence: AtomicU64,
}
static ONLINE: AtomicBool = AtomicBool::new(false);
pub fn available() -> bool {
    ONLINE.load(Ordering::Acquire)
}
static SERVICE: OnceLock<Connection> = OnceLock::new();

fn executable() -> Command {
    Command::new(
        std::env::current_exe()
            .expect("app")
            .with_file_name("camoufox-server"),
    )
}
pub fn cli(args: &[String]) {
    use std::os::unix::process::CommandExt;
    let err = executable().args(args).exec();
    eprintln!("{} {err}", l::service_down());
    std::process::exit(1)
}
pub fn connect() -> Result<Library> {
    let mut child = executable()
        .arg("--stdio")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context(l::service_down())?;
    let input = Mutex::new(child.stdin.take().unwrap());
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let pending = Pending::default();
    let waiters = pending.clone();
    ONLINE.store(true, Ordering::Release);
    thread::spawn(move || {
        while let Ok(reply) = protocol::read::<Reply>(&mut reader) {
            let (id, result) = match reply {
                Reply::Log(row) => {
                    row.publish();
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
        ONLINE.store(false, Ordering::Release);
        waiters.lock().unwrap().clear();
        drop(reader);
        let _ = child.wait();
    });
    SERVICE
        .set(Connection {
            input,
            pending,
            sequence: AtomicU64::new(1),
        })
        .ok()
        .context(l::service_down())?;
    call(Request::Load)
}
fn exchange(req: Request, mut step: impl FnMut(String)) -> Result<Payload> {
    if !available() {
        bail!(l::service_down());
    }
    let service = SERVICE.get().context(l::service_down())?;
    let id = service.sequence.fetch_add(1, Ordering::Relaxed);
    let timeout = Duration::from_secs(match &req {
        Request::Manage(..) | Request::Start(_) => 1200,
        Request::Latest(_) | Request::Command(..) => 60,
        Request::Load
        | Request::Package(_)
        | Request::Scan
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
