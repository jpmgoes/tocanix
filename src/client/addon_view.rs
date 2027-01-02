use super::*;
impl Desk {
    pub(super) fn panel_view(&self, a: &addons::Panel, c: Palette, cx: &mut Cx) -> Div {
        let measure = a.bounds.clone();
        let mut display = row()
            .relative()
            .justify_center()
            .min_h_0()
            .flex_1()
            .rounded(px(12.))
            .overflow_hidden()
            .bg(c.rail)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, w, cx| {
                    if let Some(a) = &mut s.panel {
                        a.focus.focus(w);
                        a.click(e.position);
                    }
                    cx.stop_propagation();
                }),
            )
            .on_scroll_wheel(cx.listener(|s, e: &ScrollWheelEvent, _, cx| {
                let amount = (-f32::from(e.delta.pixel_delta(px(40.)).y)).clamp(-800., 800.) as i32;
                if amount != 0
                    && let Some(a) = &s.panel
                    && a.image.is_some()
                {
                    a.send(json!({"op":"wheel","amount":amount}));
                }
                cx.stop_propagation();
            }))
            .child(
                canvas(move |b, _, _| measure.set(b), |_, _, _, _| {})
                    .absolute()
                    .inset_0()
                    .size_full(),
            );
        if let Some(im) = &a.image {
            display = display.child(
                img(im.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            );
        } else if let Some(msg) = &a.error {
            display = display.child(div().max_w(px(390.)).text_color(c.muted).child(msg.clone()));
        } else {
            display = display.gap_2().child(busy("addon-wait", c)).child(label(
                l::loading(),
                14.,
                c.muted,
            ));
        }
        if a.popup {
            // Authentication stays inside the selected profile. Never place this
            // texture in Viewer, the tab grid or the monitor. Require a mouse
            // click inside the image before routing keyboard input to it.
            return col()
                .absolute()
                .inset_0()
                .occlude()
                .bg(c.bg)
                .p_5()
                .pt(px(40.))
                .gap_3()
                .track_focus(&a.focus)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(35.))
                        .window_control_area(WindowControlArea::Drag),
                )
                .child(
                    row()
                        .gap_2()
                        .child(extension_icon(c.accent))
                        .child(title("Bitwarden", 19., c.fg))
                        .child(label(a.name.clone(), 14., c.muted).truncate().min_w_0())
                        .child(spacer())
                        .child(
                            button("bw-close", c, cx, |s, w, _| s.close_panel(w))
                                .bg(c.tint)
                                .child(icon(I::Close, c.accent))
                                .child(title(l::popup_close(), 14., c.accent)),
                        ),
                )
                .child(display)
                .child(
                    row().gap_2().child(icon(I::Info, c.muted)).child(
                        label(
                            if a.armed {
                                l::popup_check()
                            } else {
                                l::popup_focus()
                            },
                            13.,
                            c.muted,
                        )
                        .truncate()
                        .min_w_0(),
                    ),
                );
        }
        let items = lazy_rows("addon-list", a.items.len(), cx, move |s, i, cx| {
            let Some(a) = &s.panel else { return div() };
            let Some((id, name)) = a.items.get(i).cloned() else {
                return div();
            };
            let active = a.selected == id;
            row().h(px(44.)).px_1().child(
                button(format!("addon-{i}"), c, cx, move |s, w, _| {
                    if let Some(a) = &mut s.panel {
                        a.select(id.clone(), w);
                    }
                })
                .w_full()
                .justify_start()
                .when(active, |b| b.bg(c.tint))
                .child(dot(if active { c.accent } else { c.green }))
                .child(
                    title(name, 13., if active { c.accent } else { c.fg })
                        .truncate()
                        .min_w_0(),
                ),
            )
        });
        let side = col()
            .w(px(188.))
            .h_full()
            .gap_2()
            .flex_shrink_0()
            .child(
                button("addon-manager", c, cx, |s, w, _| {
                    if let Some(a) = &mut s.panel {
                        a.select(String::new(), w);
                    }
                })
                .justify_start()
                .when(a.selected.is_empty(), |b| b.bg(c.tint))
                .child(icon(I::Settings2, c.accent))
                .child(title(l::panel_manage(), 14., c.accent)),
            )
            .child(div().h(px(1.)).bg(c.line))
            .child(div().flex_1().min_h_0().child(items))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(c.muted)
                    .child(l::panel_hint()),
            );
        col()
            .absolute()
            .inset_0()
            .occlude()
            .bg(c.bg)
            .p_5()
            .pt(px(41.))
            .gap_3()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(35.))
                    .window_control_area(WindowControlArea::Drag),
            )
            .track_focus(&a.focus)
            .child(
                row()
                    .gap_2()
                    .child(extension_icon(c.accent))
                    .child(title(l::panel_title(), 20., c.fg))
                    .child(label(a.name.clone(), 14., c.muted).truncate().min_w_0())
                    .child(spacer())
                    .child(
                        button("addon-refresh", c, cx, |s, w, _| {
                            if let Some(a) = &mut s.panel {
                                a.select(String::new(), w);
                            }
                        })
                        .child(title(l::panel_refresh(), 13., c.accent)),
                    )
                    .child(
                        button("addon-close", c, cx, |s, w, _| s.close_panel(w))
                            .bg(c.tint)
                            .child(icon(I::ArrowLeft, c.accent))
                            .child(title(l::panel_back(), 14., c.accent)),
                    ),
            )
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(side)
                    .child(col().h_full().flex_1().min_w_0().child(display)),
            )
    }
}
