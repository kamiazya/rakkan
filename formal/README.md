# Lean model of the packet and its error correction

A small Lean 4 project, without dependencies, that states what the 64-bit packet and the correction of wrong bits are, proves properties of these definitions, and runs them as a reference model for the Rust tests. Cargo does not use it: the library and its default tests need no Lean, only the vector file that the model printed.

```sh
bash formal/check.sh            # proofs, their axioms, and the vectors against the model
bash formal/check.sh --update   # write the vectors after an intended change of the model

# The Rust code against the running model, on random inputs (does not run by default):
(cd formal && lake build) && cargo test -p rakkan-detect --test formal_model -- --ignored
```

This needs [elan](https://github.com/leanprover/elan), which installs the Lean version of `lean-toolchain`. The workflow `.github/workflows/formal.yml` runs the check and the random inputs when the model, the packet or the detector changes. It is not a required check.

## What is covered

The sections are those of [the specification](../docs/reference/specification.md). Status: **proven** is about the Lean definitions, for every input, checked by Lean's kernel; **tested** is about the Rust code, on finitely many inputs; **counted** is an enumeration by a Rust test; **assumed** has neither. The tests of the packet are in `crates/rakkan-format/src/lib.rs`, those of the decoder in `crates/rakkan-detect/src/lib.rs` and `level.rs`, and `formal_model` is `crates/rakkan-detect/tests/formal_model.rs`.

| Specification | Lean | Rust | Test | Status |
|---|---|---|---|---|
| 3: CRC-16/CCITT-FALSE as a remainder | `crc`; `crc_isRem` (it is the only remainder), `crc16_check` (check value) | `payload_crc` | `formal_model`; `every_id_matches_the_oracles` compares all `2³²` IDs with a bitwise CRC (does not run by default) | Model proven, Rust tested |
| 14: parity as a remainder | `parity`; `parity_isRem` | `parity` | `formal_model`; `every_id_matches_the_oracles`, with a long division in Rust | Model proven, Rust tested |
| 3, 14: the packet; the ID is read back | `packet`; `idOf_packet` | `packet_coded` | `formal_model` | Model proven, Rust tested |
| 14: both codes are affine in the ID | `packet_xor` | `packet_coded` | `coded_packets` | Model proven, Rust tested |
| 14: the least distance is the least weight of a nonzero difference | `distances_eq_weights`, `minDist_iff` | | | Proven |
| 14: minimum distance 4, plain | `plain_minDist`, `plain_attains` | `Decoder` | `minimum_distances_of_the_packet_codes` | Model proven, Rust counted |
| 14: minimum distance 8, parity | `parity_minDist`, `parity_attains` | `Decoder` | `minimum_distances_of_the_packet_codes` | Model proven, Rust counted |
| 14: minimum distance 6 of the `[64, 48]` code of the parity alone | | `parity` | `parity_code_has_minimum_distance_six` | Counted, not in Lean |
| 14: the IDs within `t` bits of a read word | `Within`, `decode`; `mem_candidates`, `decode_eq_some`, `decode_eq_none` | `Decoder::decode` | `formal_model`, for `t` up to 1 (plain) and 3 (parity) | Model proven, Rust tested |
| 16, guarantee 1: up to `t` wrong bits are corrected | `decode_corrects`; `plain_decode`, `parity_decode` | `Decoder::decode` | `formal_model`, `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance` | Model proven, Rust tested |
| 16, guarantee 1: up to `d - 1 - t` wrong bits never give another ID | `decode_never_another`, `decode_rejects`; `plain_decode`, `parity_decode` | `Decoder::decode` | the same | Model proven, Rust tested |

`decode_corrects`, `decode_never_another` and `decode_rejects` take the minimum distance as an explicit hypothesis (`MinDist`); `plain_decode` and `parity_decode` apply them with the proven distances. `check.sh` also has Lean's kernel check every compiled declaration a second time. All theorems use at most Lean's axioms `propext`, `Classical.choice` and `Quot.sound`: no `sorry`, and no proof that trusts the compiler (`native_decide`, `bv_decide`).

The model is not a copy of the Rust code. The CRC and the parity are long divisions of polynomials, where Rust has a word-wise update and a shift register. `decode` tries nearby IDs and measures distances, where Rust looks up syndromes in a table.

## What is not proven

- **The Rust code.** No theorem is about it. It agrees with the model on the vectors in [`packet_and_decode.txt`](../test-vectors/README.md#packet_and_decodetxt) and on the random inputs of the ignored test.
- **The program that prints the vectors.** It is compiled from the definitions of the theorems, so it relies on Lean's compiler and runtime. The proofs do not.
- **The soft decision.** The model has no reliabilities `|z_k|`. For radii of at least half the minimum distance (`t = 2` and more for plain, `t = 4` for parity) the Rust decoder may choose between several IDs, and the model does not describe that choice. No level uses such a radius.
- **Anything about images.** That a mark can be read from an image, how many bits an image change makes wrong, and the false-positive rates are measured or estimated elsewhere, not here. The theorems start from 64 bits already read.
