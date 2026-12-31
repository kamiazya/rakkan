//! Seeded tests of the embedding alone: which bytes change, clamping, determinism. Tests that
//! embed and then detect are in `crates/rakkan-eval/tests/roundtrip.rs`.

use core::num::NonZeroU32;
use rakkan_embed::internals::{
    dither, embed_amplitudes, embed_channels, embed_coded, embed_masked, local_variance,
    masked_amplitude, texture_amplitudes, Masking,
};
use rakkan_embed::{embed_uniform, embed_with};
use rakkan_format::internals::{pattern_words, position, signs_coded};
use rakkan_format::{Channel, Code, InputError, Key, Pattern, TILE};
use rakkan_kernels::image::tile_pattern::tile_pattern_masked_word;

/// SplitMix64, used only to draw test cases (independent of the code under test).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// An RGB image: a random base level plus uniform noise of at most `noise` levels.
fn noisy_image(rng: &mut Rng, width: usize, height: usize, noise: i32) -> Vec<u8> {
    let base = 16 + rng.below(224) as i32;
    (0..width * height * 3)
        .map(|_| {
            let n = if noise > 0 {
                rng.below(2 * noise as u64 + 1) as i32 - noise
            } else {
                0
            };
            (base + n).clamp(0, 255) as u8
        })
        .collect()
}

#[test]
fn embed_touches_only_blue_and_clamps() {
    let (w, h) = (16, 16);
    let mut img: Vec<u8> = (0..w * h * 4).map(|i| [0u8, 255, 255, 9][i % 4]).collect();
    let before = img.clone();
    embed_with(&Key::poc(), 1, 4, Pattern::default(), &mut img, w, h, 4);
    for (i, (a, b)) in before.iter().zip(&img).enumerate() {
        if i % 4 == 2 {
            assert!(*b == 255 || *b == 251, "blue at {i}: {b}");
        } else {
            assert_eq!(a, b, "channel {} changed", i % 4);
        }
    }
    assert!(
        img.chunks(4).any(|p| p[2] == 251),
        "some signs must be negative"
    );
}

#[test]
fn embedding_is_deterministic() {
    let mut rng = Rng(0x5eed_0005);
    for _ in 0..20 {
        let seed = NonZeroU32::new(rng.next() as u32 | 1).unwrap();
        let id = rng.next() as u32;
        let (w, h) = (96, 72);
        let img = noisy_image(&mut rng, w, h, 30);
        let mut a = img.clone();
        let mut b = img.clone();
        embed_with(
            &Key::from_seed(seed),
            id,
            2,
            Pattern::default(),
            &mut a,
            w,
            h,
            3,
        );
        embed_with(
            &Key::from_seed(seed),
            id,
            2,
            Pattern::default(),
            &mut b,
            w,
            h,
            3,
        );
        assert_eq!(a, b);
        assert_ne!(a, img);
    }
}

