//! The phase search after the `wiener` prefilter in one pass over the rows of the plane, without
//! storing the filtered plane.
//!
//! Every hypothesis adds the same values in the same order as [`each_phase`](crate::each_phase)
//! does on the stored plane, so its sums are rounded in the same way and what it reads is the
//! same in every bit. The price is that the sums of all hypotheses are held at once, about 1 KB
//! each, and the last rows of block sums.

use crate::internals::{filtered_rows, Decoder, Prefilter};
use crate::{Detection, Read, Residuals, TILE};
use rakkan_format::Key;

/// The same detection as [`detect_coded`](crate::internals::detect_coded) with
/// [`Prefilter::Wiener`].
pub(crate) fn detect(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    decoder: &Decoder,
) -> Detection {
    let mut d = Detection::empty();
    each_phase_by_rows(key, plane, width, height, chip, |at, read| {
        d.check(Some(decoder), at, &read)
    });
    d
}

/// The block sums of the grids with one vertical sub-chip offset. A row of blocks is one part of
/// `width / chip` sums for each horizontal sub-chip offset.
struct Grids {
    /// The last [`TILE`] complete rows of blocks; row `j` is at `j mod TILE`.
    complete: Vec<f64>,
    /// The row of blocks that is being summed.
    open: Vec<f64>,
}

/// The tiles that fit in a side of `side` pixels at the sub-chip offset `q` and the tile phase
/// `p`, which is in chips.
fn tiles(side: usize, q: usize, chip: usize, p: usize) -> usize {
    (side.saturating_sub(q) / chip).saturating_sub(p) / TILE
}

