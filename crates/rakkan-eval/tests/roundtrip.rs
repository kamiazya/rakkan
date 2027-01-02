//! Seeded property tests that embed and then detect, so they need both rakkan-embed and
//! rakkan-detect. Tests of either alone are in that crate.

use core::num::NonZeroU32;
use rakkan_detect::internals::{
    detect_coded, detect_level_with_maps, detect_prefiltered, detect_scaled, prefilter, Decoder,
    Prefilter, Sync,
};
use rakkan_detect::{blue_plane, detect, detect_with, scale_grid, Decision, LevelDetector};
use rakkan_embed::internals::{embed_coded, embed_masked, Masking};
use rakkan_embed::{embed, embed_level, embed_with};
use rakkan_format::{Channel, Code, Key, Level, Pattern};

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

fn random_key(rng: &mut Rng) -> Key {
    Key::from_seed(NonZeroU32::new(rng.next() as u32 | 1).unwrap())
}

#[test]
fn embed_then_detect_recovers_the_id() {
    let mut rng = Rng(0x5eed_0001);
    let (w, h) = (128, 128);
    for case in 0..200 {
        let key = random_key(&mut rng);
        let id = rng.next() as u32;
        let amplitude = [1, 2, 4][rng.below(3) as usize];
        let noise = 1 + rng.below(3) as i32;
        let mut img = noisy_image(&mut rng, w, h, noise);
        embed_with(&key, id, amplitude, Pattern::default(), &mut img, w, h, 3);
        let d = detect_with(&key, &blue_plane(&img, 3), w, h, 1);
        assert_eq!(
            d.decide(0.0),
            Decision::Detected(id),
            "case {case}: A={amplitude} noise={noise}"
        );
        let best = d.best().unwrap();
        assert_eq!((best.dx, best.dy), (0, 0), "case {case}");
    }
}

/// A second ID in an image that is already marked with the same key and level usually destroys
/// both marks, as the guide says (`docs/how-to-guides/choose-a-level.md`). It must not read as a third
/// ID. The same ID embedded again is still read.
#[test]
fn a_second_id_at_the_same_level_destroys_both_marks() {
    let mut rng = Rng(0x5eed_2222);
    let (w, h) = (256, 256);
    for level in [Level::L, Level::M] {
        let detector = LevelDetector::new(level);
        for case in 0..20 {
            let key = random_key(&mut rng);
            let first = rng.next() as u32;
            let second = rng.next() as u32;
            assert_ne!(first, second);
            let mut once = noisy_image(&mut rng, w, h, 3);
            embed_level(&key, first, level, &mut once, w, h, 3);
            let read = |img: &[u8]| detector.detect(&key, img, w, h, 3).decide(0.0);
            assert_eq!(read(&once), Decision::Detected(first), "{level:?} {case}");

            let mut again = once.clone();
            embed_level(&key, first, level, &mut again, w, h, 3);
            assert_eq!(read(&again), Decision::Detected(first), "{level:?} {case}");

            let mut twice = once;
            embed_level(&key, second, level, &mut twice, w, h, 3);
            assert_eq!(read(&twice), Decision::NotDetected, "{level:?} {case}");
        }
    }
}

/// The pattern of some IDs brightens many more pixels than it darkens, or the reverse. Such a
/// mark is weaker in an image with strong detail, as the guide says
/// (`docs/how-to-guides/choose-a-level.md`). If this changes, change the guide.
#[test]
fn an_uneven_id_gives_a_weaker_mark() {
    let key = Key::poc();
    let brightened = |id: u32| {
        let mut tile = vec![128u8; 8 * 8 * 3];
        embed(&key, id, &mut tile, 8, 8, 3);
        tile.iter().skip(2).step_by(3).filter(|&&b| b > 128).count()
    };
    let (uneven, even) = (489070331, 42);
    assert_eq!((brightened(uneven), brightened(even)), (9, 39));

    let (w, h) = (512, 512);
    let mut rng = Rng(0x5eed_0939);
    let mut read_in_10 = |id: u32, noise: i32| {
        (0..10)
            .filter(|_| {
                let mut img: Vec<u8> = (0..w * h * 3)
                    .map(|_| (128 - noise + rng.below(2 * noise as u64 + 1) as i32) as u8)
                    .collect();
                embed(&key, id, &mut img, w, h, 3);
                detect(&key, &img, w, h, 3).decide(0.0) == Decision::Detected(id)
            })
            .count()
    };
    assert_eq!((read_in_10(uneven, 3), read_in_10(even, 3)), (10, 10));
    assert_eq!((read_in_10(uneven, 20), read_in_10(even, 20)), (0, 10));
}