/// The body of `embed_coded` before it called the generated pixel function, kept unchanged
/// as an independent reference: signs from `signs_coded`, positions from `position`, add and
/// clamp in `i16`, pixel by pixel and channel by channel.
#[allow(clippy::too_many_arguments)]
fn embed_coded_reference(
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
        other => panic!("no reference for the channel {other:?}"),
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

/// The image of the generated word function (the function of `shaders/embed.wesl`) on every
/// little-endian word of `pixels`, the last padded with zero bytes that are dropped again:
/// the GPU program's packing, on the CPU.
#[allow(clippy::too_many_arguments)]
fn embed_by_words(
    key: &Key,
    id: u32,
    code: Code,
    amplitude: u8,
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    channels: usize,
) {
    let (g0, g1) = pattern_words(key, id, code);
    let mask = match pattern.channel {
        Channel::Blue => 0b100,
        Channel::Luma => 0b111,
        other => panic!("no reference for the channel {other:?}"),
    };
    let chip = u32::try_from(pattern.chip).unwrap_or(u32::MAX);
    for (w, chunk) in pixels.chunks_mut(4).enumerate() {
        let mut bytes = [0u8; 4];
        bytes[..chunk.len()].copy_from_slice(chunk);
        let word = u32::from_le_bytes(bytes);
        let out = tile_pattern_masked_word(
            g0,
            g1,
            w as u32,
            channels as u32,
            mask,
            width as u32,
            chip,
            amplitude as u32,
            word,
        );
        chunk.copy_from_slice(&out.to_le_bytes()[..chunk.len()]);
    }
}

/// `embed_coded`, which runs the generated `tile_pattern_masked_pixel` on each pixel, equals
/// the per-pixel reference byte for byte, and so does the generated word function of the
/// shader with the GPU program's packing. 4,000 random cases: random keys and IDs; both codes
/// and both channels; 3, 4 or 5 bytes per pixel (with 5, the last channel never moves and
/// most rows end inside a word); chip sizes 1 to 9 and one far larger than the image;
/// amplitudes 0 to 255 with 0, 1 and 255 forced on every eighth case; widths and heights from
/// 0 to 70, odd ones included; content that is random, or within 4 levels of 0 and 255 where
/// the clamp acts.
#[test]
fn generated_embedding_equals_the_per_pixel_reference() {
    let mut rng = Rng(0x5eed_00e9);
    let (mut cases, mut changed, mut clamped) = (0usize, 0usize, 0usize);
    let mut seen = [[false; 3]; 2];
    for i in 0..4000 {
        let key = Key::from_seed(NonZeroU32::new(rng.next() as u32 | 1).unwrap());
        let id = rng.next() as u32;
        let code = if rng.below(2) == 0 {
            Code::Plain
        } else {
            Code::Parity
        };
        let channel = if rng.below(2) == 0 {
            Channel::Blue
        } else {
            Channel::Luma
        };
        let channels = 3 + rng.below(3) as usize;
        let chip = match rng.below(10) {
            9 => usize::MAX,
            c => 1 + c as usize,
        };
        let amplitude = match i % 8 {
            0 => 0,
            1 => 255,
            2 => 1,
            _ => rng.below(256) as u8,
        };
        let (width, height) = (rng.below(71) as usize, rng.below(71) as usize);
        let edges = rng.below(2) == 0;
        let img: Vec<u8> = (0..width * height * channels)
            .map(|_| {
                let v = rng.next() as u8;
                if !edges {
                    v
                } else if v & 0x80 == 0 {
                    v & 3
                } else {
                    252 | (v & 3)
                }
            })
            .collect();
        let pattern = Pattern { chip, channel };
        let mut expected = img.clone();
        embed_coded_reference(
            &key,
            id,
            code,
            amplitude,
            pattern,
            &mut expected,
            width,
            height,
            channels,
        );
        let mut got = img.clone();
        embed_coded(
            &key, id, code, amplitude, pattern, &mut got, width, height, channels,
        );
        let what = format!("case {i}: {width}x{height}x{channels} chip {chip} {channel:?} {code:?} A {amplitude} id {id:#x}");
        assert_eq!(got, expected, "{what}");
        let mut by_words = img.clone();
        embed_by_words(
            &key,
            id,
            code,
            amplitude,
            pattern,
            &mut by_words,
            width,
            channels,
        );
        assert_eq!(by_words, expected, "word function, {what}");
        cases += 1;
        changed += (got != img) as usize;
        // A selected byte that moved by less than A and ended at 0 or 255: the clamp acted.
        let selected =
            |j: usize| j % channels == 2 || (channel == Channel::Luma && j % channels < 2);
        clamped += (0..img.len()).any(|j| {
            selected(j)
                && (got[j] as i16 - img[j] as i16).abs() < amplitude as i16
                && (got[j] == 0 || got[j] == 255)
        }) as usize;
        seen[(code == Code::Parity) as usize][channels - 3] = true;
    }
    // The comparison must not be vacuous: most cases move some byte, the clamp acts in some,
    // and every code meets every pixel size.
    assert!(
        changed > cases / 2,
        "{changed} of {cases} cases changed the image"
    );
    assert!(
        clamped > cases / 10,
        "{clamped} of {cases} cases clamped a byte"
    );
    assert!(seen.iter().flatten().all(|&s| s));
}

const CHIPS: [usize; 4] = [1, 2, 4, 8];

#[test]
fn luma_adds_the_same_amount_to_rgb_in_chip_blocks() {
    let mut rng = Rng(0x5eed_0009);
    let (w, h) = (80, 72);
    for chip in CHIPS {
        let img = noisy_image(&mut rng, w, h, 10);
        let mut marked = img.clone();
        embed_with(
            &Key::poc(),
            rng.next() as u32,
            3,
            Pattern {
                chip,
                channel: Channel::Luma,
            },
            &mut marked,
            w,
            h,
            3,
        );
        let delta = |x: usize, y: usize, c: usize| {
            let i = (y * w + x) * 3 + c;
            marked[i] as i32 - img[i] as i32
        };
        let (before, after) = (
            Channel::Luma.plane(&img, 3),
            Channel::Luma.plane(&marked, 3),
        );
        let mut period_8_differs = false;
        for y in 0..h {
            for x in 0..w {
                let d = delta(x, y, 0);
                assert!(d == 3 || d == -3, "chip {chip} ({x}, {y}): {d}");
                assert_eq!(
                    (delta(x, y, 1), delta(x, y, 2)),
                    (d, d),
                    "chip {chip} ({x}, {y})"
                );
                assert_eq!(
                    after[y * w + x] as i32 - before[y * w + x] as i32,
                    d,
                    "luma moves by the amplitude"
                );
                // Constant inside each chip block, periodic with the tile of 8c.
                assert_eq!(
                    d,
                    delta(x - x % chip, y - y % chip, 0),
                    "chip {chip} ({x}, {y})"
                );
                if x >= 8 * chip {
                    assert_eq!(d, delta(x - 8 * chip, y, 0));
                }
                if x >= 8 {
                    period_8_differs |= d != delta(x - 8, y, 0);
                }
            }
        }
        assert_eq!(
            period_8_differs,
            chip > 1,
            "chip {chip}: the pattern must not repeat every 8 pixels"
        );
    }
}

// Expected value from a different formula: Σ (N·p − S)² = N · (N·Q − S²), so the variance
// times N² is Σ (N·p − S)² / N, computed in i64 over an explicitly clamped window.
#[test]
fn local_variance_is_the_floored_window_variance_with_clamped_edges() {
    let mut rng = Rng(0x5eed_000a);
    for (w, h) in [(1, 1), (2, 9), (7, 7), (13, 5), (20, 17)] {
        for spread in [0u64, 3, 40, 256] {
            let plane: Vec<u8> = (0..w * h)
                .map(|_| {
                    if spread == 0 {
                        77
                    } else {
                        rng.below(spread) as u8
                    }
                })
                .collect();
            for y in 0..h {
                for x in 0..w {
                    let mut vals = Vec::new();
                    for dy in -3i64..=3 {
                        for dx in -3i64..=3 {
                            let xx = (x as i64 + dx).clamp(0, w as i64 - 1) as usize;
                            let yy = (y as i64 + dy).clamp(0, h as i64 - 1) as usize;
                            vals.push(plane[yy * w + xx] as i64);
                        }
                    }
                    let n = vals.len() as i64;
                    let s: i64 = vals.iter().sum();
                    let dev: i64 = vals.iter().map(|p| (n * p - s).pow(2)).sum();
                    assert_eq!(dev % n, 0);
                    let expected = dev / n / (n * n);
                    assert_eq!(
                        local_variance(&plane, w, h, x, y) as i64,
                        expected,
                        "{w}x{h} ({x}, {y}) spread {spread}"
                    );
                }
            }
        }
    }
    // A window of 25 zeros and 24 values of 255, near the largest variance.
    let plane: Vec<u8> = (0..49).map(|i| if i % 2 == 0 { 0 } else { 255 }).collect();
    assert_eq!(
        local_variance(&plane, 7, 7, 3, 3),
        (49 * 24 * 65025 - (24u32 * 255).pow(2)) / 2401
    );
}

// Expected value from the closed form k = min(max, isqrt(⌊G² (v + V0) / (256 V0)⌋)), in u64,
// over every variance a 7 × 7 window of bytes can have.
#[test]
fn masked_amplitude_is_the_capped_floor_of_the_root() {
    for knee in [1u32, 29, 255] {
        for max in [0u8, 1, 8, 255] {
            for gain in [0u8, 1, 15, 16, 17, 23, 24, 40, 128, 255] {
                for v in 0..=16_256u32 {
                    let m = Masking { knee, max };
                    let rhs = gain as u64 * gain as u64 * (v + knee) as u64;
                    let expected = (rhs / (256 * knee as u64)).isqrt().min(max as u64);
                    assert_eq!(
                        masked_amplitude(gain, v, m) as u64,
                        expected,
                        "G {gain} v {v} knee {knee} max {max}"
                    );
                }
            }
        }
    }
}

#[test]
fn masked_embedding_on_a_flat_image_is_the_uniform_one_at_gain_over_16() {
    let (w, h) = (40, 24);
    let m = Masking { knee: 29, max: 8 };
    for chip in [1, 3] {
        for channel in [Channel::Blue, Channel::Luma] {
            let pattern = Pattern { chip, channel };
            let img: Vec<u8> = (0..w * h * 3).map(|i| [100u8, 140, 60][i % 3]).collect();
            for (gain, a) in [(0u8, 0u8), (15, 0), (16, 1), (31, 1), (40, 2), (64, 4)] {
                let mut masked = img.clone();
                embed_masked(
                    &Key::poc(),
                    0xC0FFEE,
                    gain,
                    m,
                    pattern,
                    &mut masked,
                    w,
                    h,
                    3,
                );
                let mut uniform = img.clone();
                embed_with(&Key::poc(), 0xC0FFEE, a, pattern, &mut uniform, w, h, 3);
                assert_eq!(masked, uniform, "chip {chip} {} G {gain}", channel.name());
            }
        }
    }
}

#[test]
fn masked_embedding_is_stronger_in_texture_with_the_uniform_signs() {
    let mut rng = Rng(0x5eed_000b);
    let (w, h) = (64, 48);
    let m = Masking { knee: 29, max: 8 };
    for channel in [Channel::Blue, Channel::Luma] {
        let pattern = Pattern { chip: 1, channel };
        // Left half flat at 128, right half 128 ± 40; no value comes near the clamp.
        let img: Vec<u8> = (0..w * h * 3)
            .map(|i| {
                if (i / 3) % w < w / 2 {
                    128
                } else {
                    88 + rng.below(81) as u8
                }
            })
            .collect();
        let plane = channel.plane(&img, 3);
        let mut masked = img.clone();
        embed_masked(&Key::poc(), 7, 16, m, pattern, &mut masked, w, h, 3);
        let mut sign = img.clone();
        embed_with(&Key::poc(), 7, 1, pattern, &mut sign, w, h, 3);
        let (mut flat, mut textured) = (0i64, 0i64);
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3 + 2;
                let d = masked[i] as i64 - img[i] as i64;
                let a = masked_amplitude(16, local_variance(&plane, w, h, x, y), m) as i64;
                assert_eq!(
                    d,
                    a * (sign[i] as i64 - img[i] as i64),
                    "{} ({x}, {y})",
                    channel.name()
                );
                if x < w / 2 - 3 {
                    flat += d.abs();
                } else if x >= w / 2 + 3 {
                    textured += d.abs();
                }
            }
        }
        let n = ((w / 2 - 3) * h) as i64;
        assert_eq!(flat, n, "{}: amplitude 1 in the flat half", channel.name());
        assert!(
            textured > 2 * n,
            "{}: texture gets more ({textured} vs {flat})",
            channel.name()
        );
    }
}

