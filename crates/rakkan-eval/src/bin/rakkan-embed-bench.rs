//! CPU time of the embedding: the generated pixel function against the former hand-written body.
//!
//! usage: rakkan-embed-bench [REPETITIONS] [SIZE]
//!
//! For each level (L: blue, amplitude 1, chip 1; M: luma, 2, 4; H: luma, 4, 4) and each
//! channel count (3 and 4), it embeds the same ID with the same key into the same random
//! image of `SIZE × SIZE` pixels (default 2048) with two functions:
//!
//! - `generated`: [`rakkan_embed::embed_level`], whose pixels go through the generated
//!   `tile_pattern_masked_pixel`;
//! - `former`: a copy of the body of `embed_coded` before the generated function was used
//!   (commit dd8d052), kept here only to be measured.
//!
//! Each repetition embeds into a fresh copy of the image, and the two functions alternate
//! (former first on even repetitions, generated first on odd ones), so that a drift of the
//! machine's load falls on both. Only the call is timed, not the copy. Before timing, both
//! results are compared byte for byte; the program stops if they differ. One untimed call of
//! each warms the caches.
//!
//! For the end-to-end view it also times the level's detector ([`LevelDetector::detect`]: the
//! level's channel, prefilter, decoder and synchronization) on the marked image, which is the
//! same code for both, and reports the embedding's share of embedding plus detection.
//!
//! The output is Markdown: per case, the median, minimum, maximum and interquartile range of
//! each, the ratio of the medians, and then every raw time in microseconds, so that the
//! dispersion can be checked. The load average of the machine before and after is printed;
//! numbers taken under load are not comparable. Build with `--release`.

use std::hint::black_box;
use std::time::Instant;

use rakkan_detect::LevelDetector;
use rakkan_embed::embed_level;
use rakkan_format::internals::{position, signs_coded};
use rakkan_format::{Channel, Code, Key, Level, Pattern};

/// The ID that is embedded.
const ID: u32 = 0x1234_5678;
/// Seed of the random image (SplitMix64).
const SEED: u64 = 0x0005_EED0_F1A6;

/// The body of `embed_coded` at commit dd8d052, before the generated function.
#[allow(clippy::too_many_arguments)]
fn embed_coded_former(
    key: &Key,
    id: u32,
    code: Code,
    amplitude: u8,
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    assert!(channels >= 3, "the image needs a blue channel");
    assert!(pattern.chip >= 1, "the chip size must be at least 1");
    assert_eq!(
        pixels.len(),
        width * height * channels,
        "buffer size does not match the image"
    );
    let colours = match pattern.channel {
        Channel::Blue => 2..3,
        Channel::Luma => 0..3,
    };
    let s = signs_coded(key, id, code);
    let mut delta = [0i16; 64];
    for (d, sk) in delta.iter_mut().zip(s) {
        *d = sk * amplitude as i16;
    }
    for y in 0..height {
        for x in 0..width {
            let d = delta[position(x, y, pattern.chip)];
            for c in colours.clone() {
                let i = (y * width + x) * channels + c;
                pixels[i] = (pixels[i] as i16 + d).clamp(0, 255) as u8;
            }
        }
    }
}

fn former(key: &Key, level: Level, pixels: &mut [u8], size: usize, channels: usize) {
    embed_coded_former(
        key,
        ID,
        level.code(),
        level.amplitude(),
        level.pattern(),
        pixels,
        size,
        size,
        channels,
    );
}

fn generated(key: &Key, level: Level, pixels: &mut [u8], size: usize, channels: usize) {
    embed_level(key, ID, level, pixels, size, size, channels);
}

fn image(len: usize) -> Vec<u8> {
    let mut state = SEED;
    (0..len)
        .map(|_| {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            (z ^ (z >> 31)) as u8
        })
        .collect()
}

/// Times one call on a fresh copy of `source`, in microseconds.
fn time(source: &[u8], run: impl Fn(&mut [u8])) -> f64 {
    let mut pixels = source.to_vec();
    let start = Instant::now();
    run(black_box(&mut pixels));
    let elapsed = start.elapsed();
    black_box(&pixels);
    elapsed.as_secs_f64() * 1e6
}

