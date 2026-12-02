# Real images (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are.

**These are real images, but only 40 of them, chosen by hand.** The run uses the 40 public-domain and CC0 images of `datasets/wallpaper-pd-cc0` (landscapes, skies, fog and sunsets, textile patterns, dark scenes, night scenes, the Earth from orbit, prints and paintings). Section 8 of `docs/poc-algorithm.md` asks for at least 100 images; with 40, every per-condition rate rests on 40 trials and the 95 % upper bound on a false-positive rate with no observed event is 7.5 % per condition. The set is not a random sample of wallpapers.

**Question.** Every earlier report ran on 100 procedurally generated images and warned that real images may behave differently. Do the read rates, the false positives and the image quality carry over to real images, under the same transformations and the same configurations: the default (`c = 1`, blue), the chip sizes and channels of `2026-11-30-synthetic-chip-size.md`, and the scale search of `2026-11-30-synthetic-scale.md` (`c = 4` and `c = 8`, luma, step 0.01)?

Raw output (`trials.jsonl`, `images.jsonl`, `summary.md` for each configuration) is not committed. The commands below regenerate it; every field except the detection time of the scale search is reproduced byte for byte.

## Result in short

- **The default configuration reads less at `A = 1` and under crops, and the same elsewhere.** No transformation: 37.5 % at `A = 1` (synthetic 72 %), 92.5 % at `A = 2` (99 %), 100 % at `A = 4` (100 %). Crop to 50 % at `A = 2`: 55 % (83 %). Every resize and every JPEG setting still reads 0 %.
- **Large chips do not carry over.** The configurations that were best on synthetic images lose most here. No transformation, luma, `A = 4`: 95 % at `c = 2`, 50 % at `c = 4`, 2.5 % at `c = 8` (synthetic 100 %, 94 %, 64 %). With `c = 8`, the mark is read from at most 2 of 40 images in luma and at most 5 in blue, under any condition.
- **Small chips survive JPEG better than on synthetic images.** Luma, `A = 4`, JPEG 95 with 4:2:0: 100 % at `c = 1` (synthetic 44 %). JPEG 75 with 4:2:0: 82.5 % at `c = 2` (synthetic 72 %). On these images, `c = 2` with luma is the best of the eight configurations for JPEG. It is not good for resizing: the assisted 75 % resize reads 15 % at `A = 4`.
- **The scale search still matches the assisted restore, at a lower ceiling.** `c = 4`, luma, `A = 4`: 25 % after a 75 % resize and 12.5 % after a 50 % resize, without the original size (assisted: 27.5 % and 12.5 %). `c = 8`: 2.5 % at `A = 4` in every condition, including no transformation.
- **No false positive and no wrong ID.** 0 false positives in 600 unmarked trials per configuration (4,800 in total) and in 120 per scale-search configuration; no wrong ID and no `unknown` in any of the 15,120 marked trials.
- **PSNR is the same as on synthetic images to within 0.1 dB on average**: 52.97 / 46.96 / 40.97 dB for blue and 48.20 / 42.19 / 36.20 dB for luma at `A = 1 / 2 / 4`.
- **Explanation, partly checked.** Real images have far more content at the scale of the tile, and that content is the detector's noise: the measured residual is about 8 times larger than in the synthetic set at `c = 1` and 3 times larger at `c = 8`, and it does not shrink with block averaging as noise would. The same texture appears to act as dither under JPEG quantization. Details and the checks are under "Why real images differ".

## Run

- Commands (from this directory):

  ```
  cargo build --release
  datasets/wallpaper-pd-cc0/fetch.sh
  ./target/release/rakkan-eval --images datasets/wallpaper-pd-cc0/png --out runs/real-default
  for ch in blue luma; do for c in 1 2 4 8; do
    ./target/release/rakkan-eval --images datasets/wallpaper-pd-cc0/png --chip $c --channel $ch --out runs/real-c$c-$ch
  done; done
  for c in 8 4; do
    ./target/release/rakkan-eval --images datasets/wallpaper-pd-cc0/png --chip $c --channel luma --scale-search 0.01 \
      --out runs/real-scale-c$c-luma-s0.01
  done
  ```

  Defaults used: evaluation seed `0x20261130`, threads = available parallelism (4).
