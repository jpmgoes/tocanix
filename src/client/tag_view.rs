use super::*;

impl Desk {
    fn tag_option(&self, row_index: usize, c: Palette, cx: &mut Cx) -> Div {
        let menu = self.tags.menu.as_ref().unwrap();
        let index = menu.visible[row_index];
        let item = &menu.options[index];
        let active = self.tags.selected.contains_key(&item.key);
        let name = tag_filter::display(&item.name).to_owned();
        let fg = if active { c.accent } else { c.fg };
        let check = row()
            .justify_center()
            .flex_shrink_0()
            .size(px(17.))
            .rounded(px(5.))
            .border_1()
            .border_color(if active { c.accent } else { c.muted })
            .when(active, |d| {
                d.bg(c.accent)
                    .child(Icon::new(I::Check).with_size(px(13.)).text_color(c.ink))
            });
        let button = button(format!("tag-option-{index}"), c, cx, move |s, w, cx| {
            s.tags.toggle(index);
            s.matches = None;
            if let Some(menu) = s.tags.menu.as_mut() {
                menu.cursor = menu.visible.iter().position(|&i| i == index);
                menu.search.update(cx, |f, cx| f.focus(w, cx));
            }
        })
        .h(px(34.))
        .w_full()
        .px_2()
        .gap_2()
        .when(active, |d| d.bg(c.tint))
        .when(menu.cursor == Some(row_index), |d| {
            d.border_1().border_color(shade(c.accent, 0.6))
        })
        .child(check)
        .child(title(name.clone(), 13., fg).flex_1().min_w_0().truncate())
        .child(label(item.count.to_string(), 12., c.muted))
        .when(name.chars().count() > 24, |d| {
            d.tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(name.clone()).build(w, cx))
        });
        div().w_full().h(px(36.)).child(button)
    }

    pub(super) fn tag_select(&self, c: Palette, cx: &mut Cx) -> Div {
        let count = self.tags.selected.len();
        let open = self.tags.menu.is_some();
        let fg = if count > 0 || open { c.accent } else { c.fg };
        let caption = self
            .tags
            .selected
            .values()
            .next()
            .map(|s| tag_filter::display(s))
            .unwrap_or(l::tags())
            .to_owned();
        let mut wrap = col().w(px(158.)).flex_shrink_0().relative().child(
            button("tag-filter", c, cx, Desk::open_tags)
                .h(px(36.))
                .w_full()
                .px_2()
                .border_1()
                .border_color(if open || count > 0 {
                    shade(c.accent, 0.65)
                } else {
                    c.line
                })
                .bg(if count > 0 { c.tint } else { c.card })
                .child(icon(I::Settings2, fg))
                .child(
                    title(caption, 13., fg)
                        .flex_1()
                        .min_w_0()
                        .text_center()
                        .truncate(),
                )
                .when(count > 1, |d| {
                    d.child(
                        title(format!("+{}", count - 1), 11.5, c.ink)
                            .px(px(6.))
                            .bg(c.accent)
                            .rounded_full(),
                    )
                })
                .child(icon(if open { I::ChevronUp } else { I::ChevronDown }, fg)),
        );
        let Some(menu) = self.tags.menu.as_ref() else {
            return wrap;
        };
        let t = ease(menu.opened);
        let n = menu.visible.len();
        let list = div()
            .w_full()
            .h(px(36. * menu.options.len().clamp(1, 6) as f32));
        let list = if n == 0 {
            list.child(row().size_full().justify_center().child(label(
                l::tag_empty(),
                13.,
                c.muted,
            )))
        } else {
            list.child(
                lazy_rows("tag-choices", n, cx, move |desk, i, cx| {
                    desk.tag_option(i, c, cx)
                })
                .track_scroll(menu.scroll.clone())
                .with_decoration(Fade(c.card, 15.)),
            )
        };
        let panel = col()
            .id("tag-menu")
            .absolute()
            .right_0()
            .top(px(37. + 6. * t))
            .w(px(284.))
            .p(px(9.))
            .gap(px(7.))
            .opacity(t)
            .bg(c.card)
            .border_1()
            .border_color(c.line)
            .rounded(px(13.))
            .shadow_lg()
            .occlude()
            .child(
                row()
                    .px_1()
                    .gap_2()
                    .child(title(l::tags(), 14., c.fg))
                    .child(spacer())
                    .child(label(l::tag_any(), 12., c.muted)),
            )
            .child(
                row()
                    .w_full()
                    .h(px(34.))
                    .px_2()
                    .gap_2()
                    .bg(c.rail)
                    .border_1()
                    .border_color(c.line)
                    .rounded(px(8.))
                    .child(icon(I::Search, c.muted))
                    .child(
                        Input::new(&menu.search)
                            .appearance(false)
                            .cleanable(true)
                            .small()
                            .px_0(),
                    ),
            )
            .child(list)
            .child(
                row()
                    .border_t_1()
                    .border_color(c.line)
                    .pt(px(7.))
                    .child(
                        button("tags-clear", c, cx, |s, w, _| {
                            s.tags.reset();
                            s.matches = None;
                            s.close_tags(w);
                        })
                        .h(px(30.))
                        .gap_1()
                        .child(icon(I::Close, c.muted))
                        .child(title(l::tag_reset(), 12.5, c.muted)),
                    )
                    .child(spacer())
                    .child(
                        button("tags-done", c, cx, |s, w, _| s.close_tags(w))
                            .h(px(30.))
                            .bg(c.tint)
                            .child(title(l::tag_done(), 12.5, c.accent)),
                    ),
            );
        wrap = wrap.child(deferred(panel));
        wrap
    }
}
