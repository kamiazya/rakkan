//! Embedding of the rakkan PoC watermark, CPU reference, as specified in
//! `docs/reference/specification.md`: the pattern of `rakkan-format` added to an 8-bit sRGB image.
//! The binary `rakkan-gpu` (feature `gpu`) runs the same embedding as a WESL compute
//! shader and compares it with this reference.

/// The example in the top-level `README.md`, run as a doctest so that it keeps compiling
/// and keeps reading back the ID it embeds.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
pub struct ReadmeDoctests;

/// The examples of the tutorial and the how-to guides under `docs/`, run as doctests for the
/// same reason.
#[cfg(doctest)]
pub mod docs_doctests {
    #[doc = include_str!("../../../docs/tutorials/embed-and-read-a-mark.md")]
    pub struct Tutorial;
    #[doc = include_str!("../../../docs/how-to-guides/choose-a-level.md")]
    pub struct ChooseALevel;
    #[doc = include_str!("../../../docs/how-to-guides/read-without-knowing-the-level.md")]
    pub struct ReadWithoutKnowingTheLevel;
    #[doc = include_str!("../../../docs/how-to-guides/read-downscaled-images.md")]
    pub struct ReadDownscaledImages;
}

use rakkan_format::{position, signs, signs_coded, Channel, Code, Key, Level, Pattern};

/// Adds the watermark for `id` at the default robustness level, [`Level::default`] (level
/// `L`, `docs/reference/specification.md`, section 16): the parity packet in the blue channel at
/// amplitude 1, one pixel per chip, `B' = clamp(B + s_k, 0, 255)` with
/// `s_k = (−1)^(b_k ⊕ g_k)`. The same as [`embed_level`] with [`Level::default`].
///
/// `pixels` holds `width * height` pixels of `channels` bytes each (3 for RGB, 4 for
/// RGBA), with blue at index 2. Other channels are not touched.
///
/// The plain packet at a given amplitude, without the parity code, is [`embed_with`] with
/// [`Pattern::default`].
pub fn embed(key: &Key, id: u32, pixels: &mut [u8], width: usize, height: usize, channels: usize) {
    embed_level(key, id, Level::default(), pixels, width, height, channels)
}

/// The plain packet ([`Code::Plain`], spec sections 3 to 6) at `amplitude`, with a
/// chip size and channel: `A · s_k` is added to blue, or with [`Channel::Luma`] the same
/// `A · s_k` to R, G and B, each clamped to `[0, 255]`; alpha is not touched.
#[allow(clippy::too_many_arguments)]
pub fn embed_with(
    key: &Key,
    id: u32,
    amplitude: u8,
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    embed_coded(key, id, Code::Plain, amplitude, pattern, pixels, width, height, channels)
}

/// [`embed_with`] for the packet of `id` under `code` (`docs/reference/specification.md`, section
/// 14). With [`Code::Plain`] it is [`embed_with`].
#[allow(clippy::too_many_arguments)]
pub fn embed_coded(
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
    assert_eq!(pixels.len(), width * height * channels, "buffer size does not match the image");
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

/// [`embed_coded`] with the amplitude, chip size, channel and code of a robustness `level`
/// (`docs/reference/specification.md`, section 16).
pub fn embed_level(key: &Key, id: u32, level: Level, pixels: &mut [u8], width: usize, height: usize, channels: usize) {
    embed_coded(key, id, level.code(), level.amplitude(), level.pattern(), pixels, width, height, channels)
}

/// Parameters of texture masking ([`embed_masked`], `docs/reference/specification.md`, section 13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Masking {
    /// Variance knee `V0` in squared levels, 1 to 255: a window of variance `V0` gets
    /// `√2` times the amplitude of a flat one.
    pub knee: u32,
    /// Largest amplitude in levels.
    pub max: u8,
}

/// Half the side of the square window of [`local_variance`] (a 7 × 7 window).
pub const MASK_RADIUS: usize = 3;
const MASK_SIDE: usize = 2 * MASK_RADIUS + 1;
const MASK_N: u32 = (MASK_SIDE * MASK_SIDE) as u32;

/// `⌊(N · Σp² − (Σp)²) / N²⌋`, the population variance of `plane` over the 7 × 7 window
/// centred on `(x, y)` (`N = 49`), rounded down. Coordinates outside the image are clamped
/// to the nearest edge pixel, so every window holds 49 values. Exact in `u32`: the result
/// is at most 16,256.
pub fn local_variance(plane: &[u8], width: usize, height: usize, x: usize, y: usize) -> u32 {
    let (mut s, mut q) = (0u32, 0u32);
    for j in 0..MASK_SIDE {
        let yy = (y + j).saturating_sub(MASK_RADIUS).min(height - 1);
        for i in 0..MASK_SIDE {
            let xx = (x + i).saturating_sub(MASK_RADIUS).min(width - 1);
            let p = plane[yy * width + xx] as u32;
            s += p;
            q += p * p;
        }
    }
    (MASK_N * q - s * s) / (MASK_N * MASK_N)
}

/// The amplitude at a pixel whose window variance is `variance`: the largest integer
/// `k ≤ max` with `256 · k² · knee ≤ gain² · (variance + knee)`, that is
/// `min(max, ⌊gain · √((variance + knee) / knee) / 16⌋)` computed without rounding. `gain`
/// is in sixteenths of a level. Every product fits in `u32` for `variance ≤ 16,256` and
/// `knee ≤ 255`.
pub fn masked_amplitude(gain: u8, variance: u32, masking: Masking) -> u8 {
    let rhs = gain as u32 * gain as u32 * (variance + masking.knee);
    let mut k = 0u32;
    while k < masking.max as u32 && 256 * (k + 1) * (k + 1) * masking.knee <= rhs {
        k += 1;
    }
    k as u8
}

