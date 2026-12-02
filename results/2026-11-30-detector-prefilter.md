# Detector prefilter (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are.

**False positives did not increase.** No prefilter produced a false positive: 0 in 600 unmarked trials per configuration on the 40 real images and 0 in 1,500 per configuration on the 100 synthetic images, for each of the 16 new configurations, as without a prefilter. With 40 images this bounds the false-positive rate at 0.5 % per configuration (95 %, `3 / n`), not lower. The `wiener` prefilter did lower some read rates: at `c = 1` with luma under JPEG on real images, and in a few JPEG cells on synthetic images (listed under "Where the prefilter reads less").

**Question.** On real images the default configuration read only 37.5 % of untransformed marked images at `A = 1` (`2026-11-30-real-images.md`), and that report traced the loss to image content at the tile scale, which the detector treats as noise. Does suppressing that content in the detector, without changing the embedding, raise the read rates, and at what cost in false positives?

The embedding, the harness's transformations, the images and the IDs are those of `2026-11-30-real-images.md` and `2026-11-30-synthetic-chip-size.md`. Only the detector changes. Raw output is not committed; the commands below regenerate it.

## Result in short

- **`wiener` reads almost every untransformed image at the smallest amplitude.** Default configuration (`c = 1`, blue), real images, `A = 1`: 39 of 40 (no prefilter: 15). Crop to 50 %: 37 (5). Synthetic images: 100 of 100 (72) and 100 (48). The only real image missed at `A = 1` is a textile (`19-texture`).
- **`highpass` alone helps less.** Same cells: 31 and 18 of 40 on real images, 86 and 68 of 100 on synthetic ones.
- **Larger chips gain most.** Real images, luma, `A = 4`, `c = 4`: no transformation 40 of 40 (20), JPEG 75 with 4:2:0 40 (20), JPEG 50 with 4:2:0 40 (18), assisted 75 % resize 39 (11). `c = 8`: 35, 35, 35 and 35 (1, 2, 1, 1).
- **`wiener` loses part of what small luma chips kept under JPEG.** Real images, `c = 1`, luma, `A = 4`: JPEG 95 reads 34 of 40 (40), JPEG 85 reads 1 (12). This fits the earlier explanation that texture carries the pattern through JPEG quantization: `wiener` gives textured areas less weight.
- **What did not change.** Resizes without restoration still read 0 everywhere (the prefilter was not combined with the scale search). The default configuration (`c = 1`, blue) still reads nothing after JPEG, apart from 1 of 40 at `A = 4`, JPEG 95, 4:2:0. PSNR is unchanged, since the embedding is unchanged.
- **No wrong ID was added.** Real images: no wrong ID in any run. Synthetic images: without a prefilter there are 3 (`c = 4` blue, image 85, `A = 4`, JPEG 50 4:4:4; `c = 4` luma, image 89, `A = 1`, JPEG 50 with both subsamplings). With either prefilter only the first remains, with the same decoded ID.

## Method

`docs/poc-algorithm.md`, section 12, specifies both prefilters. In short, with a window of `8c × 8c` pixels around each pixel (cut at the border):

- `highpass`: the value minus the window mean. A full window holds every tile position the same number of times, so the pattern only shifts by a constant. Unlike the tile mean, the sliding mean also removes a gradient inside a tile, which is the same in every tile of a smooth area and therefore does not average out over tiles.
- `wiener`: the `highpass` value divided by `max(v, 1)`, `v` being the variance of the plane over the window. This weights each pixel by the inverse of the local content variance, so flat areas count more than textured ones.

Both are options of the detector (`rakkan::detect_prefiltered`, harness flag `--prefilter`); the phase search, the decision rule, `τ` and the embedding are unchanged.

Considered but not run: a 3 × 3 or 4-neighbour high-pass filter. On a pattern whose period is the tile, it mixes neighbouring chips and can cancel a bit completely (section 6 of the spec), unless the detector undoes the filter on the tile, which was not tried.

## Run

- Commands (from this directory):

  ```
  cargo build --release
  datasets/wallpaper-pd-cc0/fetch.sh
  for f in none highpass wiener; do for ch in blue luma; do for c in 1 2 4 8; do
    ./target/release/rakkan-eval --images datasets/wallpaper-pd-cc0/png --chip $c --channel $ch --prefilter $f --out runs/real-$f-c$c-$ch
    ./target/release/rakkan-eval --synthetic 100 --chip $c --channel $ch --prefilter $f --out runs/syn-$f-c$c-$ch
  done; done; done
  ```

  Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4).
