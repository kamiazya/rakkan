//! Input-contract tests of the detector (#27): they pin what the public functions do today on
//! arguments outside their documented domain, beyond the plane sizes and chip sizes of
//! `tests/boundaries.rs`, so that a later change of contract (a checked type, a `Result`, a
//! documented panic) shows up as a failing test. A pinned panic or silent result is not
//! thereby intended. Tests marked "debug" depend on overflow checks, which the test profile
//! has and a release build has not. No test allocates more than a few kilobytes: the sizes
//! that overflow are rejected before any allocation.
// `usize` constants of 64-bit targets, such as `1 << 61`.
#![cfg(target_pointer_width = "64")]

use rakkan_detect::internals::{
    autocorrelation, detect_level_with_maps, detect_scaled, fft, lattices, passing, prefilter,
    warp, warp_homography, Autocorrelation, Homography, Prefilter, Sync,
};
use rakkan_detect::{detect, detect_any_level, scale_grid, Decision, Detection, LevelDetector};
use rakkan_format::{Key, Level};

/// The message of the panic of `f`; fails if `f` returns.
fn panic_message<R>(f: impl FnOnce() -> R) -> String {
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .err()
        .expect("expected a panic");
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

/// Bytes of a fixed xorshift sequence (independent of the code under test).
fn noise(n: usize) -> Vec<u8> {
    let mut x = 0x2545_F491u32;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x >> 24) as u8
        })
        .collect()
}

/// Current behaviour, not endorsed: counterexample 1 of #27; update this test when the
/// contract changes.
///
/// The detector checks the plane it derives, not the interleaved buffer: a buffer with a
/// trailing partial pixel (2 bytes more than `width · height · 3`) is accepted and read as
/// the exact buffer, while every embedding function rejects it.
#[test]
fn currently_a_trailing_partial_pixel_is_accepted_by_detection() {
    let key = Key::poc();
    let (w, h) = (24, 24);
    let exact = noise(w * h * 3);
    let mut longer = exact.clone();
    longer.extend([1, 2]);
    let d = detect(&key, &exact, w, h, 3);
    assert!(d.decodable > 0, "the search ran");
    assert_eq!(detect(&key, &longer, w, h, 3), d);
    assert_eq!(
        detect_any_level(&key, &longer, w, h, 3),
        detect_any_level(&key, &exact, w, h, 3)
    );
    // A whole extra pixel is a plane of the wrong size.
    longer.push(3);
    let m = panic_message(|| detect(&key, &longer, w, h, 3));
    assert!(m.contains("buffer size does not match the image"), "{m}");
    assert!(m.contains("577"), "the plane of 24 · 24 + 1 values: {m}");
}

/// Current behaviour, not endorsed: counterexample 4 of #27; update this test when the
/// contract changes.
///
/// Fewer than 3 bytes per pixel: 0 is rejected by the standard library's chunking, 1 or 2
/// fail on an index when a pixel is present, and an empty buffer gives `Unknown`. None of the
/// messages names the contract (#69, item 3).
#[test]
fn currently_detection_with_fewer_than_three_channels() {
    let key = Key::poc();
    for &level in Level::ALL {
        let det = LevelDetector::new(level);
        assert!(
            panic_message(|| det.detect(&key, &[0; 12], 2, 2, 0)).contains("chunk size"),
            "{}",
            level.name()
        );
        for channels in [1, 2] {
            let m = panic_message(|| det.detect(&key, &[0; 8], 2, 2, channels));
            assert!(m.starts_with("index out of bounds"), "{m}");
            let d = det.detect(&key, &[], 0, 0, channels);
            assert_eq!(d.decide(0.0), Decision::Unknown);
        }
    }
}

/// An image without pixels passes a limit on the number of pixels however long its other side
/// is, so the work must not grow with that side.
#[test]
fn an_empty_image_with_a_long_side_is_read_at_once() {
    for (w, h) in [(0, usize::MAX), (usize::MAX, 0)] {
        for filter in [Prefilter::None, Prefilter::HighPass, Prefilter::Wiener] {
            assert!(prefilter(&[], w, h, 4, filter).is_empty());
        }
        for &level in Level::ALL {
            let det = LevelDetector::new(level);
            let (d, maps) = detect_level_with_maps(&det, &Key::poc(), &[], w, h, 3);
            assert_eq!((d.decide(0.0), maps.len()), (Decision::Unknown, 0));
        }
    }
}

