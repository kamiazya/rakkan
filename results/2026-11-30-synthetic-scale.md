# Scale search on synthetic images (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are.

**These are synthetic images.** The run uses the same 100 procedurally generated images as `2026-11-30-synthetic.md` (gradients, smooth noise, flat-colour shapes, and a mix with grain), not photographs. Their statistics differ from real images, and the numbers below may not carry over.

**Question.** Can the ID be read from a downscaled image without knowing the original size? In `2026-11-30-synthetic-chip-size.md`, resizing to 75 % and 50 % read 0 % in every configuration, while the same images read up to 80 % once the harness scaled them back to the known original size (assisted). The explanation left was loss of synchronization: the tile period changes with the scale, and the phase search covers only translations. This run adds a scale search to the detector (`docs/poc-algorithm.md`, section 11) and repeats the resize conditions without the assisted restore.

Raw output (`trials.jsonl`, `images.jsonl`, `summary.md` for each configuration) is not committed. The commands below regenerate it; every field except the detection time is reproduced byte for byte.

## Result in short

- **Partly yes.** With a scale search over 70 factors from 1 to 0.5, the ID is read from images resized as is, without knowing the original size, at about the rate of the assisted restore:
  - `c = 8`, luma, `A = 4`: 57 % at 75 % and 54 % at 50 % (assisted: 59 % and 54 %).
  - `c = 4`, luma, `A = 4`: 72 % at 75 % and 58 % at 50 % (assisted: 80 % and 58 %).
  - Without the search, the same conditions read 0 %.
- **Synchronization was the missing piece; the ceiling stays.** The rates are those of the assisted restore, not of the untransformed image. The large chips that survive resampling are the ones that read only 37–94 % without any transformation on these images, and flat-colour shapes and gradients still fail most.
- **No false positive and no wrong ID.** The search raises the hypotheses per image to 286,720 (`c = 8`), 71,680 (`c = 4`) and 4,480 (`c = 1`). The unmarked trials gave 0 false positives out of 300 per configuration (95 % upper bound 1 %). Magic-only matches were far below the fair-coin count: 23 against an expected 1,312 at `c = 8`. Among the 900 marked trials per configuration there was no wrong ID and no `unknown`.
- **The step of the search matters for `c = 4`.** A coarser grid (2 %, 36 factors) puts the true factor up to 0.6 % from the nearest candidate. With it, `c = 4` at 50 % falls from 58 % to 29 % (`A = 4`), and `c = 8` falls from 54 % to 45 %.
- **Cost.** With 70 factors, a single-threaded detection takes a median of 2.9–3.2 s on a 384-pixel image (75 %) and 1.3–1.4 s on a 256-pixel image (50 %), on a 2.1 GHz Xeon core. That is 70 phase searches, and it depends on the image size much more than on the chip size.
- **Control.** `c = 1`, blue, reads 0 % after both resizes with the search on, as it did with the assisted restore. Single-pixel chips do not survive the resampling itself.

## Run

- Commands (from this directory):

  ```
  cargo build --release
  ./target/release/rakkan-eval --synthetic 100 --chip 8 --channel luma --scale-search 0.01 --out runs/scale-c8-luma-s0.01
  ./target/release/rakkan-eval --synthetic 100 --chip 4 --channel luma --scale-search 0.01 --out runs/scale-c4-luma-s0.01
  ./target/release/rakkan-eval --synthetic 100 --chip 1 --channel blue --scale-search 0.01 --out runs/scale-c1-blue-s0.01
  ./target/release/rakkan-eval --synthetic 100 --chip 8 --channel luma --scale-search 0.02 --out runs/scale-c8-luma-s0.02
  ./target/release/rakkan-eval --synthetic 100 --chip 4 --channel luma --scale-search 0.02 --out runs/scale-c4-luma-s0.02
  ```

  Defaults used: image size 512, image seed `0x0005eed5`, evaluation seed `0x20261130`, threads = available parallelism (4).
