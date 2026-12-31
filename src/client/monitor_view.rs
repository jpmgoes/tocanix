use super::*;
use session::Tab;

pub(super) fn layout_icon(grid: bool, fg: Rgba) -> Div {
    let mut shape = col().gap(px(2.)).w(px(16.));
    for _ in 0..if grid { 2 } else { 1 } {
        let mut band = row().gap(px(2.));
        for _ in 0..2 {
            band = band.child(
                div()
                    .w(px(7.))
                    .h(px(if grid { 6. } else { 13. }))
                    .rounded(px(1.6))
                    .border_1()
                    .border_color(fg)
                    .bg(shade(fg, 0.18)),
            );
        }
        shape = shape.child(band);
    }
    shape
}
pub(super) fn layouts(v: &Viewer, c: Palette, cx: &mut Cx) -> Div {
    let mut bar = row()
        .gap(px(2.))
        .rounded(px(10.))
        .p(px(3.))
        .bg(c.rail)
        .border_1()
        .border_color(c.line)
        .flex_shrink_0();
    for (grid, hint) in [(false, l::strip_tabs()), (true, l::grid_tabs())] {
        let chosen = grid == v.grid();
        bar = bar.child(
            button(format!("layout-{grid}"), c, cx, move |s, w, _| {
                s.layout(grid, w)
            })
            .w(px(36.))
            .h(px(28.))
            .px_0()
            .rounded(px(7.))
            .when(chosen, |b| b.bg(c.tint))
            .child(layout_icon(grid, if chosen { c.accent } else { c.muted }))
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint).build(w, cx)),
        );
    }
    bar
}