- PoC source: commit `13789d6` plus `rakkan-prepare` (`crates/rakkan-eval/src/bin/rakkan-prepare.rs`) and `datasets/wallpaper-pd-cc0`. The harness and the `rakkan` crate are unchanged.
- Images: `datasets/wallpaper-pd-cc0/manifest.tsv`; `fetch.sh` reported all 40 downloads and prepared PNGs equal to their recorded SHA-256. Two downloads were deleted and fetched again from Commons during the check, and gave the same bytes.
- Environment: Ubuntu 24.04.5 LTS, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `dab8a6e5…9fae`. Wall time 20–21 s per chip-size configuration, 628 s (`c = 8`) and 589 s (`c = 4`) with the scale search.
- Default run: SHA-256 of `summary.md` `3243b8c4…be82`, of `trials.jsonl` `5d84fb97…a9`, of `images.jsonl` `5306df6a…58`. A second run gave byte-identical `trials.jsonl` and `images.jsonl`. `--chip 1 --channel blue` gives the same three files.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives `summary.md` and `trials.jsonl` with SHA-256 `537bbcea…31ba` and `439e0b9a…8b48`, as in the earlier reports, and the 30 tests pass.
- Failed or aborted runs: the first launch of the two scale-search runs overlapped a re-test of `fetch.sh`, which empties and refills `png/`. The `c = 8` run stopped with an error and the `c = 4` run read 0 images. Both were discarded and run again after `fetch.sh` had finished; the numbers below are from the second launch.

## Image set

`datasets/wallpaper-pd-cc0/README.md` lists the sources, the licence rules and the preparation. In short: 40 images from Wikimedia Commons, each public domain (US federal government works and one painting by an author who died in 1926) or CC0, downloaded as the 1280-pixel-wide JPEG thumbnail that Commons serves, then cut to the central square and resized to 512 × 512 with a Lanczos3 filter. 512 × 512 is the size of the synthetic images, so the crops (offsets 64 and 128 pixels, multiples of `8c` for every `c`), tile counts and resize conditions are the same as in the earlier reports.

Measured content, per kind (five images each). The residual is the standard deviation of luma minus its 8 × 8 tile mean, the quantity the detector at `c = 1` treats as noise. Clipped is the share of R, G and B values at 0 or 255.

| Kind | Mean luma | Residual at `c = 1` (levels) | Clipped |
|---|---|---|---|
| landscape | 111 | 19.9 | 4.2 % |
| sky | 116 | 10.9 | 0.3 % |
| gradient (fog, sunsets) | 115 | 12.1 | 0.9 % |
| texture (textiles, macro) | 105 | 30.7 | 0.7 % |
| dark | 84 | 17.8 | 0.6 % |
| night | 69 | 16.5 | 1.7 % |
| space (Earth from orbit) | 59 | 17.4 | 17.3 % |
| illustration (prints, paintings) | 153 | 18.4 | 0.2 % |

The kind names come from the searches that found the images and describe them only roughly: two of the five "dark" images are mostly bright (a snowy path and clouds under a black sky).

## Image quality

PSNR of the marked PNG against the original, over R, G and B, 40 images each. It does not depend on `c`.

| A | blue mean / min / max dB | luma mean / min / max dB | synthetic mean, blue / luma |
|---|---|---|---|
| 1 | 52.97 / 52.90 / 53.81 | 48.20 / 48.13 / 48.97 | 52.90 / 48.13 |
| 2 | 46.96 / 46.88 / 47.92 | 42.19 / 42.11 / 43.07 | 46.89 / 42.11 |
| 4 | 40.97 / 40.86 / 42.05 | 36.20 / 36.09 / 37.17 | 40.87 / 36.10 |

The minimum is the value for an image where no value clips: a change of ±A on every value of one channel (blue) or of three (luma). The maximum belongs to the two night views from orbit (31 and 33), where clamping at 0 drops part of the change. PSNR therefore depends on the content only through clipping. It says nothing about how visible the pattern is on a flat sky compared with a texture; no perceptual measure (SSIM or a viewing test) was run.

## Marked trials: comparison

Trials that give `detected` with the embedded ID, out of 40 per cell, at `τ = 0`. Columns are chip size and channel.