/// The default `embed` and `detect` are level `L`, checked against
/// the level's API and against its settings spelled out (parity packet, `A = 1`, blue,
/// `c = 1`; `wiener`, no correction). The default detector does not read the plain packet
/// of spec sections 3 to 6, which the explicit `embed_with` and `detect_with` embed
/// and read.
#[test]
fn default_embed_and_detect_are_level_l() {
    let mut rng = Rng(0x5eed_0d1f);
    let (w, h) = (128, 128);
    let t0 = Decoder::new(Code::Parity, 0);
    for case in 0..50 {
        let key = random_key(&mut rng);
        let id = rng.next() as u32;
        let noise = 1 + rng.below(3) as i32;
        let img = noisy_image(&mut rng, w, h, noise);
        let mut marked = img.clone();
        embed(&key, id, &mut marked, w, h, 3);
        let mut by_level = img.clone();
        embed_level(&key, id, Level::L, &mut by_level, w, h, 3);
        let mut spelled = img.clone();
        embed_coded(
            &key,
            id,
            Code::Parity,
            1,
            Pattern {
                chip: 1,
                channel: Channel::Blue,
            },
            &mut spelled,
            w,
            h,
            3,
        );
        assert_eq!(marked, by_level, "case {case}");
        assert_eq!(marked, spelled, "case {case}");

        let d = detect(&key, &marked, w, h, 3);
        assert_eq!(
            d.decide(0.0),
            Decision::Detected(id),
            "case {case}: noise={noise}"
        );
        assert_eq!(
            d,
            LevelDetector::new(Level::L).detect(&key, &marked, w, h, 3),
            "case {case}"
        );
        assert_eq!(
            d,
            detect_coded(
                &key,
                &blue_plane(&marked, 3),
                w,
                h,
                1,
                Prefilter::Wiener,
                &t0
            ),
            "case {case}"
        );
        assert_eq!(
            detect(&key, &img, w, h, 3).decide(0.0),
            Decision::NotDetected,
            "case {case}"
        );

        let mut legacy = img.clone();
        embed_with(&key, id, 1, Pattern::default(), &mut legacy, w, h, 3);
        assert_eq!(
            detect(&key, &legacy, w, h, 3).decide(0.0),
            Decision::NotDetected,
            "case {case}"
        );
        assert_eq!(
            detect_with(&key, &blue_plane(&legacy, 3), w, h, 1).decide(0.0),
            Decision::Detected(id),
            "case {case}"
        );
    }
}

#[test]
fn phase_search_recovers_a_shifted_crop() {
    let mut rng = Rng(0x5eed_0002);
    let (w, h) = (160, 160);
    let key = Key::poc();
    for case in 0..64 {
        let id = rng.next() as u32;
        let mut img = noisy_image(&mut rng, w, h, 2);
        embed_with(&key, id, 1, Pattern::default(), &mut img, w, h, 3);
        let (ox, oy) = (case % 8, case / 8);
        let (cw, ch) = (128, 128);
        let mut crop = Vec::with_capacity(cw * ch);
        for y in oy..oy + ch {
            for x in ox..ox + cw {
                crop.push(img[(y * w + x) * 3 + 2]);
            }
        }
        let d = detect_with(&key, &crop, cw, ch, 1);
        assert_eq!(d.decide(0.0), Decision::Detected(id), "offset ({ox}, {oy})");
        let best = d.best().unwrap();
        assert_eq!((best.dx, best.dy), ((8 - ox) % 8, (8 - oy) % 8));
    }
}

#[test]
fn wrong_key_does_not_detect() {
    let mut rng = Rng(0x5eed_0004);
    let (w, h) = (128, 128);
    for case in 0..100 {
        let key = random_key(&mut rng);
        let other = random_key(&mut rng);
        let mut img = noisy_image(&mut rng, w, h, 2);
        embed_with(
            &key,
            rng.next() as u32,
            4,
            Pattern::default(),
            &mut img,
            w,
            h,
            3,
        );
        let d = detect_with(&other, &blue_plane(&img, 3), w, h, 1);
        assert!(
            !matches!(d.decide(0.0), Decision::Detected(_)),
            "case {case}"
        );
    }
}

