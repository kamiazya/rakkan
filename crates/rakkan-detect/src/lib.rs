//! Detector of the rakkan PoC watermark, as specified in `docs/reference/specification.md`: it searches
//! the tile phases of a plane for the packet of `rakkan-format`, optionally after a
//! prefilter, under several scale hypotheses, or after undoing a linear map estimated from
//! the tile lattice, also at a named robustness level or without knowing the level. It does
//! not depend on the embedding.
//!
//! This crate's own code is all hand-written: floating-point code, and the integer syndromes
//! and error patterns of the packet codes (`syndrome`, `Decoder`), which build on the packet
//! and CRC of `rakkan-format`; see `PROVENANCE.md`.

use rakkan_format::{packet_coded, payload_crc, Code, Key, Level, MAGIC, TILE};

/// Re-exported from `rakkan-format`, where [`rakkan_format::Channel::plane`] uses it.
pub use rakkan_format::blue_plane;

mod sync;
pub use sync::{
    autocorrelation, autocorrelation_with, detect_synced, drop_sublattices, estimate,
    estimate_homography, fft, harmonic_coverage, lattices, same_map, vote_bases, warp,
    warp_homography, Autocorrelation, Estimate, Homography, Lattices, Spectrum, Sync, Whiten,
    CORE_MIN_SCALE, IDENTITY, MAX_FIT_RMS, MIN_SCORE, WHITEN, WIDE_MIN_SCALE,
};

mod level;
pub use level::{any_level_detectors, detect_any_level, LevelDetector};

/// One phase hypothesis that passed the magic and CRC check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passing {
    pub dx: usize,
    pub dy: usize,
    pub id: u32,
    /// `min_k |z_k|` of this hypothesis.
    pub z_min: f64,
    /// The scale hypothesis (see [`detect_scaled`]); 1 without a scale search. `dx` and
    /// `dy` are offsets in the plane resampled for this scale.
    pub scale: f64,
    /// Bits flipped by the [`Decoder`] before the check; 0 without one. `z_min` is then
    /// taken over the bits that were not flipped.
    pub corrected: u32,
    /// The map undone before the search (see [`detect_synced`]); [`IDENTITY`] without
    /// synchronization. `dx` and `dy` are then offsets in the resampled plane.
    pub map: [f64; 4],
}

/// The three possible results of detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Detected(u32),
    Unknown,
    NotDetected,
}

/// Everything the detector found, so that the decision can be recomputed for any `τ`.
#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    /// Hypotheses (out of `64 · chip²`) that were decodable.
    pub decodable: usize,
    /// Decodable hypotheses whose 16 magic bits matched.
    pub magic_only: usize,
    /// Hypotheses that passed both magic and CRC.
    pub passing: Vec<Passing>,
    /// `syndrome_weights[w]`: decodable hypotheses whose 32 check bits (head and CRC)
    /// disagree in `w` places with those recomputed from their read ID bits, before any
    /// correction. If the read bits were independent fair coins, `w` would follow the
    /// binomial distribution `B(32, 1/2)` (section 6, "p-value").
    pub syndrome_weights: [usize; 33],
    /// The sum over the decodable hypotheses of the probability that one passes if its read
    /// bits were independent fair coins: `N_t · 2⁻³²` each, with `N_t` the syndromes its
    /// check accepts (1 without correction). The expected number of false passes under that
    /// model.
    pub fair_coin_passes: f64,
}

impl Detection {
    /// A detection that searched nothing.
    pub fn empty() -> Detection {
        Detection {
            decodable: 0,
            magic_only: 0,
            passing: Vec::new(),
            syndrome_weights: [0; 33],
            fair_coin_passes: 0.0,
        }
    }

    /// Adds the counts and the passing hypotheses of `other`, as for one search over the
    /// hypotheses of both.
    pub fn absorb(&mut self, other: Detection, mut each: impl FnMut(Passing) -> Passing) {
        self.decodable += other.decodable;
        self.magic_only += other.magic_only;
        self.passing
            .extend(other.passing.into_iter().map(&mut each));
        for (a, b) in self.syndrome_weights.iter_mut().zip(other.syndrome_weights) {
            *a += b;
        }
        self.fair_coin_passes += other.fair_coin_passes;
    }

