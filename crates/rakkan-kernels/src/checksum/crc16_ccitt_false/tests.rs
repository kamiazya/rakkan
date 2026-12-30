//! Tests of the model `checksum/crc16_ccitt_false` against test vectors computed from its Lean
//! reference. Written by hand, adapted from takakazu's evident-kernels crate.
//!
//! `test-vectors/crc16_ccitt_false.txt` was printed by `lake exe gen-crc16 vectors` in the former lean/ directory: one
//! line `magic id crc` (decimal) per input, from Crc16.crcMagicId evaluated by compiled
//! Lean.
//! `link_entry.wesl` imports every public function of the WESL module.
use crate::test_support::{link, rows, Function, Kind};

const VECTORS: &str = include_str!("../../../../../test-vectors/crc16_ccitt_false.txt");

/// The functions of the model: the arguments are the first columns of a row of
/// the vector file, and the `words` words of the result are the columns from `expected` on.
const FUNCTIONS: [Function; 1] = [Function {
    name: "crc16_ccitt_false_magic_id",
    arity: 2,
    expected: 2,
    words: 1,
    kind: Kind::Value,
}];

/// The Rust functions equal the Lean reference on every row of the vector file.
#[test]
fn rust_matches_lean_vectors() {
    use crate::checksum::crc16_ccitt_false::crc16_ccitt_false_magic_id;
    use crate::test_support::check_rust;
    let rows = rows(VECTORS, 10, 3);
    check_rust(&rows, FUNCTIONS[0], |a| {
        vec![crc16_ccitt_false_magic_id(a[0], a[1])]
    });
}

/// The entry that imports every public function of the WESL module links with wesl against
/// the package, and naga validates the linked WGSL.
#[test]
fn wesl_module_links_and_validates() {
    link(include_str!("link_entry.wesl"));
}
