//! The steps of the detection under the levels (prefilters, decoder, scale search,
//! synchronization), for the evaluation tools and the tests of this repository. Not part of
//! the public API: anything here may change or disappear at any time.
//!
//! The fields and methods of the public types that are hidden from the documentation (every
//! field of [`LevelDetector`](crate::LevelDetector); `dx`, `dy`, `scale` and `map` of
//! [`Passing`]; `magic_only`, `syndrome_weights`, `fair_coin_passes`, `empty`, `absorb` and
//! `drop_smooth` of [`Detection`]) are outside the public API in the same way.

use crate::{detect_values, detect_with, search, Detection, Passing};
use rakkan_format::{internals::packet_coded, Code, Key};

pub use crate::level::{detect_any_level_with_maps, detect_level_with_maps};
pub use crate::sync::{
    autocorrelation, detect_synced, drop_sublattices, estimate, estimate_homography, fft,
    harmonic_coverage, lattices, same_map, vote_bases, warp, warp_homography, Autocorrelation,
    Estimate, Homography, Lattices, Spectrum, Sync, Whiten, CORE_MIN_SCALE, IDENTITY,
};

/// Pairs of neighbouring tile positions (on the torus, 128 pairs) whose bits agree, for a
/// word with position `k = u + 8v` at bit `63 − k`: 128 for a constant word, 64 on average
/// for a random one. Smooth content reads a smooth sign pattern at every phase.
pub fn smoothness(x: u64) -> u32 {
    // Row v is a byte, u runs from its top bit.
    let across = (x << 1 & 0xFEFE_FEFE_FEFE_FEFE) | (x >> 7 & 0x0101_0101_0101_0101);
    128 - (x ^ across).count_ones() - (x ^ x.rotate_left(8)).count_ones()
}

/// `P(B(32, 1/2) ≤ w)`: the probability that at most `w` of 32 fair coins come up heads.
pub fn binomial32_cdf(w: u32) -> f64 {
    let mut c = 1u64; // C(32, i)
    let mut sum = 0u64;
    for i in 0..=w.min(32) as u64 {
        sum += c;
        c = c * (32 - i) / (i + 1);
    }
    sum as f64 / 4_294_967_296.0
}

/// The check bits of `bits` xor those of the packet of its ID bits under `code`: the head
/// mismatch in the upper 16 bits, the CRC mismatch in the lower 16. Zero exactly when
/// `bits` is a packet.
pub fn syndrome(bits: u64, code: Code) -> u32 {
    let s = bits ^ packet_coded((bits >> 16) as u32, code);
    ((s >> 48) as u32) << 16 | (s & 0xFFFF) as u32
}

/// A filter applied to the plane before the phase search of [`detect_with`], to suppress
/// image content that the tile mean leaves in the residual. The embedding is not affected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefilter {
    /// The plane as it is; [`detect_prefiltered`] then equals [`detect_with`].
    None,
    /// Each value minus the mean of the `8c × 8c` window `[x − 4c, x + 4c) × [y − 4c,
    /// y + 4c)` around it, cut at the image border. Away from the border, the window holds
    /// every tile position exactly `c²` times, so the pattern only shifts by a constant.
    HighPass,
    /// [`Prefilter::HighPass`] divided by `max(v, 1)`, where `v` is the variance of the
    /// plane over the same window: the Wiener estimate of a pattern of variance 1 in
    /// content of local variance `v − 1`, up to a constant factor. It weights flat areas
    /// above textured ones.
    Wiener,
}

impl Prefilter {
    pub fn name(self) -> &'static str {
        match self {
            Prefilter::None => "none",
            Prefilter::HighPass => "highpass",
            Prefilter::Wiener => "wiener",
        }
    }
}

/// The plane (`width * height` bytes, row-major) after `filter`, for chip size `chip`.
pub fn prefilter(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
) -> Vec<f64> {
    assert!(chip >= 1, "the chip size must be at least 1");
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    if plane.is_empty() {
        // One side can still be of any length, and the work below grows with each side.
        return Vec::new();
    }
    if filter == Prefilter::None {
        return plane.iter().map(|&b| b as f64).collect();
    }
    let mut out = Vec::with_capacity(width * height);
    filtered_rows(plane, width, height, chip, filter, |_, row| {
        out.extend_from_slice(row)
    });
    out
}