#[test]
fn flat_image_is_unknown() {
    // Residuals are identical in every tile, so every sigma is 0: undecodable.
    let (w, h) = (64, 64);
    let mut img = vec![128u8; w * h * 3];
    assert_eq!(
        detect_with(&Key::poc(), &blue_plane(&img, 3), w, h, 1).decide(0.0),
        Decision::Unknown
    );
    embed_with(&Key::poc(), 42, 2, Pattern::default(), &mut img, w, h, 3);
    assert_eq!(
        detect_with(&Key::poc(), &blue_plane(&img, 3), w, h, 1).decide(0.0),
        Decision::Unknown
    );
}

const CHIPS: [usize; 4] = [1, 2, 4, 8];
const CHANNELS: [Channel; 2] = [Channel::Blue, Channel::Luma];

/// Image side for a chip size: at least 128 pixels and at least 8 tiles per side.
fn side(chip: usize) -> usize {
    (64 * chip).max(128)
}

#[test]
fn chip_and_channel_embed_then_detect() {
    let mut rng = Rng(0x5eed_0006);
    for chip in CHIPS {
        for channel in CHANNELS {
            let pattern = Pattern { chip, channel };
            let (w, h) = (side(chip), side(chip));
            for case in 0..12 {
                let key = random_key(&mut rng);
                let id = rng.next() as u32;
                let amplitude = [1, 2, 4][rng.below(3) as usize];
                let noise = 1 + rng.below(3) as i32;
                let mut img = noisy_image(&mut rng, w, h, noise);
                embed_with(&key, id, amplitude, pattern, &mut img, w, h, 3);
                let d = detect_with(&key, &channel.plane(&img, 3), w, h, chip);
                assert!(
                    d.decodable > 64 * (chip * chip - 1),
                    "{pattern:?} case {case}: {} decodable",
                    d.decodable
                );
                assert_eq!(
                    d.decide(0.0),
                    Decision::Detected(id),
                    "{pattern:?} case {case}: A={amplitude} noise={noise}"
                );
                let best = d.best().unwrap();
                assert_eq!((best.dx, best.dy), (0, 0), "{pattern:?} case {case}");
            }
        }
    }
}

#[test]
fn phase_search_covers_the_whole_larger_tile() {
    // Crop offsets anywhere in [0, 8c)², including those of 8 and more, must be recovered.
    let mut rng = Rng(0x5eed_0007);
    let key = Key::poc();
    for (chip, channel, cases) in [
        (2, Channel::Blue, 256),
        (4, Channel::Luma, 64),
        (8, Channel::Blue, 16),
    ] {
        let pattern = Pattern { chip, channel };
        let tile = 8 * chip;
        let (cw, ch) = (4 * tile, 4 * tile);
        let (w, h) = (cw + tile, ch + tile);
        for case in 0..cases {
            let (ox, oy) = if cases == tile * tile {
                (case % tile, case / tile)
            } else {
                (
                    rng.below(tile as u64) as usize,
                    rng.below(tile as u64) as usize,
                )
            };
            let id = rng.next() as u32;
            let mut img = noisy_image(&mut rng, w, h, 2);
            embed_with(&key, id, 2, pattern, &mut img, w, h, 3);
            let plane = channel.plane(&img, 3);
            let mut crop = Vec::with_capacity(cw * ch);
            for y in oy..oy + ch {
                crop.extend_from_slice(&plane[y * w + ox..y * w + ox + cw]);
            }
            let d = detect_with(&key, &crop, cw, ch, chip);
            assert_eq!(
                d.decide(0.0),
                Decision::Detected(id),
                "{pattern:?} offset ({ox}, {oy})"
            );
            // With large chips a phase one pixel off loses little signal and can have the
            // largest Z_min, so require the exact phase to pass rather than to be the best.
            let phase = ((tile - ox) % tile, (tile - oy) % tile);
            assert!(
                d.passing.iter().any(|p| (p.dx, p.dy) == phase),
                "{pattern:?} offset ({ox}, {oy}): {:?}",
                d.passing
            );
        }
    }
}

