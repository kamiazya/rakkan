# Chip size and channel on synthetic images (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are.

**These are synthetic images.** The run uses the same 100 procedurally generated images as `2026-11-30-synthetic.md` (gradients, smooth noise, flat-colour shapes, and a mix with grain), not photographs. Their statistics differ from real images, and the numbers below may not carry over.

**Question.** The first run read no ID after any resize or JPEG setting. The guess was that the pattern's spatial frequency is too high: with one pixel per chip, the signs change from pixel to pixel. This run lowers the frequency by letting each chip cover a `c × c` pixel block (`c ∈ {1, 2, 4, 8}`), and also moves the signal from blue to luma. All other parts of the protocol stay the same: images, IDs, amplitudes 1, 2 and 4, transformations and detector rules. Parameters are defined in `docs/poc-algorithm.md`, section 10.

Raw output (`trials.jsonl`, `images.jsonl`, `summary.md` for each configuration) is not committed. The commands below regenerate it byte for byte.

## Result in short

- **The hypothesis is supported for JPEG and for resampling once the size is restored, and refuted for resizing as is.**
  - Larger chips make the mark survive JPEG. At `A = 4` with luma, JPEG quality 75 with 4:2:0 goes from 0 % at `c = 1` to 72 % at `c = 2` and 91 % at `c = 4`. At `c = 8`, every JPEG setting, including quality 50, gives the same rate as no transformation.
  - Larger chips also make the mark survive the assisted resize, which scales back to the original size: 0 % at `c = 1`, and up to 80 % (75 %) and 58 % (50 %) at `c = 4` with luma.
  - **Resizing without restoring the size still reads 0 % in all 8 configurations at every amplitude.** Lower frequency is not enough there. The remaining explanation is geometric: the scale change alters the tile period, and the phase search covers only translations.
- **The channel matters as much as the chip size for JPEG.** At `c = 1`, luma already reads 44 % at JPEG 95 with 4:2:0 (`A = 4`), where blue reads 0 %. Blue under 4:2:0 stays at 0 % for `c ≤ 2` and reads at most 42 % at `c = 8`.
- **Larger chips cost detection on untransformed images.** At `A = 1`, no transformation: blue 72 → 48 → 28 → 16 %, luma 93 → 69 → 41 → 25 % for `c` = 1, 2, 4, 8. At `c = 8`, the ceiling is the rate without transformation, not the transformation.
- **No false positive** in 1,500 unmarked trials per configuration (12,000 in total). **Three wrong IDs** among 36,000 marked trials, all at JPEG 50 with `c = 4` and `Z_min ≤ 0.63`.
- Luma costs about 4.8 dB of PSNR at the same amplitude: 48.13 dB instead of 52.90 dB at `A = 1`.

## Run

- Commands (from this directory):

  ```
  cargo build --release
  for ch in blue luma; do for c in 1 2 4 8; do
    ./target/release/rakkan-eval --synthetic 100 --chip $c --channel $ch --out runs/c$c-$ch
  done; done
  ```

  Defaults used: image size 512, image seed `0x0005eed5`, evaluation seed `0x20261130`, threads = available parallelism (4).
- PoC source: commit `0b49c58` plus the change that adds `--chip` and `--channel` (`embed_with`, `detect_with`, `Channel`, `Pattern` in `crates/rakkan`).
- Evident: crate `xorshift32` from takakazu commit `8f554fb72149d39d00606fe23e8e1e332a8e0e01`, unchanged; see `PROVENANCE.md`.
- Environment: as in the first run (Ubuntu 24.04.5 LTS, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz, rustc 1.97.0); `Cargo.lock` unchanged, SHA-256 `8b74a6d0753dd48b33a3bb0ed62073d2a94f3d8ff04aef9f3974a9e0ba6f44a7`. Wall time 53–67 s per configuration.
- **Defaults reproduce the first run.** `rakkan-eval --synthetic 100` with the new code, with no `--chip` and no `--channel`, gives `summary.md`, `trials.jsonl` and `images.jsonl` byte-identical to the unmodified code at `0b49c58` (SHA-256 of `summary.md` `537bbcea…ba`, of `trials.jsonl` `439e0b9a…b48`). The run with `--chip 1 --channel blue` is identical too. Its numbers are those of `2026-11-30-synthetic.md`.
- A second run of `c = 4`, luma gave byte-identical output.
- Failed or aborted runs: none.

