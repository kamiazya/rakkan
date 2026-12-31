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

use internals::{dither, embed_coded};
use rakkan_format::internals::{marked_channels, position, signs_coded};
use rakkan_format::{Code, InputError, Key, Level, Pattern};

#[doc(hidden)]
pub mod internals;

/// Adds the watermark for `id` at the default robustness level, [`Level::default`] (level
/// `L`, `docs/reference/specification.md`, section 16): the parity packet in the blue channel at
/// amplitude 1, one pixel per chip, `B' = clamp(B + s_k, 0, 255)` with
/// `s_k = (−1)^(b_k ⊕ g_k)`. The same as [`embed_level`] with [`Level::default`].
///
/// `pixels` holds `width * height` pixels of `channels` bytes each (3 for RGB, 4 for
/// RGBA), with blue at index 2. Other channels are not touched.
///
/// **That this returns does not mean that the mark can be read.** The image can be too small or
/// too detailed, a few IDs cannot be read or give a weak mark, and a second ID in an image that
/// is already marked with the same key and level usually destroys both marks. Embed in an unmarked image,
/// and read the ID back from the file you deliver
/// (`docs/how-to-guides/choose-a-level.md`, "Read back the file you deliver").
///
/// The plain packet at a given amplitude, without the parity code, is [`embed_with`] with
/// [`Pattern::default`].
///
/// # Panics
///
/// If `channels < 3`, if `pixels` does not hold `width * height * channels` bytes, or if the
/// image is not empty and `width` or `height` is `2³²` or more.
pub fn embed(key: &Key, id: u32, pixels: &mut [u8], width: usize, height: usize, channels: usize) {
    embed_level(key, id, Level::default(), pixels, width, height, channels)
}

/// The plain packet ([`Code::Plain`], spec sections 3 to 6) at `amplitude`, with a
/// chip size and channel: `A · s_k` is added to blue, or with [`Channel::Luma`] the same
/// `A · s_k` to R, G and B, each clamped to `[0, 255]`; alpha is not touched.
///
/// # Panics
///
/// For the same arguments as [`embed`], and if the chip size of `pattern` is 0.
///
/// [`Channel::Luma`]: rakkan_format::Channel::Luma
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
    embed_coded(
        key,
        id,
        Code::Plain,
        amplitude,
        pattern,
        pixels,
        width,
        height,
        channels,
    )
}

/// Adds the watermark for `id` at a robustness `level`: the packet of [`Level::code`] at
/// [`Level::amplitude`], with the chip size and channel of [`Level::pattern`]
/// (`docs/reference/specification.md`, section 16). `pixels`, and what to check afterwards, are
/// as in [`embed`].
///
/// # Panics
///
/// For the same arguments as [`embed`].
pub fn embed_level(
    key: &Key,
    id: u32,
    level: Level,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    embed_coded(
        key,
        id,
        level.code(),
        level.amplitude(),
        level.pattern(),
        pixels,
        width,
        height,
        channels,
    )
}

/// Adds the watermark for `id` with one strength for the whole image, which can be a fraction
/// of a level. The function allocates nothing.
///
/// `gain` is the strength in 256ths of a level: 256 is one level, 384 one and a half. Each
/// pixel gets `⌊(256 · gain + dither(x, y)) / 65536⌋ · s_k` levels, at most 255, in blue or,
/// with [`Channel::Luma`], in R, G and B, clamped to `[0, 255]`; the other channels are not
/// touched. `s_k` is the sign of the pattern at the pixel, `+1` or `−1`, and `dither(x, y)` a
/// fixed 16-bit hash of the coordinates that depends on nothing else. At `gain = 256 · A` every
/// amplitude is `A`: with the code and pattern of a level and its amplitude, the bytes are those
/// of [`embed_level`].
///
/// To embed at a level's pattern with another strength, pass [`Level::code`] and
/// [`Level::pattern`], and look for the mark with the detector of that level. A weaker mark is
/// lost more easily: the measurements of a level hold for its own amplitude,
/// [`Level::amplitude`], not for other gains.
///
/// [`Channel::Luma`]: rakkan_format::Channel::Luma
///
/// ```
/// use rakkan_format::{Key, Level};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let (width, height) = (64, 64);
/// let mut rgba = vec![128; width * height * 4];
/// let (code, pattern) = (Level::M.code(), Level::M.pattern());
/// // One and a half levels.
/// rakkan_embed::embed_uniform(&Key::poc(), 42, code, 384, pattern, &mut rgba, width, height, 4)?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Fails, without changing `pixels`, if `channels < 3`, if the chip size is 0, or if `pixels`
/// does not hold `width * height * channels` bytes.
#[allow(clippy::too_many_arguments)]
pub fn embed_uniform(
    key: &Key,
    id: u32,
    code: Code,
    gain: u32,
    pattern: Pattern,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) -> Result<(), InputError> {
    if channels < 3 {
        return Err(InputError::NoBlueChannel);
    }
    if pattern.chip == 0 {
        return Err(InputError::ZeroChip);
    }
    let expected = width
        .checked_mul(height)
        .and_then(|n| n.checked_mul(channels));
    if expected != Some(pixels.len()) {
        return Err(InputError::BufferSize);
    }
    let marked = marked_channels(pattern.channel);
    let weights = core::array::from_fn(|c| if marked.contains(&c) { 256 } else { 0 });
    let weight = |_| weights;
    add_weighted(
        key,
        id,
        code,
        gain,
        weight,
        pattern.chip,
        pixels,
        width,
        height,
        channels,
    );
    Ok(())
}

/// The loop of [`internals::embed_channels`] and [`embed_uniform`]; `weight(i)` is the weight of pixel
/// `i`. The callers check the arguments.
#[allow(clippy::too_many_arguments)]
fn add_weighted(
    key: &Key,
    id: u32,
    code: Code,
    gain: u32,
    weight: impl Fn(usize) -> [u32; 3],
    chip: usize,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    channels: usize,
) {
    let s = signs_coded(key, id, code);
    for y in 0..height {
        for x in 0..width {
            let sk = s[position(x, y, chip)] as i64;
            let d = dither(x, y) as u64;
            for (c, &wc) in weight(y * width + x).iter().enumerate() {
                let a = ((gain as u64 * wc as u64 + d) >> 16).min(255) as i64;
                let i = (y * width + x) * channels + c;
                pixels[i] = (pixels[i] as i64 + sk * a).clamp(0, 255) as u8;
            }
        }
    }
}
