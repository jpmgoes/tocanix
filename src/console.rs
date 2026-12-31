use super::*;
use camoufox_app::activity::{self, Entry};
use std::collections::VecDeque;

pub struct Console {
    pub visible: bool,
    pub cli_only: bool,
    pub scroll: ScrollHandle,
    pub rows: VecDeque<Entry>,
    pub frozen: Option<VecDeque<Entry>>,
    receiver: Receiver<Entry>,
    changed: Instant,
    from: f32,
}
impl Console {
    pub fn new() -> Self {
        let receiver = activity::listen();
        activity::note(
            None,
            "App",
            "Monitor iniciado · observando sessões do camoufox-cli",
        );
        Self {
            receiver,
            visible: false,
            cli_only: false,
            scroll: Default::default(),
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
        refresh && self.visible && self.frozen.is_none()
    }
    pub fn toggle(&mut self) {
        self.from = self.progress();
        self.visible = !self.visible;
        self.changed = Instant::now();
        if self.visible {
            self.scroll.set_offset(point(px(0.), px(0.)));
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
            self.scroll.set_offset(point(px(0.), px(0.)));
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