/// An RGB image with independent uniform bytes in a random range per 16-pixel column band,
/// so that flat, textured, dark and bright areas all occur.
fn banded_image(rng: &mut Rng, width: usize, height: usize) -> Vec<u8> {
    let bands: Vec<(u64, u64)> = (0..width.div_ceil(16))
        .map(|_| {
            let lo = rng.below(256);
            (lo, 1 + rng.below(256 - lo))
        })
        .collect();
    (0..width * height * 3)
        .map(|i| {
            let (lo, span) = bands[(i / 3) % width / 16];
            (lo + rng.below(span)) as u8
        })
        .collect()
}

#[test]
fn per_pixel_amplitudes_that_are_constant_give_the_uniform_embedding() {
    let mut rng = Rng(0x5eed_0163);
    let (w, h) = (40, 24);
    for code in [Code::Plain, Code::Parity] {
        for chip in [1, 3] {
            for channel in [Channel::Blue, Channel::Luma] {
                let pattern = Pattern { chip, channel };
                for a in [0u8, 1, 2, 7] {
                    let img = banded_image(&mut rng, w, h);
                    let id = rng.next() as u32;
                    let mut masked = img.clone();
                    embed_amplitudes(
                        &Key::poc(),
                        id,
                        code,
                        &vec![a; w * h],
                        pattern,
                        &mut masked,
                        w,
                        h,
                        3,
                    );
                    let mut uniform = img.clone();
                    embed_coded(&Key::poc(), id, code, a, pattern, &mut uniform, w, h, 3);
                    assert_eq!(
                        masked,
                        uniform,
                        "{code:?} chip {chip} {} A {a}",
                        channel.name()
                    );
                }
            }
        }
    }
}

