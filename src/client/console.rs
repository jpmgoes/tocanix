use super::*;
use camoufox_app::activity::{self, Entry};
use std::collections::VecDeque;

pub struct Console {
    pub visible: bool,
    pub cli_only: bool,
    pub scroll: ListState,
    indices: Vec<usize>,
    pub rows: VecDeque<Entry>,
    pub frozen: Option<VecDeque<Entry>>,
    receiver: Receiver<Entry>,
    changed: Instant,
    from: f32,
}
impl Console {
    pub fn new() -> Self {
        let receiver = activity::listen();
        activity::note(None, l::app(), l::monitor_started());
        Self {
            receiver,
            visible: false,
            cli_only: false,
            scroll: ListState::new(0, ListAlignment::Top, px(50.)),
            indices: vec![],
            rows: Default::default(),
            frozen: None,
            changed: Instant::now(),
            from: 0.,
        }
    }
    pub fn update(&mut self) -> bool {
        let mut refresh = false;
        while let Ok(item) = self.receiver.try_recv() {
            if let Some(row) = self.rows.iter_mut().find(|row| row.id == item.id) {
                *row = item;
            } else {
                self.rows.push_front(item);
                self.rows.truncate(300);
            }
            refresh = true;
        }
        if refresh && self.frozen.is_none() {
            self.sync_list(false);
        }
        refresh && self.visible && self.frozen.is_none()
    }
    // Log messages can wrap, so let GPUI measure only the visible rows.
    pub fn sync_list(&mut self, reset: bool) {
        let rows = self.frozen.as_ref().unwrap_or(&self.rows);
        self.indices.clear();
        self.indices.extend(
            rows.iter()
                .enumerate()
                .filter(|(_, e)| !self.cli_only || e.source == "CLI")
                .map(|(i, _)| i),
        );
        if reset {
            self.scroll.reset(self.indices.len());
        } else {
            let top = self.scroll.logical_scroll_top();
            self.scroll
                .splice(0..self.scroll.item_count(), self.indices.len());
            self.scroll.scroll_to(top);
        }
    }
    pub fn entry(&self, i: usize) -> &Entry {
        &self.frozen.as_ref().unwrap_or(&self.rows)[self.indices[i]]
    }
    pub fn toggle(&mut self) {
        self.from = self.progress();
        self.visible = !self.visible;
        self.changed = Instant::now();
        if self.visible {
            self.sync_list(true);
        }
    }
    pub fn progress(&self) -> f32 {
        self.from + (self.visible as u8 as f32 - self.from) * ease(self.changed)
    }
    pub fn pause(&mut self) {
        self.frozen = if self.frozen.is_some() {
            None
        } else {
            Some(self.rows.clone())
        };
        if self.frozen.is_none() {
            self.sync_list(true);
        }
    }
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.frozen
            .as_ref()
            .unwrap_or(&self.rows)
            .iter()
            .filter(|e| !self.cli_only || e.source == "CLI")
    }
    pub fn copy(&self, cx: &mut Cx) {
        let lines = self
            .entries()
            .map(Entry::line)
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(ClipboardItem::new_string(lines));
    }
}
