//! Inputs shared by the benchmark targets: a deterministic picture, the marked copies and
//! the copies a mark has to survive. Nothing here is timed.

#![allow(dead_code, reason = "each target uses part of it")]

use image::imageops::{self, FilterType};
use image::RgbImage;
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use rakkan_detect::Detection;
use rakkan_embed::embed_level;
use rakkan_format::{Key, Level};

pub const ID: u32 = 0x1234_5678;
pub const RGBA: usize = 4;

/// Sizes: a small tile, and a phone wallpaper capture (portrait, 1080 × 2400).
pub const SIZES: [(usize, usize); 2] = [(512, 512), (1080, 2400)];

/// A deterministic picture: a sky-like vertical gradient, a hard horizon, hills, and
/// value-noise texture below it. RGBA, opaque.
pub fn picture(width: usize, height: usize) -> Vec<u8> {
    let hash = |x: u32, y: u32| -> f32 {
        let mut h = x.wrapping_mul(0x27d4_eb2d) ^ y.wrapping_mul(0x1656_67b1);
        h ^= h >> 15;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 13;
        (h & 0xffff) as f32 / 65535.0
    };
    let noise = |x: f32, y: f32| -> f32 {
        let (xi, yi) = (x.floor(), y.floor());
        let (fx, fy) = (x - xi, y - yi);
        let (xi, yi) = (xi as u32, yi as u32);
        let a = hash(xi, yi) + (hash(xi + 1, yi) - hash(xi, yi)) * fx;
        let b = hash(xi, yi + 1) + (hash(xi + 1, yi + 1) - hash(xi, yi + 1)) * fx;
        a + (b - a) * fy
    };
    let mut out = vec![0u8; width * height * RGBA];
    for y in 0..height {
        for x in 0..width {
            let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
            let hill = 0.55 + 0.08 * (u * 9.0).sin() + 0.04 * (u * 23.0).cos();
            let rgb = if v < hill {
                let t = v / hill;
                [90.0 + 120.0 * t, 140.0 + 80.0 * t, 230.0 - 40.0 * t]
            } else {
                let n = noise(x as f32 / 6.0, y as f32 / 6.0) * 0.6
                    + noise(x as f32 / 1.7, y as f32 / 1.7) * 0.4;
                [40.0 + 90.0 * n, 80.0 + 100.0 * n, 30.0 + 50.0 * n]
            };
            let p = (y * width + x) * RGBA;
            for c in 0..3 {
                out[p + c] = rgb[c].clamp(0.0, 255.0) as u8;
            }
            out[p + 3] = 255;
        }
    }
    out
}

pub fn marked(level: Level, width: usize, height: usize) -> Vec<u8> {
    let mut px = picture(width, height);
    embed_level(&Key::poc(), ID, level, &mut px, width, height, RGBA);
    px
}

pub fn rgb(px: &[u8], width: usize, height: usize) -> RgbImage {
    let raw = px
        .as_chunks::<RGBA>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    RgbImage::from_raw(width as u32, height as u32, raw).unwrap()
}

pub fn rgba(img: &RgbImage) -> Vec<u8> {
    img.pixels().flat_map(|p| [p[0], p[1], p[2], 255]).collect()
}

/// JPEG at quality 85 with 4:2:0 chroma, as a photo app or a messenger would save it.
pub fn jpeg85(px: &[u8], width: usize, height: usize) -> Vec<u8> {
    let img = rgb(px, width, height);
    let mut bytes = Vec::new();
    let mut enc = Encoder::new(&mut bytes, 85);
    enc.set_sampling_factor(SamplingFactor::R_4_2_0);
    enc.encode(img.as_raw(), width as u16, height as u16, ColorType::Rgb)
        .unwrap();
    rgba(&image::load_from_memory(&bytes).unwrap().to_rgb8())
}

pub fn found(d: &Detection) -> Option<u32> {
    d.passing.first().map(|p| p.id)
}

/// Halved size (bilinear): returns the pixels and the new size.
pub fn half(px: &[u8], width: usize, height: usize) -> (Vec<u8>, usize, usize) {
    let img = imageops::resize(
        &rgb(px, width, height),
        width as u32 / 2,
        height as u32 / 2,
        FilterType::Triangle,
    );
    (rgba(&img), img.width() as usize, img.height() as usize)
}