#[test]
fn chip_and_channel_unmarked_and_wrong_key_are_not_detected() {
    let mut rng = Rng(0x5eed_0008);
    for chip in [2, 4, 8] {
        for channel in CHANNELS {
            let pattern = Pattern { chip, channel };
            let (w, h) = (side(chip), side(chip));
            for case in 0..40 {
                let key = if case % 2 == 0 {
                    Key::poc()
                } else {
                    random_key(&mut rng)
                };
                let noise = 1 + rng.below(40) as i32;
                let mut img = noisy_image(&mut rng, w, h, noise);
                if case % 4 == 3 {
                    // Marked with another key.
                    embed_with(
                        &random_key(&mut rng),
                        rng.next() as u32,
                        4,
                        pattern,
                        &mut img,
                        w,
                        h,
                        3,
                    );
                }
                let d = detect_with(&key, &channel.plane(&img, 3), w, h, chip);
                assert!(
                    !matches!(d.decide(0.0), Decision::Detected(_)),
                    "{pattern:?} case {case}: {d:?}"
                );
            }
        }
    }
}

/// Scale candidates `0.98^i` for `i` in `0..36`, from 1 down to about 0.49. A factor of
/// 0.5 is not on this grid (nearest 0.5032), so a round trip does not rely on an exact
/// candidate.
fn coarse_scales() -> Vec<f64> {
    (0..36).map(|i| 0.98f64.powi(i)).collect()
}

#[test]
fn scale_one_equals_detect_with() {
    let mut rng = Rng(0x5eed_000b);
    for chip in [1, 2] {
        let mut img = noisy_image(&mut rng, 128, 128, 2);
        embed_with(
            &Key::poc(),
            99,
            2,
            Pattern {
                chip,
                channel: Channel::Luma,
            },
            &mut img,
            128,
            128,
            3,
        );
        let plane = Channel::Luma.plane(&img, 3);
        assert_eq!(
            detect_scaled(&Key::poc(), &plane, 128, 128, chip, &[1.0]),
            detect_with(&Key::poc(), &plane, 128, 128, chip)
        );
    }
}

/// Halves a plane by averaging each 2 × 2 block, rounding half up. Written here, apart
/// from the library's resampler, so that the round trip does not test it against itself.
fn halve(plane: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(w / 2 * h / 2);
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            let s: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .iter()
                .map(|(u, v)| plane[(2 * y + v) * w + 2 * x + u] as u32)
                .sum();
            out.push(((s + 2) / 4) as u8);
        }
    }
    out
}

#[test]
fn scale_search_reads_a_halved_image() {
    let mut rng = Rng(0x5eed_000c);
    let scales = coarse_scales();
    let key = Key::poc();
    // Chips of 1 or 2 pixels become sub-pixel after halving and do not survive it (see the
    // assisted restore in the results), so only larger chips are expected to be read.
    for (chip, channel) in [(4, Channel::Luma), (4, Channel::Blue), (8, Channel::Luma)] {
        let (w, h) = (256, 256);
        for case in 0..3 {
            let id = rng.next() as u32;
            let mut img = noisy_image(&mut rng, w, h, 2);
            embed_with(&key, id, 4, Pattern { chip, channel }, &mut img, w, h, 3);
            let small = halve(&channel.plane(&img, 3), w, h);
            let (sw, sh) = (w / 2, h / 2);
            // Without the search the period is wrong, and nothing is found.
            let plain = detect_with(&key, &small, sw, sh, chip);
            assert!(
                !matches!(plain.decide(0.0), Decision::Detected(_)),
                "chip {chip} {channel:?} case {case}: {plain:?}"
            );
            let d = detect_scaled(&key, &small, sw, sh, chip, &scales);
            assert_eq!(
                d.decide(0.0),
                Decision::Detected(id),
                "chip {chip} {channel:?} case {case}"
            );
            let best = d.best().unwrap();
            assert!(
                (best.scale - 0.5).abs() < 0.02,
                "chip {chip} {channel:?} case {case}: best scale {}",
                best.scale
            );
        }
    }
}