### A = 1

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 15 | 7 | 0 | 0 | 19 | 2 | 0 | 0 |
| crop 75 % | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 |
| crop 50 % | 5 | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| resize 75 % / 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 % / 50 %, restored (assisted) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| JPEG 95, 4:2:0 | 0 | 0 | 0 | 0 | 6 | 3 | 0 | 0 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| JPEG 95, 4:4:4 | 0 | 0 | 0 | 0 | 6 | 2 | 0 | 0 |
| JPEG 85, 4:4:4 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| JPEG 75, 4:4:4 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 |
| JPEG 50, 4:4:4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### A = 2

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 37 | 18 | 7 | 0 | 37 | 22 | 6 | 0 |
| crop 75 % | 29 | 11 | 4 | 0 | 31 | 10 | 2 | 0 |
| crop 50 % | 22 | 7 | 0 | 0 | 22 | 4 | 1 | 0 |
| resize 75 % / 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 %, restored (assisted) | 0 | 2 | 5 | 0 | 0 | 0 | 2 | 0 |
| resize 50 %, restored (assisted) | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| JPEG 95, 4:2:0 | 0 | 0 | 0 | 0 | 31 | 21 | 5 | 0 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 0 | 3 | 16 | 4 | 0 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 10 | 5 | 0 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 |
| JPEG 95, 4:4:4 | 0 | 0 | 5 | 0 | 31 | 21 | 5 | 0 |
| JPEG 85, 4:4:4 | 0 | 0 | 4 | 0 | 3 | 16 | 4 | 0 |
| JPEG 75, 4:4:4 | 0 | 0 | 3 | 0 | 0 | 10 | 5 | 0 |
| JPEG 50, 4:4:4 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 |

### A = 4

| Condition | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma |
|---|---|---|---|---|---|---|---|---|
| none | 40 | 38 | 21 | 5 | 40 | 38 | 20 | 1 |
| crop 75 % | 39 | 34 | 12 | 5 | 39 | 32 | 11 | 2 |
| crop 50 % | 37 | 23 | 11 | 2 | 37 | 23 | 6 | 0 |
| resize 75 % / 50 %, as is | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize 75 %, restored (assisted) | 0 | 5 | 12 | 5 | 0 | 6 | 11 | 1 |
| resize 50 %, restored (assisted) | 0 | 0 | 5 | 5 | 0 | 0 | 5 | 1 |
| JPEG 95, 4:2:0 | 0 | 0 | 4 | 4 | 40 | 37 | 20 | 1 |
| JPEG 85, 4:2:0 | 0 | 0 | 0 | 3 | 12 | 36 | 20 | 2 |
| JPEG 75, 4:2:0 | 0 | 0 | 0 | 4 | 2 | 33 | 20 | 2 |
| JPEG 50, 4:2:0 | 0 | 0 | 0 | 1 | 0 | 16 | 18 | 1 |
| JPEG 95, 4:4:4 | 0 | 18 | 17 | 5 | 40 | 37 | 20 | 1 |
| JPEG 85, 4:4:4 | 0 | 0 | 14 | 5 | 12 | 36 | 20 | 2 |
| JPEG 75, 4:4:4 | 0 | 0 | 16 | 5 | 2 | 33 | 20 | 2 |
| JPEG 50, 4:4:4 | 0 | 0 | 5 | 5 | 0 | 16 | 18 | 1 |

With luma, 4:2:0 and 4:4:4 give the same counts here, as on synthetic images.

Median `Z_min` of the detected trials at `A = 4`, no transformation: blue 8.98 / 3.12 / 0.96 / 1.11, luma 9.15 / 3.41 / 1.20 / 0.66 for `c` = 1 / 2 / 4 / 8. On synthetic images the luma values were 134.3 / 34.0 / 11.8 / 4.8: the margin is 7 to 15 times smaller on these images.

### Real against synthetic

Selected cells in percent; synthetic values from `2026-11-30-synthetic.md` and `2026-11-30-synthetic-chip-size.md` (100 images), real values from the tables above (40 images).

| Configuration and condition | A | synthetic | real |
|---|---|---|---|
| c=1 blue (default), none | 1 | 72 | 37.5 |
| c=1 blue (default), none | 2 | 99 | 92.5 |
| c=1 blue (default), crop 50 % | 2 | 83 | 55 |
| c=1 luma, none | 1 | 93 | 47.5 |
| c=1 luma, JPEG 95 4:2:0 | 4 | 44 | 100 |
| c=2 luma, none | 4 | 100 | 95 |
| c=2 luma, JPEG 75 4:2:0 | 4 | 72 | 82.5 |
| c=2 luma, JPEG 50 4:2:0 | 4 | 1 | 40 |
| c=4 luma, none | 4 | 94 | 50 |
| c=4 luma, JPEG 75 4:2:0 | 4 | 91 | 50 |
| c=4 luma, resize 75 % restored | 4 | 80 | 27.5 |
| c=8 luma, none | 4 | 64 | 2.5 |
| c=8 luma, JPEG 50 4:2:0 | 4 | 62 | 2.5 |

### Image kinds

Detected out of 5 per kind (landscape / sky / gradient / texture / dark / night / space / illustration):

