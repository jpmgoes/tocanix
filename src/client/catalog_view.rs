use super::*;

fn paragraph(s: impl Into<SharedString>, c: Palette) -> Div {
    div()
        .text_color(c.muted)
        .text_size(px(13.))
        .line_height(px(19.))
        .child(s.into())
}
fn cap(name: &'static str, yes: bool, c: Palette) -> Div {
    row()
        .gap_1()
        .child(icon(
            if yes { I::CircleCheck } else { I::CircleX },
            if yes { c.green } else { c.muted },
        ))
        .child(label(name, 12., if yes { c.fg } else { c.muted }))
}
impl Desk {
    fn package_row(&self, engine: Engine, c: Palette, cx: &mut Cx) -> Div {
        let cat = &self.catalog;
        let e = cat.chosen;
        let info = cat.item(engine);
        let current = e == engine;
        let activation = engine == Engine::CloakBrowser && info.local.ready() && !info.licensed;
        let upgrade = info.local.ready()
            && info
                .latest
                .as_ref()
                .is_some_and(|v| v != &info.local.version);
        let sub = if activation {
            l::version_activate(&info.local.version)
        } else if upgrade {
            l::version_update(&info.local.version)
        } else if info.local.ready() {
            l::version_origin(&info.local.version, &info.local.origin)
        } else if let Some(v) = &info.latest {
            l::version_available(v)
        } else {
            l::not_installed().into()
        };
        col().h(px(71.)).w_full().child(
            button(
                format!("pkg-{}", engine.package()),
                c,
                cx,
                move |s, w, _| {
                    s.base_focus.focus(w);
                    s.catalog.chosen = engine;
                    s.catalog.confirm = false;
                    s.catalog.changed = Instant::now();
                },
            )
            .h(px(65.))
            .gap(px(10.))
            .px(px(10.))
            .rounded(px(13.))
            .border_1()
            .border_color(if current { c.accent } else { c.line })
            .bg(if current { c.tint } else { c.card })
            .child(balanced(
                row()
                    .relative()
                    .child(brand(self.art.providers[engine.index()].clone(), 30.))
                    .when(info.local.ready() || info.job.is_some(), |r| {
                        r.child(
                            row()
                                .absolute()
                                .bottom(px(-3.))
                                .right(px(-3.))
                                .rounded_full()
                                .p(px(2.))
                                .bg(c.card)
                                .child(if info.job.is_some() {
                                    busy(format!("pkg-spin{}", engine.index()), c)
                                        .into_any_element()
                                } else {
                                    dot(if activation {
                                        c.red
                                    } else if upgrade {
                                        c.accent
                                    } else {
                                        c.green
                                    })
                                    .into_any_element()
                                }),
                        )
                    }),
                col()
                    .gap(px(3.))
                    .child(title(
                        engine.provider(),
                        14.,
                        if current { c.accent } else { c.fg },
                    ))
                    .child(label(sub, 11.5, c.muted).truncate()),
                provider_info(engine, self.art.providers[engine.index()].clone(), c),
            )),
        )
    }
    pub(super) fn marketplace(&self, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let cat = &self.catalog;
        let e = cat.chosen;
        let item = cat.item(e);
        let local = &item.local;
        let active = self
            .active
            .iter()
            .filter(|p| !p.external && p.engine.group() == e)
            .count();
        let count = self
            .lib
            .profiles
            .iter()
            .filter(|p| p.engine.group() == e)
            .count();
        let checking = cat.items.iter().any(|i| i.checking);
        let list = col()
            .min_h_0()
            .h_full()
            .w(px(220.))
            .flex_shrink_0()
            .overflow_hidden()
            .py_1()
            .child(
                lazy_rows(
                    "catalog-list",
                    provider::ALL.len(),
                    cx,
                    move |desk, i, cx| desk.package_row(provider::ALL[i], c, cx),
                )
                .with_decoration(Fade(c.bg, 25.)),
            );
        let mut actions = row().gap_2().h(px(42.)).flex_shrink_0();
        if let Some(step) = &item.job {
            actions = actions
                .child(busy("installing", c))
                .child(title(step.clone(), 13., c.accent).truncate());
        } else if cat.confirm {
            actions = actions
                .child(title(l::remove_prompt(), 13., c.fg))
                .child(spacer())
                .child(
                    button("keep", c, cx, |s, _, _| s.catalog.confirm = false).child(label(
                        l::back(),
                        13.,
                        c.muted,
                    )),
                )
                .child(
                    button("remove-yes", c, cx, move |s, _, _| s.manage(e, Job::Remove))
                        .bg(shade(c.red, 0.12))
                        .child(title(l::confirm(), 13., c.red)),
                );
        } else if active > 0 {
            actions = actions
                .child(dot(c.green))
                .child(label(l::stop_first(), 13., c.fg));
        } else {
            let action = if local.ready() {
                l::update()
            } else {
                l::download()
            };
            actions = actions.child(
                button("pkg-get", c, cx, move |s, _, _| s.manage(e, Job::Get))
                    .bg(c.accent)
                    .w(px(134.))
                    .child(action_icon(I::ArrowDown, c.ink, title(action, 14., c.ink))),
            );
            if local.ready() {
                actions =
                    actions.child(
                        button("pkg-remove", c, cx, |s, _, _| s.catalog.confirm = true)
                            .child(title(l::remove(), 13., c.red)),
                    );
            } else if item.restore {
                actions = actions.child(
                    button("pkg-use", c, cx, move |s, _, _| s.manage(e, Job::Restore))
                        .child(title(l::use_original(), 13., c.accent)),
                );
            }
        }
        let requirements = match e {
            Engine::BrowserUse | Engine::Skyvern => l::python_chrome(),
            Engine::Crawl4AI => l::python_chromium(),
            Engine::Obscura => l::github_macos(),
            Engine::CloakBrowser => l::node_license(),
            _ => l::node_firefox(),
        };
        let f = ease(cat.changed);
        let version = if local.ready() {
            format!("v{}", local.version)
        } else {
            l::missing().into()
        };
        let latest = item
            .latest
            .as_ref()
            .map(|v| format!("v{v}"))
            .unwrap_or_else(|| {
                if item.checking {
                    l::searching().into()
                } else {
                    l::unavailable().into()
                }
            });
        let mut card = col()
            .gap(px(13.))
            .px(px(20.))
            .py(px(17.))
            .bg(c.card)
            .rounded(px(16.))
            .border_1()
            .border_color(c.line)
            .flex_shrink_0()
            .child(
                row()
                    .gap_2()
                    .child(brand(self.art.providers[e.index()].clone(), 28.))
                    .child(title(e.provider(), 21., c.fg))
                    .child(spacer())
                    .child(badge(
                        if e == Engine::Chrome {
                            l::both_browsers()
                        } else {
                            e.browser()
                        },
                        c,
                    )),
            )
            .child(paragraph(e.about(), c))
            .child(
                row()
                    .gap_3()
                    .child(cap(l::window(), e.window(), c))
                    .child(cap(l::embedded(), true, c))
                    .child(cap(l::headless(), true, c))
                    .child(cap(l::proxy(), e.proxy(), c)),
            )
            .child(div().bg(c.line).h(px(1.)))
            .child(
                row()
                    .gap_4()
                    .child(
                        col()
                            .flex_1()
                            .gap_1()
                            .child(label(l::installed(), 12., c.muted))
                            .child(title(version, 14., c.fg)),
                    )
                    .child(
                        col()
                            .flex_1()
                            .gap_1()
                            .child(label(l::available(), 12., c.muted))
                            .child(title(latest, 14., c.fg)),
                    )
                    .child(
                        col()
                            .flex_1()
                            .gap_1()
                            .child(label(l::profiles(), 12., c.muted))
                            .child(title(count.to_string(), 14., c.fg)),
                    ),
            )
            .child(actions)
            .child(paragraph(
                if cat.confirm {
                    if local.dir.is_some() {
                        l::confirm_remove()
                    } else {
                        l::confirm_disable()
                    }
                } else {
                    requirements
                },
                c,
            ));
        if let Some(msg) = &item.error {
            card = card.child(paragraph(msg.clone(), c).text_color(c.red));
        }
        if e == Engine::CloakBrowser && local.ready() {
            if item.licensed {
                card = card.child(label(l::license_detected(), 13., c.green));
            } else if let Some(dir) = &local.dir {
                let login = format!(
                    "node '{}' login",
                    dir.join("node_modules/cloakbrowser/dist/cli.js")
                        .to_string_lossy()
                        .replace('\'', "'\\''")
                );
                card = card.child(
                    row()
                        .gap_2()
                        .child(icon(I::TriangleAlert, c.red))
                        .child(title(l::activation_pending(), 13., c.red))
                        .child(spacer())
                        .child(
                            button("license", c, cx, move |s, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(login.clone()));
                                s.notify_with(Cue::Confirm, l::login_copied());
                            })
                            .bg(c.tint)
                            .child(label(
                                l::copy_login(),
                                13.,
                                c.accent,
                            )),
                        ),
                );
            }
        }
        let field = item.options.clone();
        let opts = col()
            .gap(px(11.))
            .px(px(20.))
            .py(px(17.))
            .rounded(px(16.))
            .border_1()
            .border_color(c.line)
            .bg(c.card)
            .flex_shrink_0()
            .child(
                row()
                    .child(title(l::launch_defaults(), 16., c.fg))
                    .child(spacer())
                    .child(icon(I::SquareTerminal, c.muted)),
            )
            .child(flag_badges(e, &item.options, c, cx))
            .child(row().child(entry(&item.options, c, w, cx)))
            .child(
                row()
                    .gap_1()
                    .child(
                        button("sample", c, cx, move |_, w, cx| {
                            field.update(cx, |i, cx| i.set_value(e.example(), w, cx))
                        })
                        .child(title(l::example(), 13., c.accent)),
                    )
                    .child(
                        button("clear-opts", c, cx, move |s, w, cx| {
                            s.catalog
                                .item(e)
                                .options
                                .update(cx, |i, cx| i.set_value("", w, cx))
                        })
                        .child(label(l::clear(), 13., c.muted)),
                    )
                    .child(spacer())
                    .child(
                        button("pkg-save", c, cx, move |s, _, cx| {
                            let val = text(&s.catalog.item(e).options, cx);
                            match ipc::apply(Request::Defaults(e, val)) {
                                Ok(()) => s.notify_with(Cue::Confirm, l::defaults_saved()),
                                Err(err) => s.warn(err.to_string()),
                            }
                        })
                        .child(title(l::save(), 13., c.fg)),
                    ),
            )
            .child(paragraph(l::flags_help(), c));
        let right = col()
            .id(("provider-info", e.index()))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .overflow_y_scroll()
            .gap_3()
            .relative()
            .top(px((1. - f) * 8.))
            .opacity(0.55 + 0.45 * f)
            .py_1()
            .child(card)
            .child(opts);
        col()
            .size_full()
            .gap(px(17.))
            .child(
                row()
                    .gap_2()
                    .child(
                        button("pkg-back", c, cx, |s, w, _| s.hide_catalog(w))
                            .child(icon(I::ArrowLeft, c.muted)),
                    )
                    .child(title(l::providers(), 26., c.fg).font(font_for(self.lib.theme == 2)))
                    .child(badge(&l::installed_count(cat.ready()), c))
                    .child(spacer())
                    .child(
                        button("pkg-refresh", c, cx, |s, _, _| s.catalog.check(&s.tx))
                            .bg(c.card)
                            .border_1()
                            .border_color(c.line)
                            .w(px(182.))
                            .child(balanced(
                                if checking {
                                    busy("checking", c).into_any_element()
                                } else {
                                    icon(I::Redo, c.muted).into_any_element()
                                },
                                title(l::check_versions(), 13., c.fg),
                                div(),
                            )),
                    ),
            )
            .child(
                row()
                    .items_start()
                    .gap(px(18.))
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(ScrollPanel(("catalog-fade", e.index()).into(), right, c.bg)),
            )
    }
}