## Parameters

Everything not listed here is as in `2026-11-30-synthetic.md`.

| Item | Value |
|---|---|
| Chip size `c` | 1, 2, 4, 8 pixels; tile `8c × 8c` (8, 16, 32, 64 pixels) |
| Complete tiles in a 512 × 512 image at phase (0, 0) | 4,096, 1,024, 256, 64 |
| Channel | `blue`: as before. `luma`: the same `±A` added to R, G and B, each clamped; detection on integer BT.601 luma `(299 R + 587 G + 114 B + 500) / 1000` |
| Phase search | all `(8c)²` offsets (64, 256, 1,024, 4,096), not subsampled: for each of the `c²` sub-chip offsets, `c × c` block sums are formed once and the 64 tile phases are searched on them |
| Detector residual | chip-block mean minus tile mean; `τ = 0`, the same `τ` rule as before |
| Crop offsets | 64 and 128 pixels, which are multiples of `8c` for every `c`: the protocol's crops still do not exercise the phase search |

## Image quality

PSNR of the marked PNG against the original, over R, G and B, mean dB over 100 images. It does not depend on `c`. Luma changes three channels instead of one, which costs `10 log₁₀ 3 ≈ 4.8` dB.

| A | blue (any `c`) | luma (any `c`) |
|---|---|---|
| 1 | 52.90 | 48.13 |
| 2 | 46.89 | 42.11 |
| 4 | 40.87 | 36.10 |

## Marked trials: comparison

Trials that give `detected` with the embedded ID, out of 100 per cell, at `τ = 0`. Columns are chip size and channel. The `c = 1` blue column is the first run.

### A = 1

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 72 | 48 | 28 | 16 | 93 | 69 | 41 | 25 |
| crop 75 % | 65 | 41 | 27 | 14 | 88 | 53 | 35 | 22 |
| crop 50 % | 48 | 35 | 18 | 6 | 73 | 49 | 28 | 12 |
| resize 75 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 %, restored (assisted) | 0 | 18 | 22 | 16 | 0 | 33 | 37 | 24 |
| resize 50 %, restored (assisted) | 0 | 0 | 15 | 16 | 0 | 1 | 28 | 24 |
| JPEG 95, 4:2:0 | 0 | 0 | 0 | 14 | 0 | 54 | 38 | 25 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 11 | 0 | 7 | 39 | 25 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 3 | 0 | 0 | 31 | 25 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 25 |
| JPEG 95, 4:4:4 | 0 | 0 | 21 | 16 | 0 | 54 | 38 | 25 |
| JPEG 85, 4:4:4 | 0 | 0 | 11 | 16 | 0 | 7 | 39 | 25 |
| JPEG 75, 4:4:4 | 0 | 0 | 0 | 17 | 0 | 0 | 31 | 25 |
| JPEG 50, 4:4:4 | 0 | 0 | 0 | 17 | 0 | 0 | 8 | 25 |

### A = 2

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 99 | 76 | 52 | 28 | 100 | 95 | 65 | 37 |
| crop 75 % | 95 | 66 | 40 | 26 | 99 | 89 | 59 | 34 |
| crop 50 % | 83 | 50 | 33 | 16 | 96 | 71 | 48 | 28 |
| resize 75 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 %, restored (assisted) | 0 | 14 | 40 | 26 | 0 | 24 | 58 | 35 |
| resize 50 %, restored (assisted) | 0 | 0 | 20 | 22 | 0 | 1 | 37 | 33 |
| JPEG 95, 4:2:0 | 0 | 0 | 0 | 22 | 8 | 89 | 66 | 37 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 22 | 0 | 51 | 63 | 37 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 18 | 0 | 4 | 58 | 37 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 2 | 0 | 0 | 55 | 36 |
| JPEG 95, 4:4:4 | 0 | 2 | 44 | 28 | 8 | 89 | 66 | 37 |
| JPEG 85, 4:4:4 | 0 | 0 | 38 | 28 | 0 | 51 | 63 | 37 |
| JPEG 75, 4:4:4 | 0 | 0 | 18 | 26 | 0 | 4 | 58 | 37 |
| JPEG 50, 4:4:4 | 0 | 0 | 0 | 29 | 0 | 0 | 55 | 36 |