    /// The smallest syndrome weight among the decodable hypotheses; `None` if there is none.
    pub fn min_syndrome_weight(&self) -> Option<u32> {
        self.syndrome_weights
            .iter()
            .position(|&n| n > 0)
            .map(|w| w as u32)
    }

    /// A p-value for this detection: an upper bound on the probability that an image
    /// without this key's mark gives a result at least as extreme, if the bits read at each
    /// hypothesis are independent fair coins (section 6, "p-value").
    ///
    /// The event is "some hypothesis passes" when one did, and "some hypothesis passes or
    /// has a syndrome weight at most the smallest observed" when none did. The probability
    /// is bounded by the union over the hypotheses, which holds however the hypotheses
    /// depend on each other: [`Detection::fair_coin_passes`] plus, without a pass,
    /// `decodable · P(B(32, 1/2) ≤ w_min)`. It does not use `Z_min`. 1 when nothing was
    /// decodable.
    pub fn p_value(&self) -> f64 {
        let Some(w) = self.min_syndrome_weight() else {
            return 1.0;
        };
        let tail = if self.passing.is_empty() {
            self.decodable as f64 * binomial32_cdf(w)
        } else {
            0.0
        };
        (self.fair_coin_passes + tail).min(1.0)
    }

    /// Applies the decision rule of the spec (section 6) with threshold `tau`.
    pub fn decide(&self, tau: f64) -> Decision {
        let Some(first) = self.passing.first() else {
            return if self.decodable > 0 {
                Decision::NotDetected
            } else {
                Decision::Unknown
            };
        };
        if self.passing.iter().any(|p| p.id != first.id) {
            return Decision::Unknown;
        }
        if self.best().is_some_and(|b| b.z_min >= tau) {
            Decision::Detected(first.id)
        } else {
            Decision::Unknown
        }
    }

    /// The passing hypothesis with the largest `Z_min`.
    pub fn best(&self) -> Option<&Passing> {
        self.passing
            .iter()
            .max_by(|a, b| a.z_min.total_cmp(&b.z_min))
    }

    /// Experiment option, off unless called (`docs/contributing/results/2026-12-04-smooth-packets.md`): removes
    /// the passing hypotheses whose packet under `code`, xor the key's chips, has
    /// [`smoothness`] at least `min`, and returns them. It only removes passes, so the
    /// hypotheses searched and [`Detection::fair_coin_passes`] are unchanged. It looks at the
    /// decoded packet only after it passed, like the CRC, and is meant to go with an issuer
    /// that never issues those IDs.
    pub fn drop_smooth(&mut self, key: &Key, code: Code, min: u32) -> Vec<Passing> {
        let g = (key.g0 as u64) << 32 | key.g1 as u64;
        let (dropped, kept) = self
            .passing
            .drain(..)
            .partition(|p| smoothness(packet_coded(p.id, code) ^ g) >= min);
        self.passing = kept;
        dropped
    }
}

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