/// The hand-written add and clamp of [`embed_amplitudes`] (`s_k · A` added in `i16`, clamped
/// to `0..=255`, with `s` from `signs_coded` and `k` from `position`) equals the generated
/// `tile_pattern_masked_pixel` that [`embed_coded`] runs, for every byte value, every
/// amplitude 0 to 255 and both signs, exhaustively. The image is 256 × 8 pixels, pixel `(x, y)`
/// is `(x, 255 − x, x)`, so every value is in every channel on all 8 rows of tile column
/// `x mod 8`; the keys and IDs below give both signs in every tile column.
#[test]
fn per_pixel_add_and_clamp_equals_the_generated_pixel_function_exhaustively() {
    let (w, h) = (256, 8);
    let img: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let x = (i % w) as u8;
            [x, 255 - x, x]
        })
        .collect();
    let cases = [
        (Key::poc(), 0x1234_5678, Code::Parity),
        (Key::poc(), 0, Code::Plain),
        (
            Key::from_seed(NonZeroU32::new(0xFFFF_FFFF).unwrap()),
            u32::MAX,
            Code::Parity,
        ),
    ];
    let mut signs_by_column = [[false; 2]; TILE];
    for (key, id, code) in &cases {
        for (k, &s) in signs_coded(key, *id, *code).iter().enumerate() {
            signs_by_column[k % TILE][(s > 0) as usize] = true;
        }
    }
    assert_eq!(
        signs_by_column, [[true; 2]; TILE],
        "both signs in every tile column"
    );
    for (key, id, code) in &cases {
        for channel in [Channel::Blue, Channel::Luma] {
            let pattern = Pattern { chip: 1, channel };
            for a in 0..=255u8 {
                let mut hand = img.clone();
                embed_amplitudes(
                    key,
                    *id,
                    *code,
                    &vec![a; w * h],
                    pattern,
                    &mut hand,
                    w,
                    h,
                    3,
                );
                let mut generated = img.clone();
                embed_coded(key, *id, *code, a, pattern, &mut generated, w, h, 3);
                assert_eq!(
                    hand,
                    generated,
                    "seed {:#x} id {id:#x} {code:?} {} A {a}",
                    key.seed(),
                    channel.name()
                );
            }
        }
    }
}

