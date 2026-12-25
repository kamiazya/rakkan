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

`PayloadCrc.lean` and `Axioms/PayloadCrc.lean` are not copies. They are rakkan's own theorems
about the copied CRC model, on which `rakkan_format::payload_crc` relies. No generator reads
them. `PayloadCrc.crcRust_eval_crcMagicId` and `PayloadCrc.crcWgsl_eval_crcMagicId` state the
same as the copied `Crc16.crcRust_eval` and `Crc16.crcWgsl_eval`, but their proofs do not use
`bv_decide`: they, and `PayloadCrc.crcRust_payload`, use only Lean's three standard axioms. The
copied theorems, which the comments of the generated files name, still trust `bv_decide`.

The copied files are byte-identical to their sources, except for the imports of the four
generators, which name the library modules they use, and for the statements of two lemmas in
`Crc16/Kernel.lean` (`PROVENANCE.md`, "Pin of the `evidentc` library"). Their paths differ (each
experiment's `Main.lean` and `Axioms.lean` moved under `Generate/` and `Axioms/`). The models depend on
takakazu's `evidentc` library (and, through it, its std library, the Lake package `evident`),
pinned in `lakefile.toml` and `lake-manifest.json` to a later commit,
`fee578cefa04ec2d875954e787448a3b29d0167f`, and fetched by Lake into `.lake/packages`. At that
commit the source experiments and the crate `evident-kernels` are no longer in takakazu. When
the pin was raised from `d4100d6` to `6c33f2d`, every generator output, the axiom reports and the 15 files
were produced with both pins and compared byte for byte (measured on 2026-12-17): the 15 files
and the axiom reports are identical, and the only other difference is the namespace of one name
in the IntegerPrng contract and mapping layers and so their fingerprints. From `6c33f2d` to the
present pin, every generator output is identical (measured on 2026-12-22). The details are in
`PROVENANCE.md` ("Pin of the `evidentc` library").

The generators no longer write `crates/rakkan-kernels`: the 15 files that came from these models
(listed in `crates/rakkan-kernels/from-evident.txt`) are maintained by hand there, and nothing
regenerates them or compares them with generator output.

`check.sh` (CI job `lean`) builds the proofs and checks the axioms of the main theorems with the
same lists and rules as the source experiments (with takakazu's `scripts/check-axioms.py` at
the pinned commit, and, for the proven claims of the IntegerPrng manifest, with `claim_axioms.py`
and its negative controls) and those of `PayloadCrc`. It runs every Lean and Lake process under
the memory bound set at the top of `check.sh` (the values of takakazu's checks at the pinned
commit), with takakazu's `scripts/lean-mem.py`, and fails when a process goes over it; only the
fetch of the `evidentc` package is not bounded. The proofs are about the models and the ASTs in
these files; since the crate is edited by hand, they say nothing about a file of the crate that
differs from what the generators print.

takakazu verifies the whole library; rakkan verifies the part that it depends on. `check.sh` builds
the modules of `evidentc` that these models and generators import, directly or through other modules,
and checks the axioms of the theorems named in `Axioms/`, not of every theorem in those modules. When
a file here imports another module, `check.sh` builds that module too. The axiom lists do not grow by
themselves: name the theorems that rakkan relies on in `Axioms/`, and update their count in `check.sh`.

Before raising the pin, check that takakazu's CI job `library`, which builds every module of the
library (reusing cached builds) and checks the axioms of its theorems, succeeded at the new commit, or
at another commit of its main branch with the same library sources, `tests/library/`, `scripts/`,
`lean-toolchain` and Lake files: a commit that changes only documents may have no run of its own.

```sh
bash lean/check.sh            # check the proofs and the axioms
```