// Choose the matrix with the largest contained 16:10 preview. Leave the
// last row aligned and allow scrolling rather than shrinking below the floor.
#[derive(Clone, Copy)]
struct Matrix {
    cols: usize,
    height: f32,
    width: f32,
    gap: f32,
}
impl Matrix {
    fn fit(n: usize, width: f32, height: f32, min_width: f32, header: f32, gap: f32) -> Self {
        let count = n.max(1);
        let limit = count.min(((width + gap) / (min_width + gap)).floor().max(1.) as usize);
        let mut best = None;
        // Once scrolling is inevitable, fill the available columns even
        // when the last row has gaps.
        let min_height = min_width / 1.85 + header;
        let overflow = count.div_ceil(limit) as f32 * (min_height + gap) > height + gap;
        for cols in (if overflow { limit } else { 1 })..=limit {
            let rows = count.div_ceil(cols);
            let w = (width + gap) / cols as f32 - gap;
            let h = (height + gap) / rows as f32 - gap;
            let h = h.max(min_height).min(w / 1.55 + header);
            let score = (w / 1.6).min(h - header) - (rows * cols - count) as f32 * 0.8;
            if best.is_none_or(|(old, _)| score > old) {
                best = Some((
                    score,
                    Self {
                        cols,
                        height: h,
                        width: w,
                        gap,
                    },
                ));
            }
        }
        best.unwrap().1
    }
    // A profile can contain several rows of pages. Only individual pages
    // should be constrained by the aspect ratio of a single viewport.
    fn profiles(n: usize, width: f32, height: f32) -> Self {
        let mut grid = Self::fit(n, width, height, 284., 62., 14.);
        let rows = n.max(1).div_ceil(grid.cols) as f32;
        grid.height = grid.height.max((height + grid.gap) / rows - grid.gap);
        grid
    }
    fn top_offset(self, n: usize, available: f32) -> f32 {
        let content = n.div_ceil(self.cols) as f32 * (self.height + self.gap) - self.gap;
        ((available - content) / 2.).max(0.)
    }
    fn draw(
        self,
        id: impl Into<ElementId>,
        n: usize,
        cx: &Cx,
        cell: impl Fn(&Desk, usize, &mut Cx) -> Div + 'static,
    ) -> UniformList {
        lazy_rows(id, n.div_ceil(self.cols), cx, move |desk, line, cx| {
            let start = line * self.cols;
            row()
                .w_full()
                .gap(px(self.gap))
                .h(px(self.height + self.gap))
                .pb(px(self.gap))
                .children((start..start + self.cols).map(|i| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .when(i < n, |d| d.child(cell(desk, i, cx)))
                }))
        })
    }
}
impl Desk {
    fn board_size(&self, w: &Window) -> (f32, f32) {
        let expanded = self.viewer.as_ref().is_some_and(|v| v.expanded);
        let h = f32::from(w.viewport_size().height);
        (
            f32::from(w.viewport_size().width) - if expanded { 64. } else { 290. },
            h - 66. - (h * 0.32).clamp(192., 360.) * self.logs.progress(),
        )
    }
    fn tile(&self, p: &Profile, t: &Tab, mini: bool, c: Palette, cx: &mut Cx) -> Div {
        let id = format!("preview-{}-{}", p.key(), t.index);
        let tile = t
            .tab
            .as_ref()
            .and_then(|tab| self.board.tiles.get(&(p.key(), tab.clone())));
        let image = tile.and_then(|tile| tile.image.as_ref());
        let pilot = self.cursors.get(p, t.tab.as_deref());
        let failed = tile.is_some_and(|tile| tile.failed);
        let fg = if t.active { c.accent } else { c.muted };
        let host = url::Url::parse(&t.url)
            .ok()
            .and_then(|url| {
                url.host_str()
                    .map(|s| s.trim_start_matches("www.").to_owned())
            })
            .unwrap_or_else(|| t.caption());
        let caption = if failed {
            l::unavailable_preview().into()
        } else if t.tab.is_none() {
            l::popup_preview().into()
        } else {
            t.caption()
        };
        let profile = p.clone();
        let target = t.clone();
        let mut preview = button(id.clone(), c, cx, move |s, w, cx| {
            s.inspect(profile.clone(), target.clone(), w, cx)
        })
        .flex_1()
        .flex_shrink()
        .min_h_0()
        .w_full()
        .p_0()
        .bg(c.rail)
        .rounded(px(7.))
        .overflow_hidden()
        .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(caption.clone()).build(w, cx));
        if let Some(tab) = t.tab.as_ref() {
            preview = preview.child(self.board.viewport.marker(p.key(), Some(tab.clone())));
        }
        if let Some(im) = image {
            let progress = tile.and_then(|t| t.arrived).map(ease).unwrap_or(1.);
            preview = preview.child(
                img(im.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .opacity(if failed { 0.55 } else { progress }),
            );
            if progress < 1.
                && let Some(blur) = tile.and_then(|t| t.blur.as_ref())
            {
                preview = preview.child(
                    img(blur.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain)
                        .opacity(1. - progress),
                );
            }
            if let Some(a) = pilot {
                preview = preview.child(a.overlay(im, mini));
            }
        } else if failed || t.tab.is_none() {
            let reason = if failed {
                l::unavailable_preview()
            } else {
                l::popup_preview()
            };
            preview = preview
                .child(icon(I::TriangleAlert, c.muted))
                .when(!mini, |d| d.child(label(reason, 11., c.muted).truncate()));
        } else {
            preview = preview.child(busy(format!("load-{id}"), c));
        }
        let mut card = col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .bg(c.card)
            .border_1()
            .border_color(if let Some(a) = pilot {
                a.color()
            } else if t.active {
                shade(c.accent, 0.65)
            } else {
                c.line
            })
            .overflow_hidden()
            .rounded(px(if mini { 8. } else { 12. }))
            .p(px(if mini { 1. } else { 4. }))
            .when(pilot.is_some(), |d| {
                d.border_2().p(px(if mini { 0. } else { 3. }))
            });
        let status = if failed {
            c.red
        } else if image.is_some() {
            c.green
        } else {
            c.muted
        };
        if failed && image.is_some() {
            preview = preview.child(
                row()
                    .absolute()
                    .bottom(px(6.))
                    .bg(c.card)
                    .rounded(px(5.))
                    .px_2()
                    .child(label(l::stale_preview(), 11., c.red)),
            );
        }
        if mini {
            // Keep the site label outside the viewport, even on very small tiles.
            return card
                .child(
                    row()
                        .h(px(19.))
                        .gap_1()
                        .px_1()
                        .flex_shrink_0()
                        .child(dot(status))
                        .child(label(host, 10.5, c.fg).min_w_0().flex_1().truncate()),
                )
                .child(preview);
        }
        let idx = t.index;
        card = card.child(
            row()
                .h(px(32.))
                .flex_shrink_0()
                .gap(px(7.))
                .px(px(5.))
                .child(dot(status))
                .child(
                    title(host.clone(), 12.5, fg)
                        .min_w_0()
                        .max_w(relative(0.56))
                        .truncate(),
                )
                .child(
                    label(
                        if host.eq_ignore_ascii_case(&t.caption()) {
                            String::new()
                        } else {
                            t.caption()
                        },
                        11.5,
                        c.muted,
                    )
                    .truncate()
                    .min_w_0()
                    .flex_1(),
                )
                .child(
                    button(format!("close-{id}"), c, cx, move |s, w, cx| {
                        s.tab_command("close_tab", idx, w, cx)
                    })
                    .size(px(22.))
                    .px_0()
                    .child(Icon::new(I::Close).with_size(px(13.)).text_color(c.muted))
                    .tooltip(|w, cx| {
                        gpui_component::tooltip::Tooltip::new(l::tab_close()).build(w, cx)
                    }),
                ),
        );
        card.child(preview)
    }
    pub(super) fn tab_matrix(&self, v: &Viewer, w: &Window, c: Palette, cx: &mut Cx) -> Div {
        let (width, height) = self.board_size(w);
        let m = Matrix::fit(v.tabs.len(), width, height - 133., 161., 42., 10.);
        let grid = col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .track_focus(&v.focus);
        if v.tabs.is_empty() {
            return grid.child(label(l::waiting_preview(), 13., c.muted));
        }
        grid.pt(px(m.top_offset(v.tabs.len(), height - 133.)))
            .child(
                m.draw(
                    ("tab-grid", v.epoch),
                    v.tabs.len(),
                    cx,
                    move |desk, i, cx| {
                        let view = desk.viewer.as_ref().unwrap();
                        desk.tile(&view.profile, &view.tabs[i], false, c, cx)
                    },
                )
                .with_decoration(Fade(c.bg, 25.)),
            )
    }
    pub(super) fn profile_matrix(&mut self, w: &Window, c: Palette, cx: &mut Cx) -> Div {
        let (width, height) = self.board_size(w);
        self.refresh_rows(cx);
        let n = self.matches.as_ref().unwrap().monitor.len();
        let mut panel = col().size_full().gap(px(12.)).child(
            row()
                .h(px(38.))
                .flex_shrink_0()
                .gap_2()
                .child(title(l::monitor_title(), 24., c.fg))
                .child(spacer())
                .child(dot(if n > 0 { c.green } else { c.muted }))
                .child(label(l::monitor_total(n), 13., c.muted))
                .child(self.tag_select(c, cx)),
        );
        if n == 0 && !self.active.is_empty() {
            return panel.child(
                col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(icon(I::Inbox, c.muted))
                    .child(label(l::no_matches(), 14., c.muted))
                    .child(
                        button("monitor-reset-tags", c, cx, |s, _, _| {
                            s.tags.reset();
                            s.matches = None;
                        })
                        .bg(c.tint)
                        .child(title(l::tag_reset(), 13., c.accent)),
                    ),
            );
        }
        if n == 0 {
            return panel.child(
                col()
                    .flex_1()
                    .rounded(px(18.))
                    .bg(c.card)
                    .border_1()
                    .border_color(c.line)
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(self.portrait(TONES[1], 60., c))
                    .child(title(l::monitor_empty(), 18., c.fg))
                    .child(label(l::monitor_start(), 14., c.muted))
                    .child(
                        button("library-back", c, cx, |s, w, _| {
                            s.home(w);
                            s.filter = 0;
                        })
                        .bg(c.tint)
                        .child(icon(I::LayoutDashboard, c.accent))
                        .child(title(l::back_library(), 13., c.accent)),
                    ),
            );
        }
        let m = Matrix::profiles(n, width, height - 86.);
        let body = m.draw(
            ("profile-grid", self.tags.revision),
            n,
            cx,
            move |desk, i, cx| {
                let index = desk.matches.as_ref().unwrap().monitor[i];
                desk.profile_card(index, m, c, cx)
            },
        );
        panel = panel.child(
            col()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(body.with_decoration(Fade(c.bg, 30.))),
        );
        panel.child(label(l::monitor_hint(), 12., c.muted))
    }
    fn profile_card(&self, i: usize, m: Matrix, c: Palette, cx: &mut Cx) -> Div {
        let p = &self.active[i];
        let key = p.key();
        let list = self.board.rosters.get(&key);
        let tabs = list.map(|r| r.tabs.as_slice()).unwrap_or_default();
        let selected = monitor::visible(tabs, p.tab_grid);
        let profile = p.clone();
        let mut card = col()
            .relative()
            .child(self.board.viewport.marker(key.clone(), None))
            .size_full()
            .rounded(px(14.))
            .bg(c.card)
            .border_1()
            .border_color(c.line)
            .overflow_hidden()
            .p(px(8.))
            .gap(px(6.))
            .child(
                button(format!("open-{key}"), c, cx, move |s, w, cx| {
                    if !s.pending.contains(&profile.key()) {
                        s.watch(profile.clone(), w, cx);
                        if let Some(v) = s.viewer.as_mut() {
                            v.from_monitor = true;
                        }
                    }
                })
                .w_full()
                .px_1()
                .h(px(33.))
                .child(self.portrait(p.tone(), 26., c))
                .child(
                    title(p.name.clone(), 14., c.fg)
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                )
                .child(label(l::tab_total(tabs.len()), 12., c.muted))
                .child(layout_icon(p.tab_grid, c.accent))
                .child(icon(I::ArrowRight, c.muted)),
            );
        if list.is_some_and(|r| r.failed) && !selected.is_empty() {
            card = card.child(label(l::stale_preview(), 11., c.red));
        }
        if selected.is_empty() {
            return card.child(
                row()
                    .flex_1()
                    .justify_center()
                    .bg(c.rail)
                    .rounded(px(9.))
                    .gap_2()
                    .when(list.is_some_and(|r| r.failed), |d| {
                        d.child(label(l::unavailable_preview(), 13., c.red))
                    })
                    .when(list.is_none_or(|r| !r.failed), |d| {
                        d.child(busy(format!("waiting-{key}"), c)).child(label(
                            l::waiting_preview(),
                            13.,
                            c.muted,
                        ))
                    }),
            );
        }
        let sub = Matrix::fit(selected.len(), m.width - 18., m.height - 60., 78., 23., 4.);
        let sublist = sub.draw(
            SharedString::from(format!("sub-{key}")),
            selected.len(),
            cx,
            move |desk, j, cx| {
                let p = &desk.active[i];
                let tabs = &desk.board.rosters[&p.key()].tabs;
                let t = if p.tab_grid {
                    &tabs[j]
                } else {
                    &tabs[monitor::selected(tabs)]
                };
                desk.tile(p, t, true, c, cx)
            },
        );
        let handle = list.unwrap().scroll.clone();
        let inner = handle.0.borrow().base_handle.clone();
        let offset = inner.offset().y;
        // Route a wheel gesture to one grid. Bubble at the boundaries so
        // the outer monitor remains scrollable over a full row of profiles.
        let sublist = sublist
            .with_decoration(Fade(c.card, 15.))
            .track_scroll(handle)
            .on_scroll_wheel(move |ev, w, cx| {
                let dy = ev.delta.pixel_delta(w.line_height()).y;
                let limit = inner.max_offset().height;
                if limit > px(sub.gap)
                    && ((dy < px(0.) && offset > -limit + px(0.5))
                        || (dy > px(0.) && offset < px(-0.5)))
                {
                    cx.stop_propagation();
                }
            });
        card.child(
            col()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .pt(px(sub.top_offset(selected.len(), m.height - 60.)))
                .child(sublist),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Matrix;
    #[test]
    fn two_profiles_get_two_large_previews_each() {
        let outer = Matrix::profiles(2, 860., 604.);
        let inner = Matrix::fit(2, outer.width - 18., outer.height - 60., 78., 23., 4.);
        assert_eq!(outer.cols, 2);
        assert_eq!(inner.cols, 1);
        assert!(inner.width > 390. && inner.height > 250.);
        assert_eq!(inner.top_offset(10, 400.), 0.);
    }
    #[test]
    fn large_grids_fill_the_viewport_before_scrolling() {
        let tabs = Matrix::fit(101, 860., 557., 161., 42., 10.);
        assert_eq!(tabs.cols, 5);
        assert_eq!(tabs.top_offset(101, 557.), 0.);
        assert_eq!(Matrix::profiles(101, 860., 604.).cols, 2);
    }
    #[test]
    fn matrices_fit_common_counts() {
        for n in [1, 2, 3, 4, 6, 10] {
            let m = Matrix::fit(n, 860., 557., 161., 40., 10.);
            assert!(m.width >= 161.);
            assert!((m.height + m.gap) * n.div_ceil(m.cols) as f32 <= 557. + m.gap + 0.1);
        }
    }
}