### A = 4

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 100 | 98 | 72 | 50 | 100 | 100 | 94 | 64 |
| crop 75 % | 100 | 96 | 66 | 42 | 100 | 99 | 90 | 57 |
| crop 50 % | 98 | 80 | 48 | 33 | 100 | 98 | 73 | 41 |
| resize 75 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 %, restored (assisted) | 0 | 46 | 64 | 43 | 0 | 64 | 80 | 59 |
| resize 50 %, restored (assisted) | 0 | 0 | 46 | 39 | 0 | 0 | 58 | 54 |
| JPEG 95, 4:2:0 | 0 | 0 | 27 | 42 | 44 | 99 | 95 | 64 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 35 | 0 | 90 | 95 | 63 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 37 | 0 | 72 | 91 | 64 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 20 | 0 | 1 | 84 | 62 |
| JPEG 95, 4:4:4 | 0 | 37 | 67 | 49 | 45 | 99 | 95 | 64 |
| JPEG 85, 4:4:4 | 0 | 0 | 63 | 50 | 0 | 90 | 95 | 63 |
| JPEG 75, 4:4:4 | 0 | 0 | 64 | 49 | 0 | 73 | 91 | 64 |
| JPEG 50, 4:4:4 | 0 | 0 | 13 | 49 | 0 | 1 | 84 | 63 |

For luma, 4:2:0 and 4:4:4 give almost the same counts, as expected for a signal that leaves Cb and Cr unchanged.

### Strength and image kinds

Median `Z_min` of the detected trials at `A = 4`, no transformation: blue 71.7 / 19.6 / 7.5 / 2.8, luma 134.3 / 34.0 / 11.8 / 4.8 for `c` = 1 / 2 / 4 / 8. The margin falls by a factor of about 2.5 to 3.5 each time `c` doubles.

Detected out of 25 per image kind at `A = 4` (gradient / smooth-noise / shapes / mixed):

| Condition | c=1 blue | c=4 blue | c=8 blue | c=1 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|
| none | 25/25/25/25 | 16/25/6/25 | 11/25/0/14 | 25/25/25/25 | 25/25/19/25 | 17/25/3/19 |
| resize 75 %, restored | 0/0/0/0 | 13/25/2/24 | 9/25/0/9 | 0/0/0/0 | 20/25/10/25 | 15/25/1/18 |
| JPEG 75, 4:2:0 | 0/0/0/0 | 0/0/0/0 | 9/24/0/4 | 0/0/0/0 | 25/25/16/25 | 17/25/3/19 |
| JPEG 75, 4:4:4 | 0/0/0/0 | 14/25/2/23 | 11/25/0/13 | 0/0/0/0 | 25/25/16/25 | 17/25/3/19 |

Smooth-noise images read 25/25 in almost every cell with `c ≥ 4`. Flat-colour shapes lose most as `c` grows.

### Wrong ID and unknown

| | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| wrong ID (of 4,500) | 0 | 0 | 1 | 0 | 0 | 0 | 2 | 0 |
| unknown (of 4,500) | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 4 |

- **Wrong IDs.** All three occur at JPEG 50: `c = 4` blue, one image, 4:4:4, `Z_min` 0.63; `c = 4` luma, one image at `A = 1`, both 4:2:0 and 4:4:4, `Z_min` 0.0006. Each is a single passing hypothesis next to the right phase. The decoded IDs differ from the embedded ones in a few bits, and the CRC happened to agree.
- **Unknown.** All eight are image 16 (a gradient) at JPEG 50 with luma: no hypothesis is decodable (a correlation or a noise estimate is exactly 0). The unmarked image 16 gives `unknown` under the same conditions with every luma chip size (2 trials each).

## Unmarked trials

| | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| false positive (of 1,500) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| unknown | 0 | 0 | 0 | 0 | 2 | 2 | 2 | 2 |
| magic-only / decodable hypotheses | 0 / 95,853 | 0 / 383,725 | 0 / 1,535,354 | 0 / 6,142,618 | 0 / 95,568 | 0 / 382,923 | 0 / 1,532,546 | 0 / 6,132,986 |

