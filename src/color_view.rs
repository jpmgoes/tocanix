use super::*;
use crate::picker::{Hsv, Picker, Surface};

impl Editor {
    pub fn preview(&self) -> u32 {
        self.picker
            .as_ref()
            .map(|p| p.hsv.rgb())
            .unwrap_or_else(|| self.draft.tone())
    }
}
fn fade(angle: f32, a: Rgba, b: Rgba) -> Background {
    linear_gradient(angle, linear_color_stop(a, 0.), linear_color_stop(b, 1.))
}
fn handle(x: f32, y: f32, color: u32) -> Div {
    div()
        .absolute()
        .left(px(x - 7.))
        .top(px(y - 7.))
        .size(px(14.))
        .bg(rgb(color))
        .border_2()
        .border_color(rgb(0xffffff))
        .rounded_full()
        .shadow(vec![shadow(shade(rgb(0x101020), 0.75), 1., 3.)])
}
impl Desk {
    pub fn sync_icons(&mut self, w: &mut Window) {
        // Retain one texture per color in use, including the live preview.
        let tones = TONES
            .into_iter()
            .chain(self.lib.profiles.iter().map(Profile::tone))
            .chain(self.active.iter().map(Profile::tone))
            .chain(self.viewer.iter().map(|v| v.profile.tone()))
            .chain(self.editor.iter().map(Editor::preview));
        let icons = &mut self.art.icons;
        let last = tones.clone().count();
        for tone in tones.clone() {
            icons
                .entry(tone)
                .or_insert_with(|| texture(art::fox(tone, 8)));
        }
        if icons.len() > last {
            let keep: HashSet<_> = tones.collect();
            icons.retain(|color, image| {
                if keep.contains(color) {
                    return true;
                }
                let _ = w.drop_image(image.clone());
                false
            });
        }
    }
    pub fn picker(&self) -> Option<&Picker> {
        self.editor.as_ref()?.picker.as_ref()
    }
    pub fn close_picker(&mut self, apply: bool, w: &mut Window, cx: &mut Cx) {
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let Some(p) = editor.picker.as_ref() else {
            return;
        };
        if apply {
            let Ok(tone) = session::parse_color(&text(&p.hex, cx)) else {
                return self.warn(l::color_hint());
            };
            editor.draft.custom_color = Some(format!("#{tone:06X}"));
        }
        editor.picker = None;
        self.base_focus.focus(w);
        cx.notify();
    }
    pub fn color_button(&self, e: &Editor, c: Palette, cx: &mut Cx) -> impl IntoElement {
        let selected = e.draft.custom_color.is_some() || e.picker.is_some();
        let fg = if selected { c.accent } else { c.fg };
        button("color-custom", c, cx, |s, w, cx| {
            let Some(ed) = s.editor.as_mut() else { return };
            ed.picker = Some(Picker::new(ed.draft.tone(), w, cx));
            s.base_focus.focus(w);
        })
        .w(px(113.))
        .h(px(34.))
        .px_2()
        .border_1()
        .border_color(if selected { c.accent } else { c.line })
        .bg(if selected { c.tint } else { c.card })
        .child(action_icon(
            I::Palette,
            fg,
            label(format!("#{:06X}", e.preview()), 12., fg).font_family("Menlo"),
        ))
        .tooltip(|w, cx| gpui_component::tooltip::Tooltip::new(l::color_custom()).build(w, cx))
    }
    fn finish_pick(&mut self, event: &MouseUpEvent, w: &mut Window, cx: &mut Cx) {
        if let Some(p) = self.editor.as_mut().and_then(|e| e.picker.as_mut())
            && let Some(area) = p.drag.take()
        {
            p.pick(area, event.position, w, cx);
        }
    }
    fn color_surface(&self, p: &Picker, area: Surface, cx: &mut Cx) -> Div {
        let measure = p.bounds[area as usize].clone();
        let hsv = p.hsv;
        let hue = Hsv {
            h: hsv.h,
            s: 1.,
            v: 1.,
        }
        .rgb();
        let mut surface = row()
            .w(px(264.))
            .relative()
            .cursor(CursorStyle::Crosshair)
            .on_mouse_move(cx.listener(|desk, ev: &MouseMoveEvent, w, cx| {
                if let Some(p) = desk.editor.as_mut().and_then(|e| e.picker.as_mut())
                    && ev.dragging()
                    && let Some(start) = p.drag
                {
                    p.pick(start, ev.position, w, cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::finish_pick))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::finish_pick))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |desk, ev: &MouseDownEvent, w, cx| {
                    if let Some(p) = desk.editor.as_mut().and_then(|e| e.picker.as_mut()) {
                        p.drag = Some(area);
                        p.pick(area, ev.position, w, cx);
                    }
                    cx.stop_propagation();
                }),
            );
        if area == Surface::Shade {
            surface = surface
                .h(px(148.))
                .rounded(px(9.))
                .bg(fade(90., rgb(0xffffff), rgb(hue)))
                .child(
                    div()
                        .size_full()
                        .rounded(px(9.))
                        .bg(fade(180., shade(rgb(0), 0.), rgb(0))),
                )
                .child(handle(hsv.s * 264., (1. - hsv.v) * 148., hsv.rgb()));
        } else {
            let stops = [
                0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
            ];
            let mut track = row().size_full().rounded_full().overflow_hidden();
            for pair in stops.windows(2) {
                track = track.child(div().h_full().flex_1().bg(fade(
                    90.,
                    rgb(pair[0]),
                    rgb(pair[1]),
                )));
            }
            surface = surface
                .h(px(14.))
                .child(track)
                .child(handle(hsv.h * 264., 7., hue));
        }
        surface.child(
            canvas(move |bounds, _, _| measure.set(bounds), |_, _, _, _| {})
                .absolute()
                .inset_0()
                .size_full(),
        )
    }
    pub fn color_panel(&self, p: &Picker, c: Palette, w: &mut Window, cx: &mut Cx) -> Div {
        let t = ease(p.opened);
        if t < 1. {
            w.request_animation_frame();
        }
        let valid = session::parse_color(&text(&p.hex, cx)).is_ok();
        let panel = col()
            .absolute()
            .right(px(30.))
            .top(px(166. + 7. * t))
            .opacity(t)
            .gap(px(14.))
            .p(px(16.))
            .rounded(px(16.))
            .bg(c.card)
            .border_1()
            .border_color(c.line)
            .shadow_lg()
            .occlude()
            .child(
                row()
                    .gap_2()
                    .child(self.portrait(p.hsv.rgb(), 34., c))
                    .child(title(l::color_title(), 15., c.fg))
                    .child(spacer())
                    .child(
                        button("cancel-color", c, cx, |s, w, cx| {
                            s.close_picker(false, w, cx)
                        })
                        .size(px(27.))
                        .px_0()
                        .child(icon(I::Close, c.muted)),
                    ),
            )
            .child(self.color_surface(p, Surface::Shade, cx))
            .child(self.color_surface(p, Surface::Hue, cx))
            .child(
                row()
                    .w(px(264.))
                    .gap_2()
                    .child(
                        label("HEX", 11.5, if valid { c.muted } else { c.red })
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(entry(&p.hex, c, w, cx))
                    .child(
                        button("color-apply", c, cx, |s, w, cx| s.close_picker(true, w, cx))
                            .when(!valid, |b| b.opacity(0.55))
                            .child(title(l::color_apply(), 13., c.ink)),
                    ),
            );
        div()
            .absolute()
            .inset_0()
            .occlude()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(shade(rgb(0x0b0e22), 0.12 * t))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| {
                            s.close_picker(false, w, cx);
                            cx.stop_propagation();
                        }),
                    ),
            )
            .child(panel)
    }
}
