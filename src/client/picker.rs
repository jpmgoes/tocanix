//! HSV coordinates for the profile color panel. Keep the hue while dragging
//! across white or black so a second drag can restore the original shade.
use super::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    pub fn from_rgb(color: u32, previous_hue: f32) -> Self {
        let [r, g, b] = [16, 8, 0].map(|n| ((color >> n) & 255u32) as f32 / 255.);
        let v = r.max(g).max(b);
        let delta = v - r.min(g).min(b);
        if delta == 0. {
            return Self {
                h: previous_hue,
                s: 0.,
                v,
            };
        }
        let sector = if v == r {
            (g - b) / delta
        } else if v == g {
            2. + (b - r) / delta
        } else {
            4. + (r - g) / delta
        };
        Self {
            h: sector.rem_euclid(6.) / 6.,
            s: delta / v,
            v,
        }
    }
    pub fn rgb(self) -> u32 {
        let hue = self.h * 6.;
        let channel = |offset: f32| {
            let k = (offset + hue) % 6.;
            let value = self.v * (1. - self.s * k.min(4. - k).clamp(0., 1.));
            (value * 255.).round() as u32
        };
        (channel(5.) << 16) | (channel(3.) << 8) | channel(1.)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Surface {
    Shade,
    Hue,
}

pub struct Picker {
    pub hsv: Hsv,
    pub hex: InputBox,
    pub opened: Instant,
    pub bounds: [Rc<Cell<Bounds<Pixels>>>; 2],
    pub drag: Option<Surface>,
}
impl Picker {
    pub fn new(tone: u32, w: &mut Window, cx: &mut Cx) -> Self {
        let hex = field(&format!("#{tone:06X}"), "#RRGGBB", w, cx);
        cx.subscribe(&hex, |desk, field, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(p) = desk.editor.as_mut().and_then(|e| e.picker.as_mut())
                && field == p.hex
                && let Ok(color) = session::parse_color(&text(&field, cx))
                && p.hsv.rgb() != color
            {
                p.hsv = Hsv::from_rgb(color, p.hsv.h);
                cx.notify();
            }
        })
        .detach();
        Self {
            hsv: Hsv::from_rgb(tone, 0.),
            hex,
            opened: Instant::now(),
            bounds: Default::default(),
            drag: None,
        }
    }
    pub fn pick(&mut self, area: Surface, position: Point<Pixels>, w: &mut Window, cx: &mut Cx) {
        let b = self.bounds[area as usize].get();
        if b.size.width <= px(0.) || b.size.height <= px(0.) {
            return;
        }
        let x = ((position.x - b.origin.x) / b.size.width).clamp(0., 1.);
        let y = ((position.y - b.origin.y) / b.size.height).clamp(0., 1.);
        match area {
            Surface::Hue => self.hsv.h = x,
            Surface::Shade => {
                self.hsv.s = x;
                self.hsv.v = 1. - y;
            }
        }
        let color = self.hsv.rgb();
        self.hex.update(cx, |input, cx| {
            input.set_value(format!("#{color:06X}"), w, cx)
        });
        cx.notify();
    }
}
#[cfg(test)]
mod tests {
    use super::Hsv;
    #[test]
    fn rgb_round_trip() {
        for color in (0..=0xffffff)
            .step_by(991)
            .chain([0xff0000, 0x00ff00, 0x0000ff, 0xffffff, 0x818181, 0x000000])
        {
            assert_eq!(Hsv::from_rgb(color, 0.6).rgb(), color);
        }
    }
}