/// The rows of [`prefilter`] with [`Prefilter::HighPass`] or [`Prefilter::Wiener`], from the top:
/// `each` gets the index of the row and its values. It holds one row and the sums of the window.
pub(crate) fn filtered_rows(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
    mut each: impl FnMut(usize, &[f64]),
) {
    // The sums of the values and of their squares over the window, one pair per column. They
    // are integers, so moving the window by a row or a column is exact, and a window of fewer
    // than 2^37 pixels keeps them below 2^53, where the conversion to `f64` is exact too.
    let half = 4 * chip;
    let mut columns = vec![(0u64, 0u64); width];
    let mut out = vec![0f64; width];
    for y in 0..height {
        let (y0, y1) = (y.saturating_sub(half), (y + half).min(height));
        let entering = if y == 0 {
            0..y1
        } else {
            (y - 1 + half).min(height)..y1
        };
        for row in entering {
            for (c, &b) in columns.iter_mut().zip(&plane[row * width..]) {
                let b = b as u64;
                *c = (c.0 + b, c.1 + b * b);
            }
        }
        if y0 > 0 {
            for (c, &b) in columns.iter_mut().zip(&plane[(y0 - 1) * width..]) {
                let b = b as u64;
                *c = (c.0 - b, c.1 - b * b);
            }
        }
        let (mut s1, mut s2) = (0u64, 0u64);
        for c in &columns[..(half - 1).min(width)] {
            (s1, s2) = (s1 + c.0, s2 + c.1);
        }
        for (x, value) in out.iter_mut().enumerate() {
            let (x0, x1) = (x.saturating_sub(half), (x + half).min(width));
            if x + half <= width {
                let c = columns[x1 - 1];
                (s1, s2) = (s1 + c.0, s2 + c.1);
            }
            if x0 > 0 {
                let c = columns[x0 - 1];
                (s1, s2) = (s1 - c.0, s2 - c.1);
            }
            let n = ((x1 - x0) * (y1 - y0)) as f64;
            let mean = s1 as f64 / n;
            let r = plane[y * width + x] as f64 - mean;
            *value = match filter {
                Prefilter::Wiener => r / (s2 as f64 / n - mean * mean).max(1.0),
                _ => r,
            };
        }
        each(y, &out);
    }
}

/// [`detect_with`] on the plane after `filter`. With [`Prefilter::None`] it is
/// [`detect_with`].
pub fn detect_prefiltered(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
) -> Detection {
    if filter == Prefilter::None {
        return detect_with(key, plane, width, height, chip);
    }
    detect_values(
        key,
        &prefilter(plane, width, height, chip, filter),
        width,
        height,
        chip,
        None,
    )
}

/// [`detect_prefiltered`] with the check of `decoder` in place of the magic and CRC check
/// of section 6: each hypothesis's bits are corrected by [`Decoder::decode`] and pass if it
/// returns a packet.
pub fn detect_coded(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
    decoder: &Decoder,
) -> Detection {
    search(key, plane, width, height, chip, filter, Some(decoder))
}

/// Soft-decision correction of up to `max_errors` bits of a packet of [`Code`]
/// (`docs/reference/specification.md`, section 14).
///
/// Both codes are affine in the ID, so the 32 bits of [`Decoder::syndrome`] (head and CRC
/// bits against those recomputed from the ID bits) change by a fixed linear function of the
/// flipped bits. The decoder keeps the syndrome of every error pattern of weight up to
/// `max_errors`. Given the read bits and their `z_k`, it takes the patterns whose syndrome
/// cancels that of the bits, and among them the one with the smallest `Σ |z_k|` over the
/// flipped bits: the most likely pattern if the `z_k` are Gaussian with equal variance. A
/// tie between two patterns is rejected. With `max_errors = 0` the check equals that of
/// section 6 for [`Code::Plain`].
#[derive(Debug, Clone)]
pub struct Decoder {
    code: Code,
    max_errors: u32,
    /// `(syndrome, pattern)` for every pattern, sorted. Pattern bit `63 − k` flips payload
    /// bit `k`.
    pub(crate) table: Vec<(u32, u64)>,
    /// The distinct syndromes in `table`.
    accepted: usize,
}