/// Decoded bits and `Z_min` of one phase hypothesis, or `None` if it is undecodable.
///
/// `sums` is a `width × height` grid of chip-block sums (each the sum of `chip²` pixels),
/// and `(dx, dy)` is the tile phase on that grid, in chips. A residual is the block mean
/// minus the tile mean; for `chip = 1` this is the pixel value minus the tile mean.
fn decode_phase<T: Copy + Into<f64>>(
    key: &Key,
    sums: &[T],
    width: usize,
    height: usize,
    dx: usize,
    dy: usize,
    chip: usize,
) -> Option<(u64, f64, [f64; 64])> {
    let nx = width.saturating_sub(dx) / TILE;
    let ny = height.saturating_sub(dy) / TILE;
    let n = nx * ny;
    if n < 2 {
        return None;
    }
    let block = (chip * chip) as f64;
    let mut sum = [0f64; 64];
    let mut sum_sq = [0f64; 64];
    let mut tile = [0f64; 64];
    for ty in 0..ny {
        for tx in 0..nx {
            let (x0, y0) = (dx + tx * TILE, dy + ty * TILE);
            let mut total = 0f64;
            for v in 0..TILE {
                let row = (y0 + v) * width + x0;
                for u in 0..TILE {
                    let b: f64 = sums[row + u].into();
                    tile[u + TILE * v] = b / block;
                    total += b;
                }
            }
            let mean = total / (64.0 * block);
            for k in 0..64 {
                let r = tile[k] - mean;
                sum[k] += r;
                sum_sq[k] += r * r;
            }
        }
    }
    let nf = n as f64;
    let mut bits = 0u64;
    let mut z_min = f64::INFINITY;
    let mut zs = [0f64; 64];
    for k in 0..64 {
        let mean = sum[k] / nf;
        let var = ((sum_sq[k] - sum[k] * mean) / (nf - 1.0)).max(0.0);
        let sigma = var.sqrt() / nf.sqrt();
        let c = if key.chip(k) == 0 { mean } else { -mean };
        if sigma == 0.0 || c == 0.0 {
            return None;
        }
        let z = c / sigma;
        zs[k] = z;
        if z < 0.0 {
            bits |= 1 << (63 - k);
        }
        z_min = z_min.min(z.abs());
    }
    Some((bits, z_min, zs))
}

/// Detection at the default robustness level, [`Level::default`] (level `L`,
/// `docs/reference/specification.md`, section 16), on an interleaved 8-bit image (`channels` bytes per
/// pixel, R, G, B first): the 64 phases of the blue plane after the `wiener` prefilter,
/// checked against the parity packet without correction. The same as
/// [`LevelDetector::detect`] of [`Level::default`], without the (empty) estimated maps.
///
/// The plain packet in the blue plane without a prefilter is read by [`detect_with`] on
/// [`blue_plane`] with chip size 1.
///
/// The memory it needs and the arguments it panics on are those of [`LevelDetector::detect`].
pub fn detect(key: &Key, pixels: &[u8], width: usize, height: usize, channels: usize) -> Detection {
    LevelDetector::new(Level::default())
        .detect(key, pixels, width, height, channels)
        .0
}

/// Searches all `(8 · chip)²` phases of a plane (`width * height` bytes, row-major) for the
/// plain packet ([`Code::Plain`], the check of section 6), without a prefilter (spec sections
/// 3 to 6), for a pattern with the given chip size.
///
/// A phase `(dx, dy)` in `[0, 8 · chip)²` is split into a sub-chip offset
/// `(dx mod chip, dy mod chip)` and a tile phase `(⌊dx / chip⌋, ⌊dy / chip⌋)` in chips. For
/// each sub-chip offset the plane is summed into `chip × chip` blocks once, and the 64
/// tile phases are searched on that grid, so every offset is covered.
pub fn detect_with(key: &Key, plane: &[u8], width: usize, height: usize, chip: usize) -> Detection {
    detect_values(key, plane, width, height, chip, None)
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
    // The sums of the values and of their squares over the window, one pair per column. They
    // are integers, so moving the window by a row or a column is exact, and a window of fewer
    // than 2^37 pixels keeps them below 2^53, where the conversion to `f64` is exact too.
    let half = 4 * chip;
    let mut columns = vec![(0u64, 0u64); width];
    let mut out = Vec::with_capacity(width * height);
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
        for x in 0..width {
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
            out.push(match filter {
                Prefilter::Wiener => r / (s2 as f64 / n - mean * mean).max(1.0),
                _ => r,
            });
        }
    }
    out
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
    table: Vec<(u32, u64)>,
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

/// `Z_min` after correction: the smallest `|z_k|` over the payload bits that were not
/// flipped (section 14). The flipped bits were read wrong, so their `|z_k|` says nothing
/// about how reliably the packet was read.
fn z_min_unflipped(zs: &[f64; 64], flipped: u64) -> f64 {
    (0..64)
        .filter(|k| flipped >> (63 - k) & 1 == 0)
        .map(|k| zs[k].abs())
        .fold(f64::INFINITY, f64::min)
}

