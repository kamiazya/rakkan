# Check the calculations yourself

There are three ways to check what rakkan computes: your own code, which needs neither Rust nor Lean, the Rust tests, and the Lean proofs. The first two share the files of expected values below. The Lean model prints the one about packets.

Reading a mark from an image is checked on chosen images only. How often a mark is read from images like yours, how visible it is, and how often an unmarked image is misread are [measured or estimated](../contributing/results/README.md), not checked here.

## With your own code, in any language

What an embedding writes follows from the [specification](../reference/specification.md) alone, in integers. For ID 42 under the key of the namespace `rakkan-poc`:

| Step | Specification | Value |
|---|---|---|
| Chip words `G0`, `G1` of the key | sections 2 and 4 | `5b8ee2c9`, `41648457` |
| Parity packet of the ID | sections 3 and 14 | `4bb50000002a8d7b` |
| Signs: the packet XOR `G0 G1` | section 4 | `103be2c9414e092c` |
| Level `L` on 8 × 1 pixels whose blue is 100 | section 5 | 101, 101, 101, 99, 101, 101, 101, 101 |

A set bit of the signs lowers the pixels at its position by the amplitude, and a clear bit raises them. The most significant bit is position 0.

More expected values:

- **Packets and error correction**: [`formal_model.txt`](../../crates/rakkan-detect/tests/formal_model.txt), 344 lines printed by the [Lean model](../../formal/README.md). Lines that start with `#` are comments. The numbers are hexadecimal, except `T`.

  | Line | Meaning |
  |---|---|
  | `packet CODE ID = PACKET` | the packet of `ID`; `CODE` is `plain` (section 3) or `parity` (section 14) |
  | `decode CODE T WORD = ID` | the only ID whose packet differs from `WORD` in at most `T` bits |
  | `decode CODE T WORD = none` | no packet is that near |

- **Signs of four more IDs**, and what each level adds to which channels: the constants at the top of [`marked_images_stay_readable.rs`](../../crates/rakkan-eval/tests/marked_images_stay_readable.rs). They were computed from the specification, not from the library.

- **From pixels to an ID**: [`read_vectors.txt`](../../crates/rakkan-eval/tests/read_vectors.txt), four small images read at the levels `L` and `M`. The values come from [`read_vectors.py`](../../crates/rakkan-eval/tests/read_vectors.py), a second reader in plain Python that was written from the specification and does not use the library. You need sections 2 to 6, 10, 12, 14 and 16 of the specification for it, and the images, which are made in integers:

  - `plain` is 128 × 96. Start with the 32-bit number `x = 1`. Go through the rows from the top, each row from the left, and in each pixel through R, G, B with `base` = 90, 110, 130. For each of them, replace `x` by one xorshift32 step of it (section 4); the value is `base + ⌊(px + py) / 16⌋ + (x >> s)`, where `px` is the column, `py` the row, and `s` is 31 in the left half (`px < 64`) and 29 in the right half.
  - `marked-L` and `marked-M` are `plain` with ID 42 embedded at that level, under the key above (section 5).
  - `cropped-M` is `marked-M` without its first 3 columns and its first 5 rows.

  | Line | Meaning |
  |---|---|
  | `image NAME = WIDTH HEIGHT R G B` | the size, and the sum of each channel, to check your copy of the image |
  | `read NAME LEVEL = COUNT WEIGHTS PASSES` | the decodable hypotheses; how many of them have 0, 1, … 32 wrong check bits (section 6, "p-value"); each hypothesis that passes, in order of `dy` and then `dx`, or `none` |

  A pass is `dx:dy:ID:CORRECTED:Z_MIN`, with the ID in hexadecimal. `Z_MIN` is a rounded floating-point number: compare it with a tolerance, such as a relative 10⁻⁹. Compare the weights too, not only the ID: a small mistake often leaves the ID right.

  These images do not show everything: no value is near 0 or 255, every hypothesis is decodable, and there is no level `H`, no resized image and no alpha channel.

To see that your comparison can fail, change one constant of your code, such as the parity polynomial, and compare again.

These files are part of rakkan and under [its license](../../README.md#license).

## With the Rust tests

```sh
cargo test --workspace --locked
```

This builds everything and needs about 3 GB of disk. The table at the end names the tests to look at. To compare the packet of every one of the 2³² IDs with two independent computations, which takes longer:

```sh
cargo test --release --locked -p rakkan-format every_id_matches_the_oracles -- --ignored
```

## With Lean

```sh
bash formal/check.sh
```

This checks the proofs about the packet and its error correction again, lists the axioms they use, and compares `formal_model.txt` with what the model prints. It needs [elan](https://github.com/leanprover/elan), which downloads the Lean version. The proofs are about the model, not about the Rust code; [formal/README.md](../../formal/README.md) lists each theorem with the Rust function and the test that belong to it.

## From a function to its evidence

| Public API | What it computes | Evidence | Not covered |
|---|---|---|---|
| `embed`, `embed_level` | sections 3, 4, 5 and 14; the settings of the levels in 16 | **Tested**: `marked_images_stay_readable.rs`, and the CPU against the GPU shader. The packet is also **proven for the Lean model** | No proof is about the pixels |
| `detect`, `LevelDetector::detect`: from 64 read bits to an ID | section 14; section 16, guarantee 1 | **Proven for the Lean model** (`parity_decode`), **tested** in Rust: `formal_model.rs`, `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance` | The Rust code is not proven |
| `detect`, `LevelDetector::detect`: from pixels to 64 bits | sections 6, 10 and 12, the settings in 16; for `H` also 15 | **Tested** on chosen images, for `L` and `M` also against a second reader: `reading_matches_an_independent_reader`; **measured** on image sets | How often a mark is read from your images |
| `detect_any_level` | section 16, "Reading without knowing the level" | as for `L` and `H`, which it runs | as above |
| `LevelDetector::fair_coin_bound` | section 16, guarantee 2 | **Derived by hand** under a model of the read bits; no Lean proof | It is not a rate on real images, and it is an average over keys: one key can exceed it on some content |
| `Detection::p_value` | section 6, "p-value" | **Derived by hand** under the same model; **tested**: `p_value_rule` | as above |

In the other direction, `plain_decode` and `parity_decode` are the theorems behind guarantee 1. A level uses `parity_decode` with its radius: 0 for `L`, 1 for `M` and `H`.
