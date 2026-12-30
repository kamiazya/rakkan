//! The hand-written mapping and signs of this crate ([`position`], [`signs_coded`],
//! [`key_chip`]) against the generated tile pattern of `rakkan-kernels`, which computes the
//! same tile position and pattern bit inside `tile_pattern_masked_pixel`. Both are kept while
//! they coexist (PROVENANCE.md, "Hand-written by design"), so their agreement is checked here
//! bit for bit: on fixed vectors, at the boundaries, exhaustively on small ranges and on a
//! seeded pseudo-random sweep.
//!
//! The generated function does not return the tile position; it is read back from its
//! output. A pattern whose bit `k` is set exactly where bit `i` of `k` is set raises a byte by
//! 1 when bit `i` of the pixel's cell is set and lowers it by 1 otherwise, so six calls give
//! the six bits of the cell. The pattern bit of cell `k` is bit `63 - k` of `g0 << 32 | g1`,
//! as documented on the generated function.
//!
//! Not compared: coordinates and chip sizes of `2^32` and more ([`position`] takes `usize`,
//! the generated function `u32`) and the chip size 0 ([`position`] divides by it and panics,
//! the generated function reads it as 1); the embedding rejects both before either is called.
// The extreme coordinates below are `usize` values of 64-bit targets.
#![cfg(target_pointer_width = "64")]

use core::num::NonZeroU32;
use rakkan_format::internals::{chips, key_chip, packet_coded, position, signs_coded};
use rakkan_format::{Code, Key, TILE};
use rakkan_kernels::image::tile_pattern::tile_pattern_masked_pixel;
use rakkan_kernels::random::xorshift32::xorshift32_step;

/// Whether the generated function raises lane 0 of the pixel at `(x, y)` with chip size
/// `chip` under the 64-bit pattern `p` (cell `k` at bit `63 - k`).
fn raised(p: u64, x: u32, y: u32, chip: u32) -> bool {
    let out = tile_pattern_masked_pixel((p >> 32) as u32, p as u32, x, y, 1, chip, 1, 128);
    match out & 255 {
        129 => true,
        127 => false,
        v => panic!("lane 0 is {v}, not 128 ± 1"),
    }
}

/// The tile cell that the generated function uses for `(x, y)`, read back bit by bit.
fn generated_cell(x: u32, y: u32, chip: u32) -> usize {
    (0..6)
        .map(|i| {
            let p = (0..64)
                .filter(|k| k >> i & 1 == 1)
                .fold(0u64, |p, k| p | 1 << (63 - k));
            (raised(p, x, y, chip) as usize) << i
        })
        .sum()
}

fn assert_same_cell(x: u32, y: u32, chip: u32) {
    assert_eq!(
        position(x as usize, y as usize, chip as usize),
        generated_cell(x, y, chip),
        "({x}, {y}) chip {chip}"
    );
}

/// Fixed vectors, worked out by hand from `k = (x / c) % 8 + 8 · ((y / c) % 8)`.
#[test]
fn position_and_generated_cell_on_fixed_vectors() {
    for (x, y, chip, k) in [
        (0, 0, 1, 0),
        (7, 0, 1, 7),
        (0, 7, 1, 56),
        (8, 8, 1, 0),
        (9, 17, 2, 4),
        (23, 5, 3, 15),
        (u32::MAX, u32::MAX, 1, 63),
        (u32::MAX, 0, 2, 7),
        (u32::MAX, u32::MAX, u32::MAX, 9),
        (u32::MAX - 1, u32::MAX - 1, u32::MAX, 0),
    ] {
        assert_eq!(
            position(x as usize, y as usize, chip as usize),
            k,
            "({x}, {y}) chip {chip}"
        );
        assert_eq!(generated_cell(x, y, chip), k, "({x}, {y}) chip {chip}");
    }
}

/// Every `(x, y)` of two tile periods plus 3 (`0..16c + 3`), for every chip size 1 to 17.
#[test]
fn position_is_the_generated_cell_on_two_periods() {
    for chip in 1..=17u32 {
        for y in 0..16 * chip + 3 {
            for x in 0..16 * chip + 3 {
                assert_same_cell(x, y, chip);
            }
        }
    }
}

