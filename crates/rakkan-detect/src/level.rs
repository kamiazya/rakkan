//! Detection at a named robustness level (`docs/reference/specification.md`, section 16), and without
//! knowing the level.

use crate::{
    internals::{
        detect_coded, detect_scaled_with, detect_synced, Decoder, Estimate, Prefilter, Sync,
    },
    rows,
    sync::{MIN_SCORE, WHITEN, WIDE_MIN_SCALE},
    Detection,
};
use rakkan_format::{Key, Level, TILE};

/// The detector of a [`Level`]: the `wiener` prefilter, the decoder of the level's code and
/// radius, the synchronization if the level has one, and optionally a scale search.
#[derive(Debug, Clone)]
pub struct LevelDetector {
    #[doc(hidden)]
    pub level: Level,
    #[doc(hidden)]
    pub filter: Prefilter,
    #[doc(hidden)]
    pub decoder: Decoder,
    #[doc(hidden)]
    pub sync: Option<Sync>,
    /// The scale hypotheses of [`detect_scaled_with`], for an image resized by an
    /// unknown factor (section 11); `None` searches the plane as it is only. Every scale
    /// runs the whole search of the level (prefilter, decoder and synchronization).
    #[doc(hidden)]
    pub scales: Option<Vec<f64>>,
}

impl LevelDetector {
    pub fn new(level: Level) -> LevelDetector {
        LevelDetector {
            level,
            filter: Prefilter::Wiener,
            decoder: Decoder::new(level.code(), level.max_errors()),
            // The whitening and the score floor of `docs/contributing/results/2026-12-01-sync-periodic.md`
            // (periodic content outranked the tile lattice), the homography from windows of
            // `docs/contributing/results/2026-12-01-perspective.md` (perspective), and the scale range down to
            // 0.45 with the densest lattice preferred, which reads downscales to 75 % and 50 %
            // without a scale search (`docs/contributing/results/2026-12-02-scale-default.md`), and the peak
            // voting with the harmonic order, which find the tile's lattice under periodic
            // content (`docs/contributing/results/2026-12-03-lattice-scoring.md`).
            sync: (level.sync_maps() > 0).then(|| Sync {
                candidates: level.sync_maps(),
                whiten: Some(WHITEN),
                min_score: MIN_SCORE,
                windows: level.sync_windows(),
                min_scale: WIDE_MIN_SCALE,
                dense: true,
                harmonic: true,
                vote: true,
                // Reads more images that were scaled down, above all tilted ones
                // (`docs/contributing/results/2027-01-02-second-reading.md`).
                reread: true,
                ..Sync::default()
            }),
            scales: None,
        }
    }

    /// The same detector with the scale search over `scales` (section 11). Its hypotheses,
    /// and so its fair-coin bound, are multiplied by `scales.len()`.
    pub fn with_scales(mut self, scales: Vec<f64>) -> LevelDetector {
        assert!(
            !scales.is_empty(),
            "a scale search needs at least one scale"
        );
        self.scales = Some(scales);
        self
    }

    /// The most hypotheses one image can get: 64 at level `L`, 1,024 at `M` and 7,168 at `H`,
    /// times the number of scales with a scale search.
    ///
    /// At `H` these are `(1 + 3) · 1024` hypotheses of the image as it is and under up to 3
    /// estimated maps, and `3 · 1024` of the second reading of each map that scales the image
    /// down to less than 0.8 times its size. An image gets fewer when fewer maps are estimated
    /// or they scale less.
    pub fn hypotheses(&self) -> usize {
        let (corrected, exact) = self.searches();
        corrected + exact
    }

    /// The most hypotheses read with [`LevelDetector::decoder`], and the most read without
    /// correcting a bit by [`Sync::reread`].
    fn searches(&self) -> (usize, usize) {
        let tile = TILE * self.level.pattern().chip;
        let each = self.scales.as_ref().map_or(1, Vec::len) * tile * tile;
        let (corrected, exact) = self.sync.map_or((1, 0), |s| s.searches());
        (each * corrected, each * exact)
    }

