# Lean models of the generated computations

This directory holds rakkan's copy of the Lean models and generators from which Evident (the
[takakazu](https://github.com/kamiazya/takakazu) repository) generates the four kernels that
rakkan uses, and from which the generated files of `crates/rakkan-kernels` are written. They
are copied from takakazu commit `d4100d6863233e17c46a83a9a8a409f09d2988c4`:

| Here | From takakazu `experiments/` | Kernels |
|---|---|---|
| `IntegerPrng.lean`, `IntegerPrng/`, `Axioms/IntegerPrng.lean`, `Generate/IntegerPrng.lean` | `integer-prng/` (`Main.lean` is `Generate/IntegerPrng.lean`) | `xorshift32_step` |
| `ChipWord.lean`, `ChipWord/`, `Axioms/ChipWord.lean`, `Generate/ChipWord.lean` | `chip-word/` | `xorshift32_chip_word`, `xorshift32_state32` |
| `TilePattern.lean`, `TilePattern/`, `Axioms/TilePattern.lean`, `Generate/TilePattern.lean` | `tile-pattern/` | `tile_pattern_masked_word`, `tile_pattern_masked_pixel` (and `tile_pattern_word`, in the same module) |
| `Crc16.lean`, `Crc16/`, `Axioms/Crc16.lean`, `Generate/Crc16.lean` | `crc16/` | `crc16_ccitt_false_magic_id` |

The files are byte-identical to their sources; only their paths differ (each experiment's
`Main.lean` and `Axioms.lean` moved under `Generate/` and `Axioms/`). The models depend on
takakazu's `evidentc` library (and, through it, `evident-std`) at the same commit, fetched by
Lake into `.lake/packages`.

`regenerate.sh` runs the generators with the commands of takakazu's crate assembly at that
commit and writes the 15 files that come from these models (the Rust modules, the host helper,
the WESL modules and the test vectors). `generate-crate.sh` builds the proofs and writes those
files into `crates/rakkan-kernels`; commit the result. The other files of that crate
(`Cargo.toml`, `build.rs`, `src/lib.rs`, the domain modules, `src/test_support.rs`, and each
model's `tests.rs` and `link_entry.wesl`) are written by hand.

`check.sh` (CI job `lean`) builds the proofs, checks the axioms of the main theorems with the
same lists and rules as the source experiments, regenerates the 15 files and compares them
with the files of takakazu's crate `evident-kernels` at that commit and with the committed
files of `crates/rakkan-kernels`; any difference fails it. Neither the takakazu crate's
manifests, `link_entry.wesl` and `tests.rs` files nor the hand-written files of
`crates/rakkan-kernels` are compared.

```sh
bash lean/generate-crate.sh   # write the generated files of crates/rakkan-kernels
bash lean/check.sh            # check the proofs, the axioms and the generated files
```