/// Gives `each` every decodable phase `(dx, dy)` of the plane after [`Prefilter::Wiener`] and what
/// it read, in the order of the search.
fn each_phase_by_rows(
    key: &Key,
    plane: &[u8],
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
    if tiles(width, 0, chip, 0) * tiles(height, 0, chip, 0) < 2 {
        // No phase has the two tiles it needs, and what is held below grows with the width.
        return;
    }
    let stride = width / chip;
    let row_len = chip * stride;
    let mut grids: Vec<Grids> = (0..chip)
        .map(|_| Grids {
            complete: vec![0.0; TILE * row_len],
            open: vec![0.0; row_len],
        })
        .collect();
    let mut residuals = vec![Residuals::ZERO; (TILE * chip) * (TILE * chip)];
    let index =
        |qx: usize, qy: usize, px: usize, py: usize| ((qy * chip + qx) * TILE + py) * TILE + px;

    filtered_rows(plane, width, height, chip, Prefilter::Wiener, |y, row| {
        for (qy, grid) in grids.iter_mut().enumerate() {
            let Some(from) = y.checked_sub(qy) else {
                continue;
            };
            let (j, v) = (from / chip, from % chip);
            // The rows below the last complete block are added too, and never used.
            for (qx, blocks) in grid.open.chunks_exact_mut(stride).enumerate() {
                for (sum, part) in blocks.iter_mut().zip(row[qx..].chunks_exact(chip)) {
                    let above = if v == 0 { 0.0 } else { *sum };
                    *sum = above + part.iter().sum::<f64>();
                }
            }
            if v + 1 < chip {
                continue;
            }
            grid.complete[j % TILE * row_len..][..row_len].copy_from_slice(&grid.open);
            // Row `j` completes the tiles of one phase, whose first row is `top`.
            let Some(top) = j.checked_sub(TILE - 1) else {
                continue;
            };
            for qx in 0..chip {
                for px in 0..TILE {
                    let residuals = &mut residuals[index(qx, qy, px, top % TILE)];
                    for t in 0..tiles(width, qx, chip, px) {
                        residuals.add_tile(chip, |v| {
                            let start = (top + v) % TILE * row_len + qx * stride;
                            &grid.complete[start + px + t * TILE..][..TILE]
                        });
                    }
                }
            }
        }
    });

    for qy in 0..chip {
        for qx in 0..chip {
            for py in 0..TILE {
                for px in 0..TILE {
                    let n = tiles(width, qx, chip, px) * tiles(height, qy, chip, py);
                    if n < 2 {
                        continue;
                    }
                    if let Some(read) = residuals[index(qx, qy, px, py)].decode(key, n) {
                        each((qx + chip * px, qy + chip * py), read);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internals::{detect_coded, prefilter};
    use crate::{each_phase, LevelDetector};
    use rakkan_format::internals::{position, signs_coded};
    use rakkan_format::Level;

    /// A phase and the bits of everything it read.
    type Bits = ((usize, usize), u64, u64, Vec<u64>);

    fn bits(at: (usize, usize), (word, z_min, zs): Read) -> Bits {
        let zs = zs.iter().map(|z| z.to_bits()).collect();
        (at, word, z_min.to_bits(), zs)
    }

    /// The pass over the rows against the search on the stored plane, for both chip sizes of the
    /// levels without synchronization and two more, with sizes around one and two tiles, sizes the
    /// chip does not divide, and long thin planes. The word, `Z_min` and all 64 `z_k` of every
    /// phase must agree in every bit: comparing the detections alone misses tiles that are added
    /// in another order.
    #[test]
    fn every_phase_reads_the_same_bits_as_on_the_stored_plane() {
        let key = Key::poc();
        let (mut x, mut phases, mut found) = (0x2545_F491u32, 0, 0);
        for (level, chip) in [(Level::L, 1), (Level::L, 2), (Level::M, 3), (Level::M, 4)] {
            let decoder = LevelDetector::new(level).decoder;
            let signs = signs_coded(&key, 0xC0FFEE, level.code());
            let tile = TILE * chip;
            for (w, h) in [
                (0, 0),
                (0, 5),
                (5, 0),
                (chip - 1, 3 * tile),
                (tile, tile),
                (tile, 2 * tile),
                (2 * tile, tile),
                (2 * tile - 1, tile),
                (2 * tile + 1, 2 * tile - 1),
                (3 * tile + chip / 2, 2 * tile + chip),
                (5 * tile - 1, 4 * tile + 3),
                (tile + 3, 20 * tile),
                (20 * tile + 5, tile + 1),
                (150, 131),
            ] {
                for content in 0..5 {
                    let plane: Vec<u8> = (0..w * h)
                        .map(|i| {
                            x ^= x << 13;
                            x ^= x >> 17;
                            x ^= x << 5;
                            let (u, v) = (i % w, i / w);
                            match content {
                                0 => (x >> 24) as u8,
                                1 => 128,
                                2 => ((u + 2 * v) / 3) as u8,
                                3 => 255 * ((u / 5 + v / 3) % 2) as u8,
                                _ => {
                                    let sign = signs[position(u, v, chip)] as i32;
                                    (124 + (x >> 29) as i32 + 4 * sign) as u8
                                }
                            }
                        })
                        .collect();
                    let at = format!("chip {chip}, {w} x {h}, content {content}");
                    let stored = prefilter(&plane, w, h, chip, Prefilter::Wiener);
                    let (mut expected, mut actual) = (Vec::new(), Vec::new());
                    each_phase(&key, &stored, w, h, chip, |p, r| expected.push(bits(p, r)));
                    each_phase_by_rows(&key, &plane, w, h, chip, |p, r| actual.push(bits(p, r)));
                    assert!(expected == actual, "{at}");
                    phases += expected.len();

                    let d = detect(&key, &plane, w, h, chip, &decoder);
                    let filter = Prefilter::Wiener;
                    let e = detect_coded(&key, &plane, w, h, chip, filter, &decoder);
                    assert_eq!(d, e, "{at}");
                    found += d.passing.len();
                }
            }
        }
        // The comparison must reach phases that read something, and marks that are found.
        assert!(phases > 20_000 && found > 20, "{phases}, {found}");
    }
}
