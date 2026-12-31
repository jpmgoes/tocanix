use super::*;
use profile_rows::{TagOption, Tags};

#[derive(Default)]
pub struct TagFilter {
    pub selected: Tags,
    pub menu: Option<Menu>,
    pub revision: usize,
}

pub struct Menu {
    pub opened: Instant,
    pub search: InputBox,
    pub options: Vec<TagOption>,
    pub visible: Vec<usize>,
    pub cursor: Option<usize>,
    pub scroll: UniformListScrollHandle,
}

impl TagFilter {
    pub fn reset(&mut self) {
        self.selected.clear();
        self.revision += 1;
    }

    pub fn toggle(&mut self, index: usize) {
        let Some(menu) = &self.menu else { return };
        let Some(item) = menu.options.get(index) else {
            return;
        };
        if self.selected.remove(&item.key).is_none() {
            self.selected.insert(item.key.clone(), item.name.clone());
        }
        self.revision += 1;
    }
}

pub fn display(name: &str) -> &str {
    if name.is_empty() { l::tag_none() } else { name }
}

impl Menu {
    fn filter(&mut self, query: &str) {
        self.visible = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                (query.is_empty() || display(&item.name).to_lowercase().contains(query))
                    .then_some(i)
            })
            .collect();
        self.cursor = (!query.is_empty() && !self.visible.is_empty()).then_some(0);
        if !self.visible.is_empty() {
            self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
    }
}

impl Desk {
    pub fn open_tags(&mut self, w: &mut Window, cx: &mut Cx) {
        let search = field("", l::tag_find(), w, cx);
        cx.subscribe(&search, |desk, field, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(menu) = desk.tags.menu.as_mut()
                && field == menu.search
            {
                menu.filter(&text(&field, cx).to_lowercase());
                cx.notify();
            }
        })
        .detach();
        let mut options = if self.board.visible {
            profile_rows::options(&self.active, &[], &self.tags.selected)
        } else {
            profile_rows::options(&self.lib.profiles, &self.active, &self.tags.selected)
        };
        // Pin selections only on open so the list stays still between clicks.
        if !self.tags.selected.is_empty() {
            options.sort_by_key(|item| !self.tags.selected.contains_key(&item.key));
        }
        self.tags.menu = Some(Menu {
            opened: Instant::now(),
            search: search.clone(),
            visible: (0..options.len()).collect(),
            options,
            cursor: None,
            scroll: Default::default(),
        });
        search.update(cx, |s, cx| s.focus(w, cx));
    }

    pub fn close_tags(&mut self, w: &mut Window) {
        self.tags.menu = None;
        self.base_focus.focus(w);
    }

    pub fn tag_key(&mut self, key: &str, w: &mut Window) -> bool {
        let Some(menu) = self.tags.menu.as_mut() else {
            return false;
        };
        let n = menu.visible.len();
        match key {
            "escape" | "tab" => self.close_tags(w),
            "down" | "up" if n > 0 => {
                let i = match (key, menu.cursor) {
                    ("up", Some(i)) => i.saturating_sub(1),
                    ("up", None) => n - 1,
                    (_, Some(i)) => (i + 1).min(n - 1),
                    _ => 0,
                };
                menu.cursor = Some(i);
                menu.scroll.scroll_to_item(i, ScrollStrategy::Center);
            }
            "enter" => {
                if let Some(i) = menu.cursor {
                    let index = menu.visible[i];
                    self.tags.toggle(index);
                    self.matches = None;
                } else {
                    self.close_tags(w);
                }
            }
            _ => return false,
        }
        true
    }
}
