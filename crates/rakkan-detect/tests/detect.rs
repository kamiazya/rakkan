//! Seeded tests of the detector alone: unmarked images, too-small images, resampling. Tests
//! that embed and then detect are in `crates/rakkan-eval/tests/roundtrip.rs`.

use core::num::NonZeroU32;
use rakkan_detect::internals::{binomial32_cdf, resample};
use rakkan_detect::{blue_plane, detect_with, Decision};
use rakkan_format::Key;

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
fn unmarked_images_are_not_detected() {
    let mut rng = Rng(0x5eed_0003);
    let (w, h) = (128, 128);
    for case in 0..300 {
        let key = if case % 2 == 0 {
            Key::poc()
        } else {
            random_key(&mut rng)
        };
        let noise = 1 + rng.below(40) as i32;
        let img = noisy_image(&mut rng, w, h, noise);
        let d = detect_with(&key, &blue_plane(&img, 3), w, h, 1);
        assert!(
            !matches!(d.decide(0.0), Decision::Detected(_)),
            "case {case}: {d:?}"
        );
    }
}

#[test]
fn too_small_is_unknown() {
    let (w, h) = (15, 15); // at most one complete tile per phase
    let img = vec![77u8; w * h * 3];
    assert_eq!(
        detect_with(&Key::poc(), &blue_plane(&img, 3), w, h, 1).decide(0.0),
        Decision::Unknown
    );
}

#[test]
fn resample_vectors() {
    // Worked out by hand: output pixel i samples the input at (i + 0.5) · 2 / 4 − 0.5,
    // i.e. at −0.25 (clamped to 0), 0.25, 0.75 and 1.25 (clamped to 1).
    assert_eq!(resample(&[0, 100], 2, 1, 4, 1), vec![0, 25, 75, 100]);
    assert_eq!(resample(&[0, 100], 1, 2, 1, 4), vec![0, 25, 75, 100]);
    // Halving takes the mean of each pair of pixels.
    assert_eq!(resample(&[10, 20, 30, 50], 4, 1, 2, 1), vec![15, 40]);
    let mut rng = Rng(0x5eed_000a);
    let img: Vec<u8> = (0..30 * 20).map(|_| rng.below(256) as u8).collect();
    assert_eq!(
        resample(&img, 30, 20, 30, 20),
        img,
        "same size is the identity"
    );
    assert!(
        resample(&[77; 30 * 20], 30, 20, 41, 27)
            .iter()
            .all(|&v| v == 77),
        "a flat image stays flat"
    );
}

#[test]
fn binomial32_cdf_values() {
    let two32 = 4_294_967_296.0;
    assert_eq!(binomial32_cdf(0), 1.0 / two32);
    assert_eq!(binomial32_cdf(1), 33.0 / two32);
    assert_eq!(binomial32_cdf(2), (1.0 + 32.0 + 496.0) / two32);
    assert_eq!(binomial32_cdf(31), 1.0 - 1.0 / two32);
    assert_eq!(binomial32_cdf(32), 1.0);
    // Symmetry: P(W ≤ 15) = (1 − P(W = 16)) / 2, with C(32, 16) = 601,080,390.
    assert_eq!(binomial32_cdf(15), (1.0 - 601_080_390.0 / two32) / 2.0);
}

/// On unmarked noise images, where the read bits are close to fair coins, the p-value is not
/// smaller than it should be: at most a fraction `α` of the images (plus sampling slack)
/// get `p ≤ α`. The syndrome weights cover every decodable hypothesis, and their mean is
/// near the binomial's 16.
#[test]
fn p_value_on_unmarked_noise_is_not_too_small() {
    let mut rng = Rng(0x5eed_0112);
    let (w, h) = (64, 64);
    let n = 400;
    let mut ps = Vec::new();
    let (mut weights, mut count) = (0usize, 0usize);
    for _ in 0..n {
        let key = random_key(&mut rng);
        let noise = 1 + rng.below(40) as i32;
        let img = noisy_image(&mut rng, w, h, noise);
        let d = detect_with(&key, &blue_plane(&img, 3), w, h, 1);
        assert_eq!(d.syndrome_weights.iter().sum::<usize>(), d.decodable);
        weights += d
            .syndrome_weights
            .iter()
            .enumerate()
            .map(|(w, &c)| w * c)
            .sum::<usize>();
        count += d.decodable;
        ps.push(d.p_value());
    }
    let mean = weights as f64 / count as f64;
    assert!((mean - 16.0).abs() < 0.1, "mean syndrome weight {mean}");
    for alpha in [0.5, 0.2, 0.1, 0.05] {
        let k = ps.iter().filter(|&&p| p <= alpha).count();
        // Three binomial standard deviations above the expected count.
        let slack = 3.0 * (n as f64 * alpha * (1.0 - alpha)).sqrt();
        assert!(
            (k as f64) <= n as f64 * alpha + slack,
            "α = {alpha}: {k} of {n}"
        );
    }
}