- Environment: Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz; rustc 1.97.1; `Cargo.lock` unchanged, SHA-256 `dab8a6e5…9fae`.
- Images: `fetch.sh` reported all 40 downloads and prepared PNGs equal to their recorded SHA-256. Wikimedia Commons answered most requests with HTTP 429 at first; `fetch.sh` was run three times with `DELAY=30` and `DELAY=60`, with pauses of 10 minutes, before all 40 were in place. No run used the image directory while `fetch.sh` was writing to it.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives `summary.md` `537bbcea…31ba` and `trials.jsonl` `439e0b9a…8b48`. `rakkan-eval --images datasets/wallpaper-pd-cc0/png` gives `summary.md` `3243b8c4…be82`, `trials.jsonl` `5d84fb97…a9` and `images.jsonl` `5306df6a…58`, as in `2026-11-30-real-images.md`. `--prefilter none` gives the same files as no flag. The 30 earlier tests pass, with 5 new ones (35 in total).
- Reproducibility: a second run of `wiener` at `c = 1` blue and at `c = 8` luma on the real images gave byte-identical `trials.jsonl`. `wiener`, `c = 1`, blue: real `summary.md` `30144368…a5cd`, `trials.jsonl` `a76fca73…5266`; synthetic `summary.md` `ec7f63a1…787f`, `trials.jsonl` `66852db6…4913`.
- Time per real-image run (40 images, 4 threads, all 15 conditions): 20.0 s without a prefilter, 22.5 s with `wiener` (`c = 1`, blue), 24.2 s with `wiener` at `c = 8` luma. One measurement each.
- No failed or aborted evaluation run.

## Threshold

In all 48 runs (24 real, 24 synthetic), no hypothesis passed magic and CRC on any unmarked trial, so the rule leaves `τ = 0`, and every count below is also the count at the chosen `τ`.

## Real images (40)

### Default configuration (c = 1, blue), all conditions

Detected with the right ID, out of 40.

| Condition | A=1 none | A=1 highpass | A=1 wiener | A=2 none | A=2 highpass | A=2 wiener | A=4 none | A=4 highpass | A=4 wiener |
|---|---|---|---|---|---|---|---|---|---|
| none | 15 | 31 | 39 | 37 | 37 | 40 | 40 | 40 | 40 |
| crop-75 | 10 | 27 | 37 | 29 | 37 | 40 | 39 | 39 | 40 |
| crop-50 | 5 | 18 | 37 | 22 | 31 | 37 | 37 | 39 | 40 |
| resize-75, resize-50 (as is) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| resize-75, resize-50, restored (assisted) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jpeg-95-420 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| every other JPEG setting | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Per image kind, `A = 1` (landscape / sky / gradient / texture / dark / night / space / illustration, 5 each): no transformation 0 / 3 / 1 / 1 / 1 / 3 / 3 / 3 without a prefilter and 5 / 5 / 5 / 4 / 5 / 5 / 5 / 5 with `wiener`; crop 50 % 0 / 2 / 0 / 0 / 0 / 0 / 0 / 3 and 5 / 5 / 5 / 2 / 5 / 5 / 5 / 5. Landscapes, which read least before, now read fully; textiles read least.

Median `Z_min` of the detected trials, no transformation, `A = 1 / 2 / 4`: 2.34 / 3.80 / 9.11 without a prefilter, 2.98 / 7.38 / 15.81 with `highpass`, 16.44 / 30.36 / 48.94 with `wiener`. Each prefilter changes what `Z_min` measures, so these values compare margins within one prefilter, not across prefilters.

### Strength, chip size and read rate

Each cell: detected out of 40, without a prefilter / `highpass` / `wiener`. PSNR over R, G and B, mean of the 40 images; it does not depend on `c` or on the prefilter.

**No transformation**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.97 | 15 / 31 / 39 | 7 / 18 / 37 | 0 / 6 / 28 | 0 / 0 / 19 |
| blue | 2 | 46.96 | 37 / 37 / 40 | 18 / 33 / 40 | 7 / 19 / 35 | 0 / 4 / 22 |
| blue | 4 | 40.97 | 40 / 40 / 40 | 38 / 38 / 40 | 21 / 31 / 40 | 5 / 15 / 34 |
| luma | 1 | 48.20 | 19 / 30 / 39 | 2 / 13 / 37 | 0 / 2 / 28 | 0 / 1 / 16 |
| luma | 2 | 42.19 | 37 / 37 / 40 | 22 / 32 / 40 | 6 / 16 / 35 | 0 / 3 / 26 |
| luma | 4 | 36.20 | 40 / 40 / 40 | 38 / 38 / 40 | 20 / 29 / 40 | 1 / 10 / 35 |