    /// The false-positive bound per image if the read bits were independent fair coins: the sum
    /// over [`LevelDetector::hypotheses`] of `N` · 2⁻³², with `N` the syndromes the hypothesis
    /// accepts: 1 at level `L` and in the second reading of `H`, which correct nothing, and 65
    /// elsewhere at `M` and `H`. An estimate under that model, not a measured rate, and an
    /// average over keys
    /// with 64 uniform chips: with one fixed key, some kinds of content pass more often, and so
    /// can the average over the keys that seeds give (`docs/reference/specification.md`,
    /// section 16).
    pub fn fair_coin_bound(&self) -> f64 {
        let (corrected, exact) = self.searches();
        (corrected * self.decoder.syndromes() + exact) as f64 / 4_294_967_296.0
    }

    /// Detection on an interleaved 8-bit image (`channels` bytes per pixel, R, G, B first).
    ///
    /// # Panics
    ///
    /// If `channels` is 0, or less than 3 for an image that is not empty, or if `pixels` does
    /// not hold `width · height` pixels. Up to `channels − 1` extra bytes at the end are not
    /// noticed. A scale search also panics on a scale that is not positive and finite, and on an
    /// empty image that it has to resample. Very large sizes panic when the working memory cannot
    /// be counted in a `usize`.
    ///
    /// # Memory
    ///
    /// The most heap held at once beyond the image, measured unless said otherwise
    /// (`tests/memory.rs` repeats the main cases):
    ///
    /// - Levels `L` and `M`: 1 byte per pixel, and on top of it 96 bytes per column and 66 KB at
    ///   `L`, and 312 bytes per column and 1.05 MB at `M`. That makes 2.8 and 4.0 MB for
    ///   1080 × 2400. The fixed part outweighs the pixels in a small image: 1.07 MB for 64 × 64
    ///   at `M`. It depends only on the size of the image, not on its content.
    /// - Level `H`: at least 9.5 bytes per pixel, and more in two cases. The lattice estimate
    ///   rounds its windows up to a power of two: it needs about 29 MB for a small image such
    ///   as 512 × 512, and about 47 bytes per pixel for one a little over 1536 or 3072 pixels
    ///   on its short side (111 MB for 1540 × 1540). And the image is also searched warped back
    ///   to its estimated original size: one that was scaled down to 50 % needs about 39 bytes
    ///   per pixel (measured for 1080 × 1200). The estimate goes down to 45 %, which makes
    ///   about 48 bytes per pixel (computed, not measured).
    ///
    /// A scale search resamples the image first and needs more, also at `L` and `M`: beside the 1
    /// byte per pixel of the image, 9 and 9.5 bytes per pixel of the largest resampled image and
    /// up to 24 bytes per column of it. That image has four times the pixels for a scale of 0.5,
    /// which makes about 37 and 39 bytes per pixel of the image (measured for 1080 × 1200). At
    /// `H`, a scale of 0.5 needed about four times as much as no scale search (124 MB against
    /// 31 MB, measured for noise of 1080 × 1200).
    pub fn detect(
        &self,
        key: &Key,
        pixels: &[u8],
        width: usize,
        height: usize,
        channels: usize,
    ) -> Detection {
        detect_level_with_maps(self, key, pixels, width, height, channels).0
    }
}

