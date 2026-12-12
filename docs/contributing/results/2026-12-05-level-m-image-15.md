# The unmarked pass of level `M` on synthetic image 15, investigated (2026-12-05)

**`2026-12-05-fixed-pixels.md` (section 3.7) recorded 3 detections in 20,308 unmarked trials of level `M` read as it is (`native`): synthetic image 15 of image seed `0x5eed92` at 768 × 576, ID `0xECC63E9B` at phase `(13, 6)`, under the bilinear (Triangle) and the Lanczos3 50 % downscales, 2 distinct trials. Reproduced exactly with the record's commands. The two trials are one event: both read the same content word up to one position whose `|z|` is 0.06–0.08, and the `t = 1` decoder corrects that position in the Lanczos3 trial. Every smoothing filter tried at exactly 50 % reads it (Triangle, Lanczos3, Catmull-Rom, Gaussian, a 2 × 2 box); no filter at 45–49 % or 51–55 % does, nor nearest-neighbour at 50 %. It is the smooth-packet mechanism of `2026-12-04-risky-ids.md`: the passing packet's sign pattern `b ⊕ g` has smoothness 100, and only 28 of the 2³² IDs have 100 or more. No error in the code was found. The fair-coin bound `1,024 · 65 · 2⁻³² = 1.55 · 10⁻⁵` per image agrees with the specification, the code and its test. On 16,900 new images at 768 × 576 under the same ten downscale conditions (169,000 unmarked trials), one more trial passed (another image, JPEG 75, smoothness 92), against a fair-coin expectation of 2.61. That is 95 % upper bounds of 2.8 · 10⁻⁵ per trial overall and 4.4 · 10⁻⁵ per trial under the 50 % downscales (0 of 67,600). So the number of events agrees with the fair-coin model; which ID passes does not. Rule `T = 88` of `2026-12-04-smooth-packets.md` removes both events. New compared with the earlier reports: the 50 % downscale averages away the grain of the `mixed` images and makes their content words as smooth as those of smooth noise. Nothing in the embedding, the detector, the levels or the default changed. A research binary `rakkan-words` was added to read the words.**

**Question.** Is the unmarked pass of `native` level `M` on synthetic image 15 a bug, a failure of the fair-coin model on structured content, or chance? Why do two filters give the same ID at the same phase? Does the same thing happen on more images of the same generators under the same conditions?

**How this was done.** The event was known before any run of this report, and the analyses and the sets below were chosen after it. Nothing was tuned. The seed `0x5eed93` set was added after the `0x5eed92` sets had been read. Tags as in `2026-12-05-error-budget.md`: **Measured** (a count on the stated images and conditions, not a guarantee), **Tested** (a check with stated inputs), **Derived** (a short argument here, not machine-checked), **Recorded** (from an earlier report), **Not checked**.

## 1. Reproduction (Measured)

The record's two `native` runs of synthetic images at 768 × 576 (section "Run"):

| Run | Condition | Size read | Result | Phase | ID | Corrected | `Z_min` |
|---|---|---|---|---|---|---|---|
| standard | `resize-50` | 384 × 288 | detected | (13, 6) | `0xECC63E9B` | 0 | 0.0642 |
| `--downscales` | `resize-50` (the same trial) | 384 × 288 | detected | (13, 6) | `0xECC63E9B` | 0 | 0.0642 |
| `--downscales` | `resize-lanczos-50` | 384 × 288 | detected | (13, 6) | `0xECC63E9B` | 1 | 0.0622 |

Every other unmarked trial of the two runs (1,500 and 1,000) was `not_detected`. The image's digest in `trials.jsonl` is `4f348bad1750b32b4f00efbc25902e3ac257d35cb9c7386e677b8bef0fb5a35d`. Image 15 is of the kind `mixed` (`15 mod 4 = 3`): value noise of octaves 128, 64, 32 and 16 pixels, 10 to 30 half-opaque shapes and a grain of ±3 levels, made at 768 × 768 and cropped to 768 × 576. Its two 50 % downscales followed by JPEG 75 did not pass.

## 2. Why the image reads a packet

**The tool.** `rakkan-words read` (`crates/rakkan-eval/src/bin/rakkan-words.rs`) brings a source of `rakkan-eval --write-sources` to the size as `--fit` does and applies a condition. It then reads all 1,024 hypotheses of level `M` with a copy of the detector's phase decoding that also keeps the position means. Each line says whether its passes equal those of `LevelDetector` at `M` on the same pixels. **Tested:** they were the same in all 57 conditions read below, and the unit test `passes_equal_the_detectors` checks the same on a marked and an unmarked image.