/// The search of [`detect_with`] on a plane of any values. Block sums are taken in `f64`;
/// for 8-bit values they are exact integers, so they equal integer sums.
fn detect_values<T: Copy + Into<f64>>(
    key: &Key,
    plane: &[T],
    width: usize,
    height: usize,
    chip: usize,
    decoder: Option<&Decoder>,
) -> Detection {
    assert!(chip >= 1, "the chip size must be at least 1");
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    let mut d = Detection::empty();
    if chip == 1 {
        // The plane is its own grid of block sums.
        search_tile_phases(key, plane, width, height, 1, (0, 0), decoder, &mut d);
        return d;
    }
    // Reserved for the first, largest grid: growing by doubling would hold up to three times
    // the size of the sums while it copies them.
    let mut sums = Vec::with_capacity((width / chip) * (height / chip));
    for qy in 0..chip {
        for qx in 0..chip {
            let gw = width.saturating_sub(qx) / chip;
            let gh = height.saturating_sub(qy) / chip;
            sums.clear();
            for j in 0..gh {
                for i in 0..gw {
                    let mut s = 0f64;
                    for v in 0..chip {
                        let row = (qy + j * chip + v) * width + qx + i * chip;
                        s += plane[row..row + chip]
                            .iter()
                            .map(|&b| b.into())
                            .sum::<f64>();
                    }
                    sums.push(s);
                }
            }
            search_tile_phases(key, &sums, gw, gh, chip, (qx, qy), decoder, &mut d);
        }
    }
    d
}

