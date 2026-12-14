# Lean models of the generated computations

This directory holds rakkan's copy of the Lean models and generators from which Evident (the
[takakazu](https://github.com/kamiazya/takakazu) repository) generates the four kernels that
rakkan uses from the crate `evident-kernels`. They are copied from takakazu commit
`d4100d6863233e17c46a83a9a8a409f09d2988c4`, the commit that `Cargo.toml` pins the crate to:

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

rakkan still depends on the Rust crate `evident-kernels`, not on these files. `check.sh` (CI
job `lean`) builds the proofs, checks the axioms of the main theorems with the same lists and
rules as the source experiments, regenerates every crate file that comes from these models
(Rust modules, the host helper, the WESL modules, the test vectors) and compares them with the
crate at the pinned commit. The crate's manifests, `link_entry.wesl` and `tests.rs` files are
not compared: they are written by takakazu's crate assembly, not by these generators.

```sh
bash lean/check.sh
```
