//! Boundary tests of the format: tile positions at extreme coordinates and chip sizes, and
//! the planes the detector reads at the extreme byte values.
// The extreme sizes below are `usize` constants of 64-bit targets, such as `1 << 32`.
#![cfg(target_pointer_width = "64")]

use rakkan_format::{blue_plane, internals::position, Channel, TILE};

/// The tile position is below 64 at every coordinate and chip size, also at `usize::MAX`;
/// a chip size at or above both coordinates gives position 0.
#[test]
fn tile_positions_stay_in_the_tile() {
    let extremes = [
        0,
        1,
        7,
        8,
        u32::MAX as usize,
        1 << 32,
        usize::MAX - 1,
        usize::MAX,
    ];
    for &x in &extremes {
        for &y in &extremes {
            for chip in [1, 2, 3, 4, 8, u32::MAX as usize, 1 << 32, usize::MAX] {
                let k = position(x, y, chip);
                assert!(k < TILE * TILE, "({x}, {y}) chip {chip}: {k}");
                assert_eq!(k, (x / chip) % 8 + 8 * ((y / chip) % 8));
            }
        }
    }
    assert_eq!(position(usize::MAX, usize::MAX, 1), 63);
    assert_eq!(position(usize::MAX - 1, usize::MAX - 1, usize::MAX), 0);
}

/// The integer luma of white is 255 and of black 0 (the weighted sum, at most
/// `1000 · 255 + 500`, fits in `u32`), for 3 to 5 bytes per pixel; bytes after the third are
/// not read.
#[test]
fn planes_at_the_extreme_byte_values() {
    for channels in [3, 4, 5] {
        let mut px = vec![255u8; 3];
        px.extend(std::iter::repeat_n(0u8, channels - 3));
        px.extend(std::iter::repeat_n(0u8, 3));
        px.extend(std::iter::repeat_n(255u8, channels - 3));
        assert_eq!(
            Channel::Luma.plane(&px, channels),
            vec![255, 0],
            "{channels} channels"
        );
        assert_eq!(Channel::Blue.plane(&px, channels), vec![255, 0]);
        assert_eq!(blue_plane(&px, channels), vec![255, 0]);
    }
}
