//! Boundary tests of the embedding: zero dimensions, buffer sizes whose product overflows
//! `usize`, unsupported channel counts and chip sizes, saturation of the chip size and of
//! the amplitude, and the byte offsets of the word function that the GPU program uses. Every
//! buffer here is small or empty; no test allocates an image of the sizes it names.
// The extreme sizes below are `usize` constants of 64-bit targets, such as `1 << 63`.
#![cfg(target_pointer_width = "64")]

use rakkan_embed::internals::{
    dither, embed_amplitudes, embed_channels, embed_coded, embed_masked, local_variance,
    masked_amplitude, texture_amplitudes, Masking,
};
use rakkan_format::internals::{position, signs_coded};
use rakkan_format::{Channel, Code, Key, Level, Pattern};
use rakkan_kernels::image::tile_pattern::{tile_pattern_masked_pixel, tile_pattern_masked_word};

/// The message of the panic of `f`; fails if `f` returns.
fn panic_message(f: impl FnOnce()) -> String {
    let e =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).expect_err("expected a panic");
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

/// A named call of a function under test.
type Call = (&'static str, Box<dyn FnOnce()>);

const MASKING: Masking = Masking { knee: 29, max: 8 };

/// Runs each embedding function on `pixels` with the given geometry: `embed_coded`,
/// `embed_masked`, `embed_amplitudes` and `embed_channels`, the last two with one amplitude
/// or weight triple per pixel when `width * height` fits in `usize`, and none otherwise.
fn each_embedding(
    pixels: &[u8],
    width: usize,
    height: usize,
    channels: usize,
    chip: usize,
) -> Vec<Call> {
    let key = Key::poc();
    let n = width.checked_mul(height).unwrap_or(0);
    let pattern = Pattern {
        chip,
        channel: Channel::Luma,
    };
    let (a, b, c, d) = (
        pixels.to_vec(),
        pixels.to_vec(),
        pixels.to_vec(),
        pixels.to_vec(),
    );
    vec![
        (
            "embed_coded",
            Box::new(move || {
                embed_coded(
                    &key,
                    7,
                    Code::Parity,
                    3,
                    pattern,
                    &mut { a },
                    width,
                    height,
                    channels,
                )
            }),
        ),
        (
            "embed_masked",
            Box::new(move || {
                embed_masked(
                    &key,
                    7,
                    40,
                    MASKING,
                    pattern,
                    &mut { b },
                    width,
                    height,
                    channels,
                )
            }),
        ),
        (
            "embed_amplitudes",
            Box::new(move || {
                embed_amplitudes(
                    &key,
                    7,
                    Code::Parity,
                    &vec![3; n],
                    pattern,
                    &mut { c },
                    width,
                    height,
                    channels,
                )
            }),
        ),
        (
            "embed_channels",
            Box::new(move || {
                embed_channels(
                    &key,
                    7,
                    Code::Parity,
                    768,
                    &vec![[256; 3]; n],
                    chip,
                    &mut { d },
                    width,
                    height,
                    channels,
                )
            }),
        ),
    ]
}

/// An image with no pixel (a width or a height of 0, with 3 to 5 bytes per pixel) and an
/// empty buffer is accepted by every embedding function, also with a width of `2³²` and
/// more, for which `embed_coded` checks the `u32` coordinate limit only when the image is not
/// empty. `embed_coded` returns at once for any height; the other three visit every row, so
/// they are not called here with a huge height and a width of 0.
#[test]
fn images_without_pixels_are_accepted() {
    for (width, height) in [(0, 0), (0, 5), (5, 0), (1 << 32, 0), (usize::MAX, 0)] {
        for channels in [3, 4, 5] {
            for (_, f) in each_embedding(&[], width, height, channels, 1) {
                f();
            }
        }
    }
    for (width, height) in [(0, 1 << 32), (0, usize::MAX), (1 << 32, 0), (usize::MAX, 0)] {
        let mut empty: Vec<u8> = Vec::new();
        let pattern = Pattern {
            chip: usize::MAX,
            channel: Channel::Blue,
        };
        embed_coded(
            &Key::poc(),
            7,
            Code::Parity,
            255,
            pattern,
            &mut empty,
            width,
            height,
            4,
        );
        assert!(empty.is_empty());
    }
    assert!(texture_amplitudes(&[], 0, 9, 40, MASKING).is_empty());
    assert!(texture_amplitudes(&[], 9, 0, 40, MASKING).is_empty());
}

/// Fewer than 3 bytes per pixel (no blue channel) and a chip size of 0 are rejected by
/// every embedding function before it reads the buffer, also for an empty image.
#[test]
fn missing_blue_channel_and_zero_chip_are_rejected() {
    for channels in [0, 1, 2] {
        for (width, height) in [(0, 0), (2, 1)] {
            let pixels = vec![9u8; width * height * channels];
            for (name, f) in each_embedding(&pixels, width, height, channels, 1) {
                assert_eq!(
                    panic_message(f),
                    "the image needs a blue channel",
                    "{name}, {channels} channels"
                );
            }
        }
    }
    for (width, height) in [(0, 0), (2, 1)] {
        let pixels = vec![9u8; width * height * 3];
        for (name, f) in each_embedding(&pixels, width, height, 3, 0) {
            assert_eq!(
                panic_message(f),
                "the chip size must be at least 1",
                "{name}"
            );
        }
    }
}

/// `embed_masked` takes a knee in `1..=255` only, the range in which its products fit in
/// `u32`.
#[test]
fn masked_embedding_rejects_a_knee_outside_its_range() {
    for knee in [0, 256, u32::MAX] {
        let m = panic_message(|| {
            embed_masked(
                &Key::poc(),
                7,
                40,
                Masking { knee, max: 8 },
                Pattern::default(),
                &mut [0; 3],
                1,
                1,
                3,
            )
        });
        assert_eq!(m, "the knee must be in 1..=255", "knee {knee}");
    }
}

/// A buffer one byte short or long, and a `width · height · channels` that overflows
/// `usize` (with an empty or a 6-byte buffer, the size the product wraps to for
/// `(2⁶³ + 1) · 2 · 3`), are both a buffer that does not match the image, reported before
/// any pixel is written.
#[test]
fn buffer_sizes_that_do_not_match_or_overflow_are_rejected() {
    let mismatched = [((4, 3, 3), 35), ((4, 3, 3), 37), ((4, 3, 4), 0)];
    let overflowing = [
        ((usize::MAX, 2, 3), 0),
        ((2, usize::MAX, 3), 0),
        ((1 << 62, 4, 4), 0),
        ((1 << 63, 2, 3), 0),
        (((1 << 63) + 1, 2, 3), 6),
        ((1 << 32, 1 << 32, 3), 0),
        ((3, 1, usize::MAX), 0),
    ];
    for ((width, height, channels), len) in mismatched.into_iter().chain(overflowing) {
        let pixels: Vec<u8> = (0..len).map(|i| i as u8).collect();
        for (name, f) in each_embedding(&pixels, width, height, channels, 1) {
            let m = panic_message(f);
            assert!(
                m.contains("buffer size does not match the image"),
                "{name}, {width} x {height} x {channels}, {len} bytes: {m}"
            );
        }
    }
}

/// The per-pixel inputs of `embed_amplitudes` and `embed_channels` must match the number of
/// pixels; the pixel buffer is checked first.
#[test]
fn per_pixel_inputs_must_match_the_number_of_pixels() {
    let key = Key::poc();
    let mut img = vec![100u8; 2 * 2 * 3];
    for n in [0, 3, 5] {
        let m = panic_message(|| {
            embed_amplitudes(
                &key,
                7,
                Code::Parity,
                &vec![1; n],
                Pattern::default(),
                &mut img,
                2,
                2,
                3,
            )
        });
        assert!(m.contains("one amplitude per pixel"), "{n}: {m}");
        let m = panic_message(|| {
            embed_channels(
                &key,
                7,
                Code::Parity,
                256,
                &vec![[256; 3]; n],
                1,
                &mut img,
                2,
                2,
                3,
            )
        });
        assert!(m.contains("one weight triple per pixel"), "{n}: {m}");
    }
    // Both wrong: the pixel buffer is reported, not the per-pixel input.
    let mut short = vec![100u8; 11];
    let m = panic_message(|| {
        embed_amplitudes(
            &key,
            7,
            Code::Parity,
            &[1; 3],
            Pattern::default(),
            &mut short,
            2,
            2,
            3,
        )
    });
    assert!(
        m.contains("buffer size does not match the image"),
        "amplitudes: {m}"
    );
    let m = panic_message(|| {
        embed_channels(
            &key,
            7,
            Code::Parity,
            256,
            &[[256; 3]; 3],
            1,
            &mut short,
            2,
            2,
            3,
        )
    });
    assert!(
        m.contains("buffer size does not match the image"),
        "channels: {m}"
    );
    assert_eq!(short, vec![100u8; 11], "nothing was written");
    assert_eq!(img, vec![100u8; 12], "nothing was written");
}

/// A chip size at or above both dimensions puts every pixel in tile position 0, whether it
/// fits in `u32` or not: `embed_coded` saturates it to `u32::MAX` for the generated
/// function, which is exact because every coordinate is below `2³²`, and gives what the
/// `usize` arithmetic of `embed_amplitudes` gives with the same amplitude everywhere.
#[test]
fn chip_sizes_beyond_u32_saturate_exactly() {
    let key = Key::poc();
    let (w, h, channels) = (13, 6, 4);
    let img: Vec<u8> = (0..w * h * channels)
        .map(|i| (i * 37 % 256) as u8)
        .collect();
    for channel in [Channel::Blue, Channel::Luma] {
        let run = |chip: usize| {
            let mut out = img.clone();
            embed_coded(
                &key,
                0xC0FFEE,
                Code::Parity,
                9,
                Pattern { chip, channel },
                &mut out,
                w,
                h,
                channels,
            );
            out
        };
        let reference = run(13);
        assert_ne!(reference, img);
        for chip in [
            14,
            u32::MAX as usize - 1,
            u32::MAX as usize,
            1 << 32,
            usize::MAX,
        ] {
            assert_eq!(run(chip), reference, "chip {chip}");
            assert_eq!(position(w - 1, h - 1, chip), 0);
            let mut by_amplitudes = img.clone();
            embed_amplitudes(
                &key,
                0xC0FFEE,
                Code::Parity,
                &vec![9; w * h],
                Pattern { chip, channel },
                &mut by_amplitudes,
                w,
                h,
                channels,
            );
            assert_eq!(by_amplitudes, reference, "embed_amplitudes, chip {chip}");
        }
    }
}

/// The largest gain and weights of `embed_channels` (`u32::MAX`, a product of almost `2⁶⁴`)
/// saturate the amplitude at 255, so every colour byte becomes 0 or 255 by its sign, and the
/// fourth byte is not touched.
#[test]
fn channel_amplitudes_saturate_at_255() {
    let key = Key::poc();
    let (w, h) = (16, 9);
    let img: Vec<u8> = (0..w * h * 4).map(|i| (i * 11 % 256) as u8).collect();
    let mut out = img.clone();
    embed_channels(
        &key,
        5,
        Code::Parity,
        u32::MAX,
        &vec![[u32::MAX; 3]; w * h],
        1,
        &mut out,
        w,
        h,
        4,
    );
    let s = signs_coded(&key, 5, Code::Parity);
    for y in 0..h {
        for x in 0..w {
            let p = &out[(y * w + x) * 4..][..4];
            let want = if s[position(x, y, 1)] > 0 { 255 } else { 0 };
            assert_eq!(p[..3], [want; 3], "({x}, {y})");
            assert_eq!(p[3], img[(y * w + x) * 4 + 3]);
        }
    }
}

/// The integer bounds of texture masking at the corners of their domain: the variance of a
/// 7 × 7 window of bytes is at most `⌊255² / 4⌋ = 16,256` (here the largest one, 24 or 25
/// values at 0 and the rest at 255, and a constant window), and `masked_amplitude` is the
/// closed form, computed in `u64`, at the largest gain, variance and knee, where its `u32`
/// products are largest.
#[test]
fn texture_masking_stays_within_its_integer_bounds() {
    let checker: Vec<u8> = (0..49).map(|i| if i % 2 == 0 { 255 } else { 0 }).collect();
    let v = local_variance(&checker, 7, 7, 3, 3);
    assert_eq!(v, (49 * 25 * 65_025 - (25u32 * 255).pow(2)) / 2401);
    assert!(v <= 16_256);
    assert_eq!(local_variance(&[255; 49], 7, 7, 3, 3), 0);
    // A 1 × 1 plane: every coordinate of the window is clamped to the one pixel.
    assert_eq!(local_variance(&[200], 1, 1, 0, 0), 0);
    for knee in [1u32, 255] {
        for variance in [0u32, 16_249, 16_256] {
            for max in [0u8, 255] {
                let rhs = 255u64 * 255 * (variance + knee) as u64;
                let want = (rhs / (256 * knee as u64)).isqrt().min(max as u64);
                assert_eq!(
                    masked_amplitude(255, variance, Masking { knee, max }) as u64,
                    want,
                    "knee {knee} v {variance} max {max}"
                );
            }
        }
    }
}

/// The rounding threshold of `embed_channels` is a 16-bit value at every coordinate,
/// including the largest ones.
#[test]
fn the_rounding_threshold_has_16_bits_at_extreme_coordinates() {
    for (x, y) in [
        (0, 0),
        (u32::MAX as usize, 0),
        (0, u32::MAX as usize),
        (usize::MAX, usize::MAX),
        (1 << 32, 1 << 40),
    ] {
        assert!(dither(x, y) < 65_536, "({x}, {y})");
    }
}

/// The byte offsets of the GPU embedding (`rakkan-gpu` and `shaders/embed.wesl`): the
/// generated word function takes a word index `w` and computes the byte offset `4w + j`
/// modulo `2³²`. The host accepts images below `2³¹` bytes, so every offset it uses is
/// exact, and there the word function gives, byte for byte, what the per-pixel function of
/// the CPU embedding gives at the pixel of that offset, here at offsets just below `2³¹`
/// and `2³²` for 3, 4 and 5 bytes per pixel and odd widths. At `w = 2³⁰` the offset wraps to
/// 0, which is why the host bounds the size.
#[test]
fn word_offsets_are_exact_below_two_to_the_32() {
    let (g0, g1) = (0x5b8e_e2c9, 0x4164_8457);
    let word = 0xA1B2_C3D4u32;
    for channels in [3u32, 4, 5] {
        for width in [1u32, 4097, 65_535, 1 << 20] {
            for chip in [1u32, 4, 9] {
                for mask in [0b100u32, 0b111] {
                    let last = [(1u64 << 31) - 1, (1u64 << 32) - 1];
                    for b in last.iter().flat_map(|&e| (e - 40)..=e) {
                        let (w, j) = ((b / 4) as u32, (b % 4) as u32);
                        let (pixel, lane) = (b / channels as u64, (b % channels as u64) as u32);
                        let (x, y) = ((pixel % width as u64) as u32, (pixel / width as u64) as u32);
                        let got = tile_pattern_masked_word(
                            g0, g1, w, channels, mask, width, chip, 7, word,
                        ) >> (8 * j)
                            & 255;
                        let expected = if lane < 4 {
                            let pixel_word = (word >> (8 * j) & 255) << (8 * lane);
                            tile_pattern_masked_pixel(g0, g1, x, y, mask, chip, 7, pixel_word)
                                >> (8 * lane)
                                & 255
                        } else {
                            word >> (8 * j) & 255
                        };
                        assert_eq!(got, expected, "offset {b}, {channels} channels, width {width}, chip {chip}, mask {mask:#b}");
                    }
                }
            }
        }
    }
    for w in [0u32, 1, 12_345] {
        assert_eq!(
            tile_pattern_masked_word(g0, g1, w + (1 << 30), 3, 0b111, 4097, 1, 7, word),
            tile_pattern_masked_word(g0, g1, w, 3, 0b111, 4097, 1, 7, word),
            "word {w}"
        );
    }
}

/// The least PSNR that `docs/how-to-guides/choose-a-level.md` and `docs/reference/formats.md`
/// give for each level holds for plain images of every grey value, and is reached to within
/// 0.1 dB where no value is clamped, so the documents do not promise less than they could.
#[test]
fn the_psnr_of_the_levels_is_at_least_the_documented_one() {
    let (width, height) = (64, 64);
    for (level, documented) in [(Level::L, 52.9), (Level::M, 42.1), (Level::H, 36.0)] {
        for grey in 0..=255u8 {
            let mut pixels = vec![grey; width * height * 3];
            rakkan_embed::embed_level(&Key::poc(), 42, level, &mut pixels, width, height, 3);
            let squares: f64 = pixels
                .iter()
                .map(|&v| (f64::from(v) - f64::from(grey)).powi(2))
                .sum();
            let psnr = 10.0 * (255.0 * 255.0 * pixels.len() as f64 / squares).log10();
            assert!(psnr >= documented, "{level:?}, {grey}: {psnr} dB");
            if (4..=251).contains(&grey) {
                assert!(psnr < documented + 0.1, "{level:?}, {grey}: {psnr} dB");
            }
        }
    }
}