**Crop to 50 %**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.97 | 5 / 18 / 37 | 0 / 7 / 29 | 0 / 4 / 13 | 0 / 1 / 2 |
| blue | 2 | 46.96 | 22 / 31 / 37 | 7 / 18 / 35 | 0 / 9 / 24 | 0 / 2 / 8 |
| blue | 4 | 40.97 | 37 / 39 / 40 | 23 / 34 / 40 | 11 / 20 / 32 | 2 / 9 / 17 |
| luma | 1 | 48.20 | 2 / 13 / 37 | 0 / 6 / 29 | 0 / 2 / 10 | 0 / 1 / 3 |
| luma | 2 | 42.19 | 22 / 30 / 37 | 4 / 14 / 34 | 1 / 4 / 20 | 0 / 2 / 5 |
| luma | 4 | 36.20 | 37 / 39 / 40 | 23 / 32 / 40 | 6 / 15 / 30 | 0 / 4 / 13 |

**JPEG 75, 4:2:0**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.97 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| blue | 2 | 46.96 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 4 |
| blue | 4 | 40.97 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 4 / 8 / 27 |
| luma | 1 | 48.20 | 0 / 0 / 0 | 1 / 3 / 9 | 0 / 2 / 23 | 0 / 1 / 17 |
| luma | 2 | 42.19 | 0 / 0 / 0 | 10 / 20 / 22 | 5 / 15 / 35 | 0 / 3 / 26 |
| luma | 4 | 36.20 | 2 / 2 / 0 | 33 / 37 / 38 | 20 / 29 / 40 | 2 / 11 / 35 |

**JPEG 50, 4:2:0**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.97 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| blue | 2 | 46.96 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| blue | 4 | 40.97 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 4 / 7 |
| luma | 1 | 48.20 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 2 / 11 | 0 / 1 / 12 |
| luma | 2 | 42.19 | 0 / 0 / 0 | 1 / 5 / 3 | 4 / 13 / 33 | 0 / 3 / 25 |
| luma | 4 | 36.20 | 0 / 0 / 0 | 16 / 23 / 13 | 18 / 27 / 40 | 1 / 10 / 35 |

**Resize to 75 %, restored to the original size (assisted)**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.97 | 0 / 0 / 0 | 0 / 4 / 22 | 0 / 5 / 27 | 0 / 0 / 16 |
| blue | 2 | 46.96 | 0 / 0 / 0 | 2 / 13 / 30 | 5 / 15 / 34 | 0 / 4 / 23 |
| blue | 4 | 40.97 | 0 / 0 / 0 | 5 / 19 / 34 | 12 / 27 / 39 | 5 / 12 / 33 |
| luma | 1 | 48.20 | 0 / 0 / 0 | 0 / 2 / 22 | 0 / 2 / 27 | 0 / 1 / 16 |
| luma | 2 | 42.19 | 0 / 0 / 0 | 0 / 7 / 29 | 2 / 12 / 35 | 0 / 3 / 24 |
| luma | 4 | 36.20 | 0 / 0 / 0 | 6 / 21 / 34 | 11 / 23 / 39 | 1 / 10 / 35 |

With luma, JPEG with 4:4:4 gives the same counts as with 4:2:0, or one more or one fewer (real images: two cells, one of them without a prefilter).

**Reading the trade-off, with `wiener`.** These statements rest on 40 images and PSNR only.

- At the original strength (blue, `A = 1`, 52.97 dB), `c = 1` reads 39 untransformed and 37 cropped images, and nothing after JPEG or resizing. `c = 4` reads 27 of 40 after the assisted resize, but only 28 untransformed and 13 cropped.
- Luma, `A = 2` (42.19 dB), `c = 4`: 35 untransformed, 35 after JPEG 75, 33 after JPEG 50, 35 after the assisted resize, 20 after the 50 % crop.
- Luma, `A = 4` (36.20 dB), `c = 4`: 40, 40, 40 and 39 in the same conditions, 30 after the 50 % crop. `c = 8` at the same PSNR reads less in every condition (35, 35, 35, 35; 13 cropped).
- `c = 2` is no longer the best for JPEG, as it was without a prefilter; `c = 4` is, among the measured sizes.
- **PSNR does not show the cost of larger chips.** It is the same for every `c` at a given `A` and channel, but a `c = 4` pattern has its energy at a four times lower spatial frequency, where the eye is more sensitive. No perceptual measure (SSIM, a contrast-sensitivity model or a viewing test) was run, so the visual cost of moving from `c = 1` to `c = 4` is not measured here.