| Configuration and condition | A | Per kind | Total |
|---|---|---|---|
| c=1 blue, none | 1 | 0 / 3 / 1 / 1 / 1 / 3 / 3 / 3 | 15 |
| c=1 blue, none | 2 | 4 / 5 / 5 / 3 / 5 / 5 / 5 / 5 | 37 |
| c=1 luma, JPEG 85 4:2:0 | 4 | 1 / 0 / 0 / 4 / 3 / 0 / 1 / 3 | 12 |
| c=2 luma, JPEG 75 4:2:0 | 4 | 2 / 5 / 4 / 4 / 4 / 5 / 4 / 5 | 33 |
| c=2 luma, JPEG 50 4:2:0 | 4 | 0 / 1 / 1 / 4 / 2 / 1 / 2 / 5 | 16 |
| c=4 luma, none | 4 | 0 / 3 / 3 / 2 / 1 / 4 / 4 / 3 | 20 |
| c=4 luma, resize 75 % restored | 4 | 0 / 0 / 1 / 2 / 1 / 3 / 2 / 2 | 11 |
| c=8 luma, none | 4 | 0 / 0 / 0 / 1 / 0 / 0 / 0 / 0 | 1 |

Landscapes read least, or tied for least, in every row. Textiles and prints read best under strong JPEG.

## Scale search

`c = 4` and `c = 8`, luma, step 0.01 (70 factors from 1 to 0.4998), conditions none, resize 75 % and resize 50 % as is. "Assisted" is the restored condition from the tables above.

| Condition | A | c=8 luma | assisted | c=4 luma | assisted |
|---|---|---|---|---|---|
| none | 1 | 0 | – | 0 | – |
| none | 2 | 0 | – | 6 | – |
| none | 4 | 1 | – | 20 | – |
| resize 75 % | 1 | 0 | 0 | 0 | 0 |
| resize 75 % | 2 | 0 | 0 | 0 | 2 |
| resize 75 % | 4 | 1 | 1 | 10 | 11 |
| resize 50 % | 1 | 0 | 0 | 0 | 0 |
| resize 50 % | 2 | 0 | 0 | 0 | 0 |
| resize 50 % | 4 | 1 | 1 | 5 | 5 |

The `none` rows equal the runs without a search. In every detected resize trial, the best factor was the candidate nearest to the true scale (0.7472 or 0.4998).

Time of one detection, single thread, median and 90th percentile in seconds over 160 trials per condition: `c = 8` 6.75 / 16.09 (512 px), 3.66 / 8.58 (384 px), 1.53 / 3.79 (256 px); `c = 4` 7.36 / 10.52, 4.01 / 5.93, 1.82 / 2.60. The medians are 12–15 % (`c = 8`) and 37–44 % (`c = 4`) above those of the synthetic run on the same machine type, with a longer tail; the cause was not looked into.

## Wrong ID and unknown

None. 1,800 marked trials in each of the eight chip-size configurations and 360 in each of the two scale-search configurations gave no `detected` with a wrong ID and no `unknown`.

## Unmarked trials

| | c=1 blue | c=2 blue | c=4 blue | c=8 blue | c=1 luma | c=2 luma | c=4 luma | c=8 luma | scale c=8 luma | scale c=4 luma |
|---|---|---|---|---|---|---|---|---|---|---|
| false positive | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 120 | 0 / 120 |
| unknown | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| magic-only / decodable hypotheses | 0 / 38,385 | 1 / 153,584 | 1 / 614,348 | 1 / 2,457,501 | 0 / 38,385 | 0 / 153,584 | 1 / 614,353 | 0 / 2,457,494 | 4 / 34,405,428 | 0 / 8,601,126 |

The 95 % upper bound on the false-positive rate is 0.005 per chip-size configuration (0.075 per condition) and 0.025 per scale-search configuration. Magic-only matches stayed far below the fair-coin count, as on synthetic images: for example 1 against an expected 37.5 at `c = 8` blue, and 4 against 525 with the `c = 8` search.

## Threshold

No hypothesis passed magic and CRC on any unmarked trial in any configuration, so the rule leaves `τ = 0` everywhere, and the tables above are also the rates at the chosen `τ`.

## Why real images differ

Each explanation says how far it was checked.

**1. Image content is the detector's noise, and real images have much more of it at the tile scale.** Checked by measurement, not by an intervention. The detector subtracts the tile mean and treats what remains as noise. For each image, the standard deviation of that residual was computed on integer BT.601 luma, after averaging `c × c` blocks (phase (0, 0)). For the synthetic set, the images were regenerated with a copy of the harness's generator, and all 100 PNG digests matched the harness's `images.jsonl`.

