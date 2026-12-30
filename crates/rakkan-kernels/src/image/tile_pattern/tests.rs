//! Tests of the model `image/tile_pattern` against test vectors computed from its Lean
//! reference. Written by hand, adapted from takakazu's evident-kernels crate.
//!
//! `test-vectors/tile_pattern_word.txt` was printed by `lake exe gen-tile-pattern vectors-masked` in the former
//! lean/ directory: one line `g0 g1 w channels mask width scale amp word result` (decimal) per
//! input, where result is the value of TilePattern.programMasked, which the
//! generator requires to equal TilePattern.referenceMasked. `test-vectors/tile_pattern_pixel.txt` is `lake exe
//! gen-tile-pattern vectors-pixel`: one line `g0 g1 x y mask scale amp pixel result` per
//! input, where result is the value of TilePattern.programPixel, which the generator requires
//! to equal TilePattern.referencePixel.
//! `link_entry.wesl` imports every public function of the WESL module (only the word function;
//! the pixel function is Rust only).
use crate::test_support::{link, rows, Function, Kind};

const VECTORS_MASKED: &str = include_str!("../../../../../test-vectors/tile_pattern_word.txt");

const VECTORS_PIXEL: &str = include_str!("../../../../../test-vectors/tile_pattern_pixel.txt");

/// The functions of the model: the arguments are the first columns of a row of the vector
/// file of the function (`tile_pattern_word.txt` or `tile_pattern_pixel.txt`), and the `words` words of
/// the result are the columns from `expected` on.
const FUNCTIONS: [Function; 2] = [
    Function {
        name: "tile_pattern_masked_word",
        arity: 9,
        expected: 9,
        words: 1,
        kind: Kind::Value,
    },
    Function {
        name: "tile_pattern_masked_pixel",
        arity: 8,
        expected: 8,
        words: 1,
        kind: Kind::Value,
    },
];

/// The Rust functions equal the Lean reference on every row of their vector files.
#[test]
fn rust_matches_lean_vectors() {
    use crate::image::tile_pattern::{tile_pattern_masked_pixel, tile_pattern_masked_word};
    use crate::test_support::check_rust;
    let vectors_masked_rows = rows(VECTORS_MASKED, 10, 10);
    let vectors_pixel_rows = rows(VECTORS_PIXEL, 10, 9);
    check_rust(&vectors_masked_rows, FUNCTIONS[0], |a| {
        vec![tile_pattern_masked_word(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8],
        )]
    });
    check_rust(&vectors_pixel_rows, FUNCTIONS[1], |a| {
        vec![tile_pattern_masked_pixel(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7],
        )]
    });
}

/// The entry that imports every public function of the WESL module links with wesl against
/// the package, and naga validates the linked WGSL.
#[test]
fn wesl_module_links_and_validates() {
    link(include_str!("link_entry.wesl"));
}
