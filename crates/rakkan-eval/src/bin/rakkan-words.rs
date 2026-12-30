//! The words that level `M` reads at each of its 1,024 phase hypotheses on an unmarked image:
//! `docs/contributing/results/2026-12-05-level-m-image-15.md`.
//!
//! usage: rakkan-words read SOURCE W H CONDITION...
//!        rakkan-words kinds W H CONDITION SOURCE...
//!
//! `SOURCE` is a PNG written by `rakkan-eval --write-sources` (named `NNN-KIND.png`); it is
//! brought to `W × H` as `rakkan-eval --fit WxH` does. `CONDITION` is `none`, `box:F` (the
//! mean of `F × F` blocks, rounded) or `FILTER:PERCENT`, a resize to `W · PERCENT / 100` by
//! `H · PERCENT / 100` as the harness's downscales, with `FILTER` one of `tri` (Triangle, the
//! harness's `resize-*`), `lan` (Lanczos3, `resize-lanczos-*`), `cub` (Catmull-Rom), `gau`
//! (Gaussian) and `near` (nearest).
//!
//! The words are read as the detector reads them (luma plane, `wiener` prefilter, chip-block
//! sums, tile means, `z_k`), by a copy of its phase decoding that also keeps the position
//! means; each condition line says whether its passes equal those of `LevelDetector` at
//! `M` on the same pixels. The content word of a hypothesis is the read word xor the key's
//! chips: bit `63 − k` set where the mean of position `k` is negative.
//!
//! 1. `read`: for each condition, the passing hypotheses (this copy's and the detector's),
//!    the smallest syndrome weight; for each pass its content word as a tile, its position
//!    means, its `z_k`, the smoothness of the word, its distance to the nearest half-plane of
//!    the tile, and the eight neighbouring phases (syndrome weight, distance to the passing
//!    word).
//! 2. `kinds`: under one condition, over the sources, by kind: the hypotheses, the mean
//!    smoothness of the content words, the share with smoothness at least 88, and the
//!    content words that occur on more than one image.
//!
//! Nothing here is used by the embedding or the detector.

use image::{imageops, imageops::FilterType, RgbImage};
use rakkan_detect::internals::{prefilter, smoothness, syndrome, Prefilter};
use rakkan_detect::LevelDetector;
use rakkan_format::internals::{chips, key_chip};
use rakkan_format::{Key, Level, TILE};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const LEVEL: Level = Level::M;

/// `rakkan-eval --fit`: scaled (Lanczos3) to cover `w × h`, then the centre.
fn fit(img: &RgbImage, w: u32, h: u32) -> RgbImage {
    let (iw, ih) = img.dimensions();
    let s = (w as f64 / iw as f64).max(h as f64 / ih as f64);
    let (sw, sh) = (
        ((iw as f64 * s).round() as u32).max(w),
        ((ih as f64 * s).round() as u32).max(h),
    );
    let scaled = if (sw, sh) == (iw, ih) {
        img.clone()
    } else {
        imageops::resize(img, sw, sh, FilterType::Lanczos3)
    };
    imageops::crop_imm(&scaled, (sw - w) / 2, (sh - h) / 2, w, h).to_image()
}

fn condition(img: &RgbImage, c: &str) -> Result<RgbImage, String> {
    let (w, h) = img.dimensions();
    if c == "none" {
        return Ok(img.clone());
    }
    let bad = || format!("{c}: not a condition");
    let (name, n) = c.split_once(':').ok_or_else(bad)?;
    let n: u32 = n.parse().map_err(|_| bad())?;
    let filter = match name {
        "box" if n >= 1 => {
            return Ok(RgbImage::from_fn(w / n, h / n, |x, y| {
                let mut s = [0u32; 3];
                for v in 0..n {
                    for u in 0..n {
                        let p = img.get_pixel(x * n + u, y * n + v).0;
                        (0..3).for_each(|c| s[c] += p[c] as u32);
                    }
                }
                image::Rgb(s.map(|t| ((t + n * n / 2) / (n * n)) as u8))
            }))
        }
        "tri" => FilterType::Triangle,
        "lan" => FilterType::Lanczos3,
        "cub" => FilterType::CatmullRom,
        "gau" => FilterType::Gaussian,
        "near" => FilterType::Nearest,
        _ => return Err(bad()),
    };
    Ok(imageops::resize(img, w * n / 100, h * n / 100, filter))
}