impl Decoder {
    pub fn new(code: Code, max_errors: u32) -> Decoder {
        assert!(max_errors <= 4, "more than 4 corrections are not supported");
        let mut d = Decoder {
            code,
            max_errors,
            table: Vec::new(),
            accepted: 0,
        };
        let base = d.syndrome(0);
        let column: Vec<u32> = (0..64).map(|k| d.syndrome(1 << (63 - k)) ^ base).collect();
        fn extend(
            table: &mut Vec<(u32, u64)>,
            column: &[u32],
            from: usize,
            left: u32,
            s: u32,
            e: u64,
        ) {
            table.push((s, e));
            if left == 0 {
                return;
            }
            for k in from..64 {
                extend(
                    table,
                    column,
                    k + 1,
                    left - 1,
                    s ^ column[k],
                    e | 1 << (63 - k),
                );
            }
        }
        extend(&mut d.table, &column, 0, max_errors, 0, 0);
        d.table.sort_unstable();
        d.accepted = 1 + d.table.windows(2).filter(|p| p[0].0 != p[1].0).count();
        d
    }

    pub fn code(&self) -> Code {
        self.code
    }

    pub fn max_errors(&self) -> u32 {
        self.max_errors
    }

    /// The number of distinct syndromes the decoder accepts. If the 64 read bits were
    /// independent fair coins, one hypothesis would pass with probability
    /// `syndromes() · 2⁻³²`; without correction this is 1, the `2⁻³²` of section 6.
    pub fn syndromes(&self) -> usize {
        self.accepted
    }

    /// The head and CRC bits of `bits` xor those of the packet of its ID bits: the head
    /// mismatch in the upper 16 bits, the CRC mismatch in the lower 16. Zero exactly when
    /// `bits` is a packet.
    pub fn syndrome(&self, bits: u64) -> u32 {
        syndrome(bits, self.code)
    }

    /// The packet nearest to `bits` within `max_errors` flips, weighting each flip of
    /// payload bit `k` by `|z[k]|`, and the flipped bits; `None` if there is none or two
    /// are equally near.
    ///
    /// The Lean model `decode`, without the `|z[k]|`, and its theorems are in
    /// `formal/README.md`.
    pub fn decode(&self, bits: u64, z: &[f64; 64]) -> Option<(u64, u64)> {
        let s = self.syndrome(bits);
        let start = self.table.partition_point(|&(t, _)| t < s);
        let mut best: Option<(f64, u64)> = None;
        let mut tied = false;
        for &(t, e) in &self.table[start..] {
            if t != s {
                break;
            }
            let cost: f64 = (0..64)
                .filter(|k| e >> (63 - k) & 1 == 1)
                .map(|k| z[k].abs())
                .sum();
            match best {
                Some((c, _)) if cost > c => {}
                Some((c, _)) if cost == c => tied = true,
                _ => {
                    best = Some((cost, e));
                    tied = false;
                }
            }
        }
        let (_, e) = best.filter(|_| !tied)?;
        let codeword = bits ^ e;
        debug_assert_eq!(self.syndrome(codeword), 0);
        Some((codeword, e))
    }
}

