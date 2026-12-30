//! Tests of the model `random/chip_word` against test vectors computed from its Lean
//! reference. Written by hand, adapted from takakazu's evident-kernels crate.
//!
//! `test-vectors/chip_word.txt` was printed by `lake exe gen-chip-word vectors` in the former lean/ directory: one
//! line `seed chip state32` (decimal) per seed, from ChipWord.chips and ChipWord.state32
//! evaluated by compiled Lean.
//! `link_entry.wesl` imports every public function of the WESL module.
use crate::test_support::{link, rows, Function, Kind};

const VECTORS: &str = include_str!("../../../../../test-vectors/chip_word.txt");

/// The functions of the model: the arguments are the first columns of a row of
/// the vector file, and the `words` words of the result are the columns from `expected` on.
const FUNCTIONS: [Function; 2] = [
    Function {
        name: "xorshift32_chip_word",
        arity: 1,
        expected: 1,
        words: 1,
        kind: Kind::Value,
    },
    Function {
        name: "xorshift32_state32",
        arity: 1,
        expected: 2,
        words: 1,
        kind: Kind::Value,
    },
];

/// The Rust functions equal the Lean reference on every row of the vector file.
#[test]
fn rust_matches_lean_vectors() {
    use crate::random::chip_word::{xorshift32_chip_word, xorshift32_state32};
    use crate::test_support::check_rust;
    let rows = rows(VECTORS, 10, 3);
    check_rust(&rows, FUNCTIONS[0], |a| vec![xorshift32_chip_word(a[0])]);
    check_rust(&rows, FUNCTIONS[1], |a| vec![xorshift32_state32(a[0])]);
}

/// The entry that imports every public function of the WESL module links with wesl against
/// the package, and naga validates the linked WGSL.
#[test]
fn wesl_module_links_and_validates() {
    link(include_str!("link_entry.wesl"));
}