/// Current behaviour, not endorsed: counterexample 5 of #27; update this test when the
/// contract changes.
///
/// The scale search on an image without pixels: a scale that keeps the size searches the
/// plane as it is (nothing decodable), any other resamples it, which rejects the empty image
/// (#69, item 4).
#[test]
fn currently_the_scale_search_on_an_empty_image() {
    let key = Key::poc();
    assert_eq!(detect_scaled(&key, &[], 0, 5, 1, &[1.0]).decodable, 0);
    assert!(panic_message(|| detect_scaled(&key, &[], 0, 5, 1, &[0.5]))
        .contains("the image must not be empty"));
    let det = LevelDetector::new(Level::L).with_scales(vec![0.5]);
    assert!(
        panic_message(|| det.detect(&key, &[], 0, 5, 3)).contains("the image must not be empty")
    );
}

/// A list that would never end is a panic, not a loop that fills the memory: a step that
/// leaves 1 unchanged, and a minimum so small that the last factors round to themselves. On
/// both sides of the first case and at the smallest minimum, a step that does move works.
#[test]
fn a_scale_grid_that_cannot_reach_the_minimum_is_a_panic() {
    let tiny = 2f64.powi(-54);
    for (step, min) in [(tiny, 0.5), (f64::MIN_POSITIVE, 0.5), (0.01, 5e-324)] {
        let message = panic_message(|| scale_grid(step, min));
        assert!(message.contains("too small"), "{step:e} {min:e}: {message}");
    }
    // The next larger step moves 1 down by one unit in the last place, which is enough here.
    let next = f64::from_bits(tiny.to_bits() + 1);
    let below_one = 1.0 - f64::EPSILON / 2.0;
    assert_eq!(scale_grid(next, below_one), [1.0, below_one]);
    assert_eq!(scale_grid(0.5, 5e-324).len(), 1075);
}

/// Scales are checked when the search runs, not when a detector is built: a scale that is
/// not positive and finite is rejected by the search, an empty list by
/// [`LevelDetector::with_scales`].
#[test]
fn scales_are_checked_when_searched() {
    let key = Key::poc();
    let plane = [7u8; 4];
    for s in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            panic_message(|| detect_scaled(&key, &plane, 2, 2, 1, &[s]))
                .contains("a scale must be positive and finite"),
            "{s}"
        );
    }
    let det = LevelDetector::new(Level::L).with_scales(vec![f64::NAN]);
    assert!(panic_message(|| det.detect(&key, &[7; 12], 2, 2, 3))
        .contains("a scale must be positive and finite"));
    assert!(
        panic_message(|| LevelDetector::new(Level::L).with_scales(Vec::new()))
            .contains("a scale search needs at least one scale")
    );
}

/// Current behaviour, not endorsed: counterexample 12 of #27; update this test when the
/// contract changes.
///
/// The decision with a threshold that is not a number: `z_min ≥ NaN` is false, so a pass
/// gives `Unknown`; with `−∞` every pass meets the threshold.
#[test]
fn currently_the_decision_with_extreme_thresholds() {
    let mut d = Detection::empty();
    d.decodable = 1;
    d.passing.push(passing((0, 0), 42, 0.0, 0));
    assert_eq!(d.decide(f64::NAN), Decision::Unknown);
    assert_eq!(d.decide(f64::NEG_INFINITY), Decision::Detected(42));
    assert_eq!(d.decide(0.0), Decision::Detected(42));
    assert_eq!(d.decide(f64::MIN_POSITIVE), Decision::Unknown);
}