/// The 64 tile phases on one grid of chip-block sums, appended to `d`. Without a decoder,
/// the check of section 6; with one, the check after [`Decoder::decode`].
#[allow(clippy::too_many_arguments)]
fn search_tile_phases<T: Copy + Into<f64>>(
    key: &Key,
    sums: &[T],
    gw: usize,
    gh: usize,
    chip: usize,
    (qx, qy): (usize, usize),
    decoder: Option<&Decoder>,
    d: &mut Detection,
) {
    for py in 0..TILE {
        for px in 0..TILE {
            let Some((bits, z_min, zs)) = decode_phase(key, sums, gw, gh, px, py, chip) else {
                continue;
            };
            let (dx, dy) = (qx + chip * px, qy + chip * py);
            d.decodable += 1;
            let code = decoder.map_or(Code::Plain, Decoder::code);
            d.syndrome_weights[syndrome(bits, code).count_ones() as usize] += 1;
            d.fair_coin_passes += decoder.map_or(1, Decoder::syndromes) as f64 / 4_294_967_296.0;
            if let Some(decoder) = decoder {
                // The head bits (magic or parity) agree with the ID and CRC bits as read.
                if decoder.syndrome(bits) >> 16 == 0 {
                    d.magic_only += 1;
                }
                if let Some((codeword, flipped)) = decoder.decode(bits, &zs) {
                    let z_min = z_min_unflipped(&zs, flipped);
                    let id = (codeword >> 16) as u32;
                    d.passing.push(Passing {
                        dx,
                        dy,
                        id,
                        z_min,
                        scale: 1.0,
                        corrected: flipped.count_ones(),
                        map: IDENTITY,
                    });
                }
                continue;
            }
            if (bits >> 48) as u16 != MAGIC {
                continue;
            }
            d.magic_only += 1;
            let id = (bits >> 16) as u32;
            if bits as u16 == payload_crc(MAGIC, id) {
                d.passing.push(Passing {
                    dx,
                    dy,
                    id,
                    z_min,
                    scale: 1.0,
                    corrected: 0,
                    map: IDENTITY,
                });
            }
        }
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
    scaled(key, plane, width, height, chip, scales, None)
}

/// [`detect_scaled`] with the check of `decoder`.
pub fn detect_scaled_coded(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    scales: &[f64],
    decoder: &Decoder,
) -> Detection {
    scaled(key, plane, width, height, chip, scales, Some(decoder))
}

fn scaled(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    scales: &[f64],
    decoder: Option<&Decoder>,
) -> Detection {
    detect_scaled_with(
        key,
        plane,
        width,
        height,
        chip,
        scales,
        Prefilter::None,
        decoder,
        None,
    )
    .0
}

/// The phase search of [`detect_coded`] (or of [`detect_prefiltered`] without a decoder),
/// with `filter`, and, with `sync`, the search of [`detect_synced`], under each scale
/// hypothesis of [`detect_scaled`]: for each `scale` the plane is resampled to
/// `round(width / scale) × round(height / scale)` (a scale that leaves the size unchanged
/// uses the plane as it is), and the whole search, including the prefilter and the lattice
/// estimate, runs on the result. Counts are summed over the scales and each passing
/// hypothesis records its scale (and its map), so [`Detection::decide`] and
/// [`Detection::p_value`] apply unchanged to all `scales.len() · (1 + maps) · (8 · chip)²`
/// hypotheses. Returns the detection and the estimated maps of every scale, in the order of
/// `scales`. With `filter` [`Prefilter::None`] and no `sync` it equals [`detect_scaled`] (or
/// [`detect_scaled_coded`]).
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

/// Geometric scale candidates `(1 − step)^i`, from 1 down to the first at or below `min`
/// (section 11).
pub fn scale_grid(step: f64, min: f64) -> Vec<f64> {
    assert!(
        step > 0.0 && step < 1.0 && min > 0.0,
        "a step in (0, 1) and a positive minimum"
    );
    let mut grid = vec![1.0];
    while *grid.last().unwrap() > min {
        grid.push(grid.last().unwrap() * (1.0 - step));
    }
    grid
}

/// The phase search of [`detect_values`] on the plane after `filter`.
pub(crate) fn search(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
    decoder: Option<&Decoder>,
) -> Detection {
    if filter == Prefilter::None {
        detect_values(key, plane, width, height, chip, decoder)
    } else {
        detect_values(
            key,
            &prefilter(plane, width, height, chip, filter),
            width,
            height,
            chip,
            decoder,
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decision_rule() {
        let pass = |id, z_min| Passing {
            dx: 0,
            dy: 0,
            id,
            z_min,
            scale: 1.0,
            corrected: 0,
            map: IDENTITY,
        };
        let d = |decodable, passing: Vec<Passing>| Detection {
            decodable,
            magic_only: passing.len(),
            passing,
            ..Detection::empty()
        };
        assert_eq!(d(0, vec![]).decide(0.0), Decision::Unknown);
        assert_eq!(d(3, vec![]).decide(0.0), Decision::NotDetected);
        assert_eq!(
            d(3, vec![pass(7, 2.0), pass(7, 5.0)]).decide(4.0),
            Decision::Detected(7)
        );
        assert_eq!(
            d(3, vec![pass(7, 2.0), pass(7, 3.0)]).decide(4.0),
            Decision::Unknown
        );
        assert_eq!(
            d(3, vec![pass(7, 9.0), pass(8, 9.0)]).decide(0.0),
            Decision::Unknown
        );
    }

    #[test]
    fn p_value_rule() {
        let two32 = 4_294_967_296.0;
        let mut d = Detection::empty();
        assert_eq!(d.p_value(), 1.0, "nothing decodable");
        d.decodable = 64;
        d.syndrome_weights[3] = 10;
        d.syndrome_weights[16] = 54;
        d.fair_coin_passes = 64.0 / two32;
        // No pass: the passes plus every hypothesis at weight ≤ 3.
        let tail = (1.0 + 32.0 + 496.0 + 4960.0) / two32;
        assert_eq!(d.p_value(), 64.0 / two32 + 64.0 * tail);
        // A pass: the expected passes alone.
        d.passing.push(Passing {
            dx: 0,
            dy: 0,
            id: 1,
            z_min: 1.0,
            scale: 1.0,
            corrected: 0,
            map: IDENTITY,
        });
        assert_eq!(d.p_value(), 64.0 / two32);
        // Capped at 1.
        d.passing.clear();
        d.syndrome_weights = [0; 33];
        d.syndrome_weights[20] = 64;
        assert_eq!(d.p_value(), 1.0);
    }

    /// The unmarked false positive of `docs/contributing/results/2026-12-04-risky-ids.md` (ID 3990249066,
    /// smoothness 98) is dropped at 98 and kept at 99; the counts and the bound stay.
    #[test]
    fn drop_smooth_removes_only_smooth_packets() {
        let key = Key::poc();
        let pass = |id| Passing {
            dx: 0,
            dy: 0,
            id,
            z_min: 1.0,
            scale: 1.0,
            corrected: 0,
            map: IDENTITY,
        };
        let mut d = Detection {
            decodable: 9,
            passing: vec![pass(3_990_249_066), pass(7)],
            fair_coin_passes: 0.5,
            ..Detection::empty()
        };
        let g = (key.g0 as u64) << 32 | key.g1 as u64;
        assert!(smoothness(packet_coded(7, Code::Parity) ^ g) < 98);
        assert!(d.clone().drop_smooth(&key, Code::Parity, 99).is_empty());
        assert_eq!(
            d.drop_smooth(&key, Code::Parity, 98),
            vec![pass(3_990_249_066)]
        );
        assert_eq!(
            (d.passing.clone(), d.decodable, d.fair_coin_passes),
            (vec![pass(7)], 9, 0.5)
        );
        assert_eq!(d.decide(0.0), Decision::Detected(7));
    }

    #[test]
    fn absorb_adds_counts() {
        let mut a = Detection::empty();
        a.decodable = 2;
        a.syndrome_weights[5] = 2;
        a.fair_coin_passes = 2.0;
        let mut b = a.clone();
        b.syndrome_weights[5] = 0;
        b.syndrome_weights[1] = 2;
        a.absorb(b, |p| p);
        assert_eq!(
            (
                a.decodable,
                a.syndrome_weights[1],
                a.syndrome_weights[5],
                a.fair_coin_passes
            ),
            (4, 2, 2, 4.0)
        );
        assert_eq!(a.min_syndrome_weight(), Some(1));
    }

    /// Small xorshift32 for test inputs.
    fn rng(state: &mut u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;
        *state
    }

    /// Every pattern of up to `max_errors` flips on a few packets, with the flipped bits the
    /// least reliable, is undone; with two codes and several radii.
    #[test]
    fn decoder_undoes_every_correctable_pattern() {
        for (code, t) in [(Code::Plain, 1), (Code::Parity, 1), (Code::Parity, 2)] {
            let dec = Decoder::new(code, t);
            for id in [0u32, 0x12345678, 0xFFFFFFFF] {
                let p = packet_coded(id, code);
                let mut patterns = vec![0u64];
                for i in 0..64 {
                    patterns.push(1 << i);
                    if t == 2 {
                        patterns.extend((i + 1..64).map(|j| 1 << i | 1 << j));
                    }
                }
                for e in patterns {
                    let z: [f64; 64] =
                        core::array::from_fn(|k| if e >> (63 - k) & 1 == 1 { 0.5 } else { 3.0 });
                    assert_eq!(
                        dec.decode(p ^ e, &z),
                        Some((p, e)),
                        "{code:?} t={t} id {id:#x} e {e:#x}"
                    );
                }
            }
        }
    }

    /// The minimum distances of the two packet codes, by enumeration through the decoder's
    /// syndromes. Plain: the syndromes of all patterns of weight 1 are distinct, two of
    /// weight 2 coincide, so the distance is 3 or 4 (4: the CRC polynomial has the factor
    /// `x + 1`, so every codeword difference has even weight). Parity: all of weight up to 3
    /// are distinct (no codeword of weight 6 or less), no pattern of weight 4 has the
    /// syndrome of one of weight up to 3 (none of weight 7), and two of weight 4 coincide
    /// (a codeword of weight 8), so the distance is 8.
    #[test]
    fn minimum_distances_of_the_packet_codes() {
        assert_eq!(Decoder::new(Code::Plain, 0).syndromes(), 1);
        assert_eq!(Decoder::new(Code::Plain, 1).syndromes(), 65);
        assert_eq!(Decoder::new(Code::Plain, 2).syndromes(), 1937);
        assert_eq!(Decoder::new(Code::Parity, 2).syndromes(), 2081);
        assert_eq!(Decoder::new(Code::Parity, 3).syndromes(), 43745);
        let up_to_3: std::collections::HashSet<u32> = Decoder::new(Code::Parity, 3)
            .table
            .iter()
            .map(|x| x.0)
            .collect();
        let four = Decoder::new(Code::Parity, 4);
        assert!(four
            .table
            .iter()
            .all(|(s, e)| e.count_ones() < 4 || !up_to_3.contains(s)));
        assert_eq!(four.syndromes(), 679121 - 350);
    }

    /// At half the minimum distance (2 flips of the plain code, 4 of the parity code), two
    /// patterns share a syndrome, and only the soft decision tells them apart: the bits
    /// with the smaller `|z|` are flipped. Equal `|z|` is rejected.
    #[test]
    fn soft_decision_chooses_the_least_reliable_bits() {
        for (code, t) in [(Code::Plain, 2), (Code::Parity, 4)] {
            let dec = Decoder::new(code, t);
            let pair = dec
                .table
                .windows(2)
                .find(|w| w[0].0 == w[1].0 && w[0].1.count_ones() == t && w[1].1.count_ones() == t);
            let [(_, e1), (_, e2)] = *pair.expect("two patterns of weight t share a syndrome")
            else {
                unreachable!()
            };
            let p = packet_coded(0xC0FFEE, code);
            let z_low = |low: u64, v: f64| -> [f64; 64] {
                core::array::from_fn(|k| if low >> (63 - k) & 1 == 1 { v } else { 2.0 })
            };
            for (e, other) in [(e1, e2), (e2, e1)] {
                assert_eq!(dec.decode(p ^ e, &z_low(e, 0.2)), Some((p, e)), "{code:?}");
                // The same bits, with the other pattern less reliable, give another packet.
                let (q, flipped) = dec.decode(p ^ e, &z_low(other, 0.1)).unwrap();
                assert_eq!(flipped, other);
                assert_ne!(q, p);
            }
            assert_eq!(
                dec.decode(p ^ e1, &[1.0; 64]),
                None,
                "{code:?}: a tie is rejected"
            );
        }
    }

    /// Plane of `width × height` values around 128 with uniform noise of ±`noise` and the
    /// pattern of `word` (payload bit `k` = bit `63 − k`) at amplitude `a`, chip size 1.
    fn plane(
        key: &Key,
        word: u64,
        a: i32,
        noise: u32,
        width: usize,
        height: usize,
        seed: u32,
    ) -> Vec<u8> {
        let mut state = seed;
        (0..width * height)
            .map(|i| {
                let k = (i % width) % TILE + TILE * ((i / width) % TILE);
                let s = if ((word >> (63 - k)) & 1) as u32 ^ key.chip(k) == 0 {
                    a
                } else {
                    -a
                };
                let n = (rng(&mut state) % (2 * noise + 1)) as i32 - noise as i32;
                (128 + s + n) as u8
            })
            .collect()
    }

    #[test]
    fn decoder_without_correction_equals_the_plain_check() {
        let key = Key::poc();
        for (seed, word) in [
            (1, packet_coded(7, Code::Plain)),
            (2, 0),
            (3, packet_coded(7, Code::Plain) ^ 1 << 40),
        ] {
            let p = plane(&key, word, 1, 6, 96, 80, seed);
            let plain = detect_with(&key, &p, 96, 80, 1);
            let coded = detect_coded(
                &key,
                &p,
                96,
                80,
                1,
                Prefilter::None,
                &Decoder::new(Code::Plain, 0),
            );
            assert_eq!(plain, coded, "seed {seed}");
        }
    }

    /// A parity packet embedded with two bits inverted: the check of section 6 and the
    /// decoder without correction reject it; correcting two bits reads the ID.
    #[test]
    fn two_inverted_bits_are_read_with_correction() {
        let key = Key::poc();
        let p = packet_coded(0xC0FFEE, Code::Parity);
        let word = p ^ (1 << 5 | 1 << 50);
        let plane = plane(&key, word, 2, 4, 128, 128, 9);
        let none = detect_coded(
            &key,
            &plane,
            128,
            128,
            1,
            Prefilter::None,
            &Decoder::new(Code::Parity, 0),
        );
        assert!(none.passing.is_empty());
        let d = detect_coded(
            &key,
            &plane,
            128,
            128,
            1,
            Prefilter::None,
            &Decoder::new(Code::Parity, 2),
        );
        assert_eq!(d.decide(0.0), Decision::Detected(0xC0FFEE));
        assert_eq!(d.best().unwrap().corrected, 2);
        assert_eq!((d.best().unwrap().dx, d.best().unwrap().dy), (0, 0));
    }

    /// `Z_min` after correction leaves out the flipped bits, even when they are the least
    /// reliable, and with no flip it is the minimum over all 64.
    #[test]
    fn z_min_leaves_out_the_flipped_bits() {
        let mut zs = [3.0; 64];
        zs[0] = -0.1; // payload bit 0 is bit 63 of the word
        zs[10] = 0.2;
        zs[20] = -2.5;
        assert_eq!(z_min_unflipped(&zs, 0), 0.1);
        assert_eq!(z_min_unflipped(&zs, 1 << 63), 0.2);
        assert_eq!(z_min_unflipped(&zs, 1 << 63 | 1 << (63 - 10)), 2.5);
        assert_eq!(z_min_unflipped(&[1.0; 64], u64::MAX), f64::INFINITY);
    }

    /// The filters against their definition: the mean and the variance of the window around
    /// each pixel, summed directly, for sizes below, at and above the window. The values must
    /// agree in every bit.
    #[test]
    fn prefilter_equals_the_direct_window_sums() {
        let (mut x, mut checked) = (0x2545_F491u32, 0);
        for chip in [1, 2, 4] {
            let half = 4 * chip;
            for (w, h) in [
                (1, 1),
                (3, 50),
                (half - 1, half),
                (half, half + 1),
                (half + 1, 2 * half - 1),
                (2 * half, 2 * half + 1),
                (50, 37),
            ] {
                let plane: Vec<u8> = (0..w * h)
                    .map(|i| {
                        x ^= x << 13;
                        x ^= x >> 17;
                        x ^= x << 5;
                        // A part at the ends of the range, a flat part and noise.
                        match i % w * 3 / w {
                            0 => (x >> 31) as u8 * 255,
                            1 => 90,
                            _ => (x >> 24) as u8,
                        }
                    })
                    .collect();
                let high = prefilter(&plane, w, h, chip, Prefilter::HighPass);
                let wiener = prefilter(&plane, w, h, chip, Prefilter::Wiener);
                assert_eq!((high.len(), wiener.len()), (w * h, w * h));
                for i in 0..w * h {
                    let (cx, cy) = (i % w, i / w);
                    let (mut n, mut s1, mut s2) = (0u64, 0u64, 0u64);
                    for v in cy.saturating_sub(half)..(cy + half).min(h) {
                        for u in cx.saturating_sub(half)..(cx + half).min(w) {
                            let b = plane[v * w + u] as u64;
                            (n, s1, s2) = (n + 1, s1 + b, s2 + b * b);
                        }
                    }
                    let mean = s1 as f64 / n as f64;
                    let r = plane[i] as f64 - mean;
                    let variance = s2 as f64 / n as f64 - mean * mean;
                    let at = format!("chip {chip}, {w} x {h}, ({cx}, {cy})");
                    assert_eq!(high[i].to_bits(), r.to_bits(), "{at}");
                    assert_eq!(
                        wiener[i].to_bits(),
                        (r / variance.max(1.0)).to_bits(),
                        "{at}"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 8_000, "{checked}");
    }
}