- PoC source: commit `cbd919d` plus the change that adds the scale search (`detect_scaled`, `resample` and `Passing::scale` in `crates/rakkan`, `--scale-search` in the harness).
- Evident: crates `xorshift32` (takakazu `8f554fb7…`) and `crc16-ccitt-false` (takakazu `e0692dab…`), unchanged; see `PROVENANCE.md`.
- Environment: Ubuntu 24.04.5 LTS, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz, rustc 1.97.0 (2d8144b78 2026-07-07); `Cargo.lock` unchanged from `cbd919d`, SHA-256 `369c7bfe…`. Wall time 1,114 s (`c = 8`), 955 s (`c = 4`), 956 s (`c = 1`) at step 0.01; 527 s and 517 s at step 0.02.
- **Defaults are unchanged.** Without `--scale-search`, `rakkan-eval --synthetic 100` gives `summary.md`, `trials.jsonl` and `images.jsonl` byte-identical to the unmodified code at `cbd919d` (SHA-256 of `summary.md` `537bbcea…ba`, of `trials.jsonl` `439e0b9a…b48`, the same as in the earlier reports). The same holds for `--chip 4 --channel luma`.
- A second run of the first 10 images of `c = 8`, step 0.01, gave the same 120 trial records, apart from `detect_ms`.
- Failed or aborted runs: one launch failed before running any trial because the shell's `time` utility was missing. A 4-image smoke run preceded the runs.

## Parameters

Everything not listed here is as in `2026-11-30-synthetic-chip-size.md`.

| Item | Value |
|---|---|
| Configurations | `c = 8` luma, `c = 4` luma (the best two under the assisted restore), `c = 1` blue (control) |
| Amplitudes | 1, 2, 4 (the harness runs all three; the question concerns 2 and 4) |
| Conditions | none, resize 75 % as is, resize 50 % as is (`image` 0.25 `imageops::resize`, `FilterType::Triangle`, 512 → 384 and 256 pixels) |
| Scale candidates, step 0.01 | `0.99^i`, `i = 0..69`: 70 factors from 1 to 0.4998. The nearest to 0.75 is 0.7472 (0.37 % off), to 0.5 is 0.4998 (0.03 % off) |
| Scale candidates, step 0.02 | `0.98^i`, `i = 0..35`: 36 factors from 1 to 0.4931. The nearest to 0.75 is 0.7536 (0.49 % off), to 0.5 is 0.5032 (0.63 % off) |
| Restoring per candidate | bilinear, pixel centres aligned, to `round(W / s) × round(H / s)`, rounded to 8 bits; factor 1 uses the plane as it is |
| Hypotheses per image | candidates × `(8c)²`: 286,720 (`c = 8`), 71,680 (`c = 4`), 4,480 (`c = 1`) at step 0.01; 147,456 and 36,864 at step 0.02 |
| Decision | the rule of section 6 over all hypotheses pooled; `τ = 0`, the same `τ` rule as before |
| Time | wall-clock time of the detection call alone, per trial; 4 trials ran at a time, one per core |

## Marked trials

Trials that give `detected` with the embedded ID, out of 100 per cell, at `τ = 0`. "Assisted" is the restored condition of `2026-11-30-synthetic-chip-size.md`, which knows the original size. Without the search, every resize cell reads 0.

### Step 0.01 (70 factors)

| Condition | A | c=8 luma | assisted | c=4 luma | assisted | c=1 blue | assisted |
|---|---|---|---|---|---|---|---|
| none | 1 | 25 | – | 41 | – | 72 | – |
| none | 2 | 37 | – | 65 | – | 99 | – |
| none | 4 | 64 | – | 94 | – | 100 | – |
| resize 75 % | 1 | 24 | 24 | 32 | 37 | 0 | 0 |
| resize 75 % | 2 | 34 | 35 | 49 | 58 | 0 | 0 |
| resize 75 % | 4 | 57 | 59 | 72 | 80 | 0 | 0 |
| resize 50 % | 1 | 24 | 24 | 28 | 28 | 0 | 0 |
| resize 50 % | 2 | 33 | 33 | 37 | 37 | 0 | 0 |
| resize 50 % | 4 | 54 | 54 | 58 | 58 | 0 | 0 |

