//! Detector of the rakkan PoC watermark, as specified in `docs/reference/specification.md`: it searches
//! the tile phases of a plane for the packet of `rakkan-format`, optionally after a
//! prefilter, under several scale hypotheses, or after undoing a linear map estimated from
//! the tile lattice, also at a named robustness level or without knowing the level. It does
//! not depend on the embedding.
//!
//! This crate's own code is all hand-written: floating-point code, and the integer syndromes
//! and error patterns of the packet codes (`syndrome` and `Decoder` in `internals`), which
//! build on the packet and CRC of `rakkan-format`; see `PROVENANCE.md`.

use internals::{binomial32_cdf, prefilter, smoothness, syndrome, Decoder, Prefilter, IDENTITY};
use rakkan_format::internals::{chips, key_chip, packet_coded, payload_crc, MAGIC};
use rakkan_format::{Code, Key, Level, TILE};

/// Re-exported from `rakkan-format`.
pub use rakkan_format::blue_plane;

mod rows;
mod sync;

mod level;
pub use level::{any_level_detectors, detect_any_level, LevelDetector};

#[doc(hidden)]
pub mod internals;

/// One hypothesis that passed the check of the packet.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Passing {
    #[doc(hidden)]
    pub dx: usize,
    #[doc(hidden)]
    pub dy: usize,
    pub id: u32,
    /// `min_k |z_k|` of this hypothesis.
    pub z_min: f64,
    /// The scale hypothesis (see [`internals::detect_scaled`]); 1 without a scale search.
    /// `dx` and `dy` are offsets in the plane resampled for this scale.
    #[doc(hidden)]
    pub scale: f64,
    /// Bits flipped by the error correction of the level before the check; 0 without one.
    /// `z_min` is then taken over the bits that were not flipped.
    pub corrected: u32,
    /// The map undone before the search (see [`internals::Estimate::map`]);
    /// `[1.0, 0.0, 0.0, 1.0]`, the identity, without synchronization. `dx` and `dy` are then
    /// offsets in the resampled plane.
    #[doc(hidden)]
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
#[non_exhaustive]
pub struct Detection {
    /// Hypotheses that were decodable, out of those searched: at most
    /// [`LevelDetector::hypotheses`], or for [`detect_any_level`] the sum over its detectors.
    pub decodable: usize,
    /// Decodable hypotheses whose 16 head bits (magic or parity) equal those of the packet of
    /// their read ID, before correction.
    #[doc(hidden)]
    pub magic_only: usize,
    /// Hypotheses that passed the check of the packet: its CRC, and its parity (the levels) or
    /// its magic (the plain packet).
    pub passing: Vec<Passing>,
    /// `syndrome_weights[w]`: decodable hypotheses whose 32 check bits (head and CRC)
    /// disagree in `w` places with those recomputed from their read ID bits, before any
    /// correction. If the read bits were independent fair coins, `w` would follow the
    /// binomial distribution `B(32, 1/2)` (section 6, "p-value").
    #[doc(hidden)]
    pub syndrome_weights: [usize; 33],
    /// The sum over the decodable hypotheses of the probability that one passes if its read
    /// bits were independent fair coins: `N_t · 2⁻³²` each, with `N_t` the syndromes its
    /// check accepts (1 without correction). The expected number of false passes under that
    /// model.
    #[doc(hidden)]
    pub fair_coin_passes: f64,
}

impl Detection {
    /// A detection that searched nothing.
    #[doc(hidden)]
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
    #[doc(hidden)]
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