/// Every pair of coordinates at a boundary of a chip, a tile or `u32`, for chip sizes at
/// those boundaries.
#[test]
fn position_is_the_generated_cell_at_the_boundaries() {
    let chips = [1, 2, 3, 7, 8, 9, 255, 256, 1 << 31, u32::MAX - 1, u32::MAX];
    for chip in chips {
        let mut coords = vec![
            0,
            1,
            7,
            8,
            63,
            64,
            1 << 31,
            (1 << 31) - 1,
            u32::MAX - 1,
            u32::MAX,
        ];
        for m in [1, 8, 16] {
            let c = chip.saturating_mul(m);
            coords.extend([c.saturating_sub(1), c, c.saturating_add(1)]);
        }
        for &x in &coords {
            for &y in &coords {
                assert_same_cell(x, y, chip);
            }
        }
    }
}

/// 200,000 coordinates from the generated xorshift32: the full `u32` range, with small and
/// with full-range chip sizes.
#[test]
fn position_is_the_generated_cell_on_random_inputs() {
    let mut s = 0x2026_1217u32;
    let mut next = || {
        s = xorshift32_step(s);
        s
    };
    for i in 0..200_000 {
        let (x, y, r) = (next(), next(), next());
        let chip = if i % 2 == 0 { 1 + r % 64 } else { r.max(1) };
        assert_same_cell(x, y, chip);
    }
}

/// The keys of the tests below: the PoC key, seeds at the boundaries (one bit, all bits, the
/// kernel element of the seed map in the unit tests of this crate) and 300 random seeds.
fn keys() -> Vec<Key> {
    let mut seeds = vec![1, 2, 0x8000_0000, 0x7FFF_FFFF, 0xFFFF_FFFF, 0xcf3f_755e];
    let mut s = 0x5167_0001u32;
    for _ in 0..300 {
        s = xorshift32_step(s);
        seeds.push(s);
    }
    let mut keys = vec![Key::poc()];
    keys.extend(
        seeds
            .into_iter()
            .map(|s| Key::from_seed(NonZeroU32::new(s).unwrap())),
    );
    keys
}

/// [`key_chip`] is the generated pattern lookup on the chip words, and the most significant
/// bit of the `(k + 1)`-th output of the generated xorshift32 step from the seed.
#[test]
fn key_chip_is_the_generated_lookup_and_the_step_stream() {
    for key in keys() {
        let g = chips(&key);
        let mut x = key.seed().get();
        for k in 0..64 {
            x = xorshift32_step(x);
            let lookup = raised(g, (k % TILE) as u32, (k / TILE) as u32, 1) as u32;
            assert_eq!(key_chip(&key, k), lookup, "seed {:#x} chip {k}", key.seed());
            assert_eq!(
                key_chip(&key, k),
                x >> 31,
                "seed {:#x} chip {k}",
                key.seed()
            );
        }
    }
}

/// [`signs_coded`] is `+1` exactly where the generated lookup reads the same bit at cell `k`
/// in the packet and in the chip words, for both codes, on the keys above and IDs at the
/// boundaries and at random; both signs occur.
#[test]
fn signs_are_the_generated_lookup_of_packet_and_chips() {
    let mut s = 0x1d5e_ed00u32;
    let (mut plus, mut minus) = (0usize, 0usize);
    for key in keys() {
        let g = chips(&key);
        s = xorshift32_step(s);
        for id in [0, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFE, 0xFFFF_FFFF, s] {
            for code in [Code::Plain, Code::Parity] {
                let p = packet_coded(id, code);
                let signs = signs_coded(&key, id, code);
                for (k, &sk) in signs.iter().enumerate() {
                    let (x, y) = ((k % TILE) as u32, (k / TILE) as u32);
                    let same = raised(p, x, y, 1) == raised(g, x, y, 1);
                    assert_eq!(
                        sk,
                        if same { 1 } else { -1 },
                        "seed {:#x} id {id:#x} {code:?} k {k}",
                        key.seed()
                    );
                    if sk == 1 {
                        plus += 1
                    } else {
                        minus += 1
                    }
                }
            }
        }
    }
    assert!(plus > 0 && minus > 0);
}