**Measured: the passing hypothesis** (Triangle 50 %, 88 complete tiles). The content word `w = read bits ⊕ g` (`#` where the position mean is negative) is `0x070e0e0f7fffc7c3`:

```
. . . . . # # #      z:  0.84 -1.35  1.43 -0.96 -0.55 -0.24  1.22  0.10
. . . . # # # .         -3.08  4.25  3.69  1.19  0.59  1.37  0.63  1.34
. . . . # # # .         -2.40 -3.58 -3.73  1.21 -2.08 -1.69  1.16  0.71
. . . . # # # #         -1.60 -2.88  2.86  0.39  1.71 -1.57 -1.70  0.06
. # # # # # # #          0.32  0.49 -0.67 -1.39 -1.78 -2.09 -3.44  2.43
# # # # # # # #         -2.90  2.37  0.88 -0.73 -1.00  1.53 -3.53 -3.30
# # . . . # # #          2.69 -1.72  0.26  1.07  0.27  0.09 -1.72 -2.46
# # . . . . # #         -1.94  0.49  2.65 -2.21  1.52 -0.89  0.64  1.86
```

- **An exact packet.** The read bits are the parity packet of `0xECC63E9B` (syndrome weight 0, no bit corrected).
- **Smooth.** The word has smoothness 100 (agreeing neighbouring positions on the torus, of 128). `rakkan-phases id 3972415131` gives the same 100 for the packet's `b ⊕ g`. Only 28 of the 2³² IDs have 100 or more (Recorded, `2026-12-04-risky-ids.md` section 2; a random word has 64 ± 5.7).
- **Not a half-plane.** The word is 12 positions from the nearest of the 2,566 half-planes of the tile, and it has no period within the tile. It is a few blobs like the one of `2026-12-04-risky-ids.md`, not type (a) or (b) of `2026-12-05-key-false-passes.md`.
- **Weak.** `|z|` is 0.064 at its smallest, 0.32 at the seventh smallest, 1.52 at the median and 4.25 at the largest.
- **One word, two trials.** Lanczos3 50 % reads the same word except position 31 (`z` 0.06 → −0.08). The decoder corrects that position (`corrected 1`), so the second trial is the first one read again.
- **Neighbouring phases.** The eight phases `(13 ± 1, 6 ± 1)` read words 3 to 6 positions from the passing one, with syndrome weights 13 to 19 (Triangle), and none passes. Neighbouring hypotheses depend on each other, so the 1,024 are fewer than 1,024 independent draws. This does not weaken the union bound below.

**Measured: filters and factors** (`rakkan-words read … none box:2 {tri,lan,cub,gau,near}:{45..55}`, the size `W · p / 100` as in the harness):

| Condition | Passes | Smallest syndrome weight |
|---|---|---|
| full size (768 × 576) | none | 5 |
| 50 %: Triangle, Lanczos3, Catmull-Rom, Gaussian, 2 × 2 box | `(13, 6)`, `0xECC63E9B`, each | 0, 3, 2, 0, 9 |
| 50 %: nearest | none | 7 |
| 45–49 % and 51–55 %, every filter | none | 6 to 9 |

The event belongs to the 50 % low-pass version of the image, which every smoothing filter approximates. It does not belong to one filter, or to a range of scales.

**Measured: the content words of these images** (`rakkan-words kinds`, the 200 images 0–199 of seed `0x5eed92`, all 1,024 hypotheses of each):

| Kind (50 images each) | Mean smoothness, full size | after Triangle 50 % | Smoothness ≥ 88, full size | after 50 % |
|---|---|---|---|---|
| gradient | 81.2 | 85.0 | 0.380 | 0.508 |
| smooth noise | 96.0 | 97.8 | 0.897 | 0.980 |
| shapes | 100.1 | 97.5 | 0.959 | 0.928 |
| mixed | 84.8 | 94.5 | 0.404 | 0.852 |

At full size the ±3 grain of `mixed` images roughens their words. The 50 % downscale averages the grain away, and the words become as smooth as those of smooth noise. The same content word occurred on more than one image 563 times at full size and 701 times after the downscale. The most frequent were the half-planes `0x00000000ffffffff`, `0xffffffff00000000` and `0x0f0f0f0f0f0f0f0f`, on 8 to 11 images. So the read bits of an unmarked hypothesis on these images are far from independent fair coins, as `2026-12-04-risky-ids.md` found.