| c | tiles in 512 × 512 | median residual, synthetic | median residual, real | `A · √tiles / residual` at `A = 4`, synthetic | same, real |
|---|---|---|---|---|---|
| 1 | 4,096 | 1.98 | 16.04 | 157 | 16.0 |
| 2 | 1,024 | 2.71 | 16.74 | 49 | 7.6 |
| 4 | 256 | 4.09 | 18.20 | 15.6 | 3.5 |
| 8 | 64 | 6.76 | 22.04 | 4.7 | 1.5 |

The last two columns are a rough signal-to-noise proxy, not the detector's statistic. Two things follow. The residual of real images is 8 times the synthetic one at `c = 1`, so at `A = 1` and under crops, which remove tiles, the default reads less. And the residual does not fall when blocks get larger: for independent pixel noise it would fall as `1/c` and keep the proxy constant, but image content is correlated over many pixels and stays, while the number of tiles falls as `1/c²`. The proxy then falls by about 2 for each doubling of `c`, and at `c = 8` it is below the synthetic value for `c = 8` by a factor of 3. This fits the collapse of `c = 4` and `c = 8` here. Within the real set, ordering the images by their residual at `c = 1` (blue for the blue configuration, luma for luma) gives 5, 6, 4 and 0 detections out of 10 per quartile (`c = 1` blue, no transformation, `A = 1`), and 7, 6, 4 and 3 at `c = 4` luma, `A = 4`. The synthetic set hides this because its smooth noise has almost no content at the tile scale.

**2. Texture acts as dither under JPEG quantization.** Supported by the per-kind counts, not checked directly. With few chips per pixel, the pattern is a high-frequency signal smaller than half a quantization step. On a smooth area, the DCT coefficients it touches are near 0 and round to 0, and the pattern is lost. On a textured area, the same coefficients already carry content, the rounding error behaves like added noise, and the pattern survives on average. Two observations fit: in the synthetic set at `c = 1` luma, JPEG 95 with 4:2:0 at `A = 4` reads 25 of 25 "mixed" images (the only kind with ±3 grain) and 4 to 8 of 25 of the others; here, every real image reads at that setting, and under JPEG 85 at `c = 1` or JPEG 50 at `c = 2`, textiles and prints read most while skies and fog read least. A direct check would add measured grain to the smooth synthetic images and repeat the JPEG conditions. That was not done.

**3. Clipping changes PSNR, not visibly the read rate.** The space images have on average 17 % of their values at 0 or 255, where the clamp drops half of the signs, which raises their PSNR (up to 53.81 dB at `A = 1`). They still read 3 of 5 at `A = 1` with the default, as many as skies. Not examined further.

**4. Not checked.** The images went through a camera or a scanner, JPEG compression and two downscales (by Commons to 1280 pixels, here to 512) before embedding. The downscales average away much of the camera noise, so the residual measured here may be lower than in full-resolution wallpapers, or higher, because the downscales also concentrate detail. Wallpapers at 1920 × 1080 or more would also have 8 times as many tiles as a 512 × 512 image. Neither effect is measured.

## Reading

- The synthetic set overstated the default at `A = 1` and under crops, and overstated large chips a great deal. A configuration should not be chosen from synthetic results alone.
- Among the measured configurations, `c = 2` with luma is the only one that keeps both untransformed detection (95 % at `A = 4`) and most of JPEG down to quality 75 (82.5 %) on these images. Nothing measured here reads resized images well: the best is 15 % (`c = 2` luma) to 27.5 % (`c = 4` luma) for the assisted 75 % resize at `A = 4`.
- The scale search is not the limit: it recovers what the assisted restore recovers, on real images as on synthetic ones. The limit is the signal-to-noise ratio of large chips on real content.
- No false positive, wrong ID or `unknown` occurred on real content either. With 40 images this only bounds the rate at 0.5 % per configuration.

## What this run does not show

- 100 images or more, as section 8 asks, or a random sample of wallpapers.
- Full-resolution originals, other image sizes, and the larger tile counts of wallpaper resolutions.
- A perceptual measure of visibility (SSIM or viewing); PSNR only.
- A direct test of the dither explanation, or a detector that removes image content better than subtracting the tile mean (for example a high-pass or denoising filter before correlation).
- Chip sizes or amplitudes between the measured ones, other JPEG encoders, and combinations of transformations.
- Any GPU or WGSL execution.
