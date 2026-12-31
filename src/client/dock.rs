//! The Dock tile is a separate composition. Profile portraits stay transparent.
use super::art::{TONES, fox, mix};
use image::{Rgba, RgbaImage};

const SIZE: u32 = 1024;
const CENTER: f32 = SIZE as f32 / 2.;
const HALF: f32 = 412.;

fn rgba(color: u32, alpha: u8) -> Rgba<u8> {
    let [_, r, g, b] = color.to_be_bytes();
    Rgba([r, g, b, alpha])
}

// Inset the corners gradually while keeping the four sides flat.
fn edge(x: f32, y: f32) -> f32 {
    let dx = x.abs() - HALF;
    let dy = y.abs() - HALF;
    let r = 224.;
    if dx.min(dy) <= -r {
        return dx.max(dy);
    }
    ((dx + r).powf(2.4) + (dy + r).powf(2.4)).powf(1. / 2.4) - r
}

fn dusk(x: f32, y: f32) -> u32 {
    let t = (y + HALF) / (HALF * 2.);
    let sky = mix(0x5751b2, 0xc3abfb, (t + 0.07 * x / HALF) / 0.5);
    let glow = (1. - ((x - 40.) / 530.).powi(2) - ((y - 102.) / 430.).powi(2)).max(0.);
    let mut color = mix(sky, 0xffc6a2, glow * glow * (3. - 2. * glow));
    // Two stepped ridgelines recall the library's pixel-art landscape.
    let u = (x / 16.).floor();
    let v = (y / 16.).floor();
    if v >= (13. - 0.018 * (u + 1.).powi(2)).floor() {
        color = mix(0xb39be1, 0xa890d8, t);
    }
    if v >= (16. - 0.012 * (u - 2.).powi(2)).floor() {
        color = mix(0x8c78ce, 0x504ba1, (t - 0.67) * 3.);
    }
    // Small four-point stars with room between the ears.
    for (sx, sy, unit) in [(-96., -252., 18.), (108., -307., 12.), (44., -228., 7.)] {
        let dx = (x - sx).abs();
        let dy = (y - sy).abs();
        if dx.min(dy) < unit * 0.5 && dx.max(dy) < unit * 1.5 {
            return 0xfff4da;
        }
    }
    color
}

pub fn icon() -> RgbaImage {
    let face = fox(TONES[0], 40);
    let mut mask = image::GrayImage::new(SIZE, SIZE);
    for (x, y, pixel) in face.enumerate_pixels() {
        mask.put_pixel(192 + x, 218 + y, image::Luma([pixel[3]]));
    }
    let shadow = image::imageops::blur(&mask, 17.);
    let mut tile = RgbaImage::from_fn(SIZE, SIZE, |x, y| {
        let shade = shadow.get_pixel(x, y)[0] as f32 / 740.;
        let x = x as f32 + 0.5 - CENTER;
        let y = y as f32 + 0.5 - CENTER;
        let d = edge(x, y);
        if d >= 0.5 {
            return Rgba([0; 4]);
        }
        let light = (0.5 - (y + 0.3 * x) / 820.).clamp(0., 1.);
        let bevel = (1. + d / 7.).clamp(0., 1.);
        let color = mix(
            mix(dusk(x, y), 0x2a164a, shade),
            mix(0x2a245d, 0xffffff, light),
            bevel * 0.7,
        );
        rgba(color, ((0.5 - d).min(1.) * 255.) as u8)
    });
    // 16 by 13 visible cells. Leave space above the ears for the sky.
    image::imageops::overlay(&mut tile, &face, 192, 194);
    tile
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dock_uses_the_original_pixel_art_and_a_transparent_margin() {
        let tile = icon();
        assert_eq!(tile.dimensions(), (SIZE, SIZE));
        assert_eq!(tile.get_pixel(99, 512)[3], 0);
        assert_eq!(tile.get_pixel(100, 512)[3], 255);
        assert_eq!(tile.get_pixel(112, 112)[3], 0);
        assert_eq!(tile.get_pixel(512, 150)[3], 255);
        for (x, y, p) in fox(TONES[0], 40).enumerate_pixels() {
            if p[3] != 0 {
                assert_eq!(tile.get_pixel(192 + x, 194 + y), p);
            }
        }
    }
}