#[test]
fn texture_amplitudes_give_the_masked_embedding() {
    let mut rng = Rng(0x5eed_0164);
    let (w, h) = (48, 40);
    let m = Masking { knee: 29, max: 8 };
    for channel in [Channel::Blue, Channel::Luma] {
        for gain in [8u8, 16, 40, 255] {
            let pattern = Pattern { chip: 2, channel };
            let img = banded_image(&mut rng, w, h);
            let mut a = img.clone();
            embed_masked(&Key::poc(), 9, gain, m, pattern, &mut a, w, h, 3);
            let mut b = img.clone();
            let amplitudes = texture_amplitudes(&channel.plane(&img, 3), w, h, gain, m);
            embed_amplitudes(
                &Key::poc(),
                9,
                Code::Plain,
                &amplitudes,
                pattern,
                &mut b,
                w,
                h,
                3,
            );
            assert_eq!(a, b, "{} G {gain}", channel.name());
        }
    }
}

// The rounding threshold spreads evenly: at half a level with weight 256, about half of the
// pixels get one level, overall and at each of the 64 tile positions (1,024 pixels each; a
// fair coin stays within 0.08 of one half with probability above 1 − 10⁻⁶).
#[test]
fn the_rounding_threshold_is_even_over_the_tile_positions() {
    let (w, h) = (256, 256);
    assert!((0..h).all(|y| (0..w).all(|x| dither(x, y) < 65_536)));
    // Computed in Python from section 10 of the specification.
    let known =
        [(0, 0), (1, 0), (0, 1), (7, 3), (1919, 1079), (6, 0), (5, 1)].map(|(x, y)| dither(x, y));
    assert_eq!(known, [0, 8287, 18000, 14565, 59691, 53876, 36594]);
    let a: Vec<u8> = (0..w * h)
        .map(|i| ((128 * 256 + dither(i % w, i / w)) >> 16) as u8)
        .collect();
    let mut count = [0u32; 64];
    for (i, &x) in a.iter().enumerate() {
        assert!(x <= 1);
        count[(i % w) % 8 + 8 * ((i / w) % 8)] += x as u32;
    }
    let total: u32 = count.iter().sum();
    assert!(
        (total as f64 / (w * h) as f64 - 0.5).abs() < 0.01,
        "share {total}"
    );
    for (k, &c) in count.iter().enumerate() {
        assert!(
            (c as f64 / 1024.0 - 0.5).abs() < 0.08,
            "position {k}: {c} of 1024"
        );
    }
}