/// Current behaviour, not endorsed: counterexample 8 of #27; update this test when the
/// contract changes.
///
/// [`Autocorrelation::at`] and [`Autocorrelation::peak_near`] at lags far outside the range:
/// `i64::MAX` is outside (`None`), `i64::MIN` overflows `abs` (debug), a NaN lag rounds to
/// 0 and is read as the origin, and an infinite one saturates to `i64::MAX` or `i64::MIN`.
/// The neighbours are visited from `−1`: at `+∞` the first, `i64::MAX − 1`, is outside the
/// range and the result is `None` before `i64::MAX + 1` is formed; at `−∞` the first is
/// `i64::MIN − 1`, which overflows (debug). The outcome depends on the sign.
#[test]
fn currently_autocorrelation_lags_at_the_extremes() {
    let values: Vec<f64> = (0..25).map(|i| if i == 12 { 1.0 } else { 0.1 }).collect();
    let r = Autocorrelation { max_lag: 2, values };
    assert_eq!(r.at(0, 0), Some(1.0));
    assert_eq!(r.at(i64::MAX, 0), None);
    assert_eq!(r.at(3, 0), None);
    assert_eq!(r.peak_near((f64::NAN, f64::NAN)), r.peak_near((0.0, 0.0)));
    assert!(r.peak_near((0.0, 0.0)).is_some());
    assert_eq!(r.peak_near((f64::INFINITY, 0.0)), None);
    if cfg!(debug_assertions) {
        assert!(panic_message(|| r.at(i64::MIN, 0)).contains("overflow"));
        for q in [(0.0, f64::NEG_INFINITY), (f64::NEG_INFINITY, 0.0)] {
            assert!(
                panic_message(|| r.peak_near(q)).contains("overflow"),
                "{q:?}"
            );
        }
    }
}

/// Current behaviour, not endorsed: counterexample 9 of #27; update this test when the
/// contract changes.
///
/// A plane with a NaN value is not constant, so [`autocorrelation`] returns a value, and it
/// is NaN at every lag.
#[test]
fn currently_autocorrelation_propagates_nan() {
    let r = autocorrelation(&[0.0, 1.0, f64::NAN, 0.0], 2, 2, 1).expect("not constant");
    assert_eq!(r.values.len(), 9);
    assert!(r.values.iter().all(|v| v.is_nan()));
    assert!(autocorrelation(&[3.0; 4], 2, 2, 1).is_none());
}

/// Current behaviour, not endorsed: counterexamples 6 and 7 of #27; update this test when the
/// contract changes.
///
/// [`warp`] and [`warp_homography`] differ on a map that does not preserve orientation
/// (determinant 0, negative or NaN): `warp` panics, `warp_homography` returns `None`. Both
/// accept a tiny positive determinant, for which the output size saturates and its product
/// overflows (debug).
#[test]
fn currently_warps_of_degenerate_and_tiny_maps() {
    let plane = [1u8, 2, 3, 4];
    for a in [
        [0.0, 0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 1.0],
        [f64::NAN, 0.0, 0.0, 1.0],
    ] {
        assert!(
            panic_message(|| warp(&plane, 2, 2, a)).contains("the map must preserve orientation"),
            "{a:?}"
        );
        assert!(warp_homography(&plane, 2, 2, &Homography { a, g: [0.0; 2] }).is_none());
    }
    if cfg!(debug_assertions) {
        let a = [1e-150, 0.0, 0.0, 1e-150];
        assert!(panic_message(|| warp(&plane, 2, 2, a)).contains("overflow"));
        assert!(
            panic_message(|| warp_homography(&plane, 2, 2, &Homography { a, g: [0.0; 2] }))
                .contains("overflow")
        );
    }
}

/// [`fft`] takes power-of-two lengths only, which excludes 0; length 1 is the identity.
#[test]
fn fft_lengths() {
    assert!(panic_message(|| fft(&mut [], &mut [], false))
        .contains("the length must be a power of two"));
    let (mut re, mut im) = ([3.0], [-2.0]);
    fft(&mut re, &mut im, true);
    assert_eq!((re, im), ([3.0], [-2.0]));
}

/// The lattice estimate does not check its chip size or [`Sync`] parameters: `8 · chip`
/// overflows for chip `2⁶¹`, and an infinite `max_scale` saturates the lag and overflows
/// when 2 is added (both debug).
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "the overflow panics need overflow checks"
)]
fn lattice_parameters_overflow() {
    let plane = noise(16 * 16);
    assert!(
        panic_message(|| lattices(&plane, 16, 16, 1 << 61, &Sync::default())).contains("overflow")
    );
    let sync = Sync {
        max_scale: f64::INFINITY,
        ..Sync::default()
    };
    assert!(panic_message(|| lattices(&plane, 16, 16, 1, &sync)).contains("overflow"));
}
