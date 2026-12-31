//! A board only exists while it is on screen. Schedule the least recently
//! sampled tab first and keep no queue of obsolete frames.
use super::*;
use session::Tab;
use std::sync::atomic::Ordering;

pub type Key = (String, String);

// GPUI also constructs a measurement row. Register actual prepainted cells
// only, intersecting the masks of both the inner grid and the outer board.
#[derive(Default)]
pub struct Viewport {
    shown: std::rc::Rc<std::cell::RefCell<HashMap<String, HashSet<String>>>>,
}
impl Viewport {
    pub fn begin_frame(&self) {
        self.shown.borrow_mut().clear();
    }
    pub fn marker(&self, profile: String, tab: Option<String>) -> impl IntoElement {
        let shown = self.shown.clone();
        canvas(
            move |bounds, window, _| {
                if window.content_mask().bounds.intersects(&bounds) {
                    let mut map = shown.borrow_mut();
                    let tabs = map.entry(profile).or_default();
                    if let Some(tab) = tab {
                        tabs.insert(tab);
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}

#[derive(Default)]
pub struct Tile {
    pub image: Option<Texture>,
    pub blur: Option<Texture>,
    pub failed: bool,
    pub arrived: Option<Instant>,
    next: Option<Instant>,
    pending: Option<u64>,
}
#[derive(Default)]
pub struct Roster {
    pub scroll: UniformListScrollHandle,
    pub tabs: Vec<Tab>,
    pub failed: bool,
    next: Option<Instant>,
    pending: Option<u64>,
}
#[derive(Default)]
pub struct Board {
    pub viewport: Viewport,
    pub visible: bool,
    pub rosters: HashMap<String, Roster>,
    pub tiles: HashMap<Key, Tile>,
    serial: u64,
    workers: Option<Sender<Sample>>,
    shots: usize,
    lists: usize,
    pub external: HashSet<String>,
}
pub enum Update {
    List(u64, String, Option<Vec<Tab>>),
    Shot(u64, Key, Option<Texture>, Option<Texture>),
}
const PARALLEL: usize = 4;
struct Sample {
    profile: Profile,
    key: Key,
    id: u64,
    first: bool,
    detailed: bool,
}
fn workers(events: Sender<Event>) -> Sender<Sample> {
    let (send, recv) = mpsc::channel::<Sample>();
    let recv = Arc::new(std::sync::Mutex::new(recv));
    for _ in 0..PARALLEL {
        let recv = recv.clone();
        let tx = events.clone();
        ipc::worker(move || {
            loop {
                let Ok(Sample {
                    profile,
                    key,
                    id,
                    first,
                    detailed,
                }) = recv.lock().unwrap().recv()
                else {
                    break;
                };
                let image = ipc::thumbnail(profile, key.1.clone(), detailed).ok();
                let blur = image.as_ref().filter(|_| first).map(|pixels| {
                    let h = (96 * pixels.height() / pixels.width().max(1)).clamp(1, 160);
                    let small = ::image::imageops::thumbnail(pixels, 96, h);
                    texture(::image::imageops::blur(&small, 2.2))
                });
                if tx
                    .send(Event::Board(Update::Shot(
                        id,
                        key,
                        image.map(texture),
                        blur,
                    )))
                    .is_err()
                {
                    break;
                }
            }
        });
    }
    send
}
pub fn selected(tabs: &[Tab]) -> usize {
    tabs.iter()
        .position(|t| t.active)
        .or_else(|| tabs.iter().position(|t| t.tab.is_some()))
        .unwrap_or(0)
}
pub fn visible(tabs: &[Tab], grid: bool) -> &[Tab] {
    if grid || tabs.is_empty() {
        tabs
    } else {
        &tabs[selected(tabs)..][..1]
    }
}
impl Board {
    pub fn update(&mut self, event: Update, w: &mut Window) {
        match event {
            Update::List(id, key, tabs) => {
                self.lists -= 1;
                if let Some(list) = self.rosters.get_mut(&key).filter(|r| r.pending == Some(id)) {
                    list.pending = None;
                    list.failed = tabs.is_none();
                    if let Some(tabs) = tabs {
                        list.tabs = tabs;
                    }
                    list.next = Some(
                        Instant::now() + Duration::from_millis(if list.failed { 950 } else { 420 }),
                    );
                }
            }
            Update::Shot(id, key, image, blur) => {
                self.shots -= 1;
                if let Some(tile) = self.tiles.get_mut(&key).filter(|t| t.pending == Some(id)) {
                    tile.pending = None;
                    tile.failed = image.is_none();
                    if tile.failed || blur.is_some() {
                        if let Some(old) = tile.blur.take() {
                            let _ = w.drop_image(old);
                        }
                        tile.blur = blur;
                    }
                    tile.next = Some(
                        Instant::now()
                            + Duration::from_millis(if tile.failed { 1050 } else { 185 }),
                    );
                    // Keep the last frame through a transient navigation error. The
                    // view marks it as stale until a fresh capture succeeds.
                    if tile.failed {
                        return;
                    }
                    if let Some(old) = std::mem::replace(&mut tile.image, image) {
                        let _ = w.drop_image(old);
                    } else if !tile.failed {
                        tile.arrived = Some(Instant::now());
                    }
                }
            }
        }
    }
    fn cleanup(&mut self, keep: &HashSet<Key>, w: &mut Window) {
        self.tiles.retain(|key, tile| {
            if tile.arrived.is_some_and(|at| ease(at) >= 1.)
                && let Some(old) = tile.blur.take()
            {
                let _ = w.drop_image(old);
            }
            if keep.contains(key) {
                return true;
            }
            for old in [tile.image.take(), tile.blur.take()].into_iter().flatten() {
                let _ = w.drop_image(old);
            }
            false
        });
    }
    pub fn clear(&mut self, w: &mut Window) {
        self.viewport.begin_frame();
        self.rosters.clear();
        self.cleanup(&HashSet::new(), w);
    }
}
impl Viewer {
    pub fn grid(&self) -> bool {
        self.grid.load(Ordering::Relaxed)
    }
}
impl Desk {
    pub fn tick_board(&mut self, w: &mut Window) {
        let b = &mut self.board;
        let viewer = self.viewer.as_ref().filter(|v| v.grid());
        if !b.visible && viewer.is_none() {
            if !b.tiles.is_empty() || !b.rosters.is_empty() {
                b.clear(w);
            }
            return;
        }
        let now = Instant::now();
        let mut targets = vec![];
        let shown = b.viewport.shown.borrow();
        if b.visible {
            let mut due = vec![];
            for p in &self.active {
                let key = p.key();
                let Some(tabs) = shown.get(&key) else {
                    continue;
                };
                let r = b.rosters.entry(key.clone()).or_default();
                if r.pending.is_none() && r.next.is_none_or(|time| time <= now) {
                    due.push((r.next, p, key));
                }
                targets.extend(tabs.iter().map(|name| (p, name.clone())));
            }
            due.sort_by_key(|v| v.0);
            for (_, profile, key) in due.into_iter().take(3 - b.lists) {
                b.serial += 1;
                let id = b.serial;
                b.rosters.get_mut(&key).unwrap().pending = Some(id);
                b.lists += 1;
                let tx = self.tx.clone();
                let tab = self.last_tabs.get(&key).cloned();
                let p = profile.clone();
                ipc::worker(move || {
                    let tabs = ipc::call(Request::Tabs(p, tab)).ok();
                    let _ = tx.send(Event::Board(Update::List(id, key, tabs)));
                });
            }
        } else if let Some(v) = viewer
            && let Some(tabs) = shown.get(&v.profile.key())
        {
            targets.extend(tabs.iter().map(|name| (&v.profile, name.clone())));
        }
        drop(shown);
        let detailed = targets.len() <= 4;
        let mut keep = HashSet::new();
        let mut due = vec![];
        for (p, name) in targets {
            let key = (p.key(), name);
            if !keep.insert(key.clone()) {
                continue;
            }
            let tile = b.tiles.entry(key.clone()).or_default();
            if tile.pending.is_none() && tile.next.is_none_or(|time| time <= now) {
                due.push((tile.next, p, key));
            }
        }
        b.cleanup(&keep, w);
        due.sort_by_key(|v| v.0);
        for (_, profile, key) in due.into_iter().take(PARALLEL - b.shots) {
            b.serial += 1;
            let id = b.serial;
            let tile = b.tiles.get_mut(&key).unwrap();
            let work = Sample {
                profile: profile.clone(),
                key,
                id,
                first: tile.image.is_none(),
                detailed,
            };
            if b.workers
                .get_or_insert_with(|| workers(self.tx.clone()))
                .send(work)
                .is_ok()
            {
                tile.pending = Some(id);
                b.shots += 1;
            }
        }
    }
    pub fn show_monitor(&mut self, w: &mut Window) {
        self.home(w);
        self.board.visible = true;
    }
    pub fn layout(&mut self, grid: bool, w: &mut Window) {
        let Some(v) = &mut self.viewer else { return };
        let key = v.profile.key();
        if v.profile.tab_grid != grid {
            if !v.profile.external {
                if let Err(e) = ipc::apply(Request::Layout(key.clone(), grid)) {
                    return self.warn(e.to_string());
                }
            } else if grid {
                self.board.external.insert(key.clone());
                self.notice = Some((l::grid_session().into(), Instant::now()));
            } else {
                self.board.external.remove(&key);
            }
            self.edits += 1;
            v.profile.tab_grid = grid;
            for p in self
                .lib
                .profiles
                .iter_mut()
                .chain(self.active.iter_mut())
                .filter(|p| p.key() == key)
            {
                p.tab_grid = grid;
            }
        }
        if grid {
            for old in [v.frame.take(), v.blur.take()].into_iter().flatten() {
                let _ = w.drop_image(old);
            }
            v.dragging = false;
            v.pointer.lock().unwrap().take();
        }
        v.grid.store(grid, Ordering::Relaxed);
        v.focus.focus(w);
        self.transition = Instant::now();
    }
    pub fn inspect(&mut self, p: Profile, t: Tab, w: &mut Window, cx: &mut Cx) {
        if self.pending.contains(&p.key()) {
            return;
        }
        if self.board.visible {
            self.watch(p, w, cx);
            if let Some(v) = &mut self.viewer {
                v.from_monitor = true;
            }
        }
        if let Some(v) = &mut self.viewer {
            v.grid.store(false, Ordering::Relaxed);
            v.focus.focus(w);
            v.url.clear();
            v.location
                .update(cx, |input, cx| input.set_value("", w, cx));
            let _ = v.command.send(("switch", t.target()));
            self.transition = Instant::now();
        }
    }
    pub fn back_to_board(&mut self, w: &mut Window) {
        if self.viewer.as_ref().is_some_and(|v| v.from_monitor) {
            self.show_monitor(w);
        } else if self
            .viewer
            .as_ref()
            .is_some_and(|v| v.profile.tab_grid && !v.grid())
        {
            self.layout(true, w);
        } else {
            self.home(w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab, visible};
    #[test]
    fn profile_card_obeys_layout_and_selection() {
        let mut tabs = (0..10)
            .map(|index| Tab {
                index,
                active: index == 6,
                tab: Some(index.to_string()),
                url: String::new(),
                title: String::new(),
            })
            .collect::<Vec<_>>();
        assert_eq!(visible(&tabs, true).len(), 10);
        assert_eq!(visible(&tabs, false).len(), 1);
        assert_eq!(visible(&tabs, false)[0].index, 6);
        tabs.remove(6);
        assert_eq!(visible(&tabs, false)[0].index, 0);
        assert!(visible(&[], false).is_empty());
    }
}