#[test]
fn scale_search_unmarked_and_wrong_key_are_not_detected() {
    // The scale search multiplies the hypotheses by the number of scales (36 here), so the
    // false-positive guard is repeated with it on.
    let mut rng = Rng(0x5eed_000d);
    let scales = coarse_scales();
    for chip in [1, 2, 4] {
        for channel in CHANNELS {
            let pattern = Pattern { chip, channel };
            let (w, h) = (128, 128);
            for case in 0..12 {
                let key = if case % 2 == 0 {
                    Key::poc()
                } else {
                    random_key(&mut rng)
                };
                let noise = 1 + rng.below(40) as i32;
                let mut img = noisy_image(&mut rng, w, h, noise);
                if case % 4 == 3 {
                    embed_with(
                        &random_key(&mut rng),
                        rng.next() as u32,
                        4,
                        pattern,
                        &mut img,
                        w,
                        h,
                        3,
                    );
                }
                let d = detect_scaled(&key, &channel.plane(&img, 3), w, h, chip, &scales);
                // Every scale was searched. After resampling and rounding, a few hypotheses
                // have a correlation of exactly 0 and are undecodable, so not all of them.
                let all = scales.len() * 64 * chip * chip;
                assert!(
                    d.decodable <= all && d.decodable * 100 >= all * 95,
                    "{pattern:?} case {case}: {} of {all}",
                    d.decodable
                );
                assert!(
                    !matches!(d.decide(0.0), Decision::Detected(_)),
                    "{pattern:?} case {case}: {d:?}"
                );
            }
        }
    }
}

/// Halves an interleaved RGB image with [`halve`] on each channel.
fn halve_rgb(img: &[u8], w: usize, h: usize) -> Vec<u8> {
    let planes: Vec<Vec<u8>> = (0..3)
        .map(|c| {
            halve(
                &img.iter().skip(c).step_by(3).copied().collect::<Vec<u8>>(),
                w,
                h,
            )
        })
        .collect();
    (0..w / 2 * h / 2)
        .flat_map(|i| planes.iter().map(move |p| p[i]))
        .collect()
}

/// The scale search runs under levels `M` and `H` (with the prefilter, the decoder and, for
/// `H`, the synchronization at every scale): a halved image is not read by level `M` as it
/// is, and is read with the search on a fine grid. Level `H` reads it without the search
/// (see `level_h_reads_unknown_downscales_without_a_scale_search`) and with the coarse grid
/// of step 0.2, because its synchronization takes up the factor left between two scales.
#[test]
fn levels_read_a_halved_image_with_the_scale_search() {
    let mut rng = Rng(0x5eed_0151);
    let key = Key::poc();
    let (w, h) = (256, 256);
    for (level, scales) in [
        (Level::M, coarse_scales()),
        (Level::H, scale_grid(0.2, 0.5)),
    ] {
        for case in 0..2 {
            let id = rng.next() as u32;
            let mut img = noisy_image(&mut rng, w, h, 2);
            embed_level(&key, id, level, &mut img, w, h, 3);
            let small = halve_rgb(&img, w, h);
            if level == Level::M {
                let plain = LevelDetector::new(level).detect(&key, &small, w / 2, h / 2, 3);
                assert!(
                    !matches!(plain.decide(0.0), Decision::Detected(_)),
                    "{level:?} case {case}: {plain:?}"
                );
            }
            let det = LevelDetector::new(level).with_scales(scales.clone());
            let d = det.detect(&key, &small, w / 2, h / 2, 3);
            assert_eq!(
                d.decide(0.0),
                Decision::Detected(id),
                "{level:?} case {case}"
            );
            let best = d.best().unwrap();
            // Under `H` the estimated map takes up what the scale leaves.
            let total = best.scale * (best.map[0] * best.map[3] - best.map[1] * best.map[2]).sqrt();
            assert!(
                (total - 0.5).abs() < 0.02,
                "{level:?} case {case}: scale {} map {:?}",
                best.scale,
                best.map
            );
        }
    }
}