/// One decodable phase hypothesis.
struct Hyp {
    dx: usize,
    dy: usize,
    bits: u64,
    means: [f64; 64],
    zs: [f64; 64],
}

/// Every decodable hypothesis of the level's search on the plane, as `rakkan_detect` decodes it.
fn hypotheses(key: &Key, vals: &[f64], width: usize, height: usize, chip: usize) -> Vec<Hyp> {
    let mut out = Vec::new();
    for (qy, qx) in (0..chip).flat_map(|qy| (0..chip).map(move |qx| (qy, qx))) {
        let (gw, gh) = (
            width.saturating_sub(qx) / chip,
            height.saturating_sub(qy) / chip,
        );
        let sums: Vec<f64> = (0..gh * gw)
            .map(|b| {
                let (i, j) = (b % gw, b / gw);
                (0..chip)
                    .map(|v| {
                        vals[(qy + j * chip + v) * width + qx + i * chip..][..chip]
                            .iter()
                            .sum::<f64>()
                    })
                    .sum()
            })
            .collect();
        for (py, px) in (0..TILE).flat_map(|py| (0..TILE).map(move |px| (py, px))) {
            let (nx, ny) = (gw.saturating_sub(px) / TILE, gh.saturating_sub(py) / TILE);
            let n = (nx * ny) as f64;
            if nx * ny < 2 {
                continue;
            }
            let (mut sum, mut sq) = ([0f64; 64], [0f64; 64]);
            for (ty, tx) in (0..ny).flat_map(|ty| (0..nx).map(move |tx| (ty, tx))) {
                let at =
                    |k: usize| sums[(py + ty * TILE + k / TILE) * gw + px + tx * TILE + k % TILE];
                let mean = (0..64).map(at).sum::<f64>() / (64 * chip * chip) as f64;
                for k in 0..64 {
                    let r = at(k) / (chip * chip) as f64 - mean;
                    sum[k] += r;
                    sq[k] += r * r;
                }
            }
            let mut h = Hyp {
                dx: qx + chip * px,
                dy: qy + chip * py,
                bits: 0,
                means: [0.0; 64],
                zs: [0.0; 64],
            };
            let mut decodable = true;
            for k in 0..64 {
                let m = sum[k] / n;
                let sigma = ((sq[k] - sum[k] * m) / (n - 1.0)).max(0.0).sqrt() / n.sqrt();
                let c = if key_chip(key, k) == 0 { m } else { -m };
                decodable &= sigma != 0.0 && c != 0.0;
                h.means[k] = m;
                h.zs[k] = c / sigma;
                if h.zs[k] < 0.0 {
                    h.bits |= 1 << (63 - k);
                }
            }
            if decodable {
                out.push(h);
            }
        }
    }
    out
}

/// The half-planes of the tile (positions on one side of a line, the empty and the full
/// tile included), position `k` at bit `63 − k`.
fn half_planes() -> Vec<u64> {
    let mut set = BTreeSet::from([0, u64::MAX]);
    let steps = 200_000;
    for i in 0..steps {
        let t = std::f64::consts::TAU * (i as f64 + 0.5) / steps as f64;
        let mut proj: Vec<(f64, usize)> = (0..64)
            .map(|k| (t.cos() * (k % 8) as f64 + t.sin() * (k / 8) as f64, k))
            .collect();
        proj.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut w = 0u64;
        for j in 0..64 {
            w |= 1 << (63 - proj[j].1);
            if j == 63 || proj[j + 1].0 - proj[j].0 > 1e-9 {
                set.insert(w);
            }
        }
    }
    set.into_iter().collect()
}