/// Median, minimum, maximum and interquartile range (nearest-rank quartiles).
fn stats(times: &[f64]) -> (f64, f64, f64, f64) {
    let mut t = times.to_vec();
    t.sort_by(f64::total_cmp);
    let at = |q: f64| t[((q * (t.len() - 1) as f64).round()) as usize];
    (at(0.5), t[0], t[t.len() - 1], at(0.75) - at(0.25))
}

fn load() -> String {
    std::fs::read_to_string("/proc/loadavg")
        .map_or_else(|_| "unknown".to_string(), |s| s.trim().to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let reps: usize = args
        .get(1)
        .map_or(15, |a| a.parse().expect("REPETITIONS must be a number"));
    let size: usize = args
        .get(2)
        .map_or(2048, |a| a.parse().expect("SIZE must be a number"));
    assert!(reps >= 1, "REPETITIONS must be at least 1");
    let key = Key::poc();
    println!("# Embedding CPU time, former body against the generated function\n");
    println!("{size} × {size} pixels, {reps} alternating repetitions per function, ID {ID:#x}, key `Key::poc()`.");
    println!("Load average before: {}\n", load());
    println!("| level | channels | former median (min–max, IQR) ms | generated median (min–max, IQR) ms | generated / former | detection median ms | embedding share of embed + detect, former → generated |");
    println!("|---|---|---|---|---|---|---|");
    let mut raw = Vec::new();
    for level in [Level::L, Level::M, Level::H] {
        for channels in [3, 4] {
            let source = image(size * size * channels);
            let mut a = source.clone();
            let mut b = source.clone();
            former(&key, level, &mut a, size, channels);
            generated(&key, level, &mut b, size, channels);
            assert!(
                a == b,
                "the two embeddings differ at level {level:?} with {channels} channels"
            );
            let mut tf = Vec::with_capacity(reps);
            let mut tg = Vec::with_capacity(reps);
            for r in 0..reps {
                let f = |p: &mut [u8]| former(&key, level, p, size, channels);
                let g = |p: &mut [u8]| generated(&key, level, p, size, channels);
                if r % 2 == 0 {
                    tf.push(time(&source, f));
                    tg.push(time(&source, g));
                } else {
                    tg.push(time(&source, g));
                    tf.push(time(&source, f));
                }
            }
            let detector = LevelDetector::new(level);
            let mut td = Vec::new();
            for _ in 0..reps.min(5) {
                let start = Instant::now();
                black_box(detector.detect(&key, black_box(&b), size, size, channels));
                td.push(start.elapsed().as_secs_f64() * 1e6);
            }
            let (fm, fmin, fmax, fiqr) = stats(&tf);
            let (gm, gmin, gmax, giqr) = stats(&tg);
            let (dm, ..) = stats(&td);
            println!(
                "| {level:?} | {channels} | {:.2} ({:.2}–{:.2}, {:.2}) | {:.2} ({:.2}–{:.2}, {:.2}) | {:.2} | {:.1} | {:.1} % → {:.1} % |",
                fm / 1e3,
                fmin / 1e3,
                fmax / 1e3,
                fiqr / 1e3,
                gm / 1e3,
                gmin / 1e3,
                gmax / 1e3,
                giqr / 1e3,
                gm / fm,
                dm / 1e3,
                100.0 * fm / (fm + dm),
                100.0 * gm / (gm + dm),
            );
            raw.push((level, channels, tf, tg, td));
        }
    }
    println!("\nLoad average after: {}\n", load());
    println!("Detection is the level's detector (`LevelDetector::detect`), at most 5 runs per case; it is the same code for both.\n");
    println!("## Raw times (µs)\n");
    for (level, channels, tf, tg, td) in raw {
        let fmt = |t: &[f64]| {
            t.iter()
                .map(|x| format!("{x:.0}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!("- {level:?}, {channels} channels, former: {}", fmt(&tf));
        println!("- {level:?}, {channels} channels, generated: {}", fmt(&tg));
        println!("- {level:?}, {channels} channels, detection: {}", fmt(&td));
    }
}