The 95 % upper bound on the false-positive rate is 0.002 per configuration (0.03 per condition).

At `c = 8`, about 6.1 million decodable hypotheses would give about 94 magic-only matches if decoded bits were independent fair coins; none was observed. Hypotheses at neighbouring offsets read almost the same blocks and decode almost the same bits, so they are far from independent. The count of hypotheses overstates the number of independent chances. This run says nothing about the `64c² · 2⁻³²` estimate of section 10, except that it is not optimistic in this data.

## Threshold

No hypothesis passed magic and CRC on any unmarked trial in any configuration, so the rule leaves `τ = 0` everywhere, and the tables above are also the rates at the chosen `τ`.

The rule does not remove the three wrong IDs, because they come from marked images. A threshold of `τ = 0.7` would remove them, but it would also drop many correct detections. For example, 324 of 993 correct detections at `c = 8` blue and 287 of 2,277 at `c = 4` luma have `Z_min < 0.7`. Choosing `τ` from marked near-misses is left open.

## Reading: the frequency hypothesis

**Supported, for JPEG and for resampling as such.**

- With one pixel per chip, nothing survives JPEG in blue, and the assisted resize destroys the mark in both channels. As the chip size grows, both recover. With luma at `c = 8`, JPEG down to quality 50 costs nothing compared with no transformation, and the assisted resize keeps most of it. A lower-frequency pattern passes through JPEG quantization and through linear resampling. This matches the explanation in the first run's report: quantization steps are large at high frequencies, and resampling averages neighbouring chips whose signs are independent.
- The effect is graded. At `c = 2`, JPEG 95 and the 75 % assisted resize already partly survive, but JPEG 50 and the 50 % assisted resize do not. At `c = 4` almost every JPEG setting survives with luma.

**Refuted as the explanation of the resize as is.** Not one of 4,800 marked trials of resizing without restoration was detected, at any chip size, channel or amplitude. In 4,797 of them, not even the 16 magic bits matched. At `c = 8` with luma, the same images read 54–59 % at `A = 4` when the harness restores the size. The pattern survives the resampling but is no longer found at the new scale. Another explanation therefore remains: **loss of synchronization**. After a 75 % resize, the tile of `8c` pixels becomes `6c` pixels, and the detector looks for the wrong period. The phase search recovers translations only. This run does not test a scale search, which is outside the PoC's scope.

**The channel is a second cause, separate from frequency.** At `c = 1`, luma already partly survives JPEG 95, and blue does not. Under 4:2:0, blue stays at 0 % up to `c = 2`, and at `c = 4` and `A = 4` it reads 0–27 % where 4:4:4 reads 13–67 %. Chroma subsampling and the coarser chroma quantization remove what remains of a blue pattern. This agrees with the expected weakness named in section 9 of the spec. It is not checked separately, for example with a single encoder setting that varies only the chroma quantization.

**Larger chips have a cost of their own.** Detection without transformation falls as `c` grows. Two explanations fit, and neither is checked:

1. The number of tiles falls as `1/c²` (4,096 to 64 in a 512-pixel image), so the noise estimate per bit rests on far fewer samples.
2. Averaging a `c × c` block does not reduce image content that is smooth on that scale. Subtracting the tile mean removes less of a gradient when the tile is larger, and the per-position residual of a gradient grows with the tile size (the first run's bound becomes about `3.5 · 8c · 255 / 512` levels).

The kinds agree with the second explanation: smooth noise is unaffected, while gradients and flat-colour shapes lose most. These synthetic images have little fine texture, so real photographs may behave differently.

## What this run does not show

- Behaviour on real photographs, other JPEG encoders, and combinations of transformations.
- A crop whose offset is not a multiple of `8c` within the protocol. The unit tests cover all offsets for `c = 2` and sampled offsets for `c = 4` and `c = 8`.
- Any scale search, or any detector filter other than subtracting the tile mean.
- Chip sizes between the four measured, or a chip size chosen per image size.
- Embedding in Y of YCbCr with a conversion back; adding the same amplitude to R, G and B was measured instead.
- A false-positive rate anywhere near the `2⁻³²`-based estimates.
- Any GPU or WGSL execution.
