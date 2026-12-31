//! Draw decorations after the list, using this frame's measured extent.
//! No events, scroll listeners or independent animation loop.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Fade(pub Rgba, pub f32);

fn opacity(distance: Pixels, depth: f32) -> f32 {
    let t = ((f32::from(distance) - 0.5) / depth).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Fade {
    fn paint(
        self,
        w: &mut Window,
        b: Bounds<Pixels>,
        horizontal: bool,
        before: Pixels,
        after: Pixels,
    ) {
        let len = if horizontal {
            b.size.width
        } else {
            b.size.height
        };
        let depth = self.1.min(f32::from(len) * 0.28);
        if depth < 1. {
            return;
        }
        for (end, distance) in [(false, before), (true, after)] {
            let alpha = opacity(distance, depth);
            if alpha <= 0. {
                continue;
            }
            let mut strip = b;
            let angle = if horizontal {
                strip.size.width = px(depth);
                if end {
                    strip.origin.x = b.right() - px(depth);
                    270.
                } else {
                    90.
                }
            } else {
                strip.size.height = px(depth);
                if end {
                    strip.origin.y = b.bottom() - px(depth);
                    0.
                } else {
                    180.
                }
            };
            w.paint_quad(fill(
                strip,
                linear_gradient(
                    angle,
                    linear_color_stop(shade(self.0, alpha), 0.),
                    linear_color_stop(shade(self.0, 0.), 1.),
                ),
            ));
        }
    }

    pub(super) fn overlay(self, handle: ScrollHandle, horizontal: bool) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let pos = handle.offset();
                let max = handle.max_offset();
                let (offset, limit) = if horizontal {
                    (pos.x, max.width)
                } else {
                    (pos.y, max.height)
                };
                self.paint(w, b, horizontal, -offset, limit + offset);
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    pub(super) fn logs(self, state: ListState) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let n = state.item_count();
                if n == 0 {
                    return;
                }
                // Unmeasured log rows can have arbitrary height.
                let before = state
                    .bounds_for_item(0)
                    .map_or(px(self.1), |r| b.top() - r.top());
                let after = state
                    .bounds_for_item(n - 1)
                    .map_or(px(self.1), |r| r.bottom() - b.bottom());
                self.paint(w, b, false, before, after);
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}

impl UniformListDecoration for Fade {
    fn compute(
        &self,
        _: std::ops::Range<usize>,
        mut b: Bounds<Pixels>,
        offset: Point<Pixels>,
        height: Pixels,
        count: usize,
        _: &mut Window,
        _: &mut App,
    ) -> AnyElement {
        let fade = *self;
        // GPUI positions the decoration at the scrolled content origin.
        b.origin -= offset;
        let remaining = height * count - b.size.height + offset.y;
        canvas(
            |_, _, _| (),
            move |_, _, w, _| fade.paint(w, b, false, -offset.y, remaining),
        )
        .size_full()
        .into_any_element()
    }
}

#[derive(IntoElement)]
pub(super) struct ScrollPanel(pub ElementId, pub Stateful<Div>, pub Rgba);
impl RenderOnce for ScrollPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.0, cx, |_, _| ScrollHandle::new());
        let handle = state.read(cx).clone();
        col()
            .relative()
            .min_w_0()
            .min_h_0()
            .flex_1()
            .overflow_hidden()
            .child(self.1.track_scroll(&handle))
            .child(Fade(self.2, 22.).overlay(handle, false))
    }
}

#[cfg(test)]
mod tests {
    use super::{opacity, px};
    #[test]
    fn edges_are_clear_at_rest_and_follow_partial_scrolls() {
        for distance in [-12., 0., 0.4] {
            assert_eq!(opacity(px(distance), 24.), 0.);
        }
        assert_eq!(opacity(px(12.5), 24.), 0.5);
        assert_eq!(opacity(px(48.), 24.), 1.);
    }
}