/// Level `H` reads images downscaled to 75 % and 50 % without knowing the original size and
/// without a scale search: its synchronization's scale range reaches 0.45, and among
/// lattices that explain the same peaks it keeps the densest. With the earlier range
/// (0.8 to 1.25) neither downscale is read, and without the densest lattice the halved
/// images are not (their tile lattice has sublattices of the tile's own size in range,
/// which score alike), so this fails if either part is removed. The peak voting and the
/// harmonic order of `H` (`docs/contributing/results/2026-12-03-lattice-scoring.md`) also reach the halved
/// tile's lattice (a sublattice covers only part of the tile's harmonics), so the
/// densest-lattice part is checked without them.
#[test]
fn level_h_reads_unknown_downscales_without_a_scale_search() {
    let mut rng = Rng(0x5eed_0155);
    let key = Key::poc();
    let (w, h) = (256, 256);
    let level_h = LevelDetector::new(Level::H);
    assert_eq!(level_h.hypotheses(), 7168);
    let narrow = {
        let mut d = LevelDetector::new(Level::H);
        d.sync = d.sync.map(|s| Sync {
            min_scale: 0.8,
            ..s
        });
        d
    };
    let loose = {
        let mut d = LevelDetector::new(Level::H);
        d.sync = d.sync.map(|s| Sync {
            dense: false,
            vote: false,
            harmonic: false,
            ..s
        });
        d
    };
    let mut loose_halved_reads = 0;
    for case in 0..4 {
        let id = rng.next() as u32;
        let mut img = noisy_image(&mut rng, w, h, 2);
        embed_level(&key, id, Level::H, &mut img, w, h, 3);
        let halved = (halve_rgb(&img, w, h), w / 2, h / 2);
        let three_quarters = {
            let planes: Vec<Vec<u8>> = (0..3)
                .map(|c| {
                    rakkan_detect::internals::resample(
                        &img.iter().skip(c).step_by(3).copied().collect::<Vec<u8>>(),
                        w,
                        h,
                        192,
                        192,
                    )
                })
                .collect();
            (
                (0..192 * 192)
                    .flat_map(|i| planes.iter().map(move |p| p[i]))
                    .collect::<Vec<u8>>(),
                192,
                192,
            )
        };
        for (name, (small, sw, sh), factor) in
            [("50 %", &halved, 0.5), ("75 %", &three_quarters, 0.75)]
        {
            let (d, est) = detect_level_with_maps(&level_h, &key, small, *sw, *sh, 3);
            assert_eq!(
                d.decide(0.0),
                Decision::Detected(id),
                "{name} case {case}: {est:?}"
            );
            let best = d.best().unwrap();
            assert!(
                best.scale == 1.0
                    && (best.map[0] - factor).abs() < 0.01
                    && (best.map[3] - factor).abs() < 0.01,
                "{name} case {case}: {best:?}"
            );
            let n = narrow.detect(&key, small, *sw, *sh, 3);
            assert!(
                !matches!(n.decide(0.0), Decision::Detected(_)),
                "{name} case {case}: read with the range from 0.8"
            );
            if factor == 0.5
                && matches!(
                    loose.detect(&key, small, *sw, *sh, 3).decide(0.0),
                    Decision::Detected(_)
                )
            {
                loose_halved_reads += 1;
            }
        }
    }
    assert!(
        loose_halved_reads < 4,
        "every halved image was read without the densest lattice"
    );
}

/// A level's scale search counts every hypothesis of every scale in its bound and its
/// p-value, as the synchronization counts its maps, and the scale 1 alone is the level.
#[test]
fn level_scale_search_counts_its_hypotheses() {
    let mut rng = Rng(0x5eed_0152);
    let key = Key::poc();
    let (w, h) = (128, 128);
    for level in [Level::M, Level::H] {
        let plain = LevelDetector::new(level);
        let det = LevelDetector::new(level).with_scales(coarse_scales());
        assert_eq!(
            det.hypotheses(),
            coarse_scales().len() * plain.hypotheses(),
            "{level:?}"
        );
        let ratio = det.fair_coin_bound() / plain.fair_coin_bound();
        assert!(
            (ratio - coarse_scales().len() as f64).abs() < 1e-9,
            "{level:?}: {ratio}"
        );
        for case in 0..3 {
            let noise = 1 + rng.below(30) as i32;
            let img = noisy_image(&mut rng, w, h, noise);
            let one = LevelDetector::new(level).with_scales(vec![1.0]);
            let one = detect_level_with_maps(&one, &key, &img, w, h, 3);
            let base = detect_level_with_maps(&plain, &key, &img, w, h, 3);
            assert_eq!(one, base, "{level:?} case {case}");
            let d = det.detect(&key, &img, w, h, 3);
            let n = d.decodable;
            assert!(
                n > 20 * base.0.decodable && n <= det.hypotheses(),
                "{level:?} case {case}: {n}"
            );
            // Of the `n` hypotheses, those of a second reading accept one syndrome.
            let first = {
                let mut det = det.clone();
                det.sync = det.sync.map(|s| Sync { reread: false, ..s });
                det.detect(&key, &img, w, h, 3).decodable
            };
            assert!(level == Level::H || first == n, "{level:?} case {case}");
            let passes = (first * plain.decoder.syndromes() + n - first) as f64 / 4_294_967_296.0;
            assert!(
                (d.fair_coin_passes - passes).abs() < 1e-15
                    && d.fair_coin_passes <= det.fair_coin_bound(),
                "{level:?} case {case}"
            );
            assert!(d.p_value() >= d.fair_coin_passes, "{level:?} case {case}");
            assert!(
                !matches!(d.decide(0.0), Decision::Detected(_)),
                "{level:?} case {case}: {d:?}"
            );
        }
    }
}