fn tile(name: &str, f: impl Fn(usize) -> String) {
    println!("  {name}:");
    for v in 0..TILE {
        println!(
            "    {}",
            (0..TILE)
                .map(|u| f(u + TILE * v))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}

fn load(path: &str, w: u32, h: u32) -> Result<RgbImage, String> {
    Ok(fit(
        &image::open(path)
            .map_err(|e| format!("{path}: {e}"))?
            .to_rgb8(),
        w,
        h,
    ))
}

/// The detector's passes and this copy's hypotheses on an image.
fn search(key: &Key, img: &RgbImage) -> (Vec<(usize, usize, u32)>, Vec<Hyp>) {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let det = LevelDetector::new(LEVEL).detect(key, img.as_raw(), w, h, 3);
    let plane = LEVEL.pattern().channel.plane(img.as_raw(), 3);
    let vals = prefilter(&plane, w, h, LEVEL.pattern().chip, Prefilter::Wiener);
    (
        det.passing.iter().map(|p| (p.dx, p.dy, p.id)).collect(),
        hypotheses(key, &vals, w, h, LEVEL.pattern().chip),
    )
}

fn read(args: &[String]) -> Result<(), String> {
    let [src, w, h, conditions @ ..] = args else {
        return Err("read SOURCE W H CONDITION...".into());
    };
    let img = load(
        src,
        w.parse().map_err(|_| "W")?,
        h.parse().map_err(|_| "H")?,
    )?;
    let (key, decoder) = (Key::poc(), LevelDetector::new(LEVEL).decoder);
    let g = chips(&key);
    let planes = half_planes();
    let to_plane = |x: u64| {
        planes
            .iter()
            .map(|&p| (p ^ x).count_ones())
            .min()
            .unwrap_or(64)
    };
    for c in conditions {
        let t = condition(&img, c)?;
        let (theirs, hyps) = search(&key, &t);
        let passes: Vec<(&Hyp, u64, u64)> = hyps
            .iter()
            .filter_map(|h| decoder.decode(h.bits, &h.zs).map(|(p, e)| (h, p, e)))
            .collect();
        let mine: Vec<(usize, usize, u32)> = passes
            .iter()
            .map(|(h, p, _)| (h.dx, h.dy, (p >> 16) as u32))
            .collect();
        let weight = |h: &Hyp| syndrome(h.bits, LEVEL.code()).count_ones();
        println!(
            "{c}: {} × {}, {} decodable, passes {:?}, detector's {}, smallest syndrome weight {}",
            t.width(),
            t.height(),
            hyps.len(),
            mine.iter()
                .map(|(x, y, id)| format!("({x}, {y}) {id:#010X}"))
                .collect::<Vec<_>>(),
            if mine == theirs {
                "the same"
            } else {
                "DIFFERENT"
            },
            hyps.iter().map(weight).min().unwrap_or(32)
        );
        for &(h, packet, flipped) in &passes {
            let word = h.bits ^ g;
            println!(
                "  pass ({}, {}): ID {:#010X}, corrected {}, content word {word:#018x}, smoothness {}, distance to a half-plane {} (of {})",
                h.dx,
                h.dy,
                (packet >> 16) as u32,
                flipped.count_ones(),
                smoothness(word),
                to_plane(word),
                planes.len()
            );
            tile(
                "content word (# where the position mean is negative)",
                |k| (if word >> (63 - k) & 1 == 1 { "#" } else { "." }).into(),
            );
            tile("position means × 1000", |k| {
                format!("{:6.1}", h.means[k] * 1000.0)
            });
            tile("z", |k| format!("{:6.2}", h.zs[k]));
            let mut a: Vec<f64> = h.zs.iter().map(|z| z.abs()).collect();
            a.sort_by(f64::total_cmp);
            println!(
                "  |z|: min {:.3}, 7th smallest {:.2}, median {:.2}, max {:.2}",
                a[0], a[6], a[32], a[63]
            );
            for n in hyps.iter().filter(|n| {
                n.dx.abs_diff(h.dx) <= 1 && n.dy.abs_diff(h.dy) <= 1 && (n.dx, n.dy) != (h.dx, h.dy)
            }) {
                println!(
                    "  neighbour ({}, {}): syndrome weight {}, {} bits from the passing word",
                    n.dx,
                    n.dy,
                    weight(n),
                    (n.bits ^ h.bits).count_ones()
                );
            }
        }
    }
    Ok(())
}

fn kinds(args: &[String]) -> Result<(), String> {
    let [w, h, c, sources @ ..] = args else {
        return Err("kinds W H CONDITION SOURCE...".into());
    };
    let (w, h): (u32, u32) = (w.parse().map_err(|_| "W")?, h.parse().map_err(|_| "H")?);
    let key = Key::poc();
    let g = chips(&key);
    // kind -> (hypotheses, smoothness sum, smoothness ≥ 88); word -> images
    let mut by_kind: BTreeMap<String, (usize, u64, usize)> = BTreeMap::new();
    let mut images: HashMap<u64, BTreeSet<usize>> = HashMap::new();
    for (i, src) in sources.iter().enumerate() {
        let name = std::path::Path::new(src)
            .file_stem()
            .map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let kind = name
            .split_once('-')
            .map_or(name.as_str(), |(_, k)| k)
            .to_string();
        let (_, hyps) = search(&key, &condition(&load(src, w, h)?, c)?);
        let e = by_kind.entry(kind).or_default();
        for hy in hyps {
            let s = smoothness(hy.bits ^ g);
            *e = (e.0 + 1, e.1 + s as u64, e.2 + usize::from(s >= 88));
            images.entry(hy.bits ^ g).or_default().insert(i);
        }
    }
    println!("{c}, {} images:", sources.len());
    for (kind, (n, sum, smooth)) in &by_kind {
        println!(
            "  {kind}: {n} hypotheses, mean smoothness {:.1}, smoothness ≥ 88 {:.3}",
            *sum as f64 / *n as f64,
            *smooth as f64 / *n as f64
        );
    }
    let mut shared: Vec<(usize, u64)> = images
        .iter()
        .filter(|(_, s)| s.len() > 1)
        .map(|(w, s)| (s.len(), *w))
        .collect();
    shared.sort_by(|a, b| b.cmp(a));
    println!(
        "  content words on more than one image: {}; most frequent: {:?}",
        shared.len(),
        shared
            .iter()
            .take(3)
            .map(|(n, w)| format!("{w:#018x} on {n}"))
            .collect::<Vec<_>>()
    );
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("read") => read(&args[1..]),
        Some("kinds") => kinds(&args[1..]),
        _ => Err(
            "usage: rakkan-words read SOURCE W H CONDITION... | kinds W H CONDITION SOURCE..."
                .into(),
        ),
    };
    if let Err(e) = result {
        eprintln!("rakkan-words: {e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This copy's decoding passes exactly where the detector does, on a marked image (the
    /// embedded ID at its phase) and on an unmarked one.
    #[test]
    fn passes_equal_the_detectors() {
        let (w, h) = (256u32, 192u32);
        let mut state = 0x2545_f491u32;
        let mut img = RgbImage::from_fn(w, h, |x, y| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let v = (96 + (x + y) / 8 + state % 9) as u8;
            image::Rgb([v, v, v])
        });
        let (key, decoder) = (Key::poc(), LevelDetector::new(LEVEL).decoder);
        for marked in [false, true] {
            if marked {
                rakkan_embed::embed_level(
                    &key,
                    0x1234_5678,
                    LEVEL,
                    &mut img,
                    w as usize,
                    h as usize,
                    3,
                );
            }
            let (theirs, hyps) = search(&key, &img);
            let mine: Vec<(usize, usize, u32)> = hyps
                .iter()
                .filter_map(|hy| {
                    decoder
                        .decode(hy.bits, &hy.zs)
                        .map(|(p, _)| (hy.dx, hy.dy, (p >> 16) as u32))
                })
                .collect();
            assert_eq!(mine, theirs);
            assert_eq!(
                marked,
                mine.contains(&(0, 0, 0x1234_5678)),
                "{marked} {mine:?}"
            );
        }
    }

    #[test]
    fn the_tile_has_2566_half_planes() {
        assert_eq!(half_planes().len(), 2566);
    }
}
