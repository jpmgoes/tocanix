use super::*;
use provider::{ALL, Installed};

pub struct Item {
    pub local: Installed,
    pub latest: Option<String>,
    pub options: InputBox,
    pub checking: bool,
    pub job: Option<String>,
    pub error: Option<String>,
}
pub struct Catalog {
    pub visible: bool,
    pub chosen: Engine,
    pub items: Vec<Item>,
    pub confirm: bool,
    pub changed: Instant,
}
#[derive(Clone, Copy)]
pub enum Job {
    Get,
    Remove,
    Restore,
}

impl Catalog {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        Self {
            visible: false,
            chosen: Engine::Camoufox,
            confirm: false,
            changed: Instant::now(),
            items: ALL
                .into_iter()
                .map(|e| Item {
                    local: provider::installed(e),
                    latest: None,
                    checking: false,
                    job: None,
                    error: None,
                    options: field(&e.defaults(), "Padrões do provedor", w, cx),
                })
                .collect(),
        }
    }
    pub fn ready(&self) -> usize {
        self.items.iter().filter(|i| i.local.ready()).count()
    }
    pub fn item(&self, e: Engine) -> &Item {
        &self.items[e.index()]
    }
    pub fn check(&mut self, tx: &Sender<Event>) {
        for e in ALL {
            let item = &mut self.items[e.index()];
            if item.checking {
                continue;
            }
            item.checking = true;
            let tx = tx.clone();
            thread::spawn(move || {
                let v = provider::latest(e).ok().map(|x| x.0);
                let _ = tx.send(Event::Version(e, v));
            });
        }
    }
}
impl Desk {
    pub fn show_catalog(&mut self, e: Engine, w: &mut Window) {
        if self.viewer.is_some() {
            self.home(w);
        }
        self.base_focus.focus(w);
        self.catalog.visible = true;
        self.catalog.chosen = e.group();
        self.catalog.confirm = false;
        self.catalog.changed = Instant::now();
        self.transition = Instant::now();
        if self.catalog.items.iter().all(|i| i.latest.is_none()) {
            self.catalog.check(&self.tx);
        }
    }
    pub fn hide_catalog(&mut self, w: &mut Window) {
        self.base_focus.focus(w);
        self.catalog.visible = false;
        self.transition = Instant::now();
    }
    pub fn manage(&mut self, e: Engine, job: Job) {
        if self.catalog.item(e).job.is_some() {
            return;
        }
        if self
            .active
            .iter()
            .any(|p| p.engine.group() == e && !p.external)
            || self
                .lib
                .profiles
                .iter()
                .any(|p| p.engine.group() == e && self.pending.contains(&p.key()))
        {
            return self.warn("Encerre as sessões deste provedor para continuar.");
        }
        self.catalog.confirm = false;
        let item = &mut self.catalog.items[e.index()];
        item.job = Some("Preparando…".into());
        item.error = None;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = match job {
                Job::Restore => provider::restore(e),
                _ => provider::change(e, matches!(job, Job::Remove), |step| {
                    let _ = tx.send(Event::Progress(e, step));
                }),
            };
            let _ = tx.send(Event::Package(e, result.map_err(|err| err.to_string())));
        });
    }
}
