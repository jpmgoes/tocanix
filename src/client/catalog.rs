use super::*;
use provider::{ALL, Installed};

pub struct Item {
    pub licensed: bool,
    pub restore: bool,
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
use camoufox_app::shared::protocol::Package;
impl Item {
    pub fn refresh(&mut self, e: Engine) {
        if let Ok(pkg) = ipc::call::<Package>(Request::Package(e)) {
            self.local = pkg.installed;
            self.licensed = pkg.licensed;
            self.restore = pkg.restore;
        }
    }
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
                .map(|e| {
                    let pkg = ipc::call::<Package>(Request::Package(e)).unwrap_or_default();
                    Item {
                        local: pkg.installed,
                        licensed: pkg.licensed,
                        restore: pkg.restore,
                        latest: None,
                        checking: false,
                        job: None,
                        error: None,
                        options: field(&pkg.defaults, l::defaults_hint(), w, cx),
                    }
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
            ipc::worker(move || {
                let v = ipc::call::<String>(Request::Latest(e)).ok();
                let _ = tx.send(Event::Version(e, v));
            });
        }
    }
}
impl Desk {
    pub fn show_catalog(&mut self, e: Engine, w: &mut Window) {
        if self.viewer.is_some() || self.board.visible {
            self.home(w);
        }
        self.base_focus.focus(w);
        self.servers.visible = false;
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
            return self.warn(l::stop_provider());
        }
        self.catalog.confirm = false;
        let item = &mut self.catalog.items[e.index()];
        item.job = Some(l::preparing().into());
        item.error = None;
        let tx = self.tx.clone();
        ipc::worker(move || {
            let result = ipc::manage(e, job, |step| {
                let _ = tx.send(Event::Progress(e, step));
            });
            let _ = tx.send(Event::Package(e, result.map_err(|err| err.to_string())));
        });
    }
}