/// Channel weights `(0, 0, 256)` and `(256, 256, 256)` at whole levels give the blue and the
/// luma embedding.
#[test]
fn channel_weights_give_blue_and_luma_embeddings() {
    let mut rng = Rng(0x5eed_c010);
    let (w, h) = (40, 24);
    for code in [Code::Plain, Code::Parity] {
        for chip in [1, 4] {
            for a in [0u8, 1, 2, 4] {
                let img = banded_image(&mut rng, w, h);
                let id = rng.next() as u32;
                for (weights, channel) in [
                    ([0, 0, 256], Channel::Blue),
                    ([256, 256, 256], Channel::Luma),
                ] {
                    let mut got = img.clone();
                    embed_channels(
                        &Key::poc(),
                        id,
                        code,
                        256 * a as u32,
                        &vec![weights; w * h],
                        chip,
                        &mut got,
                        w,
                        h,
                        3,
                    );
                    let mut want = img.clone();
                    embed_coded(
                        &Key::poc(),
                        id,
                        code,
                        a,
                        Pattern { chip, channel },
                        &mut want,
                        w,
                        h,
                        3,
                    );
                    assert_eq!(got, want, "{code:?} chip {chip} {} A {a}", channel.name());
                }
            }
        }
    }
}

/// Each pixel gets the amplitude of its own weight: weights that differ in every row and
/// column give the pixels of [`embed_amplitudes`] with the same whole levels.
#[test]
fn channel_weights_belong_to_their_pixel() {
    let mut rng = Rng(0x5eed_c012);
    let (w, h) = (13, 9);
    let img = banded_image(&mut rng, w, h);
    let amplitudes: Vec<u8> = (0..w * h).map(|i| i as u8).collect();
    let weights: Vec<[u32; 3]> = amplitudes.iter().map(|&a| [u32::from(a); 3]).collect();
    let pattern = Pattern {
        chip: 1,
        channel: Channel::Luma,
    };
    let (key, code) = (Key::poc(), Code::Parity);
    let mut got = img.clone();
    embed_channels(&key, 7, code, 65_536, &weights, 1, &mut got, w, h, 3);
    let mut want = img.clone();
    embed_amplitudes(&key, 7, code, &amplitudes, pattern, &mut want, w, h, 3);
    assert_eq!(got, want);
}

