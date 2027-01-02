use tocanix::locale as l;
mod addons;
mod catalog;
mod connection;
use connection::Protocol;
mod cursors;
mod favicons;
mod ipc;
mod monitor;
mod server;
use std::sync::atomic::{AtomicBool, Ordering};
use tocanix::shared::protocol::{Job, Request, Revision, Snapshot};
mod console;
mod picker;
mod profile_rows;
mod tag_filter;
use catalog::Catalog;
use profile_rows::ProfileRows;
use tocanix::shared as provider;
mod sound;
use console::Console;
use sound::{Cue, Sounds};
use tocanix::activity;
mod art;
mod dock;
mod views;
use art::{Art, Palette, Texture, texture};
use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{InputEvent, InputState},
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};
use tocanix::shared::{self as session, Engine, Library, Mode, Profile};
type InputBox = Entity<InputState>;
type Cx<'a> = Context<'a, Desk>;
type Outcome = Result<(), String>;
enum Event {
    Server(Box<server::Attempt>),
    ServerDown,
    Board(monitor::Update),
    Favicons(favicons::Batch),
    GridTabs(u64, Vec<session::Tab>),
    Version(Engine, Option<String>),
    Progress(Engine, String),
    Package(Engine, Outcome),
    Navigating(u64, bool),
    Scan(u64, Option<Snapshot>),
    Launch(Profile, Outcome, bool),
    Addon(uuid::Uuid, addons::Update),
    Popup(u64, uuid::Uuid),
    Closed(String, Outcome),
    Check(String, String, Outcome),
    Notice(u64, String),
    PreviewError(u64, String),
    Image(
        u64,
        Texture,
        Option<Texture>,
        String,
        Vec<session::Tab>,
        usize,
    ),
    Cursor(u64, CursorStyle),
    Copied(u64, String),
}
struct Editor {
    draft: Profile,
    creating: bool,
    original: Option<Profile>,
    picker: Option<picker::Picker>,
    name: InputBox,
    tag: InputBox,
    url: InputBox,
    protocol: Protocol,
    menu: Option<connection::Menu>,
    proxy: InputBox,
    flags: InputBox,
}
struct Viewer {
    icons: favicons::Icons,
    shortcut: Option<(InputBox, InputBox)>,
    grid: Arc<AtomicBool>,
    from_monitor: bool,
    navigating: bool,
    profile: Profile,
    location: InputBox,
    command: Sender<(&'static str, Value)>,
    frame: Option<Texture>,
    blur: Option<Texture>,
    loaded: Instant,
    url: String,
    tabs: Vec<session::Tab>,
    strip: gpui_component::VirtualListScrollHandle,
    widths: std::rc::Rc<Vec<Size<Pixels>>>,
    pointer: Arc<std::sync::Mutex<Option<(u32, u32)>>>,
    cursor: CursorStyle,
    dragging: bool,
    anchor: Option<(u32, u32)>,
    expanded: bool,
    closed: Vec<String>,

    index: usize,
    focus: FocusHandle,
    epoch: u64,
}
struct Desk {
    cursors: cursors::Cursors,
    servers: server::Servers,
    board: monitor::Board,
    last_tabs: HashMap<String, String>,
    language_menu: Option<Instant>,
    catalog: Catalog,
    sounds: Sounds,
    sound_at: Option<Instant>,
    logs: Console,
    base_focus: FocusHandle,
    art: Art,
    lib: Library,
    prev_theme: usize,
    theme_at: Instant,
    transition: Instant,
    active: Vec<Profile>,
    pending: HashSet<String>,
    filter: usize,
    matches: Option<ProfileRows>,
    tags: tag_filter::TagFilter,
    revision: Option<Revision>,
    edits: u64,
    scanning: bool,
    search: InputBox,
    editor: Option<Editor>,
    viewer: Option<Viewer>,
    panel: Option<addons::Panel>,
    notice: Option<(String, Instant)>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    epoch: u64,
    frame_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    read_only: bool,
}
fn field(txt: &str, placeholder: &'static str, w: &mut Window, cx: &mut Cx) -> InputBox {
    let input = cx.new(|cx| {
        InputState::new(w, cx)
            .default_value(txt.to_owned())
            .placeholder(placeholder)
    });
    cx.subscribe(&input, |_, _, event: &InputEvent, cx| {
        if matches!(
            event,
            InputEvent::Focus | InputEvent::Blur | InputEvent::Change
        ) {
            cx.notify();
        }
    })
    .detach();
    input
}
fn text(input: &InputBox, cx: &App) -> String {
    input.read(cx).value().trim().to_owned()
}
fn theme(i: usize, w: &mut Window, cx: &mut App) {
    Theme::change(
        if i == 0 {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        Some(w),
        cx,
    );
}
fn ease(at: Instant) -> f32 {
    1. - (1. - (at.elapsed().as_secs_f32() / 0.35).min(1.)).powi(3)
}
impl Desk {
    fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let config = server::Endpoint::read();
        let endpoint = config.as_ref().cloned().unwrap_or_default();
        let result = config
            .and_then(|target| ipc::open(&target))
            .map(|(conn, lib)| {
                ipc::activate(conn);
                lib
            });
        let read_only = result.is_err();
        let notice = result
            .as_ref()
            .err()
            .map(|e| (l::read_failed(e), Instant::now()));
        let lib = result.unwrap_or(Library {
            language: l::Language::default(),
            muted: true,
            theme: 0,
            profiles: vec![],
        });
        lib.language.activate();
        gpui_component::set_locale(lib.language.code());
        theme(lib.theme, w, cx);
        let search = field("", l::search(), w, cx);
        cx.subscribe(&search, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        let (tx, rx) = mpsc::channel();
        cx.spawn_in(w, async move |this, cx| {
            let mut next = Instant::now();
            loop {
                Timer::after(Duration::from_millis(35)).await;
                if this
                    .update_in(cx, |s, w, cx| {
                        if !s.read_only && !s.scanning && Instant::now() >= next {
                            next = Instant::now() + Duration::from_millis(1250);
                            let tx = s.tx.clone();
                            let revision = s.revision;
                            let edits = s.edits;
                            s.scanning = true;
                            ipc::worker(move || {
                                let scan = ipc::call(Request::Scan(revision)).ok();
                                if scan.is_none() && !ipc::available() {
                                    let _ = tx.send(Event::ServerDown);
                                }
                                let _ = tx.send(Event::Scan(edits, scan));
                            });
                        }
                        if s.cursors.update(&s.active) {
                            cx.notify();
                        }
                        if s.logs.update() {
                            cx.notify();
                        }
                        while let Ok(ev) = s.rx.try_recv() {
                            s.handle(ev, w, cx);
                        }
                        s.tick_board(w);
                        s.tick_icons(w);
                        if !s.read_only
                            && s.notice
                                .as_ref()
                                .is_some_and(|n| n.1.elapsed().as_secs() >= 7)
                        {
                            s.notice = None;
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let base_focus = cx.focus_handle();
        base_focus.focus(w);
        Self {
            servers: server::Servers::new(endpoint, read_only, w, cx),
            board: Default::default(),
            cursors: Default::default(),
            last_tabs: HashMap::new(),
            language_menu: None,
            catalog: Catalog::new(w, cx),
            sounds: Sounds::new(),
            sound_at: None,
            logs: Console::new(),
            base_focus,
            art: Art::new(),
            prev_theme: lib.theme,
            lib,
            theme_at: Instant::now(),
            transition: Instant::now(),
            active: vec![],
            pending: HashSet::new(),
            filter: 0,
            matches: None,
            tags: Default::default(),
            revision: None,
            edits: 0,
            scanning: false,
            search,
            editor: None,
            viewer: None,
            panel: None,
            notice,
            tx,
            rx,
            epoch: 0,
            frame_bounds: Default::default(),
            read_only,
        }
    }
    fn play(&mut self, cue: Cue) {
        if !self.lib.muted {
            self.sounds.play(cue);
        }
    }
    fn toggle_sound(&mut self) {
        self.lib.muted = !self.lib.muted;
        self.sound_at = Some(Instant::now());
        if self.lib.muted {
            self.sounds.silence();
        } else {
            self.play(Cue::Switch);
        }
        if self.read_only || ipc::apply(Request::Mute(self.lib.muted)).is_err() {
            self.notify_with(Cue::Warning, l::mute_failed());
        }
    }
    fn warn(&mut self, msg: impl Into<String>) {
        self.notify_with(Cue::Warning, msg);
    }
    fn notify_with(&mut self, cue: Cue, msg: impl Into<String>) {
        self.play(cue);
        self.notice = Some((msg.into(), Instant::now()));
    }
    fn active(&self, p: &Profile) -> bool {
        self.active
            .iter()
            .any(|a| a.id == p.id && a.engine == p.engine)
    }
    fn change_language(&mut self, language: l::Language, w: &mut Window, cx: &mut Cx) {
        if language == self.lib.language {
            return;
        }
        self.lib.language = language;
        self.matches = None;
        language.activate();
        gpui_component::set_locale(language.code());
        self.notice = None;
        if self.read_only || ipc::apply(Request::Language(self.lib.language)).is_err() {
            self.warn(l::language_failed());
        }
        let mut hint = |input: &InputBox, label: &'static str| {
            input.update(cx, |field, cx| field.set_placeholder(label, w, cx));
        };
        hint(&self.search, l::search());
        hint(&self.servers.host, l::ssh_hint());
        if let Some(ed) = &self.editor {
            hint(&ed.tag, l::tag_hint());
            hint(&ed.name, l::name_hint());
            hint(&ed.url, l::page_hint());
            hint(&ed.proxy, l::proxy_hint());
            hint(&ed.flags, l::flags_hint());
        }
        if let Some(v) = &self.viewer {
            hint(&v.location, l::address_hint());
        }
        for engine in provider::ALL {
            let item = &mut self.catalog.items[engine.index()];
            item.refresh(engine);
            hint(&item.options, l::defaults_hint());
        }
        cx.notify();
    }
    fn handle(&mut self, ev: Event, w: &mut Window, cx: &mut Cx) {
        match ev {
            Event::Popup(epoch, ticket) => {
                if self.panel.is_none()
                    && let Some(v) = &self.viewer
                    && v.epoch == epoch
                    && v.shortcut.is_none()
                    && !v.grid()
                    && !v.dragging
                    && v.anchor.is_none()
                {
                    self.open_panel(v.profile.clone(), Some(ticket), w, cx);
                }
            }
            Event::Server(a) => self.connected(*a, w, cx),
            Event::ServerDown => {
                if self.read_only {
                    return;
                }
                self.read_only = true;
                self.home(w);
                self.servers.visible = true;
                self.active.clear();
                self.matches = None;
                self.warn(l::service_down());
            }
            Event::Favicons(batch) => self.receive_icons(batch),
            Event::Board(update) => self.board.update(update, w),
            Event::GridTabs(epoch, tabs) => {
                if let Some(v) = self
                    .viewer
                    .as_mut()
                    .filter(|v| v.epoch == epoch && v.grid())
                {
                    v.index = monitor::selected(&tabs);
                    if tabs.len() != v.widths.len() {
                        v.widths = std::rc::Rc::new(vec![size(px(168.), px(34.)); tabs.len()]);
                    }
                    v.tabs = tabs;
                }
            }
            Event::Version(e, v) => {
                let item = &mut self.catalog.items[e.index()];
                item.checking = false;
                item.latest = v;
                item.refresh(e);
            }
            Event::Progress(e, step) => self.catalog.items[e.index()].job = Some(step),
            Event::Package(e, result) => {
                let item = &mut self.catalog.items[e.index()];
                item.job = None;
                item.refresh(e);
                if let Err(msg) = result {
                    item.error = Some(msg.clone());
                    self.warn(msg);
                } else {
                    let msg = if e == Engine::CloakBrowser && item.local.ready() && !item.licensed {
                        l::sdk_installed().into()
                    } else if item.local.ready() {
                        l::package_available(e.provider(), &item.local.version)
                    } else {
                        l::package_removed(e.provider())
                    };
                    self.notify_with(Cue::Confirm, msg);
                }
            }
            Event::Navigating(epoch, on) => {
                if let Some(v) = self.viewer.as_mut().filter(|v| v.epoch == epoch) {
                    v.navigating = on;
                }
            }
            Event::Scan(edits, scan) => {
                self.scanning = false;
                // A write overtook this poll. Retry with the previous revision.
                if self.read_only || self.edits != edits {
                    return;
                }
                let Some(snapshot) = scan else { return };
                self.revision = Some(snapshot.revision);
                let mut changed = false;
                if let Some(after) = snapshot.changed
                    && self.lib.profiles != after
                {
                    self.matches = None;
                    let existing: HashSet<_> =
                        self.lib.profiles.iter().map(|p| p.id.as_str()).collect();
                    for profile in &after {
                        if !existing.contains(profile.id.as_str()) {
                            activity::note(Some(profile), "CLI", l::cli_created());
                        }
                    }
                    self.lib.profiles = after;
                    changed = true;
                }
                let mut found = snapshot.running;
                // Keep temporary native sessions in window mode until they close.
                for p in &mut found {
                    if self
                        .active
                        .iter()
                        .any(|a| a.id == p.id && a.engine == p.engine && a.mode == Mode::Window)
                    {
                        p.mode = Mode::Window;
                    }
                }
                self.board
                    .external
                    .retain(|k| found.iter().any(|p| p.external && p.key() == *k));
                for p in found.iter_mut().filter(|p| p.external) {
                    p.tab_grid = self.board.external.contains(&p.key());
                }
                if found == self.active {
                    if changed {
                        cx.notify();
                    }
                    return;
                }
                for p in &found {
                    if !self.active(p) {
                        activity::note(
                            Some(p),
                            activity::provider(p),
                            if p.external {
                                l::terminal_detected()
                            } else {
                                l::session_ready()
                            },
                        );
                    }
                }
                for p in &self.active {
                    if !found.iter().any(|q| p.key() == q.key()) {
                        self.cursors.forget(&p.key());
                        self.board.rosters.remove(&p.key());
                        activity::note(Some(p), activity::provider(p), l::disconnected());
                    }
                }
                self.active = found;
                self.matches = None;
                if self.viewer.as_ref().is_some_and(|v| {
                    !self.active(&v.profile) && !self.pending.contains(&v.profile.key())
                }) {
                    self.home(w);
                    self.notify_with(Cue::Close, l::session_closed());
                }
            }
            Event::Addon(g, e) => self.panel_update(g, e, w),
            Event::Launch(p, out, panel) => {
                self.pending.remove(&p.key());
                match out {
                    Ok(()) => {
                        self.play(Cue::Ready);
                        if let Some(current) = self
                            .active
                            .iter_mut()
                            .find(|a| a.id == p.id && a.engine == p.engine)
                        {
                            current.mode = p.mode;
                        } else {
                            self.matches = None;
                            self.active.push(p.clone())
                        }
                        if !self.catalog.visible
                            && !self.board.visible
                            && p.mode == Mode::Inside
                            && self.editor.is_none()
                            && self.viewer.is_none()
                        {
                            self.watch(p.clone(), w, cx);
                        }
                        if panel && self.editor.is_none() && self.panel.is_none() {
                            self.show_panel(p, w, cx);
                        }
                    }
                    Err(msg) => self.warn(msg),
                }
            }
            Event::Closed(key, out) => {
                self.pending.remove(&key);
                if let Err(msg) = out {
                    self.warn(msg);
                } else {
                    self.play(Cue::Close);
                    self.active.retain(|p| p.key() != key);
                    self.matches = None;
                    self.cursors.forget(&key);
                    self.board.rosters.remove(&key);
                    if self.viewer.as_ref().is_some_and(|v| v.profile.key() == key) {
                        self.home(w);
                    }
                }
            }
            Event::Check(key, path, out) => {
                self.pending.remove("proxy");
                if !self.editor.as_ref().is_some_and(|ed| {
                    ed.draft.key() == key && ed.proxy_url(cx).as_ref() == Ok(&path)
                }) {
                    return;
                }
                match out {
                    Ok(()) => self.notify_with(Cue::Confirm, l::proxy_ok()),
                    Err(msg) => self.warn(msg),
                }
            }
            Event::PreviewError(epoch, msg) => {
                if let Some(v) = self
                    .viewer
                    .as_ref()
                    .filter(|v| v.epoch == epoch && !self.pending.contains(&v.profile.key()))
                {
                    activity::note(
                        Some(&v.profile),
                        activity::provider(&v.profile),
                        l::preview_offline(),
                    );
                    self.warn(msg);
                }
            }
            Event::Notice(epoch, msg) => {
                if self.viewer.as_ref().is_some_and(|v| v.epoch == epoch) {
                    self.warn(msg)
                }
            }
            Event::Copied(epoch, text) => {
                if self.viewer.as_ref().is_some_and(|v| v.epoch == epoch) && !text.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            Event::Cursor(epoch, cursor) => {
                if let Some(v) = self.viewer.as_mut().filter(|v| v.epoch == epoch) {
                    v.cursor = cursor;
                }
            }
            Event::Image(epoch, im, blur, url, tabs, index) => {
                let Some(v) = self
                    .viewer
                    .as_mut()
                    .filter(|v| v.epoch == epoch && !v.grid())
                else {
                    return;
                };
                if blur.is_some() {
                    if let Some(old) = v.blur.take() {
                        let _ = w.drop_image(old);
                    }
                    v.loaded = Instant::now();
                    v.blur = blur;
                }
                let first_frame = v.frame.is_none();
                if let Some(old) = v.frame.replace(im) {
                    let _ = w.drop_image(old);
                }
                if v.url != url && !v.location.focus_handle(cx).is_focused(w) {
                    v.location.update(cx, |i, cx| {
                        i.set_value(
                            if url == "about:blank" {
                                String::new()
                            } else {
                                url.clone()
                            },
                            w,
                            cx,
                        )
                    });
                    v.url = url;
                }
                if first_frame || v.tabs.len() != tabs.len() || v.index != index {
                    if tabs.len() != v.widths.len() {
                        v.widths = std::rc::Rc::new(vec![size(px(168.), px(34.)); tabs.len()]);
                    }
                    let width = f32::from(v.strip.bounds().size.width);
                    let offset = -f32::from(v.strip.offset().x);
                    let x = index as f32 * 172.;
                    if x < offset || x + 168. > offset + width {
                        let new_offset = if x < offset {
                            x
                        } else {
                            (x + 168. - width).max(0.)
                        };
                        let strip = v.strip.clone();
                        w.on_next_frame(move |_, _| {
                            strip.set_offset(point(px(-new_offset), px(0.)))
                        });
                    }
                }
                let adding = !v.profile.external
                    && v.profile.engine == Engine::Camoufox
                    && tabs
                        .get(index)
                        .is_some_and(|t| t.url == "about:blank" && t.title == l::shortcut_add());
                if adding && v.shortcut.is_none() {
                    let name = field("", l::shortcut_name(), w, cx);
                    let url = field("", "https://…", w, cx);
                    name.update(cx, |i, cx| i.focus(w, cx));
                    v.shortcut = Some((name, url));
                } else if !adding && v.shortcut.take().is_some() {
                    v.focus.focus(w);
                }
                v.tabs = tabs;
                v.index = index;
            }
        }
        cx.notify()
    }
    fn home(&mut self, w: &mut Window) {
        self.close_panel(w);
        self.tags.menu = None;
        self.servers.visible = false;
        self.catalog.visible = false;
        self.board.visible = false;
        self.board.clear(w);
        self.base_focus.focus(w);
        if let Some(mut v) = self.viewer.take() {
            v.icons.clear(w);
            if let Some(owner) = v.tabs.get(v.index).and_then(|t| t.tab.as_ref()) {
                self.last_tabs.insert(v.profile.key(), owner.clone());
            }
            for old in [v.frame, v.blur].into_iter().flatten() {
                let _ = w.drop_image(old);
            }
        }
        self.editor = None;
        self.transition = Instant::now();
    }
    fn change_theme(&mut self, i: usize, w: &mut Window, cx: &mut Cx) {
        if i == self.lib.theme {
            return;
        }
        self.prev_theme = self.lib.theme;
        self.lib.theme = i;
        self.theme_at = Instant::now();
        theme(i, w, cx);
        if !self.read_only && ipc::apply(Request::Theme(self.lib.theme)).is_err() {
            self.warn(l::theme_failed());
        }
    }
    fn edit(&mut self, p: Option<Profile>, w: &mut Window, cx: &mut Cx) {
        if self.read_only {
            return self.warn(l::fix_profiles());
        }
        if p.as_ref()
            .is_some_and(|p| self.active(p) || self.pending.contains(&p.key()))
        {
            return self.warn(l::stop_edit());
        }
        self.home(w);
        let creating = p.is_none();
        let original = p.clone();
        let draft = p.unwrap_or_else(|| {
            Profile::new(
                "",
                Engine::Camoufox,
                Mode::Inside,
                self.lib.profiles.len() % session::TONES.len(),
            )
        });
        let name = field(&draft.name, l::name_hint(), w, cx);
        let url = field(
            if draft.url == "about:blank" {
                ""
            } else {
                &draft.url
            },
            l::page_hint(),
            w,
            cx,
        );
        let (protocol, endpoint) = Protocol::from_profile(&draft);
        let proxy = field(endpoint, l::proxy_hint(), w, cx);
        // Accept a pasted URL while keeping the selector and input in sync.
        cx.subscribe_in(&proxy, w, |s, input, ev: &InputEvent, w, cx| {
            if matches!(ev, InputEvent::Change)
                && let Some(ed) = s.editor.as_mut().filter(|ed| ed.proxy == *input)
                && let Some((kind, host)) = Protocol::split(&text(input, cx))
                && !host.contains("://")
            {
                ed.protocol = kind;
                input.update(cx, |f, cx| f.set_value(host.to_owned(), w, cx));
                cx.notify();
            }
        })
        .detach();
        name.update(cx, |s, cx| s.focus(w, cx));
        let flags = field(&draft.flags, l::flags_hint(), w, cx);
        let tag = field("", l::tag_hint(), w, cx);
        cx.subscribe_in(&tag, w, |s, _, ev: &InputEvent, w, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                s.add_tags(w, cx);
                cx.notify();
            }
        })
        .detach();
        self.editor = Some(Editor {
            tag,
            protocol,
            menu: None,
            flags,
            draft,
            creating,
            original,
            picker: None,
            name,
            url,
            proxy,
        });
    }
    fn add_tags(&mut self, w: &mut Window, cx: &mut Cx) -> bool {
        let Some(ed) = self.editor.as_mut() else {
            return false;
        };
        let input = text(&ed.tag, cx);
        if input.is_empty() {
            return true;
        }
        let mut tags = ed.draft.labels();
        tags.extend(input.split(',').map(str::to_owned));
        if let Err(err) = ed.draft.set_tags(tags) {
            self.warn(err.to_string());
            return false;
        }
        ed.tag.update(cx, |i, cx| i.set_value("", w, cx));
        true
    }
    fn save(&mut self, run: bool, w: &mut Window, cx: &mut Cx) {
        if !self.add_tags(w, cx) {
            return;
        }
        let Some(ed) = &self.editor else { return };
        let mut p = ed.draft.clone();
        p.name = text(&ed.name, cx);
        p.flags = text(&ed.flags, cx);
        p.url = match session::address(&text(&ed.url, cx)) {
            Ok(s) => s,
            Err(e) => return self.warn(e.to_string()),
        };
        p.proxy = match ed.proxy_url(cx) {
            Ok(value) => value,
            Err(_) if p.engine.proxy() && p.proxy_pending && text(&ed.proxy, cx).is_empty() => {
                String::new()
            }
            Err(err) => return self.warn(err),
        };
        if !p.proxy.is_empty() {
            p.proxy_pending = false;
        }
        if p.proxy_pending && run {
            return self.warn(l::connection_needed());
        }
        match ipc::call::<Library>(Request::Save(p.clone(), Box::new(ed.original.clone()))) {
            Ok(lib) => {
                self.edits += 1;
                self.lib.profiles = lib.profiles;
                self.matches = None;
            }
            Err(err) => return self.warn(l::save_failed(err)),
        }
        self.filter = 0;
        self.tags.reset();
        self.search.update(cx, |s, cx| s.set_value("", w, cx));
        self.home(w);
        if run {
            self.start(p);
        } else {
            self.play(Cue::Confirm);
        }
    }
    fn start(&mut self, p: Profile) {
        self.launch_profile(p, false);
    }
    fn launch_profile(&mut self, p: Profile, extensions: bool) {
        if !ipc::available() {
            return self.warn(l::service_down());
        }
        if self.catalog.item(p.engine).job.is_some() {
            return self.warn(l::installing());
        }
        if self.active(&p) || !self.pending.insert(p.key()) {
            return;
        }
        let tx = self.tx.clone();
        ipc::worker(move || {
            let mut p = p;
            let panel = extensions && p.embedded_extensions();
            let request = if extensions && !panel {
                let request = Request::Extensions(p.clone());
                p.mode = Mode::Window;
                request
            } else {
                Request::Start(p.clone())
            };
            let out = ipc::apply(request).map_err(|e| e.to_string());
            let _ = tx.send(Event::Launch(p, out, panel));
        });
    }
    fn test_proxy(&mut self, cx: &mut Cx) {
        let Some(ed) = self.editor.as_ref().filter(|e| e.draft.engine.proxy()) else {
            return;
        };
        let path = match ed.proxy_url(cx) {
            Ok(value) if value.is_empty() => return self.warn(l::proxy_required()),
            Ok(value) => value,
            Err(err) => return self.warn(err),
        };
        let key = ed.draft.key();
        if !self.pending.insert("proxy".into()) {
            return;
        }
        let tx = self.tx.clone();
        ipc::worker(move || {
            let result = ipc::apply(Request::Check(path.clone())).map_err(|e| e.to_string());
            let _ = tx.send(Event::Check(key, path, result));
        });
    }
    fn stop(&mut self, p: Profile) {
        if p.external || !self.pending.insert(p.key()) {
            return;
        }
        let tx = self.tx.clone();
        ipc::worker(move || {
            let out = ipc::apply(Request::Stop(p.clone())).map_err(|e| e.to_string());
            let _ = tx.send(Event::Closed(p.key(), out));
        });
    }
    fn tab_command(&mut self, action: &'static str, index: usize, w: &mut Window, cx: &mut Cx) {
        let Some(v) = &mut self.viewer else { return };
        if v.grid() && matches!(action, "new_tab" | "switch" | "reopen") {
            v.grid.store(false, Ordering::Relaxed);
            self.transition = Instant::now();
        }
        let mut params = json!({});
        match action {
            "new_tab" => {
                v.location.update(cx, |i, cx| {
                    i.set_value("", w, cx);
                    i.focus(w, cx);
                });
                v.url.clear();
            }
            "switch" | "close_tab" => {
                let Some(tab) = v.tabs.get(index) else { return };
                if action == "close_tab"
                    && (tab.url.starts_with("http://") || tab.url.starts_with("https://"))
                    && session::address(&tab.url).is_ok()
                {
                    if v.closed.len() >= 12 {
                        v.closed.remove(0);
                    }
                    v.closed.push(tab.url.clone());
                }
                params = tab.target();
                if action == "switch" || tab.active {
                    v.focus.focus(w);
                    v.url.clear();
                    v.location.update(cx, |i, cx| i.set_value("", w, cx));
                }
            }
            "reopen" => {
                if let Some(url) = v.closed.pop() {
                    v.focus.focus(w);
                    let _ = v.command.send(("reopen", json!({"url":url})));
                }
                return;
            }
            _ => v.focus.focus(w),
        }
        let _ = v.command.send((action, params));
    }
    fn go(&mut self, w: &mut Window, cx: &mut Cx) {
        if let Some(v) = &self.viewer {
            match session::address(&text(&v.location, cx)) {
                Ok(url) => {
                    let _ = v.command.send(("open", json!({"url":url})));
                    v.focus.focus(w);
                }
                Err(e) => self.warn(e.to_string()),
            }
        }
    }
    fn send(&self, action: &'static str, params: Value) {
        if let Some(v) = &self.viewer {
            let _ = v.command.send((action, params));
        }
    }
    fn watch(&mut self, p: Profile, w: &mut Window, cx: &mut Cx) {
        if self.pending.contains(&p.key()) {
            return;
        }
        self.home(w);
        self.epoch += 1;
        let epoch = self.epoch;
        let location = field("", l::address_hint(), w, cx);
        cx.subscribe_in(&location, w, |s, _, ev: &InputEvent, w, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                s.go(w, cx);
                cx.notify()
            }
        })
        .detach();
        let (command, rx) = mpsc::channel::<(&'static str, Value)>();
        let focus = cx.focus_handle();
        focus.focus(w);
        let pointer = Arc::new(std::sync::Mutex::new(None));
        let remembered = self.last_tabs.get(&p.key()).cloned();
        let grid = Arc::new(AtomicBool::new(p.tab_grid));
        self.viewer = Some(Viewer {
            icons: favicons::Icons::default(),
            shortcut: None,
            grid: grid.clone(),
            from_monitor: false,
            navigating: false,
            profile: p.clone(),
            location,
            command,
            frame: None,
            blur: None,
            loaded: Instant::now(),
            url: String::new(),
            tabs: vec![],
            strip: gpui_component::VirtualListScrollHandle::new(),
            widths: Default::default(),
            pointer: pointer.clone(),
            cursor: CursorStyle::Arrow,
            dragging: false,
            anchor: None,
            expanded: false,
            closed: vec![],
            index: 0,
            focus,
            epoch,
        });
        let tx = self.tx.clone();
        let detect = p.embedded_extensions() && !self.servers.current.remote;
        ipc::worker(move || {
            let mut next_probe = Instant::now();
            let mut tab = if p.engine == Engine::Camoufox {
                remembered
            } else {
                None
            };
            let mut last_cursor = CursorStyle::Arrow;
            let mut recent = Instant::now();
            let mut deadline = Instant::now();
            let mut failed = false;
            let mut initial = true;
            loop {
                match rx.recv_timeout(
                    deadline
                        .saturating_duration_since(Instant::now())
                        .min(Duration::from_millis(20)),
                ) {
                    Ok((a, params)) => {
                        recent = Instant::now();
                        let nav = matches!(
                            a,
                            "open"
                                | "back"
                                | "forward"
                                | "reload"
                                | "switch"
                                | "new_tab"
                                | "close_tab"
                                | "reopen"
                        );
                        if nav {
                            let _ = tx.send(Event::Navigating(epoch, true));
                        }
                        if matches!(a, "mouse_up" | "mouse_down" | "mouse_click") || nav {
                            pointer.lock().unwrap().take();
                        }
                        let result = if a == "clipboard" {
                            if params["tab"].as_str() != tab.as_deref() {
                                continue;
                            }
                            let copy = matches!(params["op"].as_str(), Some("copy" | "cut"));
                            ipc::call::<Option<String>>(Request::Clipboard(
                                p.clone(),
                                tab.clone(),
                                params,
                            ))
                            .map(|value| {
                                if copy && let Some(text) = value {
                                    let _ = tx.send(Event::Copied(epoch, text));
                                }
                            })
                        } else if a == "reopen" {
                            ipc::browser_command(&p, "new_tab", json!({}), &mut tab)
                                .and_then(|_| ipc::browser_command(&p, "open", params, &mut tab))
                        } else {
                            ipc::browser_command(&p, a, params, &mut tab)
                        };
                        if let Err(e) = result {
                            let _ = tx.send(Event::Notice(epoch, e.to_string()));
                        }
                        if nav {
                            let _ = tx.send(Event::Navigating(epoch, false));
                        }
                        deadline = deadline.min(Instant::now() + Duration::from_millis(15));
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        let pending = pointer.lock().unwrap().take();
                        if let Some((x, y)) = pending
                            && let Ok(name) =
                                ipc::call::<String>(Request::Pointer(p.clone(), tab.clone(), x, y))
                        {
                            recent = Instant::now();
                            let cursor = match name.as_str() {
                                "pointer" => CursorStyle::PointingHand,
                                "text" | "vertical-text" => CursorStyle::IBeam,
                                "grab" => CursorStyle::OpenHand,
                                "grabbing" => CursorStyle::ClosedHand,
                                "crosshair" => CursorStyle::Crosshair,
                                "not-allowed" => CursorStyle::OperationNotAllowed,
                                "col-resize" | "ew-resize" => CursorStyle::ResizeLeftRight,
                                "row-resize" | "ns-resize" => CursorStyle::ResizeUpDown,
                                _ => CursorStyle::Arrow,
                            };
                            if cursor != last_cursor {
                                last_cursor = cursor;
                                let _ = tx.send(Event::Cursor(epoch, cursor));
                            }
                        }
                        if Instant::now() < deadline {
                            continue;
                        }
                        if grid.load(Ordering::Relaxed) {
                            initial = true;
                            match ipc::call::<Vec<session::Tab>>(Request::Tabs(
                                p.clone(),
                                tab.clone(),
                            )) {
                                Ok(tabs) => {
                                    tab = tabs
                                        .get(monitor::selected(&tabs))
                                        .and_then(|t| t.tab.clone());
                                    failed = false;
                                    let _ = tx.send(Event::GridTabs(epoch, tabs));
                                }
                                Err(e) => {
                                    if !failed {
                                        let _ = tx.send(Event::PreviewError(epoch, e.to_string()));
                                    }
                                    failed = true;
                                    // A transient navigation can interrupt title retrieval. Keep sampling the known pages.
                                }
                            }
                            deadline = Instant::now()
                                + Duration::from_millis(if failed { 950 } else { 395 });
                            continue;
                        }
                        if detect && Instant::now() >= next_probe {
                            let result = ipc::call::<Value>(Request::Addon(
                                p.clone(),
                                json!({"op":"probe"}),
                            ));
                            next_probe = Instant::now()
                                + Duration::from_millis(if result.is_err() { 5000 } else { 470 });
                            if let Ok(data) = result
                                && let Some(id) = data["ticket"].as_str()
                                && let Ok(ticket) = uuid::Uuid::parse_str(id)
                            {
                                let _ = tx.send(Event::Popup(epoch, ticket));
                            }
                        }
                        match ipc::frame(&p, &tab) {
                            Ok(f) => {
                                if initial || failed {
                                    activity::note(
                                        Some(&p),
                                        activity::provider(&p),
                                        l::preview_online(),
                                    );
                                }
                                failed = false;
                                if tab != f.tab {
                                    last_cursor = CursorStyle::Arrow;
                                    let _ = tx.send(Event::Cursor(epoch, last_cursor));
                                }
                                tab = f.tab;
                                let blur = if initial {
                                    initial = false;
                                    let h = (200 * f.pixels.height() / f.pixels.width().max(1))
                                        .clamp(1, 400);
                                    let small = ::image::imageops::thumbnail(&f.pixels, 200, h);
                                    Some(texture(::image::imageops::blur(&small, 3.2)))
                                } else {
                                    None
                                };
                                if tx
                                    .send(Event::Image(
                                        epoch,
                                        texture(f.pixels),
                                        blur,
                                        f.url,
                                        f.tabs,
                                        f.index,
                                    ))
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            Err(e) => {
                                if !failed {
                                    let _ = tx.send(Event::PreviewError(epoch, e.to_string()));
                                }
                                failed = true;
                            }
                        }
                        deadline = Instant::now()
                            + Duration::from_millis(if failed {
                                950
                            } else if recent.elapsed() > Duration::from_secs(3) {
                                145
                            } else if p.engine == Engine::Camoufox {
                                58
                            } else {
                                32
                            });
                    }
                }
            }
        });
    }
}
actions!(tocanix, [Quit]);
fn main() {
    if let Some(out) = std::env::args().nth(1).filter(|s| s == "target/mark.png") {
        dock::icon().save(out).unwrap();
        return;
    }
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if !args.is_empty() && !args[0].starts_with("-psn_") {
        ipc::cli(&args);
        return;
    }
    Application::new()
        .with_assets(gpui_component_assets::Assets)
        .run(|cx| {
            gpui_component::init(cx);
            cx.set_global(views::Motion::default());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            let opts = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1150.), px(756.)),
                    cx,
                ))),
                window_min_size: Some(size(px(960.), px(638.))),
                titlebar: Some(TitlebarOptions {
                    title: Some(l::brand().into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(20.), px(18.))),
                }),
                ..Default::default()
            };
            cx.open_window(opts, |w, cx| {
                let desk = cx.new(|cx| Desk::new(w, cx));
                cx.new(|cx| Root::new(desk, w, cx))
            })
            .unwrap();
        });
}