/// Bilinear resampling of a plane (`width * height` bytes, row-major) to `out_w × out_h`,
/// rounded to the nearest level. Pixel centres are aligned: output pixel `x` samples the
/// input at `(x + 0.5) · width / out_w − 0.5`, clamped to the image.
pub fn resample(plane: &[u8], width: usize, height: usize, out_w: usize, out_h: usize) -> Vec<u8> {
    assert!(width >= 1 && height >= 1, "the image must not be empty");
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    // Source index pairs and the weight of the second, per output column or row.
    let taps = |n_in: usize, n_out: usize| -> Vec<(usize, usize, f64)> {
        (0..n_out)
            .map(|i| {
                let t = ((i as f64 + 0.5) * n_in as f64 / n_out as f64 - 0.5)
                    .clamp(0.0, (n_in - 1) as f64);
                let i0 = t.floor() as usize;
                (i0, (i0 + 1).min(n_in - 1), t - i0 as f64)
            })
            .collect()
    };
    let (xs, ys) = (taps(width, out_w), taps(height, out_h));
    let mut out = Vec::with_capacity(out_w * out_h);
    for &(y0, y1, fy) in &ys {
        let (r0, r1) = (&plane[y0 * width..][..width], &plane[y1 * width..][..width]);
        for &(x0, x1, fx) in &xs {
            let top = r0[x0] as f64 * (1.0 - fx) + r0[x1] as f64 * fx;
            let bottom = r1[x0] as f64 * (1.0 - fx) + r1[x1] as f64 * fx;
            out.push((top * (1.0 - fy) + bottom * fy).round() as u8);
        }
    }
    out
}

/// A passing hypothesis at the phase `(dx, dy)`, without a scale search or a map.
/// [`Passing`] is `#[non_exhaustive]`, so the evaluation tools and the tests build it here.
pub fn passing((dx, dy): (usize, usize), id: u32, z_min: f64, corrected: u32) -> Passing {
    Passing {
        dx,
        dy,
        id,
        z_min,
        scale: 1.0,
        corrected,
        map: IDENTITY,
    }
}

/// [`detect_with`] under several scale hypotheses, for an image that was resized by an
/// unknown factor.
///
/// For each `scale`, the plane is resampled to `round(width / scale) × round(height /
/// scale)` with [`resample`], the size it had if it was scaled by `scale`, and all
/// `(8 · chip)²` phases are searched there; a scale that leaves the size unchanged uses the
/// plane as it is. Counts are summed over the scales and each passing hypothesis records
/// its scale, so [`Detection::decide`] applies unchanged to all
/// `scales.len() · (8 · chip)²` hypotheses.
pub fn detect_scaled(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    scales: &[f64],
) -> Detection {
    detect_scaled_with(
        key,
        plane,
        width,
        height,
        chip,
        scales,
        Prefilter::None,
        None,
        None,
    )
    .0
}

/// The phase search of [`detect_coded`] (or of [`detect_prefiltered`] without a decoder),
/// with `filter`, and, with `sync`, the synchronization of [`Sync`], under each scale
/// hypothesis of [`detect_scaled`]: for each `scale` the plane is resampled to
/// `round(width / scale) × round(height / scale)` (a scale that leaves the size unchanged
/// uses the plane as it is), and the whole search, including the prefilter and the lattice
/// estimate, runs on the result. Counts are summed over the scales and each passing
/// hypothesis records its scale (and its map), so [`Detection::decide`] and
/// [`Detection::p_value`] apply unchanged to all `scales.len() · (1 + maps) · (8 · chip)²`
/// hypotheses. Returns the detection and the estimated maps of every scale, in the order of
/// `scales`. With `filter` [`Prefilter::None`] and no `sync` it equals [`detect_scaled`].
#[allow(clippy::too_many_arguments)]
pub fn detect_scaled_with(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    scales: &[f64],
    filter: Prefilter,
    decoder: Option<&Decoder>,
    sync: Option<&Sync>,
) -> (Detection, Vec<Estimate>) {
    let mut d = Detection::empty();
    let mut estimates = Vec::new();
    for &scale in scales {
        assert!(
            scale > 0.0 && scale.is_finite(),
            "a scale must be positive and finite"
        );
        let (w, h) = (
            (width as f64 / scale).round() as usize,
            (height as f64 / scale).round() as usize,
        );
        let resampled;
        let (p, w, h) = if (w, h) == (width, height) {
            (plane, width, height)
        } else {
            resampled = resample(plane, width, height, w, h);
            (&resampled[..], w, h)
        };
        let (found, e) = match sync {
            Some(sync) => detect_synced(key, p, w, h, chip, filter, decoder, sync),
            None => (search(key, p, w, h, chip, filter, decoder), Vec::new()),
        };
        d.absorb(found, |q| Passing { scale, ..q });
        estimates.extend(e);
    }
    (d, estimates)
}
