use gpui::{RenderImage, Rgba, rgb};
use image::{Frame, RgbaImage};
use std::sync::Arc;
pub type Texture = Arc<RenderImage>;
pub fn texture(mut im: RgbaImage) -> Texture {
    for p in im.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(im)]))
}

pub fn mix(a: u32, b: u32, f: f32) -> u32 {
    let f = f.clamp(0., 1.);
    let channel =
        |s: u32| (((a >> s) & 255) as f32 * (1. - f) + ((b >> s) & 255) as f32 * f).round() as u32;
    channel(16) << 16 | channel(8) << 8 | channel(0)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Rgba,
    pub rail: Rgba,
    pub card: Rgba,
    pub hover: Rgba,
    pub fg: Rgba,
    pub muted: Rgba,
    pub line: Rgba,
    pub accent: Rgba,
    pub ink: Rgba,
    pub green: Rgba,
    pub red: Rgba,
    pub tint: Rgba,
}
const COLORS: [[u32; 12]; 3] = [
    [
        0x18191f, 0x131419, 0x202127, 0x2b2d36, 0xf2f1f8, 0xa5a6b5, 0x33353f, 0xc6b6ff, 0x261b40,
        0x69dbbc, 0xff9991, 0x332d49,
    ],
    [
        0xf6f7fb, 0xedf0f7, 0xffffff, 0xe7eaf3, 0x1c2234, 0x636a81, 0xdde0eb, 0x5644bd, 0xffffff,
        0x11775e, 0xb1433b, 0xe1dffa,
    ],
    [
        0xf8f3e8, 0xeee7d8, 0xfffbf2, 0xf1e9d9, 0x362e25, 0x786957, 0xe2d8c5, 0x98462c, 0xfff9ec,
        0x32715c, 0xa03723, 0xefdccc,
    ],
];
impl Palette {
    pub fn at(a: usize, b: usize, f: f32) -> Self {
        let c = |i: usize| rgb(mix(COLORS[a][i], COLORS[b][i], f));
        Self {
            bg: c(0),
            rail: c(1),
            card: c(2),
            hover: c(3),
            fg: c(4),
            muted: c(5),
            line: c(6),
            accent: c(7),
            ink: c(8),
            green: c(9),
            red: c(10),
            tint: c(11),
        }
    }
}
pub use camoufox_app::shared::TONES;
fn put(im: &mut RgbaImage, x: i32, y: i32, c: u32) {
    if x >= 0 && y >= 0 && (x as u32) < im.width() && (y as u32) < im.height() {
        im.put_pixel(
            x as u32,
            y as u32,
            image::Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]),
        );
    }
}
pub fn fox(tone: u32, n: u32) -> RgbaImage {
    let rows = [
        " #            # ",
        " ##          ## ",
        " #o#        #o# ",
        " #+o########o+# ",
        " #++oooooooo++# ",
        " #oooooooooooo# ",
        " #oooooooooooo# ",
        "#oooo#oooo#oooo#",
        "#ooww#oooo#wwoo#",
        "#wwwwwoooowwwww#",
        " #wwwww##wwwww# ",
        "  ##wwwwwwww##  ",
        "    ########    ",
    ];
    let mut im = RgbaImage::new(16 * n, 16 * n);
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let color = match c {
                '#' => 0x282133,
                'o' => tone,
                '+' => mix(tone, 0x411d47, 0.56),
                'w' => 0xfff2d9,
                _ => continue,
            };
            for dx in 0..n {
                for dy in 0..n {
                    put(
                        &mut im,
                        (x as u32 * n + dx) as i32,
                        ((y as u32 + 2) * n + dy) as i32,
                        color,
                    );
                }
            }
        }
    }
    im
}
// Four layers of ridges, a path of reflected light and a stand of pines.
fn panorama(theme: usize) -> RgbaImage {
    let [sky, horizon, sun, far, middle, near, tree, lake] = [
        [
            0x292744, 0xd9939f, 0xffdfbc, 0x766594, 0x504974, 0x34345a, 0x1d2039, 0x595785,
        ],
        [
            0x92b6ec, 0xffd0ad, 0xfff6c9, 0xa799c9, 0x727bb1, 0x525987, 0x313858, 0x95a0d4,
        ],
        [
            0xe8c695, 0xffe5b4, 0xfff9df, 0xd59a74, 0xa76047, 0x754734, 0x443327, 0xc09364,
        ],
    ][theme];
    let mut im = RgbaImage::new(480, 92);
    let mut seed = 5101u32;
    let mut rand = |n: i32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 12) as i32) % n
    };
    for x in 0..480i32 {
        for y in 0..92i32 {
            let d = (((x - 355).pow(2) + (y - 34).pow(2)) as f32).sqrt();
            let mut c = mix(sky, horizon, (y as f32) / 63.);
            c = mix(c, sun, (1. - d / 52.) * 0.44);
            if d < 16. {
                c = sun;
            } else if y < 38 && rand(270) == 0 {
                c = mix(c, 0xfff7e0, 0.73);
            }
            if y >= 65 {
                c = mix(horizon, lake, ((y - 64) as f32) / 18. + 0.3);
                if (x - 355).abs() < rand(25) + 1 && rand(3) != 0 {
                    c = mix(c, sun, 0.63);
                }
                if rand(9) == 1 {
                    c = mix(c, far, 0.23);
                }
            }
            put(&mut im, x, y, c);
        }
    }
    for i in 0..19 {
        let x = 235 + rand(246);
        let y = 17 + rand(30);
        for j in 0..(3 + rand(28)) {
            put(
                &mut im,
                x + j,
                y,
                mix(horizon, sun, if i % 3 == 0 { 0.55 } else { 0.2 }),
            );
        }
    }
    for (layer, col) in [far, middle, near, tree].into_iter().enumerate() {
        let peaks: [i32; 17] = match layer {
            0 => [
                56, 54, 50, 39, 54, 47, 49, 34, 43, 26, 42, 53, 48, 32, 42, 23, 34,
            ],
            1 => [
                60, 64, 56, 51, 62, 54, 55, 41, 51, 46, 57, 60, 63, 49, 34, 39, 29,
            ],
            2 => [
                70, 69, 67, 63, 67, 62, 61, 60, 47, 59, 64, 70, 69, 64, 56, 44, 47,
            ],
            _ => [
                89, 80, 74, 79, 72, 80, 75, 69, 64, 70, 76, 91, 97, 81, 76, 65, 57,
            ],
        };
        for x in 0..480 {
            let k = (x / 30) as usize;
            let y0 = peaks[k] + (peaks[k + 1] - peaks[k]) * (x % 30) / 30 + rand(3);
            let bottom = if layer < 2 {
                65
            } else if layer == 2 {
                (72 - (x - 350_i32).abs() / 18).max(62)
            } else {
                92
            };
            for y in y0..bottom {
                put(&mut im, x, y, col);
            }
            if layer >= 2 && y0 < bottom && rand(5) == 0 {
                let h = if layer == 3 {
                    5 + rand(17) + if x > 433 { 15 } else { 0 }
                } else {
                    3 + rand(6)
                };
                for j in 0..h {
                    let w = (j * 2 / 9 - (j % 5) / 3).max(0);
                    for dx in -w..=w {
                        put(&mut im, x + dx, y0 - h + j + 2, col);
                    }
                }
            }
        }
    }
    for x in 0..480 {
        let t = ((x as f32 - 92.) / 193.).clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        for y in 0..92 {
            let px = im.get_pixel_mut(x, y);
            let color = u32::from_be_bytes([0, px[0], px[1], px[2]]);
            let c = mix(COLORS[theme][2], color, t);
            *px = image::Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        }
    }
    image::imageops::resize(&im, 1440, 276, image::imageops::FilterType::Nearest)
}
pub struct Art {
    pub providers: [Texture; 7],
    icons: std::cell::RefCell<std::collections::HashMap<u32, (Texture, bool)>>,
    pub scenes: Vec<[Texture; 2]>,
}
impl Art {
    // Lazily allocate custom colors for painted rows. Keep the previous frame
    // alive during layout so a scroll never discards an image still in use.
    pub fn icon(&self, tone: u32) -> Texture {
        let mut icons = self.icons.borrow_mut();
        let (image, used) = icons
            .entry(tone)
            .or_insert_with(|| (texture(fox(tone, 8)), true));
        *used = true;
        image.clone()
    }
    pub fn begin_frame(&mut self, w: &mut gpui::Window) {
        self.icons.get_mut().retain(|_, (image, used)| {
            if std::mem::take(used) {
                return true;
            }
            let _ = w.drop_image(image.clone());
            false
        });
    }
    pub fn new() -> Self {
        Self {
            providers: [
                include_bytes!("../../assets/providers/camoufox.png").as_slice(),
                include_bytes!("../../assets/providers/playwright.png"),
                include_bytes!("../../assets/providers/browser-use.png"),
                include_bytes!("../../assets/providers/crawl4ai.png"),
                include_bytes!("../../assets/providers/obscura.png"),
                include_bytes!("../../assets/providers/cloakbrowser.png"),
                include_bytes!("../../assets/providers/skyvern.png"),
            ]
            .map(|data| {
                texture(
                    image::load_from_memory(data)
                        .expect("provider icon")
                        .to_rgba8(),
                )
            }),
            icons: Default::default(),
            scenes: (0..3)
                .map(|i| {
                    let pic = panorama(i);
                    let small = image::imageops::resize(
                        &pic,
                        240,
                        46,
                        image::imageops::FilterType::Triangle,
                    );
                    let blur = image::imageops::blur(&small, 2.7);
                    [texture(pic), texture(blur)]
                })
                .collect(),
        }
    }
}
