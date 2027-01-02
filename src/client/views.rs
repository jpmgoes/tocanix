use super::*;
#[path = "addon_view.rs"]
mod addon_view;
#[path = "catalog_view.rs"]
mod catalog_view;
#[path = "color_view.rs"]
mod color_view;
#[path = "connection_view.rs"]
mod connection_view;
#[path = "monitor_view.rs"]
mod monitor_view;
#[path = "scroll_fade.rs"]
mod scroll_fade;
#[path = "server_view.rs"]
mod server_view;
#[path = "tag_view.rs"]
mod tag_view;
use art::TONES;
use gpui_component::{Icon, IconName as I, Sizable, input::Input};
use scroll_fade::{Fade, ScrollPanel};
fn lazy_rows(
    id: impl Into<ElementId>,
    count: usize,
    cx: &Cx,
    draw: impl Fn(&Desk, usize, &mut Cx) -> Div + 'static,
) -> UniformList {
    uniform_list(
        id,
        count,
        cx.processor(move |desk, range: std::ops::Range<usize>, _, cx| {
            range.map(|i| draw(desk, i, cx)).collect()
        }),
    )
    .size_full()
}

fn extension_icon(fg: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let pt = |x, y| b.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.45));
            path.move_to(pt(1.5, 4.5));
            path.line_to(pt(5.1, 4.5));
            path.cubic_bezier_to(pt(9.1, 4.5), pt(3.6, 0.), pt(10.6, 0.));
            path.line_to(pt(12., 4.5));
            path.line_to(pt(12., 7.2));
            path.cubic_bezier_to(pt(12., 11.2), pt(16.5, 5.7), pt(16.5, 12.7));
            path.line_to(pt(12., 14.8));
            path.line_to(pt(8.7, 14.8));
            path.cubic_bezier_to(pt(4.7, 14.8), pt(10.2, 10.3), pt(3.2, 10.3));
            path.line_to(pt(1.5, 14.8));
            path.line_to(pt(1.5, 11.5));
            path.cubic_bezier_to(pt(1.5, 7.5), pt(6., 13.), pt(6., 6.));
            path.close();
            if let Ok(p) = path.build() {
                window.paint_path(p, fg);
            }
        },
    )
    .size(px(17.))
    .flex_shrink_0()
}

