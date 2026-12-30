//! Boundary tests of the detector: images without pixels or too small for one tile, plane
//! sizes whose product overflows `usize`, unsupported chip sizes and correction radii, and
//! the saturation of the binomial tail. Every buffer here is small or empty; no test
//! allocates an image of the sizes it names.
// The extreme sizes below are `usize` constants of 64-bit targets, such as `1 << 63`.
#![cfg(target_pointer_width = "64")]

use rakkan_detect::internals::{
    autocorrelation, lattices, warp, warp_homography, Homography, IDENTITY,
};
use rakkan_detect::{
    binomial32_cdf, detect, detect_any_level, detect_prefiltered, detect_with, prefilter, resample,
    Decision, Decoder, LevelDetector, Prefilter, Sync,
};
use rakkan_format::{Code, Key, Level};

/// A named call of a function under test.
type Call<'a> = (&'static str, Box<dyn FnOnce() + 'a>);

/// The message of the panic of `f`; fails if `f` returns.
fn panic_message(f: impl FnOnce()) -> String {
    let e =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).expect_err("expected a panic");
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

/// An image without pixels (width or height 0) or smaller than two tiles at every phase is
/// searched without a panic and gives no decodable hypothesis: the decision is `Unknown` and
/// the p-value 1, at every level, without knowing the level, and for 3 or 4 bytes per pixel.
#[test]
fn images_without_two_tiles_are_unknown() {
    let key = Key::poc();
    for (w, h) in [(0, 0), (0, 5), (5, 0), (1, 1), (15, 15), (40, 2)] {
        for channels in [3, 4] {
            let img = vec![100u8; w * h * channels];
            let mut results = vec![
                ("default", detect(&key, &img, w, h, channels)),
                ("any level", detect_any_level(&key, &img, w, h, channels).0),
            ];
            for level in Level::ALL {
                results.push((
                    level.name(),
                    LevelDetector::new(level)
                        .detect(&key, &img, w, h, channels)
                        .0,
                ));
            }
            for (what, d) in results {
                assert_eq!(
                    (d.decodable, d.decide(0.0), d.p_value()),
                    (0, Decision::Unknown, 1.0),
                    "{what}, {w} x {h} x {channels}"
                );
            }
        }
        let plane = vec![100u8; w * h];
        for chip in [1, 2, 4] {
            for filter in [Prefilter::None, Prefilter::HighPass, Prefilter::Wiener] {
                assert_eq!(prefilter(&plane, w, h, chip, filter).len(), w * h);
                assert_eq!(
                    detect_prefiltered(&key, &plane, w, h, chip, filter).decodable,
                    0,
                    "{w} x {h}, chip {chip}"
                );
            }
        }
    }
}

/// A plane whose `width · height` does not match its length, also when the product
/// overflows `usize` (with an empty plane, the size it wraps to for `2⁶³ · 2`), is
/// rejected by every function that takes a plane, before it reads it.
#[test]
fn plane_sizes_that_do_not_match_or_overflow_are_rejected() {
    let key = Key::poc();
    let sizes = [
        ((4, 3), 11),
        ((4, 3), 13),
        ((usize::MAX, 2), 0),
        ((2, usize::MAX), 0),
        ((1 << 63, 2), 0),
        ((1 << 32, 1 << 32), 0),
    ];
    for ((w, h), len) in sizes {
        let plane = vec![7u8; len];
        let values = vec![7f64; len];
        let calls: Vec<Call> = vec![
            (
                "detect_with",
                Box::new(|| drop(detect_with(&key, &plane, w, h, 1))),
            ),
            (
                "detect_prefiltered",
                Box::new(|| drop(detect_prefiltered(&key, &plane, w, h, 1, Prefilter::Wiener))),
            ),
            (
                "prefilter",
                Box::new(|| drop(prefilter(&plane, w, h, 1, Prefilter::HighPass))),
            ),
            ("resample", Box::new(|| drop(resample(&plane, w, h, 2, 2)))),
            (
                "autocorrelation",
                Box::new(|| drop(autocorrelation(&values, w, h, 0))),
            ),
            (
                "lattices",
                Box::new(|| drop(lattices(&plane, w, h, 1, &Sync::default()))),
            ),
            ("warp", Box::new(|| drop(warp(&plane, w, h, IDENTITY)))),
            (
                "warp_homography",
                Box::new(|| {
                    drop(warp_homography(
                        &plane,
                        w,
                        h,
                        &Homography {
                            a: IDENTITY,
                            g: [0.0, 0.0],
                        },
                    ))
                }),
            ),
        ];
        for (name, f) in calls {
            let m = panic_message(f);
            assert!(
                m.contains("buffer size does not match the image"),
                "{name}, {w} x {h}, {len} values: {m}"
            );
        }
    }
}

/// A chip size of 0 is rejected, also for an empty plane.
#[test]
fn a_zero_chip_size_is_rejected() {
    let key = Key::poc();
    for (w, h) in [(0, 0), (16, 16)] {
        let plane = vec![3u8; w * h];
        assert_eq!(
            panic_message(|| drop(detect_with(&key, &plane, w, h, 0))),
            "the chip size must be at least 1"
        );
        assert_eq!(
            panic_message(|| drop(prefilter(&plane, w, h, 0, Prefilter::Wiener))),
            "the chip size must be at least 1"
        );
    }
}

/// Resampling needs at least one input pixel; an output with no pixel is empty.
#[test]
fn resampling_bounds() {
    for (w, h) in [(0, 0), (0, 3), (3, 0)] {
        assert_eq!(
            panic_message(|| drop(resample(&[], w, h, 2, 2))),
            "the image must not be empty"
        );
    }
    assert!(resample(&[1, 2, 3, 4], 2, 2, 0, 3).is_empty());
    assert!(resample(&[1, 2, 3, 4], 2, 2, 3, 0).is_empty());
    assert_eq!(resample(&[9], 1, 1, 3, 2), vec![9; 6]);
}

/// The decoder corrects at most 4 bits.
#[test]
fn more_than_four_corrections_are_rejected() {
    assert_eq!(Decoder::new(Code::Parity, 4).max_errors(), 4);
    for t in [5, u32::MAX] {
        assert_eq!(
            panic_message(|| drop(Decoder::new(Code::Parity, t))),
            "more than 4 corrections are not supported"
        );
    }
}

/// The binomial tail saturates at 1 for every weight from 32 up to `u32::MAX`.
#[test]
fn the_binomial_tail_saturates_at_one() {
    for w in [32, 33, 1 << 16, u32::MAX] {
        assert_eq!(binomial32_cdf(w), 1.0, "{w}");
    }
}