### Unmarked trials and errors

| Filter | Channel | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|
| none | blue | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |
| none | luma | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |
| highpass | blue | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |
| highpass | luma | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |
| wiener | blue | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |
| wiener | luma | 0 / 600 | 0 / 600 | 0 / 600 | 0 / 600 |

False positives out of unmarked trials. No run had a wrong ID or an `unknown` result. Magic-only matches on unmarked trials stayed far below the fair-coin count of `decodable / 65536`, as without a prefilter: at most 3 per run (`wiener`, `c = 8`, blue: 3 of 2,457,600 decodable hypotheses, against an expected 37.5). With a prefilter, every hypothesis was decodable (for example 38,400 of 38,400 at `c = 1`; 38,385 without).

## Synthetic images (100)

### Default configuration (c = 1, blue)

Detected out of 100. Every resize and JPEG condition reads 0 with all three detectors.

| Condition | A=1 none | A=1 highpass | A=1 wiener | A=2 none | A=2 highpass | A=2 wiener | A=4 none | A=4 highpass | A=4 wiener |
|---|---|---|---|---|---|---|---|---|---|
| none | 72 | 86 | 100 | 99 | 100 | 100 | 100 | 100 | 100 |
| crop-75 | 65 | 81 | 100 | 95 | 98 | 100 | 100 | 100 | 100 |
| crop-50 | 48 | 68 | 100 | 83 | 94 | 100 | 98 | 100 | 100 |

### Strength, chip size and read rate

Each cell: detected out of 100, without a prefilter / `highpass` / `wiener`.

**No transformation**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.90 | 72 / 86 / 100 | 48 / 71 / 100 | 28 / 55 / 100 | 16 / 45 / 79 |
| blue | 2 | 46.89 | 99 / 100 / 100 | 76 / 85 / 100 | 52 / 72 / 100 | 28 / 51 / 100 |
| blue | 4 | 40.87 | 100 / 100 / 100 | 98 / 100 / 100 | 72 / 86 / 100 | 50 / 71 / 100 |
| luma | 1 | 48.13 | 93 / 95 / 100 | 69 / 80 / 100 | 41 / 62 / 100 | 25 / 50 / 98 |
| luma | 2 | 42.11 | 100 / 100 / 100 | 95 / 97 / 100 | 65 / 82 / 100 | 37 / 58 / 100 |
| luma | 4 | 36.10 | 100 / 100 / 100 | 100 / 100 / 100 | 94 / 99 / 100 | 64 / 76 / 100 |

**Crop to 50 %**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.90 | 48 / 68 / 100 | 35 / 58 / 100 | 18 / 49 / 99 | 6 / 31 / 51 |
| blue | 2 | 46.89 | 83 / 94 / 100 | 50 / 71 / 100 | 33 / 56 / 100 | 16 / 49 / 75 |
| blue | 4 | 40.87 | 98 / 100 / 100 | 80 / 91 / 100 | 48 / 71 / 100 | 33 / 54 / 98 |
| luma | 1 | 48.13 | 73 / 83 / 100 | 49 / 67 / 100 | 28 / 54 / 100 | 12 / 42 / 68 |
| luma | 2 | 42.11 | 96 / 99 / 100 | 71 / 88 / 100 | 48 / 67 / 100 | 28 / 52 / 92 |
| luma | 4 | 36.10 | 100 / 100 / 100 | 98 / 98 / 100 | 73 / 90 / 100 | 41 / 60 / 99 |

**JPEG 75, 4:2:0**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.90 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 3 / 4 / 6 |
| blue | 2 | 46.89 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 18 / 31 / 44 |
| blue | 4 | 40.87 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 37 / 65 / 100 |
| luma | 1 | 48.13 | 0 / 0 / 0 | 0 / 0 / 0 | 31 / 55 / 100 | 25 / 50 / 97 |
| luma | 2 | 42.11 | 0 / 0 / 0 | 4 / 4 / 3 | 58 / 74 / 100 | 37 / 59 / 100 |
| luma | 4 | 36.10 | 0 / 0 / 0 | 72 / 74 / 79 | 91 / 96 / 100 | 64 / 76 / 100 |

**Resize to 75 %, restored (assisted)**