fn running_icon(fg: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            window.paint_quad(
                fill(b, shade(fg, 0.08))
                    .corner_radii(px(8.))
                    .border_widths(px(1.45))
                    .border_color(fg),
            );
            let mut play = PathBuilder::fill();
            let pt = |x, y| b.origin + point(px(x), px(y));
            play.move_to(pt(6.2, 4.4));
            play.line_to(pt(12., 8.));
            play.line_to(pt(6.2, 11.6));
            play.close();
            if let Ok(path) = play.build() {
                window.paint_path(path, fg);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
}

// A measured canvas keeps both corners and the full panorama inside the
// banner even as the log panel changes its height. An Img can grow to its
// intrinsic aspect ratio and lose its lower edge to the parent's clip.
fn landscape(scene: Texture) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |mut b, _, w, _| {
            // Extend the solid left edge on wide windows instead of stretching the sun.
            let width = b.size.width.min(b.size.height * (480. / 92.));
            b.origin.x += b.size.width - width;
            b.size.width = width;
            let _ = w.paint_image(b, Corners::all(px(17.)), scene.clone(), 0, false);
        },
    )
    .size_full()
}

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
// Only controls present on each side take up space. The label fills the rest.
fn balanced(left: impl IntoElement, center: Div, right: impl IntoElement) -> Div {
    row()
        .w_full()
        .gap(px(4.))
        .child(left)
        .child(center.flex_1().min_w_0().text_center())
        .child(right)
}
fn library_item(left: impl IntoElement, center: Div, right: impl IntoElement) -> Div {
    row()
        .w_full()
        .gap(px(9.))
        .child(row().w(px(21.)).justify_center().child(left))
        .child(center.flex_1().min_w_0())
        .child(right)
}
fn action_icon(symbol: I, color: Rgba, caption: Div) -> Div {
    balanced(icon(symbol, color), caption, div())
}
fn flag_badges(engine: Engine, field: &InputBox, c: Palette, cx: &mut Cx) -> Div {
    let value = text(field, cx);
    let mut strip = row().gap(px(6.)).flex_wrap().flex_shrink_0();
    for &key in engine.allowed_flags() {
        let input = field.clone();
        let actual = engine.flag_value(&value, key);
        let active = actual.is_some();
        let note = engine
            .reference()
            .split('·')
            .map(str::trim)
            .find(|v| v.starts_with(key))
            .unwrap_or(key);
        let action = if active {
            l::flag_remove(key)
        } else {
            l::flag_add(key)
        };
        let hint = format!("{action}   ·   {note}");
        let fg = if active { c.accent } else { c.muted };
        strip = strip.child(
            button(format!("flag-{key}"), c, cx, move |_, w, cx| {
                let next = engine.toggle_flag(&text(&input, cx), key);
                input.update(cx, |i, cx| i.set_value(next, w, cx));
            })
            .px(px(9.))
            .h(px(27.))
            .gap(px(5.))
            .rounded_full()
            .border_1()
            .border_color(if active { shade(c.accent, 0.4) } else { c.line })
            .bg(if active { c.tint } else { c.card })
            .child(
                Icon::new(if active { I::Check } else { I::Plus })
                    .with_size(px(12.))
                    .text_color(fg),
            )
            .child(
                label(key, 11.5, fg)
                    .font_family("Menlo")
                    .font_weight(FontWeight::MEDIUM),
            )
            .when_some(actual.filter(|s| !s.is_empty()), |b, v| {
                b.child(
                    label(v.to_string(), 11.5, c.fg)
                        .max_w(px(80.))
                        .truncate()
                        .bg(c.card)
                        .px(px(6.))
                        .rounded_full(),
                )
            })
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)),
        );
    }
    strip
}
fn language_label(language: l::Language, c: Palette) -> Div {
    let (flag, name) = match language {
        l::Language::PtBr => ("🇧🇷", l::pt_br()),
        l::Language::En => ("🇺🇸", l::english()),
    };
    row()
        .gap_2()
        .child(label(flag, 18., c.fg).font_family("Apple Color Emoji"))
        .child(title(name, 13., c.fg))
}
fn brand(image: Texture, size: f32) -> Div {
    row()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(size * 0.23))
        .overflow_hidden()
        .child(img(image).size_full().object_fit(ObjectFit::Contain))
}
fn provider_info(engine: Engine, logo: Texture, c: Palette) -> impl IntoElement {
    row()
        .id(("provider-help", engine.index()))
        .size(px(25.))
        .rounded_full()
        .justify_center()
        .text_color(c.muted)
        .hover(move |s| s.bg(c.tint).text_color(c.accent))
        .cursor_default()
        .child(Icon::new(I::Info).with_size(px(16.)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .tooltip(move |w, cx| {
            let pic = logo.clone();
            gpui_component::tooltip::Tooltip::element(move |_, _| {
                col()
                    .w(px(276.))
                    .p_2()
                    .gap_2()
                    .child(row().gap_2().child(brand(pic.clone(), 24.)).child(title(
                        engine.provider(),
                        14.,
                        c.fg,
                    )))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(c.fg)
                            .whitespace_normal()
                            .child(engine.tip()),
                    )
            })
            .bg(c.card)
            .border_color(c.line)
            .rounded(px(12.))
            .build(w, cx)
        })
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
    let primary = matches!(
        id.as_ref(),
        "new" | "server-connect" | "save-run" | "pkg-get" | "color-apply"
    );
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
fn tag_badge(name: &str, c: Palette) -> Div {
    row()
        .bg(c.tint)
        .rounded(px(7.))
        .h(px(24.))
        .px_2()
        .gap_1()
        .min_w_0()
        .child(
            title(name.to_owned(), 12., c.accent)
                .max_w(px(112.))
                .truncate(),
        )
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
    fn portrait(&self, tone: u32, n: f32, c: Palette) -> Div {
        let mut bg = rgb(tone);
        bg.a = 0.14;
        row()
            .justify_center()
            .size(px(n))
            .rounded(px(n * 0.29))
            .bg(bg)
            .flex_shrink_0()
            .border_1()
            .border_color(bg)
            .child(img(self.art.icon(tone)).size(px(n * 0.78)))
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
                    .mb(px(17.))
                    .child(img(self.art.icon(TONES[0])).size(px(36.)))
                    .child(title(l::brand(), 20., c.fg)),
            )
            .child(
                div()
                    .px_3()
                    .mb(px(9.))
                    .child(title(l::library(), 12., c.muted)),
            );
        let viewing = self.viewer.as_ref().map(|v| v.profile.key());
        for (i, (name, symbol, count)) in [
            (l::all_profiles(), Some(I::LayoutDashboard), total),
            (l::running(), None, self.active.len()),
            (
                l::terminal_sessions(),
                Some(I::ExternalLink),
                self.active.iter().filter(|p| p.external).count(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let chosen = !self.servers.visible
                && !self.catalog.visible
                && !self.board.visible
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
                .child(library_item(
                    match symbol {
                        Some(sym) => icon(sym, fg).into_any_element(),
                        None => running_icon(if count > 0 && !chosen { c.green } else { fg })
                            .into_any_element(),
                    },
                    title(name, if count >= 10000 { 12.5 } else { 14. }, fg).truncate(),
                    label(count.to_string(), 13., fg).flex_shrink_0(),
                )),
            );
        }
        let fg = if self.board.visible { c.accent } else { c.fg };
        side = side.child(
            button("monitor", c, cx, |s, w, _| s.show_monitor(w))
                .h(px(39.))
                .gap(px(10.))
                .mb_1()
                .when(self.board.visible, |b| b.bg(c.tint))
                .child(library_item(
                    monitor_view::layout_icon(true, fg),
                    title(l::monitor(), 14., fg),
                    label("⇧⌘M", 12., c.muted),
                )),
        );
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
            .child(library_item(
                icon(I::GalleryVerticalEnd, fg),
                title(l::providers(), 14., fg),
                if self.catalog.items.iter().any(|i| i.job.is_some()) {
                    busy("pkg-tasks", c).into_any_element()
                } else {
                    label(self.catalog.ready().to_string(), 13., fg).into_any_element()
                },
            )),
        );
        let chosen = self.servers.visible;
        let fg = if chosen { c.accent } else { c.fg };
        side = side.child(
            button("server", c, cx, |s, w, _| {
                s.home(w);
                s.servers.visible = true;
                if s.read_only {
                    s.notice = None;
                }
            })
            .h(px(39.))
            .mb_1()
            .gap(px(10.))
            .when(chosen, |b| b.bg(c.tint))
            .child(library_item(
                icon(I::Globe, fg),
                title(l::server(), 14., fg),
                label(
                    if self.servers.current.remote {
                        "VPS"
                    } else {
                        l::server_local()
                    },
                    12.,
                    c.muted,
                ),
            )),
        );
        side = side.child(
            button("logs", c, cx, |s, _, _| s.logs.toggle())
                .h(px(39.))
                .gap(px(10.))
                .when(self.logs.visible, |b| b.bg(c.tint))
                .child(library_item(
                    icon(
                        I::SquareTerminal,
                        if self.logs.visible { c.accent } else { c.fg },
                    ),
                    title(
                        l::cli_logs(),
                        14.,
                        if self.logs.visible { c.accent } else { c.fg },
                    ),
                    label(l::log_shortcut(), 12., c.muted),
                )),
        );
        let quick = col().min_h_0().flex_1().overflow_hidden();
        let quick = if self.active.is_empty() {
            quick.child(
                div()
                    .px_3()
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(c.muted)
                    .child(l::quick_help()),
            )
        } else {
            quick.child(
                lazy_rows("quick", self.active.len(), cx, move |desk, i, cx| {
                    let p = &desk.active[i];
                    let profile = p.clone();
                    let chosen = viewing.as_ref() == Some(&p.key());
                    col().w_full().h(px(44.)).child(
                        button(format!("quick-{}", p.key()), c, cx, move |s, w, cx| {
                            s.watch(profile.clone(), w, cx)
                        })
                        .h(px(40.))
                        .when(chosen, |b| b.bg(c.hover))
                        .child(library_item(
                            desk.portrait(p.tone(), 25., c),
                            label(p.name.clone(), 14., c.fg)
                                .truncate()
                                .overflow_hidden(),
                            dot(c.green),
                        )),
                    )
                })
                .with_decoration(Fade(c.rail, 18.)),
            )
        };
        side = side
            .child(div().bg(c.line).h(px(1.)).mx_2().my(px(12.)))
            .child(
                div()
                    .px_3()
                    .mb(px(12.))
                    .child(title(l::quick_access(), 12., c.muted)),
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
            (l::soft_dark(), I::Moon),
            (l::soft_light(), I::Sun),
            (l::paper(), I::BookOpen),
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
        let mut languages = col().relative().flex_shrink_0().mb_2().child(
            button("language", c, cx, |s, _, _| {
                s.language_menu = if s.language_menu.is_some() {
                    None
                } else {
                    Some(Instant::now())
                };
            })
            .h(px(37.))
            .bg(c.card)
            .border_1()
            .border_color(if self.language_menu.is_some() {
                c.accent
            } else {
                c.line
            })
            .child(language_label(self.lib.language, c))
            .child(spacer())
            .child(icon(
                if self.language_menu.is_some() {
                    I::ChevronUp
                } else {
                    I::ChevronDown
                },
                c.muted,
            ))
            .tooltip(|w, cx| gpui_component::tooltip::Tooltip::new(l::language()).build(w, cx)),
        );
        if let Some(at) = self.language_menu {
            let t = ease(at);
            let mut menu = col()
                .id("language-menu")
                .absolute()
                .bottom(px(39. + 4. * t))
                .left_0()
                .w(px(195.))
                .p_1()
                .gap_1()
                .opacity(t)
                .bg(c.card)
                .border_1()
                .border_color(c.line)
                .rounded(px(12.))
                .shadow_lg()
                .occlude();
            for language in [l::Language::PtBr, l::Language::En] {
                let active = language == self.lib.language;
                menu = menu.child(
                    button(language.code(), c, cx, move |s, w, cx| {
                        s.language_menu = None;
                        s.change_language(language, w, cx)
                    })
                    .h(px(36.))
                    .when(active, |b| b.bg(c.tint))
                    .child(language_label(language, c))
                    .child(spacer())
                    .when(active, |b| b.child(icon(I::Check, c.accent))),
                );
            }
            languages = languages.child(deferred(menu));
        }
        side.child(languages)
            .child(
                button("sounds", c, cx, |s, _, _| s.toggle_sound())
                    .h(px(38.))
                    .gap(px(10.))
                    .child(balanced(
                        icon(I::Bell, if self.lib.muted { c.muted } else { c.accent }),
                        title(l::app_sounds(), 14., c.fg),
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
                    )),
            )
            .child(
                row()
                    .px_2()
                    .mb_2()
                    .mt_3()
                    .child(title(l::appearance(), 12., c.muted))
                    .child(spacer())
                    .child(label(
                        [l::soft_dark(), l::soft_light(), l::paper()][self.lib.theme],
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
                .size_full()
                .opacity(opacity)
                .child(landscape(self.art.scenes[theme][0].clone()))
                .when(blend > 0.01, |s| {
                    s.child(
                        div()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .opacity(blend)
                            .child(landscape(self.art.scenes[theme][1].clone())),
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
                        [l::browsers(), l::running(), l::terminal_sessions()][self.filter],
                        30. - 4. * dock,
                        c.fg,
                    )
                    .font(font_for(self.lib.theme == 2))
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    row().child(
                        button("new", c, cx, |s, w, cx| s.edit(None, w, cx))
                            .w(px(148.))
                            .h(px(37.))
                            .child(action_icon(
                                I::Plus,
                                c.ink,
                                title(l::new_profile(), 14., c.ink),
                            )),
                    ),
                ),
        )
    }
    fn profile_row(&self, p: &Profile, c: Palette, dock: f32, cx: &mut Cx) -> Div {
        let key = p.key();
        let active = self.active(p);
        let is_busy = self.pending.contains(&key);
        let q = p.clone();
        let r = p.clone();
        let mut actions = row()
            .w(px(if active && p.embedded_extensions() {
                232.
            } else {
                216.
            }))
            .justify_end()
            .gap_2()
            .flex_shrink_0();
        let active_mode = self
            .active
            .iter()
            .find(|s| s.id == p.id && s.engine == p.engine)
            .map_or(p.mode, |s| s.mode);
        let mut r = r;
        r.mode = active_mode;
        if !is_busy
            && (!active || r.embedded_extensions())
            && (r.embedded_extensions() || r.mode == Mode::Window)
            && !p.external
            && !p.proxy_pending
            && !self.servers.current.remote
            && p.engine.extension_store().is_some()
        {
            let profile = r.clone();
            let embedded = profile.embedded_extensions();
            actions = actions.child(
                button(format!("extensions-{key}"), c, cx, move |s, w, cx| {
                    if active {
                        s.show_panel(profile.clone(), w, cx);
                    } else {
                        s.launch_profile(profile.clone(), true);
                    }
                })
                .w(px(32.))
                .px_0()
                .child(extension_icon(c.accent))
                .tooltip(move |w, cx| {
                    gpui_component::tooltip::Tooltip::new(if embedded {
                        l::panel_title()
                    } else {
                        l::extension_open()
                    })
                    .build(w, cx)
                }),
            );
        }
        if is_busy {
            actions = actions
                .child(busy(format!("loading-{key}"), c))
                .child(label(
                    if active {
                        l::wait()
                    } else if !p.proxy.is_empty() {
                        l::checking()
                    } else {
                        l::opening()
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
                        title(l::stop(), 13., c.red).into_any_element()
                    } else {
                        icon(I::Settings2, c.muted).into_any_element()
                    }),
                );
            }
            actions = actions.child(
                button(format!("go-{key}"), c, cx, move |s, w, cx| {
                    if active {
                        s.watch(r.clone(), w, cx)
                    } else if r.proxy_pending {
                        s.edit(Some(r.clone()), w, cx);
                    } else {
                        s.start(r.clone())
                    }
                })
                .bg(if active { c.tint } else { c.bg })
                .border_1()
                .border_color(c.line)
                .w(px(112.))
                .px(px(6.))
                .child(action_icon(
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
                    title(
                        if active {
                            l::access()
                        } else if p.proxy_pending {
                            l::configure()
                        } else {
                            l::open()
                        },
                        14.,
                        if active { c.accent } else { c.fg },
                    ),
                )),
            );
        }
        let info = if p.external {
            l::cli_session()
        } else {
            active_mode.label()
        };
        let proxy = if p.external {
            l::external()
        } else if p.proxy_pending {
            l::pending_connection()
        } else if p.proxy.is_empty() {
            l::direct()
        } else if p.proxy.starts_with("socks5") {
            "SOCKS5"
        } else if p.proxy.starts_with("https:") {
            "HTTPS"
        } else {
            "HTTP"
        };
        let tags = p.labels();
        row()
            .w_full()
            .flex_shrink_0()
            .h(px(84. - 13. * dock))
            .rounded(px(14.))
            .border_1()
            .border_color(c.line)
            .bg(c.card)
            .px(px(17.))
            .gap(px(13.))
            .child(self.portrait(p.tone(), 46., c))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        row()
                            .gap_2()
                            .min_w_0()
                            .child(title(p.name.clone(), 16., c.fg).truncate().min_w_0())
                            .overflow_hidden()
                            .children(tags.iter().take(3).map(|t| tag_badge(t, c)))
                            .when(tags.len() > 3, |r| {
                                r.child(badge(&format!("+{}", tags.len() - 3), c))
                            })
                            .when(!p.note.is_empty() && !p.legacy_label(), |r| {
                                r.child(label(p.note.clone(), 12., c.muted).truncate().min_w_0())
                            }),
                    )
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
                            l::busy()
                        } else if active {
                            l::running()
                        } else {
                            l::stopped()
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
            .child(actions)
    }
    fn refresh_rows(&mut self, cx: &mut Cx) {
        let query = text(&self.search, cx).to_lowercase();
        if self
            .matches
            .as_ref()
            .is_none_or(|m| m.filter != self.filter || m.query != query)
        {
            self.matches = Some(ProfileRows::new(
                &self.lib.profiles,
                &self.active,
                self.filter,
                &query,
                &self.tags.selected,
            ));
        }
    }
    fn list(&mut self, c: Palette, cx: &mut Cx) -> Div {
        let dock = self.logs.progress();
        self.refresh_rows(cx);
        let query = &self.matches.as_ref().unwrap().query;
        let total = self.matches.as_ref().unwrap().indices.len();
        let rows = col().flex_1().min_h_0().overflow_hidden();
        let rows = if total == 0 {
            let msg = if !query.is_empty() || !self.tags.selected.is_empty() {
                l::no_matches()
            } else if self.filter == 2 {
                l::no_terminal()
            } else {
                l::no_running()
            };
            rows.child(
                col()
                    .h(px(150.))
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(icon(I::Inbox, c.muted))
                    .child(label(msg, 14., c.muted)),
            )
        } else {
            let id = SharedString::from(format!(
                "library-{}-{}-{query}",
                self.filter, self.tags.revision
            ));
            rows.child(
                lazy_rows(id, total, cx, move |desk, i, cx| {
                    let index = desk.matches.as_ref().unwrap().indices[i];
                    let profiles = &desk.lib.profiles;
                    let p = profiles
                        .get(index)
                        .unwrap_or_else(|| &desk.active[index - profiles.len()]);
                    col()
                        .w_full()
                        .h(px(94. - 13. * dock))
                        .child(desk.profile_row(p, c, dock, cx))
                })
                .with_decoration(Fade(c.bg, 32.)),
            )
        };
        col()
            .size_full()
            .gap(px(20. - 6. * dock))
            .child(self.banner(c, cx))
            .child(
                row()
                    .gap_3()
                    .child(title(l::profiles_count(total), 17., c.fg))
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
                    )
                    .child(self.tag_select(c, cx)),
            )
            .child(rows)
    }
    fn editor(&self, e: &Editor, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let d = &e.draft;
        let mut colors = row().gap(px(6.)).flex_shrink_0();
        for (i, color) in TONES.iter().enumerate() {
            colors = colors.child(
                button(format!("color{i}"), c, cx, move |s, _, _| {
                    let draft = &mut s.editor.as_mut().unwrap().draft;
                    draft.color = i;
                    draft.custom_color = None;
                })
                .size(px(29.))
                .rounded_full()
                .px_0()
                .border_2()
                .border_color(if d.custom_color.is_none() && d.color == i {
                    c.fg
                } else {
                    c.bg
                })
                .child(div().size(px(19.)).rounded_full().bg(rgb(*color))),
            );
        }
        colors = colors.child(self.color_button(e, c, cx));
        let mut tags = row().gap_2().flex_wrap();
        for (index, name) in d.labels().iter().enumerate() {
            tags = tags.child(
                tag_badge(name, c).child(
                    button(format!("remove-tag-{index}"), c, cx, move |s, _, _| {
                        if let Some(ed) = s.editor.as_mut() {
                            let mut tags = ed.draft.labels();
                            if index < tags.len() {
                                tags.remove(index);
                                let _ = ed.draft.set_tags(tags);
                            }
                        }
                    })
                    .size(px(17.))
                    .px_0()
                    .child(Icon::new(I::Close).with_size(px(12.)).text_color(c.accent))
                    .tooltip(|w, cx| {
                        gpui_component::tooltip::Tooltip::new(l::tag_remove()).build(w, cx)
                    }),
                ),
            );
        }
        let engine = d.engine;
        let mut providers = col().gap_2().flex_shrink_0();
        for chunk in provider::ALL.chunks(4) {
            let mut strip = row().gap_2();
            for &choice in chunk {
                let picked = choice == engine.group();
                let logo = self.art.providers[choice.index()].clone();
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
                    .child(balanced(
                        brand(logo.clone(), 22.),
                        title(choice.provider(), 13., if picked { c.accent } else { c.fg }),
                        provider_info(choice, logo, c),
                    )),
                );
            }
            if chunk.len() < 4 {
                strip = strip.child(
                    button("edit-pkgs", c, cx, move |s, w, _| s.show_catalog(engine, w))
                        .flex_1()
                        .px_1()
                        .child(balanced(
                            icon(I::Settings2, c.accent),
                            title(l::manage(), 13., c.accent),
                            div(),
                        )),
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
            engine == Engine::CloakBrowser && info.ready() && !self.catalog.item(engine).licensed;
        browsers = browsers.child(spacer()).child(label(
            if license_missing {
                l::activate_help().to_owned()
            } else if info.ready() {
                l::origin_version(&info.origin, &info.version)
            } else {
                l::download_help().to_owned()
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
                .child(action_icon(
                    sym,
                    if on { c.accent } else { c.muted },
                    title(mode.label(), 14., if on { c.accent } else { c.fg }),
                )),
            );
        }
        let desc = match d.mode {
            Mode::Inside => l::inside_help(),
            Mode::Window => l::window_help(),
            Mode::Headless => l::headless_help(),
        };
        let address_fields = self.address_fields(e, c, w, cx);
        let flag_fields = col()
            .gap_2()
            .child(heading(l::flags(), c))
            .child(row().child(entry(&e.flags, c, w, cx)))
            .child(flag_badges(engine, &e.flags, c, cx));
        let details = col()
            .id("settings")
            .flex_1()
            .overflow_y_scroll()
            .gap(px(8.))
            .py_1()
            .min_h_0()
            .child(
                col().gap_2().child(heading(l::name_color(), c)).child(
                    row()
                        .gap_4()
                        .child(self.portrait(e.preview(), 40., c))
                        .child(entry(&e.name, c, w, cx))
                        .child(colors),
                ),
            )
            .child(
                row()
                    .gap_2()
                    .child(heading(l::tags(), c))
                    .child(entry(&e.tag, c, w, cx))
                    .child(
                        button("add-tags", c, cx, |s, w, cx| {
                            s.add_tags(w, cx);
                        })
                        .bg(c.tint)
                        .child(icon(I::Plus, c.accent))
                        .child(title(l::tag_add(), 13., c.accent)),
                    ),
            )
            .when(!d.labels().is_empty(), |el| el.child(tags))
            .child(
                col()
                    .gap_2()
                    .child(heading(l::provider_browser(), c))
                    .child(providers)
                    .child(browsers),
            )
            .child(
                col()
                    .gap_2()
                    .child(heading(l::on_launch(), c))
                    .child(modes)
                    .child(label(desc, 13., c.muted)),
            )
            .when(
                engine.extension_store().is_some()
                    && !self.servers.current.remote
                    && !d.external
                    && d.mode != Mode::Window,
                |view| {
                    let on = !d.disable_extension_panel;
                    view.child(
                        row()
                            .gap_3()
                            .flex_shrink_0()
                            .p_2()
                            .rounded(px(10.))
                            .bg(c.rail)
                            .child(extension_icon(c.accent))
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(title(l::panel_toggle(), 14., c.fg))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(c.muted)
                                            .child(l::panel_help()),
                                    ),
                            )
                            .child(
                                button("addon-toggle", c, cx, |s, _, _| {
                                    if let Some(ed) = s.editor.as_mut() {
                                        ed.draft.disable_extension_panel =
                                            !ed.draft.disable_extension_panel;
                                    }
                                })
                                .bg(if on { c.tint } else { c.card })
                                .child(dot(if on { c.green } else { c.muted }))
                                .child(title(
                                    if on { l::panel_on() } else { l::panel_off() },
                                    13.,
                                    if on { c.accent } else { c.muted },
                                )),
                            ),
                    )
                },
            )
            .child(address_fields)
            .when(
                e.needs_direct() || (d.proxy_pending && text(&e.proxy, cx).is_empty()),
                |view| {
                    view.child(
                        row()
                            .gap_2()
                            .child(icon(I::Info, c.accent))
                            .child(label(
                                if e.needs_direct() {
                                    l::confirm_direct()
                                } else {
                                    l::connection_needed()
                                },
                                12.,
                                c.fg,
                            ))
                            .child(spacer())
                            .child(
                                button("direct-connection", c, cx, |s, w, cx| {
                                    if let Some(ed) = s.editor.as_mut() {
                                        ed.choose_protocol(Protocol::Direct, w, cx);
                                    }
                                })
                                .bg(c.tint)
                                .child(title(
                                    l::choose_direct(),
                                    12.,
                                    c.accent,
                                )),
                            ),
                    )
                },
            )
            .child(flag_fields)
            .child(
                row()
                    .gap_2()
                    .child(icon(I::SquareTerminal, c.muted))
                    .child(label(
                        if d.engine == Engine::Camoufox {
                            l::session_id(&d.id)
                        } else {
                            l::data_separate().into()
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
                                l::new_profile()
                            } else {
                                l::edit_profile()
                            },
                            25.,
                            c.fg,
                        )
                        .font(font_for(self.lib.theme == 2))
                        .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .child(ScrollPanel("editor-fade".into(), details, c.bg))
            .child(
                row()
                    .pt_3()
                    .border_t_1()
                    .border_color(c.line)
                    .gap_2()
                    .child(button("cancel", c, cx, |s, w, _| s.home(w)).child(label(
                        l::cancel(),
                        14.,
                        c.muted,
                    )))
                    .child(spacer())
                    .child(
                        button("save", c, cx, |s, w, cx| s.save(false, w, cx))
                            .bg(c.hover)
                            .child(title(l::save(), 14., c.fg)),
                    )
                    .child(
                        button("save-run", c, cx, |s, w, cx| s.save(true, w, cx))
                            .w(px(172.))
                            .child(action_icon(
                                I::ArrowRight,
                                c.ink,
                                title(l::save_open(), 14., c.ink),
                            )),
                    ),
            )
    }
    fn log_row(&self, line: &activity::Entry, c: Palette) -> Div {
        use activity::Status;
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
        row()
            .w_full()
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
                    line.source.clone(),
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
            )
    }
    fn log_panel(&self, c: Palette, cx: &mut Cx) -> Div {
        let paused = self.logs.frozen.is_some();
        let only = self.logs.cli_only;
        let list = col().flex_1().min_h_0().overflow_hidden();
        let list = if self.logs.scroll.item_count() == 0 {
            list.child(label(l::awaiting(), 13., c.muted).m_4())
        } else {
            list.relative()
                .child(
                    gpui::list(
                        self.logs.scroll.clone(),
                        cx.processor(move |desk, i, _, _| {
                            desk.log_row(desk.logs.entry(i), c).into_any_element()
                        }),
                    )
                    .size_full(),
                )
                .child(Fade(c.rail, 20.).logs(self.logs.scroll.clone()))
        };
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
                    .child(title(l::logs(), 15., c.fg))
                    .child(dot(if paused { c.muted } else { c.green }))
                    .child(label(
                        if paused { l::paused() } else { l::live() },
                        12.,
                        c.muted,
                    ))
                    .child(spacer())
                    .child(
                        button("cli-only", c, cx, |s, _, _| {
                            s.logs.cli_only = !s.logs.cli_only;
                            s.logs.sync_list(true);
                        })
                        .h(px(29.))
                        .bg(if only { c.tint } else { c.card })
                        .w(px(99.))
                        .px(px(4.))
                        .child(balanced(
                            if only {
                                icon(I::CircleCheck, c.accent).into_any_element()
                            } else {
                                div().into_any_element()
                            },
                            label(l::only_cli(), 12., if only { c.accent } else { c.fg }),
                            div(),
                        )),
                    )
                    .child(
                        button("pause", c, cx, |s, _, _| s.logs.pause())
                            .h(px(29.))
                            .w(px(78.))
                            .child(label(
                                if paused { l::resume() } else { l::pause() },
                                12.,
                                c.fg,
                            )),
                    )
                    .child(
                        button("copy", c, cx, |s, _, cx| {
                            s.logs.copy(cx);
                            s.notify_with(Cue::Confirm, l::copied());
                        })
                        .h(px(29.))
                        .w(px(94.))
                        .px(px(4.))
                        .child(action_icon(
                            I::Copy,
                            c.muted,
                            label(l::copy(), 12., c.fg),
                        )),
                    )
                    .child(
                        button("log-close", c, cx, |s, _, _| s.logs.toggle())
                            .child(icon(I::Close, c.muted)),
                    ),
            )
            .child(list)
    }
    fn page_coords(&self, pos: Point<Pixels>, clip: bool) -> Option<(u32, u32)> {
        let size = self.viewer.as_ref()?.frame.as_ref()?.size(0);
        let b = ObjectFit::Contain.get_bounds(self.frame_bounds.get(), size);
        if !clip && !b.contains(&pos) {
            return None;
        }
        let width = u32::from(size.width);
        let height = u32::from(size.height);
        let x = ((pos.x - b.origin.x) / b.size.width * width as f32) as u32;
        let y = ((pos.y - b.origin.y) / b.size.height * height as f32) as u32;
        Some((
            x.min(width.saturating_sub(1)),
            y.min(height.saturating_sub(1)),
        ))
    }
    fn release_pointer(&mut self, event: &MouseUpEvent) {
        if let Some((ax, ay)) = self.viewer.as_mut().and_then(|v| v.anchor.take()) {
            let Some((x, y)) = self.page_coords(event.position, true) else {
                return;
            };
            if ax.abs_diff(x).max(ay.abs_diff(y)) < 5 {
                self.send("mouse_click", json!({"x":ax,"y":ay,"count":1}));
                if event.click_count < 2 {
                    return;
                }
            }
            if let Some(t) = self.viewer.as_ref().and_then(|v| v.tabs.get(v.index)) {
                self.send(
                    "clipboard",
                    json!({"op":"range","tab":t.tab,"expected":t.url,
                    "from":[ax,ay],"to":[x,y],"count":event.click_count.clamp(1,3)}),
                );
            }
            return;
        }
        if let Some(v) = self.viewer.as_mut()
            && std::mem::take(&mut v.dragging)
            && let Some((x, y)) = self.page_coords(event.position, true)
        {
            self.send(
                "mouse_up",
                json!({"x":x,"y":y,"count":event.click_count.clamp(1,3)}),
            );
        }
    }
    fn tab_button(&self, v: &Viewer, tab: &session::Tab, c: Palette, cx: &mut Cx) -> Div {
        let idx = tab.index;
        let on = idx == v.index;
        let agent = self.cursors.get(&v.profile, tab.tab.as_deref());
        let hint = tab.caption();
        let caption = hint.clone();
        let fg = if on { c.accent } else { c.muted };

        row()
            .w(px(168.))
            .h(px(34.))
            .flex_shrink_0()
            .rounded(px(10.))
            .px(px(3.))
            .border_1()
            .border_color(agent.map(|a| a.color()).unwrap_or(if on {
                shade(c.accent, 0.4)
            } else {
                c.line
            }))
            .bg(if on { c.tint } else { c.card })
            .child(
                button(format!("tab-{idx}"), c, cx, move |s, w, cx| {
                    s.tab_command("switch", idx, w, cx)
                })
                .flex_1()
                .flex_shrink()
                .min_w_0()
                .px(px(5.))
                .h(px(28.))
                .child(match v.icons.get(&tab.url) {
                    Some(site) => img(site)
                        .size(px(16.))
                        .flex_shrink_0()
                        .object_fit(ObjectFit::Contain)
                        .into_any_element(),
                    None => icon(I::Globe, fg).into_any_element(),
                })
                .child(
                    label(caption, 12.5, if on { c.fg } else { c.muted })
                        .flex_1()
                        .truncate(),
                )
                .tooltip(move |w, cx| {
                    gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                }),
            )
            .child(
                button(format!("tab-close-{idx}"), c, cx, move |s, w, cx| {
                    s.tab_command("close_tab", idx, w, cx)
                })
                .size(px(23.))
                .px_0()
                .child(Icon::new(I::Close).with_size(px(13.)).text_color(c.muted))
                .tooltip(|w, cx| {
                    gpui_component::tooltip::Tooltip::new(l::tab_close()).build(w, cx)
                }),
            )
    }
    fn finish_shortcut(&self, save: bool, cx: &App) {
        if let Some((name, url)) = self.viewer.as_ref().and_then(|v| v.shortcut.as_ref()) {
            self.send(
                "shortcut",
                json!({"save":save,"title":text(name,cx),"url":text(url,cx)}),
            );
        }
    }
    fn shortcut_modal(
        &self,
        name: &InputBox,
        url: &InputBox,
        c: Palette,
        w: &Window,
        cx: &mut Cx,
    ) -> Div {
        row()
            .absolute()
            .inset_0()
            .justify_center()
            .bg(shade(c.fg, 0.28))
            .occlude()
            .child(
                col()
                    .w(px(414.))
                    .p_5()
                    .rounded(px(18.))
                    .bg(c.card)
                    .shadow_lg()
                    .gap_2()
                    .child(row().gap_2().child(icon(I::Plus, c.accent)).child(title(
                        l::shortcut_add(),
                        18.,
                        c.fg,
                    )))
                    .child(heading(l::shortcut_name(), c))
                    .child(row().child(entry(name, c, w, cx)))
                    .child(heading(l::shortcut_url(), c))
                    .child(row().child(entry(url, c, w, cx)))
                    .child(
                        row()
                            .mt_2()
                            .gap_2()
                            .child(spacer())
                            .child(
                                button("shortcut-cancel", c, cx, |s, _, cx| {
                                    s.finish_shortcut(false, cx)
                                })
                                .child(title(
                                    l::cancel(),
                                    14.,
                                    c.muted,
                                )),
                            )
                            .child(
                                button("shortcut-save", c, cx, |s, _, cx| {
                                    s.finish_shortcut(true, cx)
                                })
                                .bg(c.tint)
                                .child(title(
                                    l::save(),
                                    14.,
                                    c.accent,
                                )),
                            ),
                    ),
            )
    }
    fn viewer(&self, v: &Viewer, c: Palette, w: &Window, cx: &mut Cx) -> Div {
        let strip = if v.grid() {
            None
        } else {
            Some(
                row()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(
                        gpui_component::h_virtual_list(
                            cx.entity(),
                            ("tab-strip", v.epoch),
                            v.widths.clone(),
                            move |desk, range, _, cx| {
                                let view = desk.viewer.as_ref().unwrap();
                                range
                                    .map(|i| desk.tab_button(view, &view.tabs[i], c, cx))
                                    .collect()
                            },
                        )
                        .track_scroll(&v.strip)
                        .gap(px(4.))
                        .h(px(34.))
                        .flex_1()
                        .min_w_0(),
                    )
                    .child(Fade(c.bg, 22.).overlay(v.strip.as_ref().clone(), true)),
            )
        };
        let tabs = row()
            .gap_1()
            .flex_shrink_0()
            .children(strip)
            .when(v.grid(), |r| {
                r.child(title(l::grid_tabs(), 15., c.fg))
                    .child(badge(&l::tab_total(v.tabs.len()), c))
                    .child(spacer())
            })
            .child(
                button("new-tab", c, cx, |s, w, cx| {
                    s.tab_command("new_tab", 0, w, cx)
                })
                .size(px(32.))
                .px_0()
                .bg(c.tint)
                .child(icon(I::Plus, c.accent))
                .tooltip(|w, cx| {
                    gpui_component::tooltip::Tooltip::new(format!("{}  ⌘T", l::tab_new()))
                        .build(w, cx)
                }),
            );
        let tabs = tabs.child(monitor_view::layouts(v, c, cx));
        let mut toolbar = row().gap_1().flex_shrink_0();
        for (a, sym, hint) in [
            ("back", I::ArrowLeft, l::page_back()),
            ("forward", I::ArrowRight, l::page_forward()),
            ("reload", I::Redo, l::page_reload()),
        ] {
            toolbar = toolbar.child(
                button(a, c, cx, move |s, w, cx| s.tab_command(a, 0, w, cx))
                    .px_2()
                    .child(icon(sym, c.fg))
                    .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint).build(w, cx)),
            );
        }
        let expand_hint = if v.expanded {
            l::viewer_restore()
        } else {
            l::viewer_expand()
        };
        toolbar = toolbar.child(entry(&v.location, c, w, cx)).child(
            button("visit", c, cx, |s, w, cx| s.go(w, cx)).child(title(l::go(), 14., c.accent)),
        );
        if let Some(store) = v.profile.engine.extension_store()
            && !v.profile.external
            && (v.profile.mode == Mode::Window || v.profile.embedded_extensions())
            && !self.servers.current.remote
        {
            let native = v.profile.mode == Mode::Window;
            let profile = v.profile.clone();
            toolbar = toolbar.child(
                button("extension-store", c, cx, move |s, w, cx| {
                    if native {
                        s.send("reopen", json!({"url": store}));
                    } else {
                        s.show_panel(profile.clone(), w, cx);
                    }
                })
                .w(px(34.))
                .px_0()
                .child(extension_icon(c.accent))
                .tooltip(move |w, cx| {
                    gpui_component::tooltip::Tooltip::new(if native {
                        l::extension_open()
                    } else {
                        l::panel_title()
                    })
                    .build(w, cx)
                }),
            );
        }
        let expand = {
            button("expand", c, cx, |s, _, _| {
                if let Some(v) = s.viewer.as_mut() {
                    v.expanded = !v.expanded;
                }
            })
            .child(icon(
                if v.expanded { I::Minimize } else { I::Maximize },
                c.fg,
            ))
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(expand_hint).build(w, cx))
        };
        let tabs = if v.grid() {
            let profile = v.profile.clone();
            tabs.when(
                profile.embedded_extensions() && !self.servers.current.remote,
                |t| {
                    t.child(
                        button("addon-grid", c, cx, move |s, w, cx| {
                            s.show_panel(profile.clone(), w, cx)
                        })
                        .child(extension_icon(c.accent)),
                    )
                },
            )
            .child(expand)
        } else {
            toolbar = toolbar.child(expand);
            tabs
        };
        let return_hint = if v.from_monitor {
            l::return_monitor()
        } else if v.profile.tab_grid && !v.grid() {
            l::return_grid()
        } else {
            l::back_library()
        };
        let loading = if v.grid() {
            !self.board.tiles.values().any(|t| t.image.is_some())
        } else {
            v.frame.is_none()
        };
        let mut header = row()
            .gap_2()
            .child(
                button("home", c, cx, |s, w, _| s.back_to_board(w))
                    .child(icon(
                        if v.from_monitor || (v.profile.tab_grid && !v.grid()) {
                            I::ArrowLeft
                        } else {
                            I::LayoutDashboard
                        },
                        c.fg,
                    ))
                    .tooltip(move |w, cx| {
                        gpui_component::tooltip::Tooltip::new(return_hint).build(w, cx)
                    }),
            )
            .child(self.portrait(v.profile.tone(), 32., c))
            .child(title(v.profile.name.clone(), 18., c.fg).truncate())
            .child(spacer())
            .when(v.navigating || loading, |r| {
                r.child(busy("page-loading", c))
                    .child(label(l::loading(), 13., c.accent))
            })
            .when(!v.navigating && !loading, |r| {
                r.child(dot(c.green)).child(label(l::live(), 13., c.green))
            })
            .child(badge(v.profile.engine.display(), c));
        if !v.profile.external {
            let p = v.profile.clone();
            header = header.child(
                button("stop", c, cx, move |s, _, _| s.stop(p.clone()))
                    .w(px(97.))
                    .px(px(4.))
                    .child(balanced(
                        if self.pending.contains(&v.profile.key()) {
                            busy("stopping", c).into_any_element()
                        } else {
                            div().into_any_element()
                        },
                        title(l::stop(), 13., c.red),
                        div(),
                    )),
            );
        }
        if v.grid() {
            return col()
                .size_full()
                .gap(px(8.))
                .child(header)
                .child(tabs)
                .child(self.tab_matrix(v, w, c, cx))
                .child(label(l::grid_hint(), 12., c.muted));
        }
        let measure = self.frame_bounds.clone();
        let mut view=row().flex_1().min_h_0().justify_center().relative().bg(c.rail).rounded(px(9.)).overflow_hidden()
            .track_focus(&v.focus)
            .cursor(v.cursor)
            .on_mouse_move(cx.listener(|s,event:&MouseMoveEvent,_,_|{
                if let Some(v)=s.viewer.as_ref() && let Some(coords)=s.page_coords(event.position,v.dragging){
                    *v.pointer.lock().unwrap()=Some(coords);
                }
            }))
            .on_mouse_down(MouseButton::Left,cx.listener(|s,ev:&MouseDownEvent,w,_|{
                let Some((x,y))=s.page_coords(ev.position,false) else{return};
                let Some(v)=s.viewer.as_mut() else{return};
                v.focus.focus(w);
                v.dragging=v.profile.engine!=Engine::Camoufox;
                if v.dragging {
                    s.send("mouse_down",json!({"x":x,"y":y,"count":ev.click_count.clamp(1,3)}));
                } else {
                    v.anchor=Some((x,y));
                }
            }))
            .on_mouse_up(MouseButton::Left,cx.listener(|s,ev:&MouseUpEvent,_,_|s.release_pointer(ev)))
            .on_mouse_up_out(MouseButton::Left,cx.listener(|s,ev:&MouseUpEvent,_,_|s.release_pointer(ev)))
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
            if let Some(pilot) = self.cursors.get(
                &v.profile,
                v.tabs.get(v.index).and_then(|t| t.tab.as_deref()),
            ) {
                view = view
                    .child(pilot.overlay(im, false))
                    .border_2()
                    .border_color(pilot.color());
            }
        } else {
            view = view.gap_2().child(busy("connecting", c)).child(label(
                l::connecting(),
                14.,
                c.muted,
            ));
        }
        col()
            .size_full()
            .gap(px(6.))
            .child(header)
            .child(tabs)
            .child(toolbar)
            .child(view)
            .child(label(l::viewer_help(), 12., c.muted))
    }
}
impl Render for Desk {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        self.art.begin_frame(w);
        self.board.viewport.begin_frame();
        let t = ease(self.transition);
        let f = ease(self.theme_at);
        let log_t = self.logs.progress();
        let log_h = (f32::from(w.viewport_size().height) * 0.32).clamp(192., 360.);
        if self
            .editor
            .as_ref()
            .and_then(|ed| ed.menu.as_ref())
            .is_some_and(|m| ease(m.opened) < 1.)
            || self.tags.menu.as_ref().is_some_and(|m| ease(m.opened) < 1.)
            || self.language_menu.is_some_and(|at| ease(at) < 1.)
            || self
                .board
                .tiles
                .values()
                .any(|t| t.arrived.is_some_and(|at| ease(at) < 1.))
            || self.cursors.moving()
            || cx.global::<Motion>().moving()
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
        let content = if self.servers.visible {
            self.server_page(c, w, cx)
        } else if self.catalog.visible {
            self.marketplace(c, w, cx)
        } else if self.board.visible {
            self.profile_matrix(w, c, cx)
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
        let expanded = self.viewer.as_ref().is_some_and(|v| v.expanded);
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
                if let Some(a) = &s.panel {
                    if k.key == "escape" || (k.modifiers.platform && k.key == "w") {
                        s.close_panel(w);
                        cx.notify();
                    } else {
                        a.key(k, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                // Keep GPUI's native editing shortcuts for address and dialog fields.
                if k.modifiers.platform
                    && !k.modifiers.control
                    && !k.modifiers.alt
                    && let Some(v) = s.viewer.as_ref()
                    && !v.grid()
                    && v.shortcut.is_none()
                    && v.focus.is_focused(w)
                    && let Some(tab) = v.tabs.get(v.index)
                    && let Some(op) = match (k.key.as_str(), k.modifiers.shift) {
                        ("v", _) => Some("paste"),
                        ("c", false) => Some("copy"),
                        ("x", false) => Some("cut"),
                        ("a", false) => Some("select"),
                        _ => None,
                    }
                {
                    cx.stop_propagation();
                    let text = if op == "paste" {
                        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
                        else {
                            return;
                        };
                        if text.len() > 1024 * 1024 {
                            s.warn(l::clipboard_large());
                            return;
                        }
                        Some(text)
                    } else {
                        None
                    };
                    s.send(
                        "clipboard",
                        json!({"op":op,"tab":tab.tab,"expected":tab.url,"text":text}),
                    );
                    return;
                }
                if let Some((name, url)) = s.viewer.as_ref().and_then(|v| v.shortcut.as_ref()) {
                    match k.key.as_str() {
                        "escape" => s.finish_shortcut(false, cx),
                        "enter" if name.focus_handle(cx).is_focused(w) => {
                            url.update(cx, |i, cx| i.focus(w, cx))
                        }
                        "enter" => s.finish_shortcut(true, cx),
                        "tab" => {
                            let next = if name.focus_handle(cx).is_focused(w) {
                                url
                            } else {
                                name
                            };
                            next.update(cx, |i, cx| i.focus(w, cx));
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if s.tags.menu.is_some() {
                    if s.tag_key(k.key.as_str(), w) {
                        cx.stop_propagation();
                        cx.notify();
                    }
                    return;
                }
                if s.picker().is_some() {
                    match k.key.as_str() {
                        "escape" => s.close_picker(false, w, cx),
                        "enter" => s.close_picker(true, w, cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if let Some(ed) = s.editor.as_mut()
                    && let Some(menu) = &mut ed.menu
                {
                    let count = Protocol::OPTIONS.len();
                    match k.key.as_str() {
                        "escape" | "tab" => ed.menu = None,
                        "up" => menu.selected = (menu.selected + count - 1) % count,
                        "down" => menu.selected = (menu.selected + 1) % count,
                        "enter" | "space" => {
                            let kind = Protocol::OPTIONS[menu.selected];
                            ed.choose_protocol(kind, w, cx);
                        }
                        _ => {}
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if s.language_menu.is_some() {
                    match k.key.as_str() {
                        "escape" => s.language_menu = None,
                        "up" | "down" => {
                            let language = if s.lib.language == l::Language::En {
                                l::Language::PtBr
                            } else {
                                l::Language::En
                            };
                            s.change_language(language, w, cx);
                        }
                        "enter" => s.language_menu = None,
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if k.modifiers.control
                    && k.key == "tab"
                    && let Some(v) = s.viewer.as_ref()
                    && !v.tabs.is_empty()
                {
                    let n = v.tabs.len();
                    let idx = (v.index + if k.modifiers.shift { n - 1 } else { 1 }) % n;
                    s.tab_command("switch", idx, w, cx);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if k.modifiers.platform {
                    match k.key.as_str() {
                        "m" if k.modifiers.shift && s.editor.is_none() => s.show_monitor(w),
                        "g" if s.viewer.is_some() => {
                            s.layout(!s.viewer.as_ref().unwrap().grid(), w)
                        }
                        "j" => {
                            s.play(Cue::Switch);
                            s.logs.toggle();
                        }
                        "n" if s.editor.is_none() => s.edit(None, w, cx),
                        "t" if s.viewer.is_some() => s.tab_command(
                            if k.modifiers.shift {
                                "reopen"
                            } else {
                                "new_tab"
                            },
                            0,
                            w,
                            cx,
                        ),
                        "w" if s.viewer.is_some() => {
                            s.tab_command("close_tab", s.viewer.as_ref().unwrap().index, w, cx)
                        }
                        "r" if s.viewer.is_some() => s.tab_command("reload", 0, w, cx),
                        "[" if s.viewer.is_some() => s.tab_command("back", 0, w, cx),
                        "]" if s.viewer.is_some() => s.tab_command("forward", 0, w, cx),
                        "l" if s.viewer.is_some() => {
                            if let Some(v) = s.viewer.as_ref() {
                                v.grid.store(false, Ordering::Relaxed);
                            }
                            let field = &s.viewer.as_ref().unwrap().location;
                            field.update(cx, |i, cx| i.focus(w, cx));
                            field.focus_handle(cx).dispatch_action(
                                &gpui_component::input::SelectAll,
                                w,
                                cx,
                            );
                        }
                        "f" if !s.servers.visible
                            && !s.board.visible
                            && !s.catalog.visible
                            && s.editor.is_none()
                            && s.viewer.is_none() =>
                        {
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
                } else if k.key == "escape"
                    && (s.board.visible
                        || s.viewer
                            .as_ref()
                            .is_some_and(|v| v.grid() || v.from_monitor || v.profile.tab_grid))
                {
                    s.back_to_board(w);
                    cx.stop_propagation();
                    cx.notify();
                } else if k.key == "escape" && s.servers.visible {
                    s.home(w);
                    cx.notify();
                } else if k.key == "escape" && s.catalog.visible {
                    s.hide_catalog(w);
                    cx.notify();
                } else if k.key == "escape" && s.editor.is_some() {
                    s.home(w);
                    cx.notify();
                }
            }))
            .when(!expanded, |d| d.child(self.sidebar(c, cx)))
            .child(panel);
        if self.language_menu.is_some() || self.editor.as_ref().is_some_and(Editor::menu_open) {
            screen = screen.child(div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.language_menu = None;
                    if let Some(ed) = s.editor.as_mut() {
                        ed.menu = None;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            ));
        }
        if log_t > 0. {
            screen = screen.child(
                div()
                    .absolute()
                    .left(px(if expanded { 0. } else { 226. }))
                    .right_0()
                    .bottom(px(-log_h * (1. - log_t)))
                    .h(px(log_h))
                    .opacity(log_t)
                    .child(self.log_panel(c, cx)),
            );
        }
        if self.tags.menu.is_some() {
            screen = screen.child(div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, w, cx| {
                    s.close_tags(w);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ));
        }
        if let Some(picker) = self.picker() {
            screen = screen.child(self.color_panel(picker, c, w, cx));
        }
        if let Some((name, url)) = self.viewer.as_ref().and_then(|v| v.shortcut.as_ref()) {
            screen = screen.child(self.shortcut_modal(name, url, c, w, cx));
        }
        if let Some(panel) = &self.panel {
            screen = screen.child(self.panel_view(panel, c, cx));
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
                    .w(px(
                        (f32::from(w.viewport_size().width) - 60.).clamp(140., 570.)
                    ))
                    .bg(c.card)
                    .opacity(enter)
                    .child(icon(I::Info, c.accent))
                    .child(
                        div()
                            .id("toast-body")
                            .flex_1()
                            .min_w_0()
                            .max_h(px((f32::from(w.viewport_size().height) * 0.4).max(40.)))
                            .overflow_y_scroll()
                            .text_color(c.fg)
                            .text_size(px(14.))
                            .line_height(px(20.))
                            .whitespace_normal()
                            .child(msg.clone()),
                    )
                    .child(
                        button("dismiss", c, cx, |s, _, _| s.notice = None)
                            .child(icon(I::Close, c.muted)),
                    ),
            );
        }
        screen
    }
}