/// The image of [`embed_uniform`] by its formula, from the signs and the positions of
/// `rakkan-format` and the rounding threshold.
#[allow(clippy::too_many_arguments)]
fn uniform_reference(
    key: &Key,
    id: u32,
    code: Code,
    gain: u32,
    pattern: Pattern,
    before: &[u8],
    width: usize,
    channels: usize,
) -> Vec<u8> {
    let s = signs_coded(key, id, code);
    let mut out = before.to_vec();
    for (i, v) in out.iter_mut().enumerate() {
        let (pixel, c) = (i / channels, i % channels);
        let (x, y) = (pixel % width, pixel / width);
        let marked = match pattern.channel {
            Channel::Blue => c == 2,
            Channel::Luma => c < 3,
            other => panic!("no reference for the channel {other:?}"),
        };
        if marked {
            let a = ((256 * u128::from(gain) + u128::from(dither(x, y))) / 65_536).min(255);
            let d = i32::from(s[position(x, y, pattern.chip)]) * a as i32;
            *v = (i32::from(*v) + d).clamp(0, 255) as u8;
        }
    }
    out
}

/// [`embed_uniform`] gives the bytes of its formula and those of [`embed_channels`] with the
/// same weights everywhere, at whole and fractional levels up to the largest gain, for every
/// code, channel and channel count, on images whose sides are and are not multiples of a tile.
#[test]
fn uniform_gain_equals_equal_weights() {
    let mut rng = Rng(0x5eed_c011);
    let gains = [0, 1, 128, 255, 256, 257, 384, 512, 1024, 65_535, u32::MAX];
    for (w, h) in [(1, 1), (37, 23), (64, 32)] {
        for channels in [3, 4, 5] {
            for (channel, weights) in [
                (Channel::Blue, [0, 0, 256]),
                (Channel::Luma, [256, 256, 256]),
            ] {
                for chip in [1, 3, 4] {
                    for code in [Code::Plain, Code::Parity] {
                        for gain in gains {
                            let key =
                                Key::from_seed(NonZeroU32::new(rng.next() as u32 | 1).unwrap());
                            let id = rng.next() as u32;
                            let img: Vec<u8> =
                                (0..w * h * channels).map(|_| rng.next() as u8).collect();
                            let pattern = Pattern { chip, channel };
                            let mut got = img.clone();
                            embed_uniform(&key, id, code, gain, pattern, &mut got, w, h, channels)
                                .unwrap();
                            let mut by_weights = img.clone();
                            embed_channels(
                                &key,
                                id,
                                code,
                                gain,
                                &vec![weights; w * h],
                                chip,
                                &mut by_weights,
                                w,
                                h,
                                channels,
                            );
                            let case = format!(
                                "{w} x {h} x {channels}, {} chip {chip} {code:?} gain {gain}",
                                channel.name()
                            );
                            assert_eq!(got, by_weights, "{case}");
                            let want =
                                uniform_reference(&key, id, code, gain, pattern, &img, w, channels);
                            assert_eq!(got, want, "{case}");
                        }
                    }
                }
            }
        }
    }
}

/// A rejected call says why and leaves the pixels as they were; an image without pixels is
/// accepted.
#[test]
fn uniform_gain_rejects_what_it_cannot_mark() {
    let key = Key::poc();
    let run = |chip, pixels: &mut [u8], w, h, channels| {
        let pattern = Pattern {
            chip,
            channel: Channel::Luma,
        };
        embed_uniform(&key, 1, Code::Parity, 512, pattern, pixels, w, h, channels)
    };
    let before = [100u8; 48];
    let mut px = before;
    // The words of the error are those of the panics of the other functions.
    for (error, words) in [
        (InputError::NoBlueChannel, "the image needs a blue channel"),
        (InputError::ZeroChip, "the chip size must be at least 1"),
        (
            InputError::BufferSize,
            "buffer size does not match the image",
        ),
    ] {
        assert_eq!(error.to_string(), words);
    }
    assert_eq!(run(1, &mut px, 8, 3, 2), Err(InputError::NoBlueChannel));
    assert_eq!(run(0, &mut px, 4, 4, 3), Err(InputError::ZeroChip));
    for (w, h) in [(4, 3), (4, 5), (0, 4), (usize::MAX, 2)] {
        assert_eq!(run(1, &mut px, w, h, 3), Err(InputError::BufferSize));
    }
    assert_eq!(px, before);
    assert_eq!(run(1, &mut [], 0, 4, 3), Ok(()));
    assert_eq!(run(1, &mut px, 4, 4, 3), Ok(()));
    assert_ne!(px, before);
}