The rows `none` equal the earlier runs without a search for all three configurations. The 69 extra factors did not turn any detection into a conflict between IDs.

The factor of the best hypothesis was the candidate nearest to the true scale in almost every detected trial: 0.7472 for 75 %, and 0.4998 for 50 %. In 10 trials, all at `A ≤ 2` (8 with `c = 8`, 2 with `c = 4` at 75 %), it was the neighbouring candidate (0.7547 or 0.5049).

### Step 0.02 (36 factors)

| Condition | A | c=8 luma | c=4 luma |
|---|---|---|---|
| resize 75 % | 1 | 22 | 29 |
| resize 75 % | 2 | 33 | 44 |
| resize 75 % | 4 | 53 | 67 |
| resize 50 % | 1 | 19 | 20 |
| resize 50 % | 2 | 29 | 15 |
| resize 50 % | 4 | 45 | 29 |

The rows `none` are the same as at step 0.01.

### Strength and image kinds

Median `Z_min` of the detected trials at `A = 4`, step 0.01: `c = 8` none 4.69, 75 % 3.73, 50 % 3.60; `c = 4` none 11.67, 75 % 5.84, 50 % 5.84.

Detected out of 25 per image kind at `A = 4`, step 0.01 (gradient / smooth-noise / shapes / mixed):

| Condition | c=8 luma | c=4 luma |
|---|---|---|
| none | 17/25/3/19 | 25/25/19/25 |
| resize 75 % | 14/25/0/18 | 17/25/7/23 |
| resize 50 % | 13/25/0/16 | 14/25/0/19 |

Smooth noise reads 25/25 in every cell. Shapes lose almost everything after resizing.

### Wrong ID and unknown

None in any of the 4,500 marked trials (5 runs × 900).

## Unmarked trials

| | c=8 luma, 0.01 | c=4 luma, 0.01 | c=1 blue, 0.01 | c=8 luma, 0.02 | c=4 luma, 0.02 |
|---|---|---|---|---|---|
| hypotheses per image | 286,720 | 71,680 | 4,480 | 147,456 | 36,864 |
| false positive (of 300) | 0 | 0 | 0 | 0 | 0 |
| unknown (of 300) | 0 | 0 | 0 | 0 | 0 |
| magic-only / decodable hypotheses | 23 / 85,996,175 | 1 / 21,494,258 | 0 / 1,342,377 | 11 / 44,226,611 | 0 / 11,054,255 |
| expected magic-only if fair coins | 1,312 | 328 | 20.5 | 675 | 169 |
| estimated false positives per image, `hypotheses · 2⁻³²` | 6.7 · 10⁻⁵ | 1.7 · 10⁻⁵ | 1.0 · 10⁻⁶ | 3.4 · 10⁻⁵ | 8.6 · 10⁻⁶ |

Each configuration has 100 unmarked images under 3 conditions (none, 75 %, 50 %), all with the search on. The 95 % upper bound on the false-positive rate is 0.01 per configuration (0.03 per condition).

The magic-only matches were 1.8 % (`c = 8`), 0.3 % (`c = 4`) and 0 % (`c = 1`) of what independent fair coins would give. Neighbouring factors and phases read almost the same pixels, so they decode almost the same bits. The number of hypotheses overstates the number of independent chances, as already seen with the phase search alone. This makes the `hypotheses · 2⁻³²` estimate in the last row look pessimistic, not optimistic, in this data. A rate near that estimate is still far below what 300 trials can measure.