/// [`LevelDetector::detect`] of `detector`, and the estimated maps if the level synchronizes
/// (of every scale, in order, with a scale search).
pub fn detect_level_with_maps(
    detector: &LevelDetector,
    key: &Key,
    pixels: &[u8],
    width: usize,
    height: usize,
    channels: usize,
) -> (Detection, Vec<Estimate>) {
    let pattern = detector.level.pattern();
    let plane = pattern.channel.plane(pixels, channels);
    let (chip, dec) = (pattern.chip, Some(&detector.decoder));
    match (&detector.scales, &detector.sync) {
        (Some(scales), sync) => detect_scaled_with(
            key,
            &plane,
            width,
            height,
            chip,
            scales,
            detector.filter,
            dec,
            sync.as_ref(),
        ),
        (None, Some(sync)) => {
            detect_synced(key, &plane, width, height, chip, detector.filter, dec, sync)
        }
        (None, None) => (
            match detector.filter {
                // The same detection as `detect_coded`, in less memory.
                Prefilter::Wiener => {
                    rows::detect(key, &plane, width, height, chip, &detector.decoder)
                }
                filter => detect_coded(key, &plane, width, height, chip, filter, &detector.decoder),
            },
            Vec::new(),
        ),
    }
}

/// The searches that detection without a known level pools: for each chip size and channel
/// used by some level, the detector of the level with the largest radius and the most maps
/// among them. Its hypotheses include those of every other level with that pattern, because
/// the identity map is always searched and all levels share the code and the prefilter.
pub fn any_level_detectors() -> Vec<LevelDetector> {
    let mut out: Vec<LevelDetector> = Vec::new();
    for &level in Level::ALL {
        match out
            .iter_mut()
            .find(|d| d.level.pattern() == level.pattern())
        {
            None => out.push(LevelDetector::new(level)),
            Some(d) => {
                let nests = |a: Level, b: Level| {
                    a.max_errors() >= b.max_errors()
                        && a.sync_maps() >= b.sync_maps()
                        && a.sync_windows() >= b.sync_windows()
                };
                let (covers, covered) = (nests(d.level, level), nests(level, d.level));
                assert!(
                    covers || covered,
                    "levels {} and {} do not nest",
                    d.level.name(),
                    level.name()
                );
                if !covers {
                    *d = LevelDetector::new(level);
                }
            }
        }
    }
    out
}

/// Detection without knowing the level: the searches of [`any_level_detectors`] are run and
/// pooled, and [`Detection::decide`] applies unchanged to all their hypotheses. Its
/// fair-coin bound is the sum of theirs.
///
/// The image and the arguments it panics on are those of [`LevelDetector::detect`].
pub fn detect_any_level(
    key: &Key,
    pixels: &[u8],
    width: usize,
    height: usize,
    channels: usize,
) -> Detection {
    detect_any_level_with_maps(key, pixels, width, height, channels).0
}

