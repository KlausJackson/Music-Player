//! Covers for songs without one: the logo's stem and diagonals, cut to be unique per song.

use crate::text::hash;
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};

fn oklch(l: f32, c: f32, hue: f32) -> Rgb8Pixel {
    let (s, co) = hue.to_radians().sin_cos();
    let (a, b) = (c * co, c * s);
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let to = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        let g = if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (g * 255.0).round() as u8
    };
    Rgb8Pixel {
        r: to(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        g: to(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_4 * s_),
        b: to(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
    }
}

/// `shape` decides the cut and `color` the hue.
pub fn draw(shape: &str, color: &str, px: u32) -> Image {
    let h = hash(shape);
    let hue = (hash(color) % 360) as f32;
    let stem = 12.0 + (h % 4) as f32 * 6.0;
    let mid = 34.0 + ((h >> 4) % 5) as f32 * 8.0;
    let flip = (h >> 8) % 2 == 1;
    let (ground, arms, mark) = (oklch(0.36, 0.05, hue), oklch(0.55, 0.06, hue), oklch(0.72, 0.07, hue));
    // Both diagonals leave the point (stem + 20, mid) at 45 degrees, 22 wide.
    let side = |x: f32, y: f32| std::f32::consts::FRAC_1_SQRT_2 * ((x - stem - 20.0) - (y - mid).abs());
    let at = |x: f32, y: f32| {
        if (stem..stem + 16.0).contains(&x) {
            mark
        } else if side(x, y).abs() <= 11.0 && x >= stem + 4.0 {
            arms
        } else {
            ground
        }
    };
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(px, px);
    let unit = 100.0 / px as f32;
    for (i, p) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % px) as f32, (i as u32 / px) as f32);
        let mirror = |x: f32| if flip { 100.0 - x } else { x };
        // Most pixels are a whole pixel away from every edge and have one colour.
        let (cx, cy) = (mirror((x + 0.5) * unit), (y + 0.5) * unit);
        let edge = (cx - stem).abs().min((cx - stem - 16.0).abs()).min((side(cx, cy).abs() - 11.0).abs());
        if edge > unit {
            *p = at(cx, cy);
            continue;
        }
        // Four samples per pixel keep the edges smooth.
        let s = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
            .map(|(dx, dy)| at(mirror((x + dx) * unit), (y + dy) * unit));
        let mean = |f: fn(&Rgb8Pixel) -> u8| (s.iter().map(|c| f(c) as u32).sum::<u32>() / 4) as u8;
        *p = Rgb8Pixel { r: mean(|c| c.r), g: mean(|c| c.g), b: mean(|c| c.b) };
    }
    Image::from_rgb8(buf)
}