| Channel | A | PSNR dB | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|---|
| blue | 1 | 52.90 | 0 / 0 / 0 | 18 / 49 / 89 | 22 / 52 / 100 | 16 / 45 / 78 |
| blue | 2 | 46.89 | 0 / 0 / 0 | 14 / 36 / 56 | 40 / 67 / 100 | 26 / 49 / 99 |
| blue | 4 | 40.87 | 0 / 0 / 0 | 46 / 67 / 92 | 64 / 77 / 100 | 43 / 67 / 100 |
| luma | 1 | 48.13 | 0 / 0 / 0 | 33 / 52 / 91 | 37 / 57 / 100 | 24 / 50 / 97 |
| luma | 2 | 42.11 | 0 / 0 / 0 | 24 / 38 / 56 | 58 / 73 / 100 | 35 / 53 / 100 |
| luma | 4 | 36.10 | 0 / 0 / 0 | 64 / 76 / 91 | 80 / 90 / 100 | 59 / 75 / 100 |

### Unmarked trials and errors

0 false positives in 1,500 unmarked trials for each of the 24 configurations. Magic-only matches: at most 2 per run (expected about 1.5 at `c = 1` and 94 at `c = 8` for fair coins). `unknown` results occur only after JPEG 50 or 75 on flat images, where every hypothesis is undecodable, and in two marked trials with `highpass` where two phases passed with different IDs (`c = 4` blue, JPEG 85 4:4:4, `A = 1`; `c = 8` blue, crop 75 %, `A = 1`). Wrong IDs: see "Result in short".

## Where the prefilter reads less

Out of the 360 (condition, `A`, `c`, channel) cells of each image set:

| | Cells better than no prefilter | Cells worse | Detections in total |
|---|---|---|---|
| `highpass`, real | 196 | 0 | 1,785 → 3,064 |
| `wiener`, real | 209 | 13 | 1,785 → 5,799 |
| `highpass`, synthetic | 198 | 1 | 9,979 → 13,220 |
| `wiener`, synthetic | 198 | 4 | 9,979 → 18,162 |

Every cell where `wiener` reads less is a JPEG condition with luma at `c = 1` or `c = 2`, except one with blue:

- Real, `c = 1` luma: JPEG 95 `A = 2` 31 → 21, `A = 4` 40 → 34; JPEG 85 `A = 2` 3 → 0, `A = 4` 12 → 1; JPEG 75 `A = 4` 2 → 0 (each the same for 4:2:0 and 4:4:4).
- Real, `c = 2` luma: JPEG 50 `A = 4` 16 → 13 (4:2:0 and 4:4:4). Real, `c = 2` blue: JPEG 95 4:4:4 `A = 4` 18 → 16.
- Synthetic, `c = 1` luma: JPEG 95 `A = 2` 8 → 6; `c = 2` luma: JPEG 75 `A = 2` 4 → 3 (both for 4:2:0 and 4:4:4).
- `highpass`, synthetic, `c = 8` blue: JPEG 50 4:2:0 `A = 2` 2 → 1.

## Why it works, and how far that is checked

- **Coherent gradients.** Checked by the `highpass` result only. The tile mean removes one constant per tile; a gradient inside the tile remains and has the same sign in every tile of a smooth area, so it adds up over tiles like the signal instead of averaging out. `highpass` removes it and doubles the reads at `A = 1` on real images (15 → 31) without changing anything else.
- **Uneven noise.** Supported, not isolated. Most of the remaining noise comes from textured or edge areas. Weighting by the inverse local variance (`wiener`) lets flat areas, where the pattern is close to the only content, decide the bits. The one fixed-case test `wiener_reads_a_mark_that_strong_texture_hides_from_the_plain_detector` shows the mechanism on an image whose left three quarters carry ±60 levels of noise; it is not a rate.
- **JPEG and texture.** The losses of `wiener` for small luma chips under JPEG fit the dither explanation of `2026-11-30-real-images.md`: there, texture carries the pattern through quantization, and `wiener` lowers the weight of texture. A detector that uses both (for example the better of the two decisions) was not tried; it would double the hypotheses and the false-positive exposure.

## What this run does not show

- 100 images or more, a random sample of wallpapers, or full-resolution originals (the same limits as `2026-11-30-real-images.md`). With 40 images, the false-positive bound is 0.5 % per configuration and 7.5 % per condition.
- Any perceptual measure; PSNR only, which does not depend on the chip size.
- The prefilters together with the scale search, so resizes without restoration are not covered.
- Other windows (smaller or larger than the tile), other variance floors, or other estimators (median, adaptive Wiener with an estimated noise level, deconvolving a small high-pass filter on the tile).
- That the `f64` results are identical on other platforms, or a GPU detector.