## 3. The bound (Derived and tested)

Level `M` searches `64 c² = 1,024` phases (16 sub-chip offsets times 64 tile phases, `c = 4`) with no scale and no map. It decodes the parity code at `t = 1`, which accepts `N_t = 65` syndromes: zero and the 64 single-position columns, distinct because the code's distance is 8. The fair-coin bound per image is `1,024 · 65 · 2⁻³² = 66,560 / 4,294,967,296 = 1.5497 · 10⁻⁵`. This is the value of the levels table in `docs/reference/specification.md` section 16, of `LevelDetector::fair_coin_bound`, and of the harness's `summary.md`. The test `detectors_and_bounds_of_the_levels` asserts 1,024 and 65. The soft decision rejects ties, which can only remove passes. On the 384 × 288 image all 1,024 hypotheses were decodable, so the bound applies in full.

Correction widens acceptance 65 times against `t = 0`. Without it the Triangle trial would still have passed (no bit corrected) and the Lanczos3 trial would not. The record's expectation is 20,308 trials × 1.55 · 10⁻⁵ ≤ 0.315 (its 0.34 is an upper figure). Under a Poisson model with mean 0.34, at least one event has probability `1 − e^{−0.34} = 0.29`. The conditions of one image are strongly dependent (`2026-12-04-risky-ids.md`, "Rate"), so once one event occurs, its repetition under the other smoothing filter is expected.

## 4. More images under the same conditions (Measured)

Unmarked trials only (`--amplitudes none`), level `M`, the ten conditions of `--downscales`, 768 × 576, `--p-value`. The conditions are none, JPEG 75 (4:2:0), and Triangle and Lanczos3 downscales to 75 % and 50 %, each also followed by JPEG 75 (4:2:0). "New" leaves out images 0–99 of `0x5eed92`, which the record had read.

| Set | Images | Unmarked trials | Detected trials (images) | Fair-coin expectation | 95 % upper bound per trial |
|---|---|---|---|---|---|
| synthetic `0x5eed92`, images 0–7,999 | 8,000 | 80,000 | 2 (1: image 15, section 1) | 1.24 | – |
| of which new (100–7,999) | 7,900 | 79,000 | 0 | 1.22 | 3.8 · 10⁻⁵ |
| synthetic `0x5eed93`, images 0–5,999 | 6,000 | 60,000 | 1 (1: image 3,098) | 0.93 | – |
| periodic `0x5eed92`, images 0–2,999 | 3,000 | 30,000 | 0 | 0.46 | 1.0 · 10⁻⁴ |
| **all new** | **16,900** | **169,000** | **1 (1)** | **2.61** | **2.8 · 10⁻⁵** |
| all new, the four 50 % conditions | 16,900 | 67,600 | 0 | 1.05 | 4.4 · 10⁻⁵ |

- **Expectations and bounds.** The fair-coin expectation is the sum of `65 · 2⁻³²` over the decodable hypotheses. The upper bounds are one-sided 95 % Clopper–Pearson bounds: `3 / n` with no event and `4.74 / n` with one. They bound the rate on these generated images and conditions only, not on real images.
- **The new event.** Seed `0x5eed93`, image 3,098 (kind `shapes`), `jpeg-75-420` at 768 × 576: ID `0x9FF56D44` (2683661636) at phase `(2, 14)`, one position corrected, `Z_min` 0.00024. The image's other nine conditions did not pass. `rakkan-phases id 2683661636` gives its packet smoothness 92, among the smoothest 2.6 · 10⁻⁶ of IDs (Recorded, `2026-12-04-risky-ids.md`). Its content word was not read (`rakkan-words` has no JPEG condition).
- **Undecodable trials.** 8 trials of `0x5eed92` and 9 of `0x5eed93` were `unknown` because no hypothesis was decodable (flat images after JPEG or the 50 % downscale). None was in the periodic set.
- **Syndrome weights.** Weights of the decodable hypotheses, cumulative, observed against expected under `B(32, ½)`, from the p-value section of `summary.md`:

| Set | `w ≤ 2` | `w ≤ 3` | `w ≤ 4` | `w ≤ 5` | `w ≤ 6` |
|---|---|---|---|---|---|
| synthetic `0x5eed92` (81,911,450 hypotheses) | 13 / 10.1 | 106 / 104.7 | 700 / 790.5 | 4,339 / 4,631 | 20,403 / 21,913 |
| synthetic `0x5eed93` (61,430,666) | 11 / 7.6 | 84 / 78.5 | 533 / 592.8 | 3,149 / 3,473 | 14,910 / 16,434 |
| periodic `0x5eed92` (30,719,993) | 3 / 3.8 | 31 / 39.3 | 201 / 296.5 | 1,372 / 1,737 | 6,435 / 8,218 |

At `w ≥ 3` the ratios lie between 0.68 and 1.07. This matches `2026-12-01-p-value.md`: in the range that can be counted, the fair-coin model is not too lenient for this key on this content. It says nothing at `w = 0`.

## 5. Classification

- **A bug, code against specification: none found** (Tested, section 2 and 3). The independent copy of the phase decoding agrees with the detector, the bits are an exact packet, and the hypothesis count, `N_t` and the bound agree with the specification and the test. Not checked: the prefilter and the resampling were taken from the library and the `image` crate, not re-implemented.
- **The fair-coin model on structured content: its assumption fails, and this event is the smooth-packet mechanism** (Measured and Recorded). The content words are smooth and some recur across images, so the bits are not independent fair coins. Both passing packets are among the smoothest IDs (100 and 92). Under fair coins the passing ID would be uniform, and the chance of a packet of smoothness 100 or more would be 6.5 · 10⁻⁹. As in `2026-12-04-risky-ids.md`, the model gets wrong which ID passes, not how many passes there are.
- **The number of events: consistent with the fair-coin expectation** (Measured). The record had one event against at most 0.34 expected. The new images had one against 2.61 (Poisson `P(N ≤ 1) = 0.27`). These counts can show neither an excess nor a deficit at rates below about 3 · 10⁻⁵ per trial. A key-specific excess of the kind of `2026-12-05-key-false-passes.md`, at rates this sample cannot resolve, is not excluded.

**Relation to the earlier reports.** This is the event that `2026-12-04-risky-ids.md` section 2 describes: smooth content, a smooth sign pattern at every phase, a pass where a valid packet's `b ⊕ g` is smooth, small `z_k`, and the ID decided by the key and the code. It also matches `2026-12-04-smooth-packets.md` section 5: at `M`, 9 of 10 unmarked passing trials had smoothness 90 to 96, and the rate without the rule was near the fair-coin count. The passing word is neither a half-plane nor periodic, so it is not of the recurring kinds of `2026-12-05-key-false-passes.md`. What is new:

- It happens under 50 % downscales at 768 × 576, where `native` reads no marked image.
- Every smoothing filter at exactly 50 % gives the same word.
- The downscale itself makes the content words of grainy images smoother.
- On 16,900 new images under the same conditions, the count stayed at the fair-coin level.

**Rule `T`** (Measured, a property of the existing option). With `--drop-smooth 88`, both trials of image 15 are `not_detected`, and their pass is listed in `smooth_dropped` with smoothness 100. The second event's packet has smoothness 92, so the same rule ignores it, by its definition (not run). Whether to adopt the rule, and its cost, stay as in `2026-12-04-smooth-packets.md`.

## Hypotheses and false positives

Nothing in the detector changed. Level `M` has 1,024 hypotheses with `N_t = 65` (1.55 · 10⁻⁵ per image). Every unmarked pass of this report's runs is listed in sections 1 and 4. The runs had no marked trials.

## Default level `L` unchanged

No file of the embedding, the detector, the specification or the harness changed. The only addition is the research binary `crates/rakkan-eval/src/bin/rakkan-words.rs`, with two unit tests. `rakkan-eval --synthetic 100` wrote the three digests of `crates/rakkan-eval/default-output.sha256` (`sha256sum --strict --check`: all three OK).

## What was not measured

- Real photographs, level `H`, other sizes than 768 × 576, and other keys of the family under these conditions.
- Rates below about 3 · 10⁻⁵ per trial: the sample cannot show or exclude an excess at the fair-coin scale of 1.55 · 10⁻⁵ per image.
- The content word, `z_k` and neighbourhood of the second event (seed `0x5eed93`, image 3,098, JPEG 75).
- Whether the alignment of the value-noise lattices with the tile matters for the syndromes. The cells are 16 to 128 pixels at multiples of 16 from the origin, so at multiples of 2 chips after a 50 % downscale. The generator suggests it; no count here shows it.

