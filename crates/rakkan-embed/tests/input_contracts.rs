//! Input-contract tests of the texture-masking helpers (#27): they pin what the public
//! functions [`local_variance`], [`masked_amplitude`] and [`texture_amplitudes`] do today on
//! arguments outside their documented domain, which, unlike the embedding functions, they do
//! not check. A later change of contract (a checked type, a `Result`, a documented panic)
//! shows up as a failing test. A pinned panic or silent result is not thereby intended.
//! Tests marked "debug" depend on overflow checks, which the test profile has and a release
//! build has not.
// `usize` constants of 64-bit targets, such as `1 << 32`.
#![cfg(target_pointer_width = "64")]

use rakkan_embed::internals::{local_variance, masked_amplitude, texture_amplitudes, Masking};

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

const MASKING: Masking = Masking { knee: 29, max: 8 };

/// Current behaviour, not endorsed: counterexample 3 of #27; update this test when the
/// contract changes.
///
/// [`local_variance`] does not check the plane against `width · height`: a short plane fails
/// on an index, bytes past the image are not read, and an image without pixels underflows
/// `height − 1` (debug).
#[test]
fn currently_local_variance_does_not_check_the_plane() {
    let m = panic_message(|| local_variance(&[1, 2, 3], 2, 2, 1, 1));
    assert!(m.starts_with("index out of bounds"), "{m}");
    let plane = [0u8, 255, 255, 0];
    assert_eq!(
        local_variance(&[0, 255, 255, 0, 77, 99], 2, 2, 0, 0),
        local_variance(&plane, 2, 2, 0, 0)
    );
    if cfg!(debug_assertions) {
        for (w, h) in [(0, 0), (3, 0), (0, 3)] {
            assert!(
                panic_message(|| local_variance(&[], w, h, 0, 0)).contains("overflow"),
                "{w} x {h}"
            );
        }
    }
}

/// Current behaviour, not endorsed: counterexample 11 of #27; update this test when the
/// contract changes.
///
/// Coordinates outside the image are clamped to its edge, also far outside, but the window
/// coordinate `x + i` overflows at `usize::MAX` (debug; a release build wraps it to the
/// first column instead of clamping it to the last).
#[test]
fn currently_local_variance_at_extreme_coordinates() {
    // Columns 0..3 constant 0, column 3 alternating 0 and 255 down the rows.
    let (w, h) = (4, 8);
    let plane: Vec<u8> = (0..w * h)
        .map(|i| {
            if i % w == 3 && (i / w) % 2 == 1 {
                255
            } else {
                0
            }
        })
        .collect();
    let far = local_variance(&plane, w, h, 1 << 40, 3);
    assert_eq!(far, local_variance(&plane, w, h, w + 3, 3));
    assert!(far > 0, "the last column varies");
    assert_eq!(local_variance(&plane, w, h, 0, 3), {
        // x = 0: columns clamp to 0..=3, the window holds column 3 once.
        let col: Vec<u32> = (0..7).map(|j| [0, 255][j % 2]).collect();
        let (s, q): (u32, u32) = (col.iter().sum(), col.iter().map(|v| v * v).sum());
        (49 * q - s * s) / 2401
    });
    if cfg!(debug_assertions) {
        assert!(panic_message(|| local_variance(&plane, w, h, usize::MAX, 0)).contains("overflow"));
    }
}

/// Current behaviour, not endorsed: counterexample 2 of #27; update this test when the
/// contract changes.
///
/// [`masked_amplitude`] does not check the knee (documented as 1 to 255; only
/// [`rakkan_embed::internals::embed_masked`] checks it). With knee 0 the condition `256 k² · 0 ≤ rhs`
/// always holds and the result is `max` for every gain, also gain 0, for which every valid
/// knee gives 0.
#[test]
fn currently_masked_amplitude_with_a_zero_knee_is_the_maximum() {
    for gain in [0u8, 1, 255] {
        for variance in [0u32, 16_256] {
            assert_eq!(
                masked_amplitude(gain, variance, Masking { knee: 0, max: 8 }),
                8,
                "gain {gain}, variance {variance}"
            );
        }
    }
    assert_eq!(masked_amplitude(0, 16_256, Masking { knee: 1, max: 8 }), 0);
}

/// Current behaviour, not endorsed: counterexample 11 of #27; update this test when the
/// contract changes.
///
/// Outside its documented bounds (`variance ≤ 16,256`, `knee ≤ 255`) the `u32` products of
/// [`masked_amplitude`] overflow (debug).
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "the overflow panics need overflow checks"
)]
fn currently_masked_amplitude_overflows_outside_its_bounds() {
    assert!(panic_message(|| masked_amplitude(
        1,
        0,
        Masking {
            knee: u32::MAX,
            max: 8
        }
    ))
    .contains("overflow"));
    assert!(
        panic_message(|| masked_amplitude(1, u32::MAX, Masking { knee: 1, max: 8 }))
            .contains("overflow")
    );
}

/// Current behaviour, not endorsed: counterexamples 2 and 3 of #27; update this test when the
/// contract changes.
///
/// [`texture_amplitudes`] checks neither the plane length nor the knee: a short plane fails on
/// an index (not with "buffer size does not match the image"), a long one is read up to
/// `width · height`, knee 0 gives `max` everywhere, and `width · height` overflows (debug).
#[test]
fn currently_texture_amplitudes_does_not_check_its_inputs() {
    let m = panic_message(|| texture_amplitudes(&[1, 2, 3], 2, 2, 40, MASKING));
    assert!(m.starts_with("index out of bounds"), "{m}");
    let plane = [0u8, 200, 30, 90];
    assert_eq!(
        texture_amplitudes(&[0, 200, 30, 90, 5], 2, 2, 40, MASKING),
        texture_amplitudes(&plane, 2, 2, 40, MASKING)
    );
    assert_eq!(
        texture_amplitudes(&plane, 2, 2, 0, Masking { knee: 0, max: 8 }),
        vec![8; 4]
    );
    if cfg!(debug_assertions) {
        assert!(
            panic_message(|| texture_amplitudes(&[], 1 << 32, 1 << 32, 40, MASKING))
                .contains("overflow")
        );
    }
}
