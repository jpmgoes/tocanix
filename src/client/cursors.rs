use super::*;
use session::AgentEvent;

#[derive(Clone)]
pub struct Pilot {
    event: AgentEvent,
    origin: [f32; 2],
    target: [f32; 2],
    since: Instant,
    moved: Instant,
    clicked: Option<Instant>,
    positioned: bool,
}
#[derive(Default)]
pub struct Cursors(HashMap<monitor::Key, Pilot>);
impl Cursors {
    pub fn forget(&mut self, profile: &str) {
        self.0.retain(|(key, _), _| key != profile);
    }
    pub fn update(&mut self, profiles: &[Profile]) -> bool {
        let old = self.0.len();
        self.0
            .retain(|_, p| p.since.elapsed() < Duration::from_secs(30));
        let events = ipc::events();
        let changed = !events.is_empty() || self.0.len() != old;
        for event in events {
            let key = (event.profile.clone(), event.tab.clone());
            if event.action == "release" {
                if self.0.get(&key).is_some_and(|p| p.event.name == event.name) {
                    self.0.remove(&key);
                }
                continue;
            }
            if self.0.len() >= 256 && !self.0.contains_key(&key) {
                continue;
            }
            if matches!(
                event.action.as_str(),
                "click" | "press" | "open" | "type" | "scroll"
            ) {
                let profile = profiles.iter().find(|p| p.key() == event.profile);
                let op = match event.action.as_str() {
                    "click" => "mouse_click",
                    "type" => "press",
                    op => op,
                };
                activity::note(
                    profile,
                    "CLI",
                    format!("{} · {}", event.name, activity::operation(op)),
                );
            }
            let now = Instant::now();
            let prev = self.0.get(&key).filter(|p| p.event.name == event.name);
            let target = event
                .point
                .or_else(|| prev.map(|p| p.target))
                .unwrap_or([0., 0.]);
            let origin = prev
                .filter(|p| p.positioned)
                .map(Pilot::point)
                .unwrap_or(target);
            let positioned = event.point.is_some() || prev.is_some_and(|p| p.positioned);
            let clicked = if event.action == "click" {
                Some(now)
            } else {
                prev.and_then(|p| p.clicked)
            };
            self.0.insert(
                key,
                Pilot {
                    event,
                    origin,
                    target,
                    positioned,
                    clicked,
                    since: now,
                    moved: now,
                },
            );
        }
        changed
    }
    pub fn get(&self, p: &Profile, tab: Option<&str>) -> Option<&Pilot> {
        self.0.get(&(p.key(), tab?.to_owned()))
    }
    pub fn moving(&self) -> bool {
        self.0.values().any(|p| {
            p.moved.elapsed().as_millis() < 230
                || p.clicked.is_some_and(|t| t.elapsed().as_millis() < 640)
        })
    }
}
impl Pilot {
    pub fn color(&self) -> Rgba {
        rgb(self.event.color)
    }
    fn point(&self) -> [f32; 2] {
        let t = 1. - (1. - (self.moved.elapsed().as_secs_f32() / 0.21).min(1.)).powi(3);
        std::array::from_fn(|i| self.origin[i] + (self.target[i] - self.origin[i]) * t)
    }
    pub fn overlay(&self, image: &Texture, mini: bool) -> impl IntoElement {
        let pilot = self.clone();
        let dims = image.size(0);
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                if bounds.size.width < px(20.) || bounds.size.height < px(15.) {
                    return;
                }
                let page = ObjectFit::Contain.get_bounds(bounds, dims);
                let pos = pilot.point();
                let x = page.origin.x + page.size.width * pos[0];
                let y = page.origin.y + page.size.height * pos[1];
                let color = pilot.color();
                let compact = mini || bounds.size.width < px(260.);
                let mut scale = if compact { 0.77 } else { 1. };
                if pilot.positioned {
                    if let Some(click) = pilot.clicked {
                        let t = (click.elapsed().as_secs_f32() / 0.62).min(1.);
                        if t < 1. {
                            let r = px((5. + 23. * (1. - (1. - t).powi(3))) * scale);
                            let mut ring = color;
                            ring.a = 1. - t;
                            window.paint_quad(
                                fill(
                                    Bounds::new(point(x - r, y - r), size(r * 2., r * 2.)),
                                    transparent_black(),
                                )
                                .corner_radii(r)
                                .border_widths(px(2.5))
                                .border_color(ring),
                            );
                            scale *= 1. - 0.25 * (1. - 3. * t).max(0.);
                        }
                    }
                    for (offset, factor, fg) in [(-1.7, 1.25, rgb(0xffffff)), (0., 1., color)] {
                        let pt = |a: f32, b: f32| {
                            point(
                                x + px((a * factor + offset) * scale),
                                y + px((b * factor + offset) * scale),
                            )
                        };
                        let mut arrow = PathBuilder::fill();
                        arrow.move_to(pt(0., 0.));
                        for (a, b) in [(18., 8.), (10., 10.), (7., 18.)] {
                            arrow.line_to(pt(a, b));
                        }
                        arrow.close();
                        if let Ok(path) = arrow.build() {
                            window.paint_path(path, fg);
                        }
                    }
                }
                let dark = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b > 0.56;
                let name: SharedString = pilot
                    .event
                    .name
                    .chars()
                    .take(if compact { 12 } else { 24 })
                    .collect::<String>()
                    .into();
                let mut font = window.text_style().font();
                font.weight = FontWeight::SEMIBOLD;
                let run = TextRun {
                    len: name.len(),
                    font,
                    color: if dark { rgb(0x151524) } else { rgb(0xffffff) }.into(),
                    underline: None,
                    strikethrough: None,
                    background_color: None,
                };
                let text = window.text_system().shape_line(
                    name,
                    px(if compact { 10.5 } else { 12.5 }),
                    &[run],
                    None,
                );
                let width = text.width + px(14.);
                let h = px(if compact { 19. } else { 23. });
                let left = if pilot.positioned {
                    x + px(14.)
                } else {
                    page.origin.x + px(5.)
                };
                let top = if !pilot.positioned {
                    page.origin.y + px(5.)
                } else if y + px(17.) + h > bounds.bottom() {
                    y - h - px(5.)
                } else {
                    y + px(15.)
                };
                let a = left
                    .min(bounds.right() - width - px(3.))
                    .max(bounds.left() + px(2.));
                let b = top.max(bounds.top() + px(2.));
                window.paint_quad(
                    fill(
                        Bounds::new(point(a, b + px(2.)), size(width, h)),
                        rgba(0x11112255),
                    )
                    .corner_radii(px(6.)),
                );
                window.paint_quad(
                    fill(Bounds::new(point(a, b), size(width, h)), color).corner_radii(px(6.)),
                );
                let _ = text.paint(point(a + px(7.), b), h, window, cx);
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}