    /// Counts the decodable phase `(dx, dy)`, and keeps it if its packet passes: without a
    /// decoder, the check of section 6; with one, the check after [`Decoder::decode`].
    fn check(
        &mut self,
        decoder: Option<&Decoder>,
        (dx, dy): (usize, usize),
        &(bits, z_min, ref zs): &Read,
    ) {
        self.decodable += 1;
        let code = decoder.map_or(Code::Plain, Decoder::code);
        self.syndrome_weights[syndrome(bits, code).count_ones() as usize] += 1;
        self.fair_coin_passes += decoder.map_or(1, Decoder::syndromes) as f64 / 4_294_967_296.0;
        if let Some(decoder) = decoder {
            // The head bits (magic or parity) are those of the packet of the read ID.
            if decoder.syndrome(bits) >> 16 == 0 {
                self.magic_only += 1;
            }
            if let Some((codeword, flipped)) = decoder.decode(bits, zs) {
                let z_min = z_min_unflipped(zs, flipped);
                let id = (codeword >> 16) as u32;
                self.passing.push(Passing {
                    dx,
                    dy,
                    id,
                    z_min,
                    scale: 1.0,
                    corrected: flipped.count_ones(),
                    map: IDENTITY,
                });
            }
            return;
        }
        if (bits >> 48) as u16 != MAGIC {
            return;
        }
        self.magic_only += 1;
        let id = (bits >> 16) as u32;
        if bits as u16 == payload_crc(MAGIC, id) {
            self.passing.push(Passing {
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

    /// The smallest syndrome weight among the decodable hypotheses; `None` if there is none.
    fn min_syndrome_weight(&self) -> Option<u32> {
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
    /// depend on each other: the expected number of false passes under that model plus,
    /// without a pass, `decodable · P(B(32, 1/2) ≤ w_min)`, with `w_min` that weight.
    /// It does not use `Z_min`. 1 when nothing was decodable.
    ///
    /// The bits read from a real image need not behave like fair coins: with one fixed key, some
    /// kinds of content pass more often than this, and so can the average over the keys that seeds
    /// give (section 16, "The fair-coin bound is an average over keys").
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
    #[doc(hidden)]
    pub fn drop_smooth(&mut self, key: &Key, code: Code, min: u32) -> Vec<Passing> {
        let g = chips(key);
        let (dropped, kept) = self
            .passing
            .drain(..)
            .partition(|p| smoothness(packet_coded(p.id, code) ^ g) >= min);
        self.passing = kept;
        dropped
    }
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
) -> Option<Read> {
    let nx = width.saturating_sub(dx) / TILE;
    let ny = height.saturating_sub(dy) / TILE;
    let n = nx * ny;
    if n < 2 {
        return None;
    }
    let mut residuals = Residuals::ZERO;
    for ty in 0..ny {
        for tx in 0..nx {
            let (x0, y0) = (dx + tx * TILE, dy + ty * TILE);
            residuals.add_tile(chip, |v| &sums[(y0 + v) * width + x0..][..TILE]);
        }
    }
    residuals.decode(key, n)
}

/// What a hypothesis read: the bits, `Z_min` and the 64 `z_k`.
type Read = (u64, f64, [f64; 64]);

/// The sums over the tiles of one phase hypothesis, of the residual of each chip and of its
/// square. The order in which the tiles are added decides how the sums are rounded, so every
/// search adds them in rows from the top, each from the left.
#[derive(Clone)]
struct Residuals {
    sum: [f64; 64],
    sum_sq: [f64; 64],
}

impl Residuals {
    const ZERO: Residuals = Residuals {
        sum: [0.0; 64],
        sum_sq: [0.0; 64],
    };

    /// Adds the tile whose chip row `v` has the block sums `row(v)`.
    fn add_tile<'a, T: Copy + Into<f64> + 'a>(
        &mut self,
        chip: usize,
        row: impl Fn(usize) -> &'a [T],
    ) {
        let block = (chip * chip) as f64;
        let mut tile = [0f64; 64];
        let mut total = 0f64;
        for v in 0..TILE {
            let row = row(v);
            for u in 0..TILE {
                let b: f64 = row[u].into();
                tile[u + TILE * v] = b / block;
                total += b;
            }
        }
        let mean = total / (64.0 * block);
        for k in 0..64 {
            let r = tile[k] - mean;
            self.sum[k] += r;
            self.sum_sq[k] += r * r;
        }
    }

    /// The bits and their `z_k` from the sums over `n` tiles, or `None` if they are undecodable.
    fn decode(&self, key: &Key, n: usize) -> Option<Read> {
        let nf = n as f64;
        let mut bits = 0u64;
        let mut z_min = f64::INFINITY;
        let mut zs = [0f64; 64];
        for k in 0..64 {
            let mean = self.sum[k] / nf;
            let var = ((self.sum_sq[k] - self.sum[k] * mean) / (nf - 1.0)).max(0.0);
            let sigma = var.sqrt() / nf.sqrt();
            let c = if key_chip(key, k) == 0 { mean } else { -mean };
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
}

/// Detection at the default robustness level, [`Level::default`] (level `L`,
/// `docs/reference/specification.md`, section 16), on an interleaved 8-bit image (`channels` bytes per
/// pixel, R, G, B first): the 64 phases of the blue plane after the `wiener` prefilter,
/// checked against the parity packet without correction. The same as
/// [`LevelDetector::detect`] of [`Level::default`].
///
/// The plain packet in the blue plane without a prefilter is read by [`detect_with`] on
/// [`blue_plane`] with chip size 1.
///
/// The memory it needs and the arguments it panics on are those of [`LevelDetector::detect`].
pub fn detect(key: &Key, pixels: &[u8], width: usize, height: usize, channels: usize) -> Detection {
    // Not through `LevelDetector`: it chooses the search at run time, so a program that only calls
    // this function would carry the synchronization, which this level does not use.
    let level = Level::default();
    let decoder = Decoder::new(level.code(), level.max_errors());
    let pattern = level.pattern();
    let plane = pattern.channel.plane(pixels, channels);
    rows::detect(key, &plane, width, height, pattern.chip, &decoder)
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
pub(crate) fn detect_values<T: Copy + Into<f64>>(
    key: &Key,
    plane: &[T],
    width: usize,
    height: usize,
    chip: usize,
    decoder: Option<&Decoder>,
) -> Detection {
    let mut d = Detection::empty();
    each_phase(key, plane, width, height, chip, |at, read| {
        d.check(decoder, at, &read)
    });
    d
}

/// Gives `each` every decodable phase `(dx, dy)` of a plane and what it read, in the order of
/// the search.
fn each_phase<T: Copy + Into<f64>>(
    key: &Key,
    plane: &[T],
    width: usize,
    height: usize,
    chip: usize,
    mut each: impl FnMut((usize, usize), Read),
) {
    assert!(chip >= 1, "the chip size must be at least 1");
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    if chip == 1 {
        // The plane is its own grid of block sums.
        each_tile_phase(key, plane, width, height, 1, (0, 0), &mut each);
        return;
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
            each_tile_phase(key, &sums, gw, gh, chip, (qx, qy), &mut each);
        }
    }
}

/// [`each_phase`] for the 64 tile phases on one grid of chip-block sums.
fn each_tile_phase<T: Copy + Into<f64>>(
    key: &Key,
    sums: &[T],
    gw: usize,
    gh: usize,
    chip: usize,
    (qx, qy): (usize, usize),
    mut each: impl FnMut((usize, usize), Read),
) {
    for py in 0..TILE {
        for px in 0..TILE {
            if let Some(read) = decode_phase(key, sums, gw, gh, px, py, chip) {
                each((qx + chip * px, qy + chip * py), read);
            }
        }
    }
}

/// Geometric scale candidates `(1 − step)^i`, from 1 down to the first at or below `min`
/// (section 11).
///
/// The list has about `ln(min) / ln(1 − step)` factors, 70 for `scale_grid(0.01, 0.5)`, and
/// [`LevelDetector::with_scales`] runs its whole search once for each.
///
/// # Panics
///
/// If `step` is not between 0 and 1, both excluded, if `min` is not positive, or if a factor
/// times `1 − step` rounds to the same factor, so that the list would never end. This happens
/// at 1 for a `step` below about `5.6 · 10⁻¹⁷`, and for a `min` near the smallest `f64`.
pub fn scale_grid(step: f64, min: f64) -> Vec<f64> {
    assert!(
        step > 0.0 && step < 1.0 && min > 0.0,
        "a step in (0, 1) and a positive minimum"
    );
    let mut grid = vec![1.0];
    let mut last = 1.0;
    while last > min {
        let next = last * (1.0 - step);
        assert!(next < last, "the step is too small to get below {last:e}");
        grid.push(next);
        last = next;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internals::detect_coded;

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
        let g = chips(&key);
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

    /// Steps 1 to 4 of section 6 of the specification on two tiles, against values worked out by
    /// hand. The residuals of a position are 3 and 1, or -3 and -1: `|c| = 2`, `sd = √2`,
    /// `σ = √2 / √2 = 1`, and `|z| = 2`. A position with mean 0, or one without deviation, makes the
    /// hypothesis undecodable.
    #[test]
    fn two_tiles_are_read_by_the_formula_and_a_zero_is_undecodable() {
        let key = Key::poc();
        // The residuals of the 64 positions in the two tiles: the sign alternates, so each tile
        // has the mean 100 that is added.
        let sign = |k: usize| [1, -1][k % 2];
        let mut tiles = [[0i32; 64]; 2];
        for k in 0..64 {
            tiles[0][k] = 3 * sign(k);
            tiles[1][k] = sign(k);
        }
        let read = |tiles: &[[i32; 64]; 2], n: usize| {
            let plane: Vec<f64> = (0..8 * 8 * n)
                .map(|i| f64::from(100 + tiles[i % (8 * n) / 8][i % 8 + 8 * (i / (8 * n))]))
                .collect();
            decode_phase(&key, &plane, 8 * n, 8, 0, 0, 1)
        };
        // A bit is 1 where the sign differs from that of the key.
        let bits = (0..64).fold(0u64, |b, k| {
            b << 1 | u64::from((sign(k) < 0) != (key_chip(&key, k) == 1))
        });
        let (got, z_min, z) = read(&tiles, 2).expect("decodable");
        assert_eq!(got, bits);
        assert!((z_min - 2.0).abs() < 1e-12, "{z_min}");
        assert!(z.iter().all(|z| (z.abs() - 2.0).abs() < 1e-12), "{z:?}");
        assert_eq!(read(&tiles, 1), None, "one tile has no deviation");
        // Two positions of opposite sign, so that the means of the tiles stay.
        for (name, first, second) in [("mean 0", 1, -1), ("deviation 0", 2, 2)] {
            let mut tiles = tiles;
            for k in [10, 11] {
                tiles[0][k] = first * sign(k);
                tiles[1][k] = second * sign(k);
            }
            assert_eq!(read(&tiles, 2), None, "{name}");
        }
    }

    /// Every pattern of up to `max_errors` flips on a few packets, with the flipped bits the
    /// least reliable, is undone; with two codes and several radii.
    #[test]
    fn decoder_undoes_every_correctable_pattern() {
        for (code, t) in [
            (Code::Plain, 1),
            (Code::Parity, 1),
            (Code::Parity, 2),
            (Code::Parity, 3),
        ] {
            let dec = Decoder::new(code, t);
            for id in [0u32, 0x12345678, 0xFFFFFFFF] {
                let p = packet_coded(id, code);
                let mut patterns = vec![0u64];
                // Add one more flip, above the highest one so far, `t` times.
                let mut last = patterns.clone();
                for _ in 0..t {
                    last = last
                        .iter()
                        .flat_map(|&e| (64 - e.leading_zeros()..64).map(move |i| e | 1 << i))
                        .collect();
                    patterns.extend(&last);
                }
                assert_eq!(patterns.len(), dec.syndromes());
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
    ///
    /// Properties: R2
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
                let s = if ((word >> (63 - k)) & 1) as u32 ^ key_chip(key, k) == 0 {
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