const FILTERS: [Prefilter; 2] = [Prefilter::HighPass, Prefilter::Wiener];

#[test]
fn prefilter_none_equals_detect_with() {
    let mut rng = Rng(0x5eed_000e);
    for chip in [1, 2] {
        let mut img = noisy_image(&mut rng, 128, 128, 3);
        embed_with(
            &Key::poc(),
            5,
            1,
            Pattern {
                chip,
                channel: Channel::Blue,
            },
            &mut img,
            128,
            128,
            3,
        );
        let plane = blue_plane(&img, 3);
        assert_eq!(
            detect_prefiltered(&Key::poc(), &plane, 128, 128, chip, Prefilter::None),
            detect_with(&Key::poc(), &plane, 128, 128, chip)
        );
    }
}

#[test]
fn highpass_shifts_the_pattern_by_a_constant_away_from_the_border() {
    // On a flat image the pattern is all the content, and every full 8c × 8c window holds
    // each tile position c² times, so the filtered value is the pattern minus one constant.
    for chip in [1, 2, 3] {
        let pattern = Pattern {
            chip,
            channel: Channel::Blue,
        };
        let side = 64 * chip;
        let mut img = vec![100u8; side * side * 3];
        embed_with(
            &Key::poc(),
            0x1234_5678,
            4,
            pattern,
            &mut img,
            side,
            side,
            3,
        );
        let plane = blue_plane(&img, 3);
        let f = prefilter(&plane, side, side, chip, Prefilter::HighPass);
        let (lo, hi) = (4 * chip, side - 4 * chip);
        let shift = plane[lo * side + lo] as f64 - f[lo * side + lo];
        for y in lo..=hi {
            for x in lo..=hi {
                let i = y * side + x;
                assert!(
                    (plane[i] as f64 - f[i] - shift).abs() < 1e-9,
                    "chip {chip} ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn prefiltered_embed_then_detect() {
    let mut rng = Rng(0x5eed_000f);
    for filter in FILTERS {
        for chip in CHIPS {
            for channel in CHANNELS {
                let pattern = Pattern { chip, channel };
                let (w, h) = (side(chip), side(chip));
                for case in 0..4 {
                    let id = rng.next() as u32;
                    let amplitude = [1, 2, 4][rng.below(3) as usize];
                    let noise = 1 + rng.below(3) as i32;
                    let mut img = noisy_image(&mut rng, w, h, noise);
                    embed_with(&Key::poc(), id, amplitude, pattern, &mut img, w, h, 3);
                    let d = detect_prefiltered(
                        &Key::poc(),
                        &channel.plane(&img, 3),
                        w,
                        h,
                        chip,
                        filter,
                    );
                    assert_eq!(
                        d.decide(0.0),
                        Decision::Detected(id),
                        "{filter:?} {pattern:?} case {case}: A={amplitude} noise={noise}"
                    );
                }
            }
        }
    }
}

#[test]
fn prefiltered_unmarked_and_wrong_key_are_not_detected() {
    let mut rng = Rng(0x5eed_0010);
    for filter in FILTERS {
        for chip in [1, 2, 4] {
            for channel in CHANNELS {
                let pattern = Pattern { chip, channel };
                let (w, h) = (side(chip), side(chip));
                for case in 0..20 {
                    let key = if case % 2 == 0 {
                        Key::poc()
                    } else {
                        random_key(&mut rng)
                    };
                    let noise = 1 + rng.below(40) as i32;
                    let mut img = noisy_image(&mut rng, w, h, noise);
                    if case % 4 == 3 {
                        embed_with(
                            &random_key(&mut rng),
                            rng.next() as u32,
                            4,
                            pattern,
                            &mut img,
                            w,
                            h,
                            3,
                        );
                    }
                    let d = detect_prefiltered(&key, &channel.plane(&img, 3), w, h, chip, filter);
                    assert!(
                        !matches!(d.decide(0.0), Decision::Detected(_)),
                        "{filter:?} {pattern:?} case {case}: {d:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn wiener_reads_a_mark_that_strong_texture_hides_from_the_plain_detector() {
    // One fixed case, not a rate: the left three quarters carry noise of ±60 levels, the
    // right quarter ±1. The plain detector averages all tiles alike; the Wiener prefilter
    // weights the quiet quarter up.
    let mut rng = Rng(0x5eed_0011);
    let (w, h) = (256, 256);
    let mut img = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let noise: i32 = if x < 192 { 60 } else { 1 };
            let v = 128 + rng.below(2 * noise as u64 + 1) as i32 - noise;
            img[(y * w + x) * 3..][..3].fill(v as u8);
        }
    }
    embed_with(
        &Key::poc(),
        0xC0FFEE,
        1,
        Pattern::default(),
        &mut img,
        w,
        h,
        3,
    );
    let plane = blue_plane(&img, 3);
    assert!(!matches!(
        detect_with(&Key::poc(), &plane, w, h, 1).decide(0.0),
        Decision::Detected(_)
    ));
    assert_eq!(
        detect_prefiltered(&Key::poc(), &plane, w, h, 1, Prefilter::Wiener).decide(0.0),
        Decision::Detected(0xC0FFEE)
    );
}

// A pipeline check of the masked embedding with the unchanged detector, not a rate: low
// noise, gain 16 (one level where the image is flat).
#[test]
fn masked_embed_then_detect() {
    let mut rng = Rng(0x5eed_0012);
    let masking = Masking { knee: 29, max: 8 };
    for filter in [Prefilter::None, Prefilter::HighPass, Prefilter::Wiener] {
        for chip in [1, 2] {
            for channel in CHANNELS {
                let pattern = Pattern { chip, channel };
                let (w, h) = (side(chip), side(chip));
                for case in 0..5 {
                    let key = random_key(&mut rng);
                    let id = rng.next() as u32;
                    let noise = 1 + rng.below(3) as i32;
                    let mut img = noisy_image(&mut rng, w, h, noise);
                    embed_masked(&key, id, 16, masking, pattern, &mut img, w, h, 3);
                    let d = detect_prefiltered(&key, &channel.plane(&img, 3), w, h, chip, filter);
                    assert_eq!(
                        d.decide(0.0),
                        Decision::Detected(id),
                        "{filter:?} {pattern:?} case {case}"
                    );
                }
            }
        }
    }
}

/// The parity packet, embedded and read back with the decoder of its code, with and without
/// correction; the plain check, which expects the magic in the head bits, does not read it,
/// and the parity decoder does not read a plain packet.
#[test]
fn parity_code_embed_then_detect() {
    let mut rng = Rng(0x5eed_00ec);
    let (w, h) = (128, 128);
    let (t0, t2) = (Decoder::new(Code::Parity, 0), Decoder::new(Code::Parity, 2));
    for case in 0..50 {
        let key = random_key(&mut rng);
        let id = rng.next() as u32;
        let mut img = noisy_image(&mut rng, w, h, 2);
        let mut plain = img.clone();
        embed_coded(
            &key,
            id,
            Code::Parity,
            2,
            Pattern::default(),
            &mut img,
            w,
            h,
            3,
        );
        let plane = blue_plane(&img, 3);
        for dec in [&t0, &t2] {
            let d = detect_coded(&key, &plane, w, h, 1, Prefilter::None, dec);
            assert_eq!(
                d.decide(0.0),
                Decision::Detected(id),
                "case {case}, t = {}",
                dec.max_errors()
            );
            // A pass gives the fair-coin expected number of passes, N_t · 2⁻³² per hypothesis.
            let expected = (d.decodable * dec.syndromes()) as f64 / 4_294_967_296.0;
            assert!(
                (d.p_value() - expected).abs() <= 1e-12 * expected,
                "case {case}: {}",
                d.p_value()
            );
        }
        assert_eq!(
            detect_with(&key, &plane, w, h, 1).decide(0.0),
            Decision::NotDetected,
            "case {case}"
        );
        embed_with(&key, id, 2, Pattern::default(), &mut plain, w, h, 3);
        let d = detect_coded(&key, &blue_plane(&plain, 3), w, h, 1, Prefilter::None, &t0);
        assert_eq!(d.decide(0.0), Decision::NotDetected, "case {case}");
    }
}
