use super::*;
#[path = "catalog_view.rs"]
mod catalog_view;
use art::TONES;
use gpui_component::{Icon, IconName as I, Sizable, input::Input};
fn row() -> Div {
    div().flex().flex_row().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn spacer() -> Div {
    div().flex_1()
}
fn label(s: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    div()
        .text_size(px(size))
        .text_color(color)
        .whitespace_nowrap()
        .child(s.into())
}
fn title(s: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    label(s, size, color).font_weight(FontWeight::SEMIBOLD)
}
fn icon(name: I, color: Rgba) -> Icon {
    Icon::new(name).with_size(px(16.)).text_color(color)
}
fn dot(c: Rgba) -> Div {
    div().size(px(7.)).rounded_full().bg(c).flex_shrink_0()
}
#[derive(Default)]
pub(super) struct Motion {
    // Key the animation by the control id, never by its position in a list.
    hover: Option<(SharedString, Instant)>,
    leave: Option<(SharedString, Instant)>,
    down: Option<SharedString>,
    released: Option<(SharedString, Instant)>,
}
impl Global for Motion {}
impl Motion {
    fn elapsed(v: &Option<(SharedString, Instant)>, key: &SharedString, secs: f32) -> f32 {
        v.as_ref()
            .filter(|(id, _)| id == key)
            .map(|(_, at)| (at.elapsed().as_secs_f32() / secs).min(1.))
            .unwrap_or(1.)
    }
    fn hovering(&self, key: &SharedString) -> f32 {
        if self.hover.as_ref().is_some_and(|(id, _)| id == key) {
            1. - (1. - Self::elapsed(&self.hover, key, 0.125)).powi(3)
        } else {
            (1. - Self::elapsed(&self.leave, key, 0.14)).powi(2)
        }
    }
    fn release(&mut self) {
        if let Some(key) = self.down.take() {
            self.released = Some((key, Instant::now()));
        }
    }
    fn moving(&self) -> bool {
        [&self.hover, &self.leave, &self.released].iter().any(|v| {
            v.as_ref()
                .is_some_and(|(_, at)| at.elapsed().as_millis() < 210)
        })
    }
}
fn shade(mut c: Rgba, opacity: f32) -> Rgba {
    c.a = opacity;
    c
}
fn shadow(color: Rgba, y: f32, blur: f32) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
    }
}
fn button(
    id: impl Into<SharedString>,
    c: Palette,
    cx: &mut Cx,
    f: impl Fn(&mut Desk, &mut Window, &mut Cx) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let hover_key = id.clone();
    let press_key = id.clone();
    let motion = cx.global::<Motion>();
    let hover = motion.hovering(&id);
    let press = if motion.down.as_ref() == Some(&id) {
        1.
    } else {
        (1. - Motion::elapsed(&motion.released, &id, 0.17)).powi(3)
    };
    let primary = matches!(id.as_ref(), "new" | "save-run" | "pkg-get");
    let raised = primary
        || id.starts_with("go-")
        || matches!(
            id.as_ref(),
            "save" | "pkg-save" | "check" | "visit" | "stop"
        );
    let depth = if primary {
        3.5
    } else if raised {
        2.6
    } else {
        0.
    };
    let lift = hover * 1.35 * (1. - press);
    // Keep pointer movement within the original footprint. The face moves
    // into its bevel, while the label also recedes via balanced vertical padding.
    let travel = press * depth * 0.54 - lift * 0.55;
    let rim = if primary {
        c.accent.blend(shade(rgb(0x100920), 0.42))
    } else {
        c.line.blend(shade(rgb(0x120d22), 0.24))
    };
    let face = if primary { c.accent } else { c.hover };
    let mut b = row()
        .id(id)
        .justify_center()
        .flex_shrink_0()
        .relative()
        .top(px(travel))
        .pt(px(2. * press + depth * press * 0.85))
        .pb(px(lift * 0.9))
        .h(px(35.))
        .gap(px(7.))
        .px(px(11.))
        .rounded(px(9.))
        .cursor_pointer();
    if raised {
        b = b.bg(face).border_1().border_color(if primary {
            shade(rgb(0xffffff), 0.33)
        } else {
            c.line
        });
    }
    if raised || hover > 0. || press > 0. {
        let glow = if primary { c.accent } else { c.fg };
        b = b.shadow(vec![
            shadow(
                shade(glow, 0.025 + 0.13 * hover * (1. - press)),
                3. + lift,
                8. + 5. * hover,
            ),
            shadow(
                shade(rim, if raised { 1. } else { hover * 0.8 }),
                depth * (1. - press) + lift,
                0.,
            ),
        ]);
    }
    b.hover(move |s| {
        s.bg(if primary {
            face.blend(shade(rgb(0xffffff), 0.13))
        } else {
            c.hover.blend(shade(c.accent, 0.14))
        })
        .border_color(c.accent)
    })
    .active(move |s| {
        s.bg(if primary {
            c.accent.blend(shade(rgb(0), 0.15))
        } else {
            c.tint
        })
        .border_color(c.accent)
    })
    .on_hover(cx.listener(move |_, inside: &bool, _, cx| {
        let m = cx.global_mut::<Motion>();
        if *inside {
            m.hover = Some((hover_key.clone(), Instant::now()));
        } else {
            if m.hover.as_ref().is_some_and(|(key, _)| key == &hover_key) {
                m.hover = None;
            }
            m.leave = Some((hover_key.clone(), Instant::now()));
        }
        cx.notify();
    }))
    .on_mouse_down(
        MouseButton::Left,
        cx.listener(move |s, _, _, cx| {
            if press_key.as_ref() != "sounds" {
                let cue = if raised {
                    Cue::Press
                } else if press_key.starts_with("theme")
                    || press_key.starts_with("quick-")
                    || matches!(press_key.as_ref(), "logs" | "log-close")
                {
                    Cue::Switch
                } else {
                    Cue::Tap
                };
                s.play(cue);
            }
            cx.global_mut::<Motion>().down = Some(press_key.clone());
            cx.notify();
        }),
    )
    .on_mouse_up(
        MouseButton::Left,
        cx.listener(|_, _, _, cx| {
            cx.global_mut::<Motion>().release();
            cx.notify();
        }),
    )
    .on_mouse_up_out(
        MouseButton::Left,
        cx.listener(|_, _, _, cx| {
            if cx.global::<Motion>().down.is_some() {
                cx.global_mut::<Motion>().release();
                cx.notify();
            }
        }),
    )
    .on_click(cx.listener(move |s, _, w, cx| {
        f(s, w, cx);
        cx.notify();
    }))
}
fn busy(id: impl Into<SharedString>, c: Palette) -> Stateful<Div> {
    row().id(id.into()).size(px(18.)).justify_center().child(
        gpui_component::spinner::Spinner::new()
            .icon(I::LoaderCircle)
            .color(c.accent.into())
            .with_size(px(17.)),
    )
}
fn entry(field: &InputBox, c: Palette, w: &Window, cx: &App) -> Div {
    let focused = field.focus_handle(cx).is_focused(w);
    row()
        .flex_1()
        .min_w_0()
        .bg(c.card)
        .h(px(38.))
        .rounded(px(9.))
        .border_1()
        .border_color(if focused { c.accent } else { c.line })
        .when(focused, |d| {
            d.shadow(vec![shadow(shade(c.accent, 0.20), 0., 5.)])
        })
        .hover(move |d| d.border_color(if focused { c.accent } else { c.muted }))
        .child(
            Input::new(field)
                .appearance(false)
                .bordered(false)
                .focus_bordered(false)
                .text_color(c.fg)
                .px(px(10.))
                .h(px(36.)),
        )
}
fn badge(s: &str, c: Palette) -> Div {
    row()
        .py_1()
        .px_2()
        .rounded(px(6.))
        .bg(c.hover)
        .child(label(s.to_owned(), 12., c.muted))
}
fn heading(s: &'static str, c: Palette) -> Div {
    title(s, 13., c.fg)
}
fn font_for(paper: bool) -> Font {
    let mut f = font(if paper {
        "Iowan Old Style"
    } else {
        ".SystemUIFont"
    });
    f.features = FontFeatures(Arc::new(vec![("kern".into(), 1), ("liga".into(), 1)]));
    f
}
impl Desk {
    fn portrait(&self, index: usize, n: f32, c: Palette) -> Div {
        let mut bg = rgb(TONES[index]);
        bg.a = 0.14;
        row()
            .justify_center()
            .size(px(n))
            .rounded(px(n * 0.29))
            .bg(bg)
            .flex_shrink_0()
            .border_1()
            .border_color(bg)
            .child(img(self.art.icons[index].clone()).size(px(n * 0.78)))
            .text_color(c.fg)
    }
    fn sidebar(&self, c: Palette, cx: &mut Cx) -> Div {
        let total = self.lib.profiles.len() + self.active.iter().filter(|p| p.external).count();
        let mut side = col()
            .w(px(226.))
            .h_full()
            .flex_shrink_0()
            .bg(c.rail)
            .border_r_1()
            .border_color(c.line)
            .px(px(15.))
            .pb(px(17.))
            .child(
                div()
                    .h(px(47.))
                    .flex_shrink_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                row()
                    .px_2()
                    .gap_2()
                    .mb(px(34.))
                    .child(img(self.art.icons[0].clone()).size(px(36.)))
                    .child(title("Camoufox", 20., c.fg)),
            )
            .child(
                div()
                    .px_3()
                    .mb(px(9.))
                    .child(title("Biblioteca", 12., c.muted)),
            );
        let viewing = self.viewer.as_ref().map(|v| v.profile.key());
        for (i, (name, symbol, count)) in [
            ("Todos os perfis", I::LayoutDashboard, total),
            ("Em execução", I::LoaderCircle, self.active.len()),
            (
                "Do terminal",
                I::ExternalLink,
                self.active.iter().filter(|p| p.external).count(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let chosen = !self.catalog.visible
                && self.filter == i
                && self.editor.is_none()
                && viewing.is_none();
            let fg = if chosen { c.accent } else { c.fg };
            side = side.child(
                button(format!("filter{i}"), c, cx, move |s, w, _| {
                    s.home(w);
                    s.filter = i;
                })
                .h(px(39.))
                .gap(px(10.))
                .mb_1()
                .when(chosen, |b| b.bg(c.tint))
                .child(icon(symbol, fg))
                .child(title(name, 14., fg))
                .child(spacer())
                .child(label(count.to_string(), 13., fg)),
            );
        }
        let selected = self.catalog.visible;
        let fg = if selected { c.accent } else { c.fg };
        side = side.child(
            button("providers", c, cx, |s, w, _| {
                let e = s
                    .editor
                    .as_ref()
                    .map(|e| e.draft.engine)
                    .unwrap_or(s.catalog.chosen);
                s.show_catalog(e, w);
            })
            .h(px(39.))
            .mb_1()
            .gap(px(10.))
            .when(selected, |b| b.bg(c.tint))
            .child(icon(I::GalleryVerticalEnd, fg))
            .child(title("Provedores", 14., fg))
            .child(spacer())
            .when(self.catalog.items.iter().any(|i| i.job.is_some()), |b| {
                b.child(busy("pkg-tasks", c))
            })
            .child(label(self.catalog.ready().to_string(), 13., fg)),
        );
        side = side.child(
            button("logs", c, cx, |s, _, _| s.logs.toggle())
                .h(px(39.))
                .gap(px(10.))
                .when(self.logs.visible, |b| b.bg(c.tint))
                .child(icon(
                    I::SquareTerminal,
                    if self.logs.visible { c.accent } else { c.fg },
                ))
                .child(title(
                    "Logs do CLI",
                    14.,
                    if self.logs.visible { c.accent } else { c.fg },
                ))
                .child(spacer())
                .child(label("⌘J", 12., c.muted)),
        );
        let mut quick = col()
            .id("quick")
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .gap_1();
        for p in &self.active {
            let profile = p.clone();
            let chosen = viewing.as_ref() == Some(&p.key());
            quick = quick.child(
                button(format!("quick-{}", p.key()), c, cx, move |s, w, cx| {
                    s.watch(profile.clone(), w, cx)
                })
                .h(px(40.))
                .when(chosen, |b| b.bg(c.hover))
                .child(self.portrait(p.color, 25., c))
                .child(label(p.name.clone(), 14., c.fg).flex_1().truncate())
                .child(dot(c.green)),
            );
        }
        if self.active.is_empty() {
            quick = quick.child(
                div()
                    .px_3()
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(c.muted)
                    .child("Abra um perfil para alternar entre sessões aqui."),
            );
        }
        side = side
            .child(div().bg(c.line).h(px(1.)).mx_2().my(px(20.)))
            .child(
                div()
                    .px_3()
                    .mb(px(12.))
                    .child(title("Acesso rápido", 12., c.muted)),
            )
            .child(quick);
        let thumb = self.prev_theme as f32
            + (self.lib.theme as f32 - self.prev_theme as f32) * ease(self.theme_at);
        let mut themes = row()
            .relative()
            .p_1()
            .rounded(px(11.))
            .bg(c.bg)
            .border_1()
            .border_color(c.line)
            .child(
                div()
                    .absolute()
                    .left(px(4. + 61.66 * thumb))
                    .top(px(4.))
                    .w(px(61.66))
                    .h(px(32.))
                    .rounded(px(8.))
                    .bg(c.tint),
            );
        for (i, (_name, symbol)) in [
            ("Soft Dark", I::Moon),
            ("Soft Light", I::Sun),
            ("Papel", I::BookOpen),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = i == self.lib.theme;
            themes = themes.child(
                button(format!("theme{i}"), c, cx, move |s, w, cx| {
                    s.change_theme(i, w, cx)
                })
                .flex_1()
                .px_0()
                .h(px(32.))
                .child(icon(symbol, if selected { c.accent } else { c.muted })),
            );
        }
        let progress = self.sound_at.map(ease).unwrap_or(1.);
        let sound = if self.lib.muted {
            1. - progress
        } else {
            progress
        };
        side.child(
            button("sounds", c, cx, |s, _, _| s.toggle_sound())
                .h(px(38.))
                .gap(px(10.))
                .child(icon(
                    I::Bell,
                    if self.lib.muted { c.muted } else { c.accent },
                ))
                .child(title("Sons do app", 14., c.fg))
                .child(spacer())
                .child(
                    div()
                        .relative()
                        .w(px(33.))
                        .h(px(19.))
                        .rounded_full()
                        .bg(c.muted.blend(shade(c.accent, sound)))
                        .child(
                            div()
                                .absolute()
                                .top(px(2.5))
                                .left(px(2.5 + sound * 14.))
                                .size(px(14.))
                                .rounded_full()
                                .bg(rgb(0xffffff))
                                .shadow(vec![shadow(shade(rgb(0), 0.22), 1., 2.)]),
                        ),
                ),
        )
        .child(
            row()
                .px_2()
                .mb_2()
                .mt_3()
                .child(title("Aparência", 12., c.muted))
                .child(spacer())
                .child(label(
                    ["Soft Dark", "Soft Light", "Papel"][self.lib.theme],
                    12.,
                    c.muted,
                )),
        )
        .child(themes)
    }
    fn banner(&self, c: Palette, cx: &mut Cx) -> Div {
        let t = ease(self.transition);
        let f = ease(self.theme_at);
        let dock = self.logs.progress();
        let blend = (1. - t).max((f * std::f32::consts::PI).sin());
        let mut b = col()
            .relative()
            .h(px(157. - 42. * dock))
            .w_full()
            .overflow_hidden()
            .rounded(px(17.))
            .bg(c.card)
            .flex_shrink_0()
            .justify_center();
        for (theme, opacity) in [(self.prev_theme, 1.), (self.lib.theme, f)] {
            if (theme == self.prev_theme && f >= 1. && self.prev_theme != self.lib.theme)
                || (self.prev_theme == self.lib.theme && opacity < 1.)
            {
                continue;
            }
            let layer = div()
                .absolute()
                .inset_0()
                .opacity(opacity)
                .child(
                    img(self.art.scenes[theme][0].clone())
                        .size_full()
                        .rounded(px(17.))
                        .object_fit(ObjectFit::Fill),
                )
                .when(blend > 0.01, |s| {
                    s.child(
                        img(self.art.scenes[theme][1].clone())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .opacity(blend)
                            .rounded(px(17.))
                            .object_fit(ObjectFit::Fill),
                    )
                });
            b = b.child(layer);
        }
        b.child(
            col()
                .pl(px(26.))
                .gap(px(13. - 5. * dock))
                .child(
                    title(
                        ["Navegadores", "Em execução", "Do terminal"][self.filter],
                        30. - 4. * dock,
                        c.fg,
                    )
                    .font(font_for(self.lib.theme == 2))
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    row().child(
                        button("new", c, cx, |s, w, cx| s.edit(None, w, cx))
                            .px_4()
                            .h(px(37.))
                            .child(icon(I::Plus, c.ink))
                            .child(title("Novo perfil", 14., c.ink)),
                    ),
                ),
        )
    }
    fn list(&self, c: Palette, cx: &mut Cx) -> Div {
        let dock = self.logs.progress();
        let query = text(&self.search, cx).to_lowercase();
        let mut profiles = self.lib.profiles.clone();
        profiles.extend(self.active.iter().filter(|p| p.external).cloned());
        profiles.retain(|p| {
            (match self.filter {
                1 => self.active(p),
                2 => p.external,
                _ => true,
            }) && format!("{} {} {}", p.name, p.engine.display(), p.id)
                .to_lowercase()
                .contains(&query)
        });
        let mut rows = col()
            .id("list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(10.))
            .pb_4();
        if profiles.is_empty() {
            let msg = if !query.is_empty() {
                "Nenhum perfil encontrado."
            } else if self.filter == 2 {
                "As sessões abertas pelo camoufox-cli aparecem aqui."
            } else {
                "Nenhum perfil em execução."
            };
            rows = rows.child(
                col()
                    .h(px(150.))
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(icon(I::Inbox, c.muted))
                    .child(label(msg, 14., c.muted)),
            );
        }
        let total = profiles.len();
        for p in profiles {
            let key = p.key();
            let active = self.active(&p);
            let is_busy = self.pending.contains(&key);
            let q = p.clone();
            let r = p.clone();
            let mut actions = row().w(px(157.)).justify_end().gap_2().flex_shrink_0();
            if is_busy {
                actions = actions
                    .child(busy(format!("loading-{key}"), c))
                    .child(label(
                        if active {
                            "Aguarde…"
                        } else if !p.proxy.is_empty() {
                            "Verificando…"
                        } else {
                            "Abrindo…"
                        },
                        13.,
                        c.accent,
                    ));
            } else {
                if !p.external {
                    actions = actions.child(
                        button(format!("opts-{key}"), c, cx, move |s, w, cx| {
                            if active {
                                s.stop(q.clone())
                            } else {
                                s.edit(Some(q.clone()), w, cx)
                            }
                        })
                        .px_2()
                        .child(if active {
                            title("Parar", 13., c.red).into_any_element()
                        } else {
                            icon(I::Settings2, c.muted).into_any_element()
                        }),
                    );
                }
                actions = actions.child(
                    button(format!("go-{key}"), c, cx, move |s, w, cx| {
                        if active {
                            s.watch(r.clone(), w, cx)
                        } else {
                            s.start(r.clone())
                        }
                    })
                    .bg(if active { c.tint } else { c.bg })
                    .border_1()
                    .border_color(c.line)
                    .w(px(93.))
                    .child(title(
                        if active { "Acessar" } else { "Abrir" },
                        14.,
                        if active { c.accent } else { c.fg },
                    ))
                    .child(icon(
                        if active {
                            I::ArrowRight
                        } else if p.mode == Mode::Window {
                            I::ExternalLink
                        } else if p.mode == Mode::Inside {
                            I::PanelLeft
                        } else {
                            I::EyeOff
                        },
                        c.muted,
                    )),
                );
            }
            let info = if p.external {
                "Sessão do CLI"
            } else {
                p.mode.label()
            };
            let proxy = if p.external {
                "Externo"
            } else if p.proxy.is_empty() {
                "Direto"
            } else {
                "Proxy"
            };
            rows = rows.child(
                row()
                    .flex_shrink_0()
                    .h(px(84. - 13. * dock))
                    .rounded(px(14.))
                    .border_1()
                    .border_color(c.line)
                    .bg(c.card)
                    .px(px(17.))
                    .gap(px(13.))
                    .child(self.portrait(p.color, 46., c))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(title(p.name.clone(), 16., c.fg).truncate())
                            .child(
                                row()
                                    .gap_2()
                                    .child(label(p.engine.display(), 13., c.muted))
                                    .child(label("·", 13., c.muted))
                                    .child(label(info, 13., c.muted).truncate()),
                            ),
                    )
                    .child(div().w(px(72.)).child(badge(proxy, c)))
                    .child(
                        row()
                            .w(px(110.))
                            .gap_2()
                            .child(dot(if is_busy {
                                c.accent
                            } else if active {
                                c.green
                            } else {
                                c.muted
                            }))
                            .child(label(
                                if is_busy {
                                    "Em curso"
                                } else if active {
                                    "Em execução"
                                } else {
                                    "Parado"
                                },
                                13.,
                                if is_busy {
                                    c.accent
                                } else if active {
                                    c.green
                                } else {
                                    c.muted
                                },
                            )),
                    )
                    .child(actions),
            );
        }
        col()
            .size_full()
            .gap(px(20. - 6. * dock))
            .child(self.banner(c, cx))
            .child(
                row()
                    .gap_3()
                    .child(title(format!("Perfis  ·  {total}"), 17., c.fg))
                    .child(spacer())
                    .child(
                        row()
                            .w(px(300.))
                            .pl(px(10.))
                            .pr(px(3.))
                            .gap(px(7.))
                            .h(px(36.))
                            .bg(c.card)
                            .border_1()
                            .border_color(c.line)
                            .rounded(px(9.))
                            .child(icon(I::Search, c.muted))
                            .child(
                                Input::new(&self.search)
                                    .appearance(false)
                                    .cleanable(true)
                                    .small()
                                    .px_0(),
                            ),
                    ),
            )
            .child(rows)
    }
    fn editor(&self, e: &Editor, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let d = &e.draft;
        let mut colors = row().gap_2();
        for (i, color) in TONES.iter().enumerate() {
            colors = colors.child(
                button(format!("color{i}"), c, cx, move |s, _, _| {
                    s.editor.as_mut().unwrap().draft.color = i
                })
                .size(px(29.))
                .rounded_full()
                .px_0()
                .border_2()
                .border_color(if d.color == i { c.fg } else { c.bg })
                .child(div().size(px(19.)).rounded_full().bg(rgb(*color))),
            );
        }
        let engine = d.engine;
        let mut providers = col().gap_2().flex_shrink_0();
        for chunk in provider::ALL.chunks(4) {
            let mut strip = row().gap_2();
            for &choice in chunk {
                let picked = choice == engine.group();
                let item = self.catalog.item(choice);
                strip = strip.child(
                    button(
                        format!("pick-{}", choice.index()),
                        c,
                        cx,
                        move |s, w, cx| {
                            let ed = s.editor.as_mut().unwrap();
                            if ed.draft.engine.group() == choice {
                                return;
                            }
                            ed.draft.engine = if choice == Engine::Chrome
                                && ed.draft.engine == Engine::Camoufox
                            {
                                Engine::Firefox
                            } else {
                                choice
                            };
                            if ed.draft.mode == Mode::Window && !choice.window() {
                                ed.draft.mode = Mode::Inside;
                            }
                            ed.flags.update(cx, |f, cx| f.set_value("", w, cx));
                        },
                    )
                    .flex_1()
                    .min_w_0()
                    .h(px(40.))
                    .px_1()
                    .border_1()
                    .border_color(if picked { c.accent } else { c.line })
                    .bg(if picked { c.tint } else { c.card })
                    .child(icon(
                        if picked {
                            I::CircleCheck
                        } else if item.local.ready() {
                            I::Globe
                        } else {
                            I::ArrowDown
                        },
                        if picked { c.accent } else { c.muted },
                    ))
                    .child(title(
                        choice.provider(),
                        13.,
                        if picked { c.accent } else { c.fg },
                    )),
                );
            }
            if chunk.len() < 4 {
                strip = strip.child(
                    button("edit-pkgs", c, cx, move |s, w, _| s.show_catalog(engine, w))
                        .flex_1()
                        .px_1()
                        .child(icon(I::Settings2, c.accent))
                        .child(title("Gerenciar", 13., c.accent)),
                );
            }
            providers = providers.child(strip);
        }
        let mut browsers = row().gap_2().h(px(32.));
        if engine.group() == Engine::Chrome {
            for choice in [Engine::Chrome, Engine::Firefox] {
                let picked = choice == engine;
                browsers = browsers.child(
                    button(choice.browser(), c, cx, move |s, _, _| {
                        s.editor.as_mut().unwrap().draft.engine = choice
                    })
                    .h(px(31.))
                    .bg(if picked { c.tint } else { c.card })
                    .child(title(
                        choice.browser(),
                        13.,
                        if picked { c.accent } else { c.fg },
                    )),
                );
            }
        } else {
            browsers = browsers.child(badge(engine.browser(), c));
        }
        let info = &self.catalog.item(engine).local;
        let license_missing =
            engine == Engine::CloakBrowser && info.ready() && !provider::licensed();
        browsers = browsers.child(spacer()).child(label(
            if license_missing {
                "Ative a licença em Gerenciar".to_owned()
            } else if info.ready() {
                format!("{}  ·  v{}", info.origin, info.version)
            } else {
                "Baixe em Gerenciar para abrir".to_owned()
            },
            13.,
            if info.ready() && !license_missing {
                c.green
            } else {
                c.red
            },
        ));
        let mut modes = row().gap_2();
        for (mode, sym) in [
            (Mode::Inside, I::PanelLeft),
            (Mode::Window, I::ExternalLink),
            (Mode::Headless, I::EyeOff),
        ] {
            if mode == Mode::Window && !engine.window() {
                modes = modes.child(
                    row()
                        .flex_1()
                        .justify_center()
                        .h(px(45.))
                        .opacity(0.58)
                        .child(label("Sem janela nativa", 13., c.muted)),
                );
                continue;
            }
            let on = d.mode == mode;
            modes = modes.child(
                button(mode.label(), c, cx, move |s, _, _| {
                    s.editor.as_mut().unwrap().draft.mode = mode
                })
                .flex_1()
                .h(px(45.))
                .bg(if on { c.tint } else { c.card })
                .border_1()
                .border_color(if on { c.accent } else { c.line })
                .child(icon(sym, if on { c.accent } else { c.muted }))
                .child(title(mode.label(), 14., if on { c.accent } else { c.fg })),
            );
        }
        let desc = match d.mode {
            Mode::Inside => "Navegue pelo painel interativo dentro do Camoufox.",
            Mode::Window => "Abre o navegador em uma janela própria do macOS.",
            Mode::Headless => "Roda em segundo plano. Use Acessar para ver a página.",
        };
        let mut proxy = row().gap_2().child(entry(&e.proxy, c, w, cx));
        if engine.proxy() {
            let checking = self.pending.contains("proxy");
            proxy = proxy.child(
                button("check", c, cx, |s, _, cx| s.test_proxy(cx))
                    .w(px(98.))
                    .when(checking, |b| b.child(busy("proxy-spinner", c)))
                    .child(title(if checking { "Teste…" } else { "Testar" }, 13., c.fg)),
            );
        }
        let address_fields = row()
            .gap_4()
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(heading("Página inicial", c))
                    .child(row().child(entry(&e.url, c, w, cx))),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(heading(
                        if engine.proxy() {
                            "Proxy HTTP ou HTTPS  ·  opcional"
                        } else {
                            "Sem proxy local  ·  deixe em branco"
                        },
                        c,
                    ))
                    .child(proxy),
            );
        let flag_fields = col()
            .gap_2()
            .child(heading("Flags deste perfil  ·  opcional", c))
            .child(row().child(entry(&e.flags, c, w, cx)))
            .child(label(engine.reference(), 13., c.muted));
        let details = col()
            .id("settings")
            .flex_1()
            .overflow_y_scroll()
            .gap(px(12.))
            .py_1()
            .min_h_0()
            .child(
                col().gap_2().child(heading("Nome e cor", c)).child(
                    row()
                        .gap_4()
                        .child(self.portrait(d.color, 40., c))
                        .child(entry(&e.name, c, w, cx))
                        .child(colors),
                ),
            )
            .child(
                col()
                    .gap_2()
                    .child(heading("Provedor e navegador", c))
                    .child(providers)
                    .child(browsers),
            )
            .child(
                col()
                    .gap_2()
                    .child(heading("Ao abrir", c))
                    .child(modes)
                    .child(label(desc, 13., c.muted)),
            )
            .child(address_fields)
            .child(flag_fields)
            .child(
                row()
                    .gap_2()
                    .child(icon(I::SquareTerminal, c.muted))
                    .child(label(
                        if d.engine == Engine::Camoufox {
                            format!("Sessão do CLI  ·  {}", d.id)
                        } else {
                            "Dados locais separados por perfil e navegador".into()
                        },
                        13.,
                        c.muted,
                    )),
            );
        col()
            .size_full()
            .gap(px(16.))
            .child(
                row()
                    .gap_2()
                    .child(
                        button("back", c, cx, |s, w, _| s.home(w))
                            .child(icon(I::ArrowLeft, c.muted)),
                    )
                    .child(
                        title(
                            if e.creating {
                                "Novo perfil"
                            } else {
                                "Editar perfil"
                            },
                            25.,
                            c.fg,
                        )
                        .font(font_for(self.lib.theme == 2))
                        .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .child(details)
            .child(
                row()
                    .pt_3()
                    .border_t_1()
                    .border_color(c.line)
                    .gap_2()
                    .child(
                        button("cancel", c, cx, |s, w, _| s.home(w))
                            .child(label("Cancelar", 14., c.muted)),
                    )
                    .child(spacer())
                    .child(
                        button("save", c, cx, |s, w, cx| s.save(false, w, cx))
                            .bg(c.hover)
                            .child(title("Salvar", 14., c.fg)),
                    )
                    .child(
                        button("save-run", c, cx, |s, w, cx| s.save(true, w, cx))
                            .child(title("Salvar e abrir", 14., c.ink))
                            .child(icon(I::ArrowRight, c.ink)),
                    ),
            )
    }
    fn log_panel(&self, c: Palette, cx: &mut Cx) -> Div {
        use camoufox_app::activity::Status;
        let paused = self.logs.frozen.is_some();
        let only = self.logs.cli_only;
        let mut list = col()
            .id("events")
            .track_scroll(&self.logs.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if self.logs.entries().next().is_none() {
            list = list.child(label("Aguardando comandos do Camoufox CLI…", 13., c.muted).m_4());
        }
        for line in self.logs.entries() {
            let color = match line.status {
                Status::Ok(_) => c.green,
                Status::Error(_) => c.red,
                Status::Running => c.accent,
                Status::Info => c.muted,
            };
            let profile = self
                .lib
                .profiles
                .iter()
                .find(|p| p.id == line.session)
                .map(|p| p.name.as_str())
                .unwrap_or(&line.session);
            let msg = if line.message.contains("<id>") {
                line.message.replace("<id>", &line.session)
            } else {
                line.message.clone()
            };
            list = list.child(
                row()
                    .flex_shrink_0()
                    .items_start()
                    .gap_2()
                    .py(px(7.))
                    .px_2()
                    .border_b_1()
                    .border_color(c.line)
                    .child(
                        label(line.time.clone(), 11., c.muted)
                            .font_family("Menlo")
                            .w(px(62.))
                            .flex_shrink_0(),
                    )
                    .child(
                        title(
                            line.source,
                            12.,
                            if line.source == "CLI" {
                                c.accent
                            } else {
                                c.muted
                            },
                        )
                        .w(px(70.))
                        .flex_shrink_0(),
                    )
                    .child(
                        label(profile.to_string(), 12., c.fg)
                            .w(px(98.))
                            .truncate()
                            .flex_shrink_0(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(12.))
                            .font_family("Menlo")
                            .line_height(px(17.))
                            .text_color(c.fg)
                            .child(msg),
                    )
                    .child(
                        row()
                            .w(px(115.))
                            .justify_end()
                            .gap_1()
                            .flex_shrink_0()
                            .when(line.status == Status::Running, |r| {
                                r.child(busy(format!("op-{}", line.id), c))
                            })
                            .child(label(line.result(), 11., color)),
                    ),
            );
        }
        col()
            .size_full()
            .bg(c.rail)
            .occlude()
            .border_t_1()
            .border_color(c.line)
            .px(px(20.))
            .pb_2()
            .child(
                row()
                    .h(px(48.))
                    .flex_shrink_0()
                    .gap_2()
                    .child(icon(I::SquareTerminal, c.accent))
                    .child(title("Logs", 15., c.fg))
                    .child(dot(if paused { c.muted } else { c.green }))
                    .child(label(
                        if paused { "Pausado" } else { "Ao vivo" },
                        12.,
                        c.muted,
                    ))
                    .child(spacer())
                    .child(
                        button("cli-only", c, cx, |s, _, _| {
                            s.logs.cli_only = !s.logs.cli_only;
                            s.logs.scroll.set_offset(point(px(0.), px(0.)));
                        })
                        .h(px(29.))
                        .bg(if only { c.tint } else { c.card })
                        .child(label(
                            if only { "✓ Só CLI" } else { "Só CLI" },
                            12.,
                            if only { c.accent } else { c.fg },
                        )),
                    )
                    .child(
                        button("pause", c, cx, |s, _, _| s.logs.pause())
                            .h(px(29.))
                            .child(label(if paused { "Retomar" } else { "Pausar" }, 12., c.fg)),
                    )
                    .child(
                        button("copy", c, cx, |s, _, cx| {
                            s.logs.copy(cx);
                            s.notify_with(Cue::Confirm, "Logs copiados.");
                        })
                        .h(px(29.))
                        .child(icon(I::Copy, c.muted))
                        .child(label("Copiar", 12., c.fg)),
                    )
                    .child(
                        button("log-close", c, cx, |s, _, _| s.logs.toggle())
                            .child(icon(I::Close, c.muted)),
                    ),
            )
            .child(list)
    }
    fn viewer(&self, v: &Viewer, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let mut toolbar = row().gap_1();
        for (a, sym) in [
            ("back", I::ArrowLeft),
            ("forward", I::ArrowRight),
            ("reload", I::Redo),
        ] {
            toolbar = toolbar.child(
                button(a, c, cx, move |s, _, _| s.send(a, json!({})))
                    .px_2()
                    .child(icon(sym, c.fg)),
            );
        }
        toolbar = toolbar.child(entry(&v.location, c, w, cx)).child(
            button("visit", c, cx, |s, w, cx| s.go(w, cx)).child(title("Ir", 14., c.accent)),
        );
        if v.tabs > 1 {
            let next = (v.index + 1) % v.tabs;
            toolbar = toolbar.child(
                button("tabs", c, cx, move |s, _, _| {
                    s.send("switch", json!({"index":next}))
                })
                .bg(c.hover)
                .child(label(
                    format!("Aba {}/{} →", v.index + 1, v.tabs),
                    13.,
                    c.fg,
                )),
            );
        }
        let mut header = row()
            .gap_2()
            .child(button("home", c, cx, |s, w, _| s.home(w)).child(icon(I::LayoutDashboard, c.fg)))
            .child(self.portrait(v.profile.color, 32., c))
            .child(title(v.profile.name.clone(), 18., c.fg).truncate())
            .child(spacer())
            .when(v.navigating || v.frame.is_none(), |r| {
                r.child(busy("page-loading", c))
                    .child(label("Carregando…", 13., c.accent))
            })
            .when(!v.navigating && v.frame.is_some(), |r| {
                r.child(dot(c.green)).child(label("Ao vivo", 13., c.green))
            })
            .child(badge(v.profile.engine.display(), c));
        if !v.profile.external {
            let p = v.profile.clone();
            header = header.child(
                button("stop", c, cx, move |s, _, _| s.stop(p.clone()))
                    .when(self.pending.contains(&v.profile.key()), |b| {
                        b.child(busy("stopping", c))
                    })
                    .child(title("Parar", 13., c.red)),
            );
        }
        let measure = self.frame_bounds.clone();
        let mut view=row().flex_1().min_h_0().justify_center().relative().bg(c.rail).rounded(px(9.)).overflow_hidden()
            .track_focus(&v.focus)
            .on_mouse_down(MouseButton::Left,cx.listener(|s,ev:&MouseDownEvent,w,_|{
                let Some(v)=&s.viewer else{return};v.focus.focus(w);
                let Some(frame)=&v.frame else{return};
                let size=frame.size(0);
                let b=ObjectFit::Contain.get_bounds(s.frame_bounds.get(),size);
                if !b.contains(&ev.position){return}
                let x=(ev.position.x-b.origin.x)/b.size.width*u32::from(size.width)as f32;
                let y=(ev.position.y-b.origin.y)/b.size.height*u32::from(size.height)as f32;
                s.send("mouse_click",json!({"x":x,"y":y}));
            }))
            .on_scroll_wheel(cx.listener(|s,e:&ScrollWheelEvent,_,_|{
                let dy=f32::from(e.delta.pixel_delta(px(40.)).y);
                if dy.abs()>0.5{s.send("scroll",json!({"direction":if dy>0.{"up"}else{"down"},"amount":dy.abs().min(1200.)}));}
            }))
            .on_key_down(cx.listener(|s,ev:&KeyDownEvent,_,cx|{
                let k=&ev.keystroke;
                let mut key=match k.key.as_str(){
                    "enter"=>"Enter","backspace"=>"Backspace","escape"=>"Escape","tab"=>"Tab","space"=>"Space",
                    "up"=>"ArrowUp","down"=>"ArrowDown","left"=>"ArrowLeft","right"=>"ArrowRight","delete"=>"Delete",
                    "home"=>"Home","end"=>"End","pageup"=>"PageUp","pagedown"=>"PageDown",
                    _=>k.key_char.as_deref().unwrap_or(&k.key)
                }.to_owned();
                if k.modifiers.platform{key=format!("Meta+{key}");}
                if k.modifiers.control{key=format!("Control+{key}");}
                if k.modifiers.shift&&k.key_char.is_none(){key=format!("Shift+{key}");}
                s.send("press",json!({"key":key}));cx.stop_propagation();
            }))
            .child(canvas(move|b,_,_|measure.set(b),|_,_,_,_|{}).absolute().inset_0().size_full());
        if let Some(im) = &v.frame {
            let progress = ease(v.loaded);
            view = view.child(
                img(im.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            );
            if let Some(blur) = &v.blur
                && progress < 1.
            {
                view = view.child(
                    img(blur.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain)
                        .opacity(1. - progress),
                );
            }
        } else {
            view = view.gap_2().child(busy("connecting", c)).child(label(
                "Conectando à sessão…",
                14.,
                c.muted,
            ));
        }
        col()
            .size_full()
            .gap_3()
            .child(header)
            .child(toolbar)
            .child(view)
            .child(label(
                "Clique na página para digitar  ·  ⌘L para navegar  ·  ⌘1–9 para alternar",
                12.,
                c.muted,
            ))
    }
}
impl Render for Desk {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        let t = ease(self.transition);
        let f = ease(self.theme_at);
        let log_t = self.logs.progress();
        let log_h = (f32::from(w.viewport_size().height) * 0.32).clamp(192., 360.);
        if cx.global::<Motion>().moving()
            || (self.catalog.visible && ease(self.catalog.changed) < 1.)
            || self.sound_at.is_some_and(|at| ease(at) < 1.)
            || (0.0..1.0).contains(&log_t) && self.logs.visible
            || (!self.logs.visible && log_t > 0.)
            || t < 1.
            || f < 1.
            || self.viewer.as_ref().is_some_and(|v| ease(v.loaded) < 1.)
        {
            w.request_animation_frame();
        }
        let c = Palette::at(self.prev_theme, self.lib.theme, f);
        let content = if self.catalog.visible {
            self.marketplace(c, w, cx)
        } else if let Some(e) = &self.editor {
            self.editor(e, c, w, cx)
        } else if let Some(v) = &self.viewer {
            self.viewer(v, c, w, cx)
        } else {
            self.list(c, cx)
        };
        let panel = col()
            .flex_1()
            .h_full()
            .min_w_0()
            .relative()
            .overflow_hidden()
            .child(
                div()
                    .w_full()
                    .h(px(32.))
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(
                t < 1. && (self.editor.is_some() || self.catalog.visible),
                |s| {
                    s.child(
                        img(self.art.scenes[self.lib.theme][1].clone())
                            .absolute()
                            .top(px(34. - t * 12.))
                            .left(px(30.))
                            .right(px(30.))
                            .h(px(157.))
                            .rounded(px(17.))
                            .opacity((1. - t) * 0.85),
                    )
                },
            )
            .child(
                div()
                    .absolute()
                    .left(px(30. + (1. - t) * 14.))
                    .right(px(30. - (1. - t) * 14.))
                    .top(px(34. + (1. - t) * 7.))
                    .bottom(px(28. - (1. - t) * 7. + log_h * log_t))
                    .opacity(t)
                    .child(content),
            );
        let mut screen = row()
            .track_focus(&self.base_focus)
            .size_full()
            .relative()
            .bg(c.bg)
            .text_color(c.fg)
            .text_size(px(14.))
            .font(font_for(false))
            .capture_key_down(cx.listener(|s, ev: &KeyDownEvent, w, cx| {
                let k = &ev.keystroke;
                if k.modifiers.platform {
                    match k.key.as_str() {
                        "j" => {
                            s.play(Cue::Switch);
                            s.logs.toggle();
                        }
                        "n" if s.editor.is_none() => s.edit(None, w, cx),
                        "l" if s.viewer.is_some() => s
                            .viewer
                            .as_ref()
                            .unwrap()
                            .location
                            .update(cx, |i, cx| i.focus(w, cx)),
                        "f" if !s.catalog.visible && s.editor.is_none() && s.viewer.is_none() => {
                            s.search.update(cx, |i, cx| i.focus(w, cx))
                        }
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
                            if s.editor.is_none() =>
                        {
                            if let Some(p) = s.active.get(k.key.parse::<usize>().unwrap() - 1) {
                                let selected = p.clone();
                                s.play(Cue::Switch);
                                s.watch(selected, w, cx)
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                } else if k.key == "escape" && s.logs.visible {
                    s.logs.toggle();
                    cx.notify();
                } else if k.key == "escape" && s.catalog.visible {
                    s.hide_catalog(w);
                    cx.notify();
                } else if k.key == "escape" && s.editor.is_some() {
                    s.home(w);
                    cx.notify();
                }
            }))
            .child(self.sidebar(c, cx))
            .child(panel);
        if log_t > 0. {
            screen = screen.child(
                div()
                    .absolute()
                    .left(px(226.))
                    .right_0()
                    .bottom(px(-log_h * (1. - log_t)))
                    .h(px(log_h))
                    .opacity(log_t)
                    .child(self.log_panel(c, cx)),
            );
        }
        if let Some((msg, at)) = &self.notice {
            let enter = ease(*at)
                * if self.read_only {
                    1.
                } else {
                    ((7. - at.elapsed().as_secs_f32()) / 0.27).clamp(0., 1.)
                };
            if enter < 1. {
                w.request_animation_frame();
            }
            screen = screen.child(
                row()
                    .absolute()
                    .bottom(px(72. - 12. * (1. - enter)))
                    .right(px(30.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c.line)
                    .shadow_lg()
                    .px_4()
                    .py_2()
                    .gap_3()
                    .max_w(px(570.))
                    .bg(c.card)
                    .opacity(enter)
                    .child(icon(I::Info, c.accent))
                    .child(div().text_color(c.fg).text_size(px(14.)).child(msg.clone()))
                    .child(
                        button("dismiss", c, cx, |s, _, _| s.notice = None)
                            .child(icon(I::Close, c.muted)),
                    ),
            );
        }
        screen
    }
}