Is it acceptable? Under the `hypotheses · 2⁻³²` estimate, the search at `c = 8` gives about one false positive in 15,000 unmarked images. That is about 70 times the estimate without the search. The magic-only proxy suggests the real rate is lower. Whether one in 15,000 is acceptable depends on how a detection is used, which this run does not decide.

## Threshold

No hypothesis passed magic and CRC on any unmarked trial in any configuration, so the rule leaves `τ = 0` everywhere, and the tables above are also the rates at the chosen `τ`.

## Time per image

Wall-clock time of one detection, in seconds (median, 90th percentile), over the 400 trials per condition (marked and unmarked):

| Condition (input size) | c=8 luma, 0.01 | c=4 luma, 0.01 | c=1 blue, 0.01 | c=8 luma, 0.02 | c=4 luma, 0.02 |
|---|---|---|---|---|---|
| resize 75 % (384 px) | 3.17, 4.22 | 2.93, 3.02 | 2.93, 3.07 | 1.59, 1.71 | 1.58, 1.65 |
| resize 50 % (256 px) | 1.36, 1.93 | 1.26, 1.32 | 1.28, 1.36 | 0.69, 0.75 | 0.68, 0.72 |
| none (512 px) | 5.90, 7.39 | 5.29, 5.44 | 5.26, 5.48 | 2.92, 3.09 | 2.85, 2.95 |

The cost is the sum over the candidates of one phase search on the restored image, whose area grows as `1 / s²`: the smallest factors double the side. It scales with the number of candidates and with the input area, and hardly with the chip size. The CPU implementation does nothing to make this faster. It runs no search in parallel inside one image and reuses no work between candidates.

## Reading

**The loss-of-synchronization explanation is confirmed.** Searching over the scale recovers what the assisted restore recovered, exactly at 50 % and within 0–9 points at 75 % (0–2 for `c = 8`, 5–9 for `c = 4`). At 75 %, the nearest candidate is 0.37 % off the true factor, while at 50 % it is 0.03 % off. The coarser grid shows the same effect more strongly. A wrong factor `ε` shifts the tile grid by up to about `ε · W / 2` pixels from the best-aligned point, and the loss sets in when that approaches half a chip: for a 512-pixel image, 0.6 % gives about 1.5 pixels, which `c = 8` tolerates better than `c = 4`. This fits the counts, but it is not checked separately, for example by sweeping the error at a fixed scale.

**The question is answered partly.**

- **Positive.** The ID can be read without the original size from 75 % and 50 % downscales, for `c = 8` and `c = 4` with luma. No false positive or wrong ID occurred, with up to 286,720 hypotheses per image.
- **Not answered.** Whether the rates are good enough. They are capped by the large-chip configurations themselves (37–94 % without any transformation at `A = 2` and 4 on these images). Those are the only configurations that survive resampling.
- **Not answered.** Whether the cost is acceptable. It is 1–6 s per image on one CPU core, which is 70 phase searches, one per candidate.

**What remains:**

- Factors other than 0.75 and 0.5, in particular ones midway between candidates. The 2 % grid gives an idea of that penalty, but no sweep was run.
- Upscaling, aspect-ratio changes, and resizing combined with crops or JPEG, which a screenshot path would also bring.
- Real photographs and wallpapers.
- A cheaper search. One option is a coarse grid followed by refinement around the best candidates. Another is to estimate the period first, from autocorrelation or the spectrum, and search only near it. The second option was not tried here, because the simplest approach worked.
- A false-positive rate measured anywhere near the `hypotheses · 2⁻³²` estimate.

## What this run does not show

- Behaviour on real photographs, other resampling filters, and scale factors other than 0.75 and 0.5.
- Upscaled images, or a scale below 0.5, which the grid does not cover.
- Combinations of resizing with crops, JPEG or rotation.
- The blue channel at `c = 4` and `c = 8` with the search.
- Period estimation from the autocorrelation of the residual (not implemented).
- Any GPU or WGSL execution.
