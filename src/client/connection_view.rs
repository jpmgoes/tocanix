use super::*;

impl Desk {
    fn protocol_select(&self, e: &Editor, c: Palette, cx: &mut Cx) -> Div {
        let open = e.menu_open();
        let mut anchor = col().relative().flex_shrink_0().child(
            button("proxy-protocol", c, cx, |s, w, _| {
                s.base_focus.focus(w);
                if let Some(ed) = &mut s.editor {
                    ed.menu = Some(connection::Menu {
                        opened: Instant::now(),
                        selected: Protocol::OPTIONS
                            .iter()
                            .position(|v| *v == ed.protocol)
                            .unwrap_or(0),
                    });
                }
            })
            .h(px(38.))
            .w(px(122.))
            .px(px(10.))
            .bg(if open { c.tint } else { c.card })
            .border_1()
            .border_color(if open { c.accent } else { c.line })
            .child(title(e.protocol.label(), 13., c.fg))
            .child(spacer())
            .child(icon(
                if open { I::ChevronUp } else { I::ChevronDown },
                c.muted,
            )),
        );
        if let Some(menu) = &e.menu {
            let t = ease(menu.opened);
            let mut list = col()
                .id("proxy-protocol-options")
                .absolute()
                .bottom(px(39. + 4. * t))
                .left_0()
                .p_1()
                .gap_1()
                .w(px(145.))
                .opacity(t)
                .bg(c.card)
                .border_1()
                .border_color(c.line)
                .rounded(px(12.))
                .shadow_lg()
                .occlude();
            for (i, kind) in Protocol::OPTIONS.into_iter().enumerate() {
                list = list.child(
                    button(format!("protocol-option-{i}"), c, cx, move |s, w, cx| {
                        if let Some(ed) = &mut s.editor {
                            ed.choose_protocol(kind, w, cx);
                        }
                    })
                    .h(px(32.))
                    .when(i == menu.selected, |b| b.bg(c.tint))
                    .child(title(kind.label(), 13., c.fg))
                    .child(spacer())
                    .when(kind == e.protocol, |b| b.child(icon(I::Check, c.accent))),
                );
            }
            anchor = anchor.child(deferred(list));
        }
        anchor
    }
    pub(super) fn address_fields(&self, e: &Editor, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let mut line = row().gap_4().child(
            col()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(heading(l::start_page(), c))
                .child(row().child(entry(&e.url, c, w, cx))),
        );
        if !e.draft.engine.proxy() {
            return line;
        }
        let enabled = e.protocol != Protocol::Direct;
        let mut proxy = row().gap_2().child(self.protocol_select(e, c, cx));
        if enabled {
            let checking = self.pending.contains("proxy");
            proxy = proxy.child(entry(&e.proxy, c, w, cx)).child(
                button("check", c, cx, |s, _, cx| s.test_proxy(cx))
                    .w(px(92.))
                    .px(px(5.))
                    .when(checking, |b| b.child(busy("proxy-spinner", c)))
                    .child(title(
                        if checking { l::testing() } else { l::test() },
                        13.,
                        c.fg,
                    )),
            );
        }
        line = line.child(
            col()
                .min_w_0()
                .gap_2()
                .when(enabled, |d| d.flex_1().min_w(px(376.)))
                .child(heading(l::proxy_protocol(), c))
                .child(proxy),
        );
        line
    }
}