/// [`detect_any_level`], and the estimated maps of its searches, in order.
pub fn detect_any_level_with_maps(
    key: &Key,
    pixels: &[u8],
    width: usize,
    height: usize,
    channels: usize,
) -> (Detection, Vec<Estimate>) {
    let mut d = Detection::empty();
    let mut estimates = Vec::new();
    for det in any_level_detectors() {
        let (found, e) = detect_level_with_maps(&det, key, pixels, width, height, channels);
        d.absorb(found, |p| p);
        estimates.extend(e);
    }
    (d, estimates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rakkan_format::{internals::packet_coded, Code};

    /// SplitMix64, used only to draw test inputs.
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A random set of `w` of the 64 payload bits.
    fn pattern_of_weight(state: &mut u64, w: u32) -> u64 {
        let mut e = 0u64;
        while e.count_ones() < w {
            e |= 1 << (next(state) % 64);
        }
        e
    }

    /// The bit guarantee of every level, at the aligned hypothesis: any `w ≤ t` wrong bits
    /// give the embedded packet (every pattern, exhaustively), and any `w` with
    /// `t < w ≤ d − 1 − t` give no packet at all, never another one (sampled). `d = 8` is the
    /// distance of the parity code, enumerated in `minimum_distances_of_the_packet_codes`.
    ///
    /// Properties: R3, R4
    #[test]
    fn levels_correct_within_their_radius_and_never_give_another_id_below_the_distance() {
        const D: u32 = 8;
        let mut state = 0x110_u64;
        for &level in Level::ALL {
            assert_eq!(level.code(), Code::Parity);
            let t = level.max_errors();
            assert!(
                2 * t < D,
                "{level:?}: radius {t} is not below half the distance"
            );
            let dec = LevelDetector::new(level).decoder;
            for id in [0u32, 0x12345678, 0xFFFFFFFF, 0xC0FFEE] {
                let p = packet_coded(id, Code::Parity);
                let mut within = vec![0u64];
                if t >= 1 {
                    within.extend((0..64).map(|i| 1u64 << i));
                }
                assert!(t <= 1, "extend the exhaustive list for larger radii");
                for e in within {
                    let z: [f64; 64] =
                        core::array::from_fn(|k| if e >> (63 - k) & 1 == 1 { 0.5 } else { 3.0 });
                    assert_eq!(
                        dec.decode(p ^ e, &z),
                        Some((p, e)),
                        "{level:?} id {id:#x} e {e:#x}"
                    );
                }
                for w in t + 1..=D - 1 - t {
                    for _ in 0..2000 {
                        let e = pattern_of_weight(&mut state, w);
                        let z: [f64; 64] =
                            core::array::from_fn(|_| 0.1 + (next(&mut state) % 100) as f64 / 10.0);
                        assert_eq!(dec.decode(p ^ e, &z), None, "{level:?} id {id:#x} e {e:#x}");
                    }
                }
            }
        }
    }

    #[test]
    fn detectors_and_bounds_of_the_levels() {
        let h: Vec<(usize, usize)> = Level::ALL
            .iter()
            .map(|&l| {
                (
                    LevelDetector::new(l).hypotheses(),
                    LevelDetector::new(l).decoder.syndromes(),
                )
            })
            .collect();
        assert_eq!(h, vec![(64, 1), (1024, 65), (7168, 65)]);
        let any: Vec<Level> = any_level_detectors().iter().map(|d| d.level).collect();
        assert_eq!(any, vec![Level::L, Level::H], "H's search contains M's");
        let total: f64 = any_level_detectors()
            .iter()
            .map(LevelDetector::fair_coin_bound)
            .sum();
        assert!((total - (64.0 + 4096.0 * 65.0 + 3072.0) / 4_294_967_296.0).abs() < 1e-18);
        for &l in Level::ALL {
            assert_eq!(Level::from_name(l.name()), Some(l));
        }
        assert_eq!(Level::from_name("Q"), None);
    }

    /// Level `H`'s synchronization, spelled out: its guarantees and its fair-coin bound were
    /// measured with exactly these settings (`docs/contributing/results/2026-12-01-levels.md`,
    /// `2026-12-01-sync-periodic.md` and `2026-12-01-perspective.md`), so any change to them
    /// must come with new measurements. `M` and `L` have none.
    #[test]
    fn level_h_synchronization_is_the_measured_one() {
        use crate::{internals::Whiten, sync::MAX_FIT_RMS};
        let want = Sync {
            candidates: 2,
            min_scale: 0.45,
            max_scale: 1.25,
            window: 512,
            min_relative_score: 0.75,
            min_score: 0.015,
            whiten: Some(Whiten {
                radius: 6,
                floor: 3.0,
                cap: 20.0,
            }),
            windows: 3,
            dense: true,
            harmonic: true,
            vote: true,
            reread: true,
        };
        assert_eq!(LevelDetector::new(Level::H).sync, Some(want));
        assert_eq!(MAX_FIT_RMS, 0.01);
        assert_eq!(LevelDetector::new(Level::M).sync, None);
        assert_eq!(LevelDetector::new(Level::L).sync, None);
        // `crate::detect` reads the default level with the search that does not synchronize.
        assert_eq!(LevelDetector::new(Level::default()).sync, None);
        assert!((LevelDetector::new(Level::H).fair_coin_bound() - 6.270e-5).abs() < 1e-8);
    }
}