## Run

```
cargo build --release --locked -p rakkan-eval --bins
E=./target/release/rakkan-eval; W=./target/release/rakkan-words; R=runs/l15
# Reproduction: the record's two native runs of synthetic images at 768 × 576
$E --synthetic 100 --image-seed 5eed92 --fit 768x576 --level M --chip-grid --threads 2 --out $R/M-768-syn-std-native
$E --synthetic 100 --image-seed 5eed92 --fit 768x576 --level M --downscales --chip-grid --threads 2 --out $R/M-768-syn-down-native
# The words (sources at 768 × 768, brought to 768 × 576 by rakkan-words)
$E --synthetic 200 --image-seed 5eed92 --fit 768x576 --write-sources --out $R/src
$W read $R/src/015-mixed.png 768 576 tri:50 lan:50 > $R/read.txt
$W read $R/src/015-mixed.png 768 576 none box:2 {tri,lan,cub,gau,near}:{45,46,47,48,49,50,51,52,53,54,55} | grep -v '^ ' > $R/scan.txt
for c in none tri:50; do $W kinds 768 576 $c $R/src/*.png; done > $R/kinds.txt
./target/release/rakkan-phases id 3972415131; ./target/release/rakkan-phases id 2683661636
# Rule T on image 15
$E --synthetic 16 --image-seed 5eed92 --fit 768x576 --level M --downscales --amplitudes none --drop-smooth 88 --threads 1 --out $R/drop88
# More images
O="--level M --downscales --amplitudes none --p-value --threads 4"
$E --synthetic 8000 --image-seed 5eed92 --fit 768x576 $O --out $R/syn92
$E --periodic 3000 --image-seed 5eed92 --fit 768x576 $O --out $R/per92
$E --synthetic 6000 --image-seed 5eed93 --fit 768x576 $O --out $R/syn93
$E --synthetic 100 --out $R/def100   # the default
```

- **Counts.** Taken from `summary.md` (the unmarked table and the p-value section) and `trials.jsonl` (`result_tau0`, `passing_hypotheses`, `decodable`, `smooth_dropped`).
- **Digests (SHA-256).**

| Output | Digest |
|---|---|
| `Cargo.lock` | `2414809ad698ea874de73afb2bc03e44e3a234907db49cd2393d24f84f26222e` |
| `M-768-syn-std-native/summary.md` | `faac4b2f16505fd932b19c55aa47f6d954ec06880b11fb1fd4812b0239c68178` |
| `M-768-syn-down-native/summary.md` | `16deba766ac6598f2fc951774e1addea446e9d19db750214fdbc4fe5ad3c54da` |
| `images.jsonl` of both | `c3f1deb3b2bf10b020953a3e969b624027073d25a424433ba174335fffc6b929` |
| `syn92/trials.jsonl` | `d90d1b1af6c1103f0c382fa4acc990ef5d3ff31fa79fdf1dd1b3f748a9359851` |
| `syn93/trials.jsonl` | `e0a271f3246fdcfea7a7652b6a6cf1a0bbe9bd571480a5be7ce405645c1e665a` |
| `per92/trials.jsonl` | `0f054bb6400f8f4f9ee066c75c1a87060d1837cbcb4ab54b22d7b56cdeb04902` |
| `drop88/trials.jsonl` | `b8b02fd2523e2604f6915143231253a006fa22a9481d3b37dd80d6de8abe73c0` |
| `read.txt`, `scan.txt`, `kinds.txt` | `efc1a443…13b4`, `4dfe52ed…0565`, `59645e49…4054` |

  The `trials.jsonl` files of the two reproduction runs carry each trial's detection time (`detect_ms`), so their digests differ from run to run. Without that field they were identical between the two toolchains below.
- **Toolchain.** Rust 1.97.1, `Cargo.lock` unchanged. The CI toolchain (`RUST_TOOLCHAIN` 1.100.1 in `.github/workflows/ci.yml`) was not installed on the machine, so it was not used. The `rakkan-eval` runs above (reproduction and more images) were also made with Rust 1.97.0 and `--ignore-rust-version` (a dependency declares 1.97.1): the same digests, and for the reproduction runs the same records apart from `detect_ms`. The `rakkan-words` outputs were made with 1.97.1 only. A shared 4-core machine; about 20 minutes for the 8,000 images, 7 for the 3,000 periodic images and 15 for the 6,000 images, with 4 threads.
