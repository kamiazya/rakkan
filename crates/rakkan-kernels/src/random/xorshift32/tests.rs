//! Tests of the model `random/xorshift32` against test vectors computed from its Lean
//! reference. Written by hand, adapted from takakazu's evident-kernels crate.
//!
//! `test-vectors/xorshift32.txt` was printed by `lake exe gen-integer-prng oracle 20240601 1024` in the former lean/ directory: after the `#`
//! header, one line `input expected` (hex) per input, 64 boundary inputs and 1024 splitmix64
//! inputs from seed 20240601, where expected is IntegerPrng.step input evaluated by compiled
//! Lean. The step has no WESL module.
use crate::test_support::{rows, Function, Kind};

const VECTORS: &str = include_str!("../../../../../test-vectors/xorshift32.txt");

/// The functions of the model: the arguments are the first columns of a row of
/// the vector file, and the `words` words of the result are the columns from `expected` on.
const FUNCTIONS: [Function; 1] = [Function {
    name: "xorshift32_step",
    arity: 1,
    expected: 1,
    words: 1,
    kind: Kind::Value,
}];

/// The Rust functions equal the Lean reference on every row of the vector file.
#[test]
fn rust_matches_lean_vectors() {
    use crate::random::xorshift32::xorshift32_step;
    use crate::test_support::check_rust;
    let rows = rows(VECTORS, 16, 2);
    check_rust(&rows, FUNCTIONS[0], |a| vec![xorshift32_step(a[0])]);
}
