use super::*;
impl Desk {
    pub(super) fn server_page(&self, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let cfg = &self.servers;
        let online = ipc::available() && !self.read_only;
        let status = if online {
            l::server_current(if cfg.current.remote {
                &cfg.current.host
            } else {
                l::server_local()
            })
        } else {
            l::server_offline().to_owned()
        };
        let mut choices = row().gap_2();
        for (remote, name, sym) in [
            (false, l::server_local(), I::LayoutDashboard),
            (true, "VPS · SSH", I::Globe),
        ] {
            let selected = remote == cfg.remote;
            choices = choices.child(
                button(format!("server-{remote}"), c, cx, move |s, _, _| {
                    if !s.servers.busy {
                        s.servers.remote = remote;
                        s.servers.status = None;
                    }
                })
                .flex_1()
                .h(px(46.))
                .bg(if selected { c.tint } else { c.card })
                .rounded(px(12.))
                .border_1()
                .border_color(if selected { c.accent } else { c.line })
                .child(action_icon(
                    sym,
                    if selected { c.accent } else { c.muted },
                    title(name, 14., if selected { c.accent } else { c.fg }),
                )),
            );
        }
        let mut card = col()
            .flex_shrink_0()
            .gap_3()
            .bg(c.card)
            .p_5()
            .rounded(px(16.))
            .border_1()
            .border_color(c.line)
            .child(choices)
            .child(
                div()
                    .text_color(c.muted)
                    .text_size(px(14.))
                    .child(if cfg.remote {
                        l::server_remote_help()
                    } else {
                        l::server_local_help()
                    }),
            );
        if cfg.remote {
            card = card
                .child(heading(l::server_host(), c))
                .child(row().child(entry(&cfg.host, c, w, cx)))
                .child(heading(l::server_path(), c))
                .child(row().child(entry(&cfg.path, c, w, cx)));
        }
        let mut footer = row().gap_2().child(spacer());
        if cfg.busy {
            footer =
                footer
                    .child(busy("server-busy", c))
                    .child(label(l::connecting(), 13., c.muted));
        } else {
            footer = footer
                .child(
                    button("server-test", c, cx, |s, _, cx| s.connect_to(false, cx))
                        .bg(c.hover)
                        .child(title(l::test(), 14., c.fg)),
                )
                .child(
                    button("server-connect", c, cx, |s, _, cx| s.connect_to(true, cx))
                        .w(px(148.))
                        .child(action_icon(
                            I::ArrowRight,
                            c.ink,
                            title(l::server_apply(), 14., c.ink),
                        )),
                );
        }
        card = card.child(footer);
        if let Some((ok, msg)) = &cfg.status {
            card = card.child(
                div()
                    .text_color(if *ok { c.green } else { c.red })
                    .child(msg.clone()),
            );
        }
        col()
            .size_full()
            .gap_4()
            .child(
                row()
                    .gap_2()
                    .child(title(l::server(), 25., c.fg))
                    .child(spacer())
                    .child(dot(if online { c.green } else { c.red }))
                    .child(label(status, 13., c.muted).truncate()),
            )
            .child(ScrollPanel(
                "server-fade".into(),
                col()
                    .flex_1()
                    .min_h_0()
                    .id("servers")
                    .overflow_y_scroll()
                    .gap_3()
                    .child(card)
                    .child(
                        div()
                            .text_color(c.muted)
                            .text_size(px(13.))
                            .child(l::server_separate()),
                    ),
                c.bg,
            ))
    }
}