/// [`embed_with`] with an amplitude that depends on the local variance of the original
/// image: pixel `(x, y)` gets `a = masked_amplitude(gain, v, masking)`, where `v` is
/// [`local_variance`] at `(x, y)` of the plane the detector reads (blue, or the integer
/// BT.601 luma of [`Channel::plane`]) before embedding, and `a · s_k` is added as in
/// [`embed_with`]. Flat areas get `⌊gain / 16⌋` levels, textured ones more, up to
/// `masking.max`. The detector is unchanged.
#[allow(clippy::too_many_arguments)]
pub fn embed_masked(
    key: &Key,
    id: u32,
    gain: u8,
    masking: Masking,
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    assert!(channels >= 3, "the image needs a blue channel");
    assert!(pattern.chip >= 1, "the chip size must be at least 1");
    assert!((1..=255).contains(&masking.knee), "the knee must be in 1..=255");
    assert_eq!(pixels.len(), width * height * channels, "buffer size does not match the image");
    let colours = match pattern.channel {
        Channel::Blue => 2..3,
        Channel::Luma => 0..3,
    };
    let plane = pattern.channel.plane(pixels, channels);
    let s = signs(key, id);
    for y in 0..height {
        for x in 0..width {
            let a = masked_amplitude(gain, local_variance(&plane, width, height, x, y), masking) as i16;
            let d = s[position(x, y, pattern.chip)] * a;
            for c in colours.clone() {
                let i = (y * width + x) * channels + c;
                pixels[i] = (pixels[i] as i16 + d).clamp(0, 255) as u8;
            }
        }
    }
}

/// The per-pixel amplitudes of [`embed_masked`]: `masked_amplitude(gain, v, masking)` with
/// `v` the [`local_variance`] of `plane`, row by row.
pub fn texture_amplitudes(plane: &[u8], width: usize, height: usize, gain: u8, masking: Masking) -> Vec<u8> {
    (0..width * height)
        .map(|i| masked_amplitude(gain, local_variance(plane, width, height, i % width, i / width), masking))
        .collect()
}

/// [`embed_coded`] with one amplitude per pixel: pixel `(x, y)` gets
/// `amplitudes[y * width + x] · s_k`, added and clamped as in [`embed_coded`]. With every
/// amplitude equal to `A` it is [`embed_coded`] at `A`. With [`texture_amplitudes`] and
/// [`Code::Plain`] it is [`embed_masked`].
#[allow(clippy::too_many_arguments)]
pub fn embed_amplitudes(
    key: &Key,
    id: u32,
    code: Code,
    amplitudes: &[u8],
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    assert!(channels >= 3, "the image needs a blue channel");
    assert!(pattern.chip >= 1, "the chip size must be at least 1");
    assert_eq!(pixels.len(), width * height * channels, "buffer size does not match the image");
    assert_eq!(amplitudes.len(), width * height, "one amplitude per pixel");
    let colours = match pattern.channel {
        Channel::Blue => 2..3,
        Channel::Luma => 0..3,
    };
    let s = signs_coded(key, id, code);
    for y in 0..height {
        for x in 0..width {
            let d = s[position(x, y, pattern.chip)] * amplitudes[y * width + x] as i16;
            for c in colours.clone() {
                let i = (y * width + x) * channels + c;
                pixels[i] = (pixels[i] as i16 + d).clamp(0, 255) as u8;
            }
        }
    }
}

/// The rounding threshold of pixel `(x, y)` in [`embed_channels`], 16 bits: a fixed hash of
/// the coordinates that depends on nothing else (not on the key, the ID or the image).
pub fn dither(x: usize, y: usize) -> u32 {
    let mut v = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    v = v.wrapping_mul(0x297A_2D39);
    v ^= v >> 15;
    v >> 16
}

/// [`embed_coded`] with a weight per pixel and colour channel (experiment, `--embed-channel`
/// of the harness; `docs/reference/specification.md`, section 10): channel `c` of pixel `(x, y)` gets
/// `a_c · s_k` with `a_c = ⌊(gain · W_c + dither(x, y)) / 65536⌋` levels, added and clamped to
/// `[0, 255]`, where `W = weights[y * width + x]` is in 256ths and `gain` in 256ths of a
/// level. The three channels share the threshold, so equal weights give equal amplitudes.
/// With `W = (0, 0, 256)` and `gain = 256 · A` it is the blue embedding at `A`, with
/// `(256, 256, 256)` the luma one; other gains give fractions of a level.
#[allow(clippy::too_many_arguments)]
pub fn embed_channels(
    key: &Key,
    id: u32,
    code: Code,
    gain: u32,
    weights: &[[u32; 3]],
    chip: usize,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    assert!(channels >= 3, "the image needs a blue channel");
    assert!(chip >= 1, "the chip size must be at least 1");
    assert_eq!(pixels.len(), width * height * channels, "buffer size does not match the image");
    assert_eq!(weights.len(), width * height, "one weight triple per pixel");
    let s = signs_coded(key, id, code);
    for y in 0..height {
        for x in 0..width {
            let sk = s[position(x, y, chip)] as i64;
            let d = dither(x, y) as u64;
            for (c, &wc) in weights[y * width + x].iter().enumerate() {
                let a = ((gain as u64 * wc as u64 + d) >> 16).min(255) as i64;
                let i = (y * width + x) * channels + c;
                pixels[i] = (pixels[i] as i64 + sk * a).clamp(0, 255) as u8;
            }
        }
    }
}
