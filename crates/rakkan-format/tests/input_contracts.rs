//! Input-contract tests of the format (#27): they pin what the public functions do today on
//! arguments outside their documented domain, so that a later change of contract (a checked
//! type, a `Result`, a documented panic) shows up as a failing test. They are not a
//! specification: a test here that pins a panic or a silently ignored byte does not say that
//! the behaviour is intended. Tests marked "debug" depend on overflow checks, which the test
//! profile has and a release build has not.

use rakkan_format::internals::{chip_words, key_chip, position};
use rakkan_format::{blue_plane, Channel, Key};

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

/// A chip size of 0 is a division by zero in [`position`]: it has no message of its own,
/// unlike the embedding and detection functions, which reject chip 0 with "the chip size must
/// be at least 1".
#[test]
fn position_divides_by_a_zero_chip_size() {
    for (x, y) in [(0, 0), (5, 9)] {
        assert!(panic_message(|| position(x, y, 0)).contains("divide by zero"));
    }
}

/// Current behaviour, not endorsed: counterexample 11 of #27; update this test when the
/// contract changes.
///
/// [`key_chip`] is documented for `k` in `0..64`. Chip 63 is the lowest bit of `g1`; for
/// `k = 64` the index `63 − k` underflows, which panics with overflow checks only (a release
/// build shifts by a wrapped amount instead).
#[test]
fn currently_chip_index_64_is_outside_the_key() {
    let key = Key::poc();
    let (g0, g1) = chip_words(&key);
    for k in 0..32 {
        assert_eq!(key_chip(&key, k), (g0 >> (31 - k)) & 1, "chip {k}");
        assert_eq!(
            key_chip(&key, 32 + k),
            (g1 >> (31 - k)) & 1,
            "chip 32 + {k}"
        );
    }
    if cfg!(debug_assertions) {
        assert!(panic_message(|| key_chip(&key, 64)).contains("overflow"));
    }
}

/// Current behaviour, not endorsed: counterexample 4 of #27; update this test when the
/// contract changes.
///
/// The planes take `channels` as given: 0 bytes per pixel is rejected by the standard
/// library's chunking, and 1 or 2 bytes per pixel fail on the first missing byte of the first
/// pixel (luma reads R, G and B in turn, blue only B), so an empty buffer passes with any
/// count, and the messages do not name the contract.
#[test]
fn currently_planes_with_fewer_than_three_channels() {
    type Plane = fn(&[u8], usize) -> Vec<u8>;
    let planes: [(&str, Plane); 3] = [
        ("luma", |p, c| Channel::Luma.plane(p, c)),
        ("blue", |p, c| Channel::Blue.plane(p, c)),
        ("blue_plane", blue_plane),
    ];
    for (name, plane) in planes {
        for px in [&[][..], &[1, 2, 3][..]] {
            assert!(
                panic_message(|| plane(px, 0)).contains("chunk size"),
                "{name}"
            );
        }
        for channels in [1, 2] {
            assert!(plane(&[], channels).is_empty(), "{name}");
            let px = vec![1u8; channels];
            let m = panic_message(|| plane(&px, channels));
            assert!(
                m.starts_with("index out of bounds"),
                "{name}, {channels} channels: {m}"
            );
        }
    }
}

/// Current behaviour, not endorsed: counterexample 1 of #27; update this test when the
/// contract changes.
///
/// Bytes after the last whole pixel are dropped without a check: a buffer of 4 bytes at 3
/// bytes per pixel reads as one pixel. The embedding rejects such a buffer ("buffer size
/// does not match the image"); the detector, which goes through these planes, accepts it
/// (see the input-contract tests of `rakkan-detect`).
#[test]
fn currently_a_trailing_partial_pixel_is_dropped() {
    let px = [10u8, 20, 30, 40];
    assert_eq!(blue_plane(&px, 3), vec![30]);
    assert_eq!(Channel::Blue.plane(&px, 3), vec![30]);
    assert_eq!(
        Channel::Luma.plane(&px, 3),
        Channel::Luma.plane(&px[..3], 3)
    );
    assert_eq!(blue_plane(&px[..2], 3), Vec::<u8>::new());
}
