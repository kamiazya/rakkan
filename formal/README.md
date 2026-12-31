# Lean model of the packet and its error correction

A small Lean 4 project, without dependencies, that states what the 64-bit packet, the correction of wrong bits and the chips of a key are, proves properties of these definitions, and runs them as a reference model for the Rust tests. Cargo does not use it: the library and its default tests need no Lean, only the vector file that the model printed and a copy of its chip rows.

```sh
bash formal/check.sh            # proofs, their axioms, and the vectors against the model
bash formal/check.sh --update   # write the vectors after an intended change of the model

# The Rust code against the running model, on random inputs (does not run by default):
(cd formal && lake build) && cargo test -p rakkan-detect --test formal_model -- --ignored
```

This needs [elan](https://github.com/leanprover/elan), which installs the Lean version of `lean-toolchain`. The workflow `.github/workflows/formal.yml` runs the check and the random inputs when the model, the packet or the detector changes. It is not a required check.

## What is covered

The sections are those of [the specification](../docs/reference/specification.md). Status: **proven** is about the Lean definitions, for every input, checked by Lean's kernel; **tested** is about the Rust code, on finitely many inputs; **counted** is an enumeration by a Rust test; **assumed** has neither. The tests of the packet are in `crates/rakkan-format/src/lib.rs`, those of the decoder in `crates/rakkan-detect/src/lib.rs` and `level.rs`, and `formal_model` is `crates/rakkan-detect/tests/formal_model.rs`.

| ID | Specification | Lean | Rust | Test | Status |
|---|---|---|---|---|---|
| R5 | 3: CRC-16/CCITT-FALSE as a remainder | `crc`; `crc_isRem` (it is the only remainder), `crc16_check` (check value) | `payload_crc` | `formal_model`; `every_id_matches_the_oracles` compares all `2³²` IDs with a bitwise CRC (does not run by default) | Model proven, Rust tested |
| R5 | 14: parity as a remainder | `parity`; `parity_isRem` | `parity` | `formal_model`; `every_id_matches_the_oracles`, with a long division in Rust | Model proven, Rust tested |
| R1 | 3, 14: the packet; the ID is read back | `packet`; `idOf_packet` | `packet_coded` | `formal_model` | Model proven, Rust tested |
| R2 | 14: both codes are affine in the ID | `packet_xor` | `packet_coded` | `coded_packets` | Model proven, Rust tested |
| R2 | 14: the least distance is the least weight of a nonzero difference | `distances_eq_weights`, `minDist_iff` | | | Proven |
| R2 | 14: minimum distance 4, plain | `plain_minDist`, `plain_attains` | `Decoder` | `minimum_distances_of_the_packet_codes` | Model proven, Rust counted |
| R2 | 14: minimum distance 8, parity | `parity_minDist`, `parity_attains` | `Decoder` | `minimum_distances_of_the_packet_codes` | Model proven, Rust counted |
| R2 | 14: minimum distance 6 of the `[64, 48]` code of the parity alone | | `parity` | `parity_code_has_minimum_distance_six` | Counted, not in Lean |
| R3 | 14: the IDs within `t` bits of a read word | `Within`, `decode`; `mem_candidates`, `decode_eq_some`, `decode_eq_none` | `Decoder::decode` | `formal_model`, for `t` up to 1 (plain) and 3 (parity) | Model proven, Rust tested |
| R3 | 16, guarantee 1: up to `t` wrong bits are corrected | `decode_corrects`; `plain_decode`, `parity_decode` | `Decoder::decode` | `formal_model`, `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance` | Model proven, Rust tested |
| R4 | 16, guarantee 1: up to `d - 1 - t` wrong bits never give another ID | `decode_never_another`, `decode_rejects`; `plain_decode`, `parity_decode` | `Decoder::decode` | the same | Model proven, Rust tested |
| R6 | 4: the chips of a seed | `chips`; `chips_getLsbD` (chip `k` is the top bit of the state after `k + 1` steps), `chips_xor` (linear in the seed), `chips_eq_rows` | `Key::from_seed` | `keys_have_the_chips_of_the_lean_model` | Model proven, Rust tested |
| R6 | 4, 14: the seeds `s` and `s ^ 0xcf3f755e` have the same parity marks, for IDs that differ by `0x2f89e5e9` | `twin_marks` | `signs_coded` | `seeds_whose_masks_differ_by_a_packet_difference_give_the_same_patterns` | Model proven, Rust tested |
| R8 | 16, average over keys: how many of all `2⁶⁴` chip words pass | `Passes`; `uniform_passes`, `uniform_passes_any` | | | Proven |
| R9 | 16, average over keys: how many of the `2³²` seeds pass, plain | `plain_seeds` | | | Proven |
| R9 | 16, average over keys: how many of the seeds pass, parity | `parity_seeds`, `parity_seeds_high`, `parity_seeds_low`; `parity_usable_seeds`, `parity_usable_seeds_any`, `parity_worst_content` | | | Proven |
| R11 | 16, average over keys: a single key has no bound | `every_key_passes` | | | Proven |

Rows with the same ID support one property. An ID is never reused: a property that is dropped keeps its row, with the reason. `R7` and `R10` have not been used here. A Rust test of the table names the IDs that it tests on a `Properties:` line of its doc comment, and `check.sh` compares these lines with the table.

`decode_corrects`, `decode_never_another` and `decode_rejects` take the minimum distance as an explicit hypothesis (`MinDist`); `plain_decode` and `parity_decode` apply them with the proven distances. `check.sh` also has Lean's kernel check every compiled declaration a second time. All theorems use at most Lean's axioms `propext`, `Classical.choice` and `Quot.sound`: no `sorry`, and no proof that trusts the compiler (`native_decide`, `bv_decide`).

The model is not a copy of the Rust code. The CRC and the parity are long divisions of polynomials, where Rust has a word-wise update and a shift register. `decode` tries nearby IDs and measures distances, where Rust looks up syndromes in a table.

## Unmarked images: how many keys pass

On an unmarked image, a hypothesis reads the word `w ^ g`: `w` comes from the content of the image, and `g` are the 64 chips of the key. It passes when a packet is at most `t` bits away. The theorems fix `w` and count keys. This is for one hypothesis:

| Keys | `t = 0` (level `L`) | `t = 1` (levels `M`, `H`) | Theorem |
|---|---|---|---|
| All `2⁶⁴` chip words, either code | `2³²`, for every `w` | `65 · 2³²`, for every `w` | `uniform_passes` |
| All `2³²` seeds, parity | 0 or 2, depending on `w` | 62 or 68, depending on `w` | `parity_seeds` |
| The `2³² − 1` usable seeds, parity | at most 2 | at most 68 | `parity_usable_seeds` |
| All `2³²` seeds, plain | 1, for every `w` | 65, for every `w` | `plain_seeds` |

For parity, a `w` with 2 has 68, and a `w` with 0 has 62; both kinds exist. Divided by the number of keys, the first row is the fair-coin value `N_t · 2⁻³²` of the specification. With real seeds and the parity packet it is not a bound: for the least favourable `w`, 2 of the `2³² − 1` usable seeds pass at `t = 0`, about twice the share of all chip words (`parity_worst_content`), and at most 68 instead of 65 at `t = 1`. For `n` hypotheses, at most `n` times these numbers of keys make any of them pass, however the hypotheses are related (`uniform_passes_any`, `parity_usable_seeds_any`).

To read these numbers as an average rate, three things are **assumed**, not proven:

- **The key is uniform**: over all chip words for the first row, over the seeds named in the row for the others. Nothing here says that keys in use are drawn that way.
- **The hypotheses are made without looking at the key.** Which hypotheses are tried, and how many, is the same for every key.
- **The content word `w` of each hypothesis does not depend on the key.** An image that was marked with the key, or chosen by someone who knows it, is not covered.

## What is not proven

- **The Rust code.** No theorem is about it. It agrees with the model on the vectors in [`packet_and_decode.txt`](../test-vectors/README.md#packet_and_decodetxt) and on the random inputs of the ignored test.
- **The program that prints the vectors.** It is compiled from the definitions of the theorems, so it relies on Lean's compiler and runtime. The proofs do not.
- **The soft decision.** The model has no reliabilities `|z_k|`. For radii of at least half the minimum distance (`t = 2` and more for plain, `t = 4` for parity) the Rust decoder may choose between several IDs, and the model does not describe that choice. No level uses such a radius.
- **The rate for one key.** The counts are averages over keys. For every key there is content that always passes (`every_key_passes`), so no bound holds for a chosen key on all content.
- **How often a word `w` occurs in images.** The counts hold for each `w`. Which of the two parity cases real images have, and how often, is not known from them.
- **Anything about images.** That a mark can be read from an image, how many bits an image change makes wrong, and the false-positive rates are measured or estimated elsewhere, not here. The theorems start from 64 bits already read.
