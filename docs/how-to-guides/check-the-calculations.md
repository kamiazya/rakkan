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

- **Files to compare with**: [`test-vectors/`](../../test-vectors/README.md) has the packets and what error correction makes of damaged ones, small images with everything that is read from them, and the integer steps in between: the CRC, the chip words and the pattern on single pixels. Its README explains each file: the lines, how the images are made, how to compare, and what the values do not show.

- **Signs of four more IDs**, and what each level adds to which channels: the constants at the top of [`marked_images_stay_readable.rs`](../../crates/rakkan-eval/tests/marked_images_stay_readable.rs). They were computed from the specification, not from the library.

To see that your comparison can fail, change one constant of your code, such as the parity polynomial, and compare again.

You may copy the files of `test-vectors/` into your own project, whatever its license: they are under CC0-1.0. Everything else here, such as the constants in the Rust test, is under [the license of rakkan](../../README.md#license).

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

This checks again the proofs about the packet, its error correction, the chips of a key, and how many keys pass on unmarked content, lists the axioms they use, and compares [`packet_and_decode.txt`](../../test-vectors/README.md#packet_and_decodetxt) with what the model prints. It needs [elan](https://github.com/leanprover/elan), which downloads the Lean version. The proofs are about the model, not about the Rust code; [formal/README.md](../../formal/README.md) lists each theorem with the Rust function and the test that belong to it.

## From a function to its evidence

| Public API | What it computes | Evidence | Not covered |
|---|---|---|---|
| `embed`, `embed_level` | sections 3, 4, 5 and 14; the settings of the levels in 16 | **Tested**: `marked_images_stay_readable.rs`, and the CPU against the GPU shader. The packet is also **proven for the Lean model** | No proof is about the pixels |
| `detect`, `LevelDetector::detect`: from 64 read bits to an ID | section 14; section 16, guarantee 1 | **Proven for the Lean model** (`parity_decode`), **tested** in Rust: `formal_model.rs`, `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance` | The Rust code is not proven |
| `detect`, `LevelDetector::detect`: from pixels to 64 bits | sections 6, 10 and 12, the settings in 16; for `H` also 15 | **Tested** on chosen images, for `L` and `M` also against a second reader: `reading_matches_an_independent_reader`; **measured** on image sets | How often a mark is read from your images |
| `detect_any_level` | section 16, "Reading without knowing the level" | as for `L` and `H`, which it runs | as above |
| `LevelDetector::fair_coin_bound` | section 16, guarantee 2 | **Derived by hand** under a model of the read bits. **Proven for the Lean model**: the share of uniform keys that pass for one content word, and the sum over hypotheses that correct the same number of bits (`uniform_passes`, `uniform_passes_any`). At level `H`, adding the sums of its two readings, which correct 1 bit and none, is **derived by hand** | It is not a rate on real images, and it is an average over uniform keys: one key can exceed it on some content, and so can the average over the keys that seeds give (`parity_worst_content`) |
| `Detection::p_value` | section 6, "p-value" | **Derived by hand** under the same model; **tested**: `p_value_rule` | as above |

In the other direction, `plain_decode` and `parity_decode` are the theorems behind guarantee 1. A level uses `parity_decode` with its radius: 0 for `L`, 1 for `M` and `H`.
