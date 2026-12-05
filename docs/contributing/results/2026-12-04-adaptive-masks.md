# Content-adaptive amplitude: local variance, edge strength and luminance (2026-12-04)

> **Removed after this experiment** (2026-12-04): the option `--masking variance|edge|luma` (with `--mask-params`) is no longer in the tree; the numbers below were measured at commit `a29e7c3`, in the development history before this repository.

**None of the three masks should become part of a level: with the levels' detector (`wiener`), at the same SSIM as the uniform embedding of the same image, the tuned masks read within a few trials of the uniform embedding (4,117, 4,107 and 4,109 detections for `variance`, `edge` and `luma` against 4,111, summed over the three levels and three image sets), the reading margin does not rise and falls at `L`, and stronger masks and the existing texture masking lose reads at `L` and `M`.** The tuning, on separate images, chose for every mask the numbers nearest the uniform embedding. Their gains and losses come from single images (one periodic texture gives `variance` 10 trials at `H`), and their median `Z_min` on the untransformed image is 0.89 to 0.99 of the uniform one at `L` and 0.98 to 1.01 at `M` and `H`. On the real images at `M`, over all 15 conditions, the uniform embedding reads 87, strong `variance` 79, strong `edge` 69 and texture masking 67. The cause is the detector: `wiener` weights pixels by the inverse of the local variance, and with `highpass` instead the strong `variance` and `edge` masks read more than the uniform embedding (real, `M`: 59 and 60 against 43), but still less than the uniform embedding read with `wiener` (87). No unmarked image was detected, and the unmarked records of every masked run equal those of the uniform run. The defaults are unchanged. Only 7 of the 40 real images could be fetched, so the real-image evidence is thin, and SSIM is the only measure of visibility used.

**Question.** The pattern has the same amplitude everywhere. Older published techniques adapt the amplitude to the content (local variance, edges, luminance) to hide more signal where it is seen less. The earlier attempt, `2026-11-30-texture-masking.md`, compared a hand-written variance rule at equal mean SSIM over the image set, with whole-level rounding, the plain packet and no levels, and found a gain only without the `wiener` prefilter. Does a content-adaptive amplitude, at the same SSIM as the uniform embedding image by image, read more or with a larger margin under the levels `L`, `M` and `H` as they are (parity packet, `wiener`, unchanged detector)?

The detector, the levels, the packet and the format are unchanged; only the embedder changes. Raw output is not committed; the commands below regenerate it.

## Result in short

- **With `wiener`, at equal SSIM, no mask is clearly ahead of the uniform embedding.** On the synthetic images every tuned mask reads exactly what it reads; on the 7 real images they read 21, 21 and 21 against 21 at `L`, 87, 84 and 86 against 87 at `M`, and 101, 102 and 101 against 101 at `H`. On the periodic textures `variance` loses 6 trials at `L` and gains 2 at `M` and 10 at `H`, each gain on a single image. The strong masks and texture masking are below the uniform embedding at `L` and `M` (tables under "Levels").
- **The reading margin falls with every mask at `L`.** Median over images of `Z_min` (masked) / `Z_min` (uniform), untransformed, real images: 0.93 (`variance`), 0.89 (`edge`), 0.97 (`luma`); strong masks 0.56, 0.40 and 0.91; texture masking reads only 2 of 7.
- **The detector's prefilter decides the sign of the effect.** Under `highpass`, strong `variance` and `edge` gain reads at equal SSIM on every set and texture masking on all but the synthetic one; strong `luma` gains nowhere. Under `wiener` the gain is gone. On the real and synthetic images the best pair is still the uniform embedding with `wiener`.
- **Rounding was the main fault of texture masking at `L`, not its formula.** The strong `variance` mask has texture masking's weight (7 × 7 window, knee 29, square root) but rounds with a per-pixel threshold instead of rounding down. At `L` and equal SSIM it reads 20 of 21 real, 300 of 300 synthetic and 219 of 269 periodic trials where texture masking reads 8, 225 and 94. It is still at or below the uniform embedding (21, 300, 269).
- **Lifting the plain-packet restriction was small.** `embed_amplitudes` takes the packet code, so every mask, texture masking included, now embeds the parity packet; all runs here use the levels' packet and decoder.
- **Equal readability, the converse.** With each mask's gain chosen so that `Z_min` on the untransformed image equals the uniform one's, the mean SSIM is lower than the uniform one's on the real and synthetic images for every mask (real, `M`: 0.9798 uniform against 0.9791 to 0.9534). On the periodic textures at `M`, `variance`, `edge` and texture masking reach it at a slightly higher SSIM (0.9854 against 0.9855 to 0.9867).
- **False positives.** 0 detections in the unmarked trials of every run; the hypotheses per image and the fair-coin bounds are those of the levels (64, 1,024 and at most 4,096; 1.5 · 10⁻⁸, 1.5 · 10⁻⁵ and 6.2 · 10⁻⁵).

## Method

`docs/poc-algorithm.md`, section 13 ("Content-adaptive masks"), gives the formulas exactly as implemented. In short:

- **Weights.** Each mask gives every pixel a weight `W` in 256ths from the original image alone, in integers, over a `(2r + 1)²` window with clamped edges. `variance` (`r`, `V0`, `q`): `⌊256 · ((v + V0) / V0)^(1/q)⌋` with `v` the window variance of the plane the detector reads and `q` 2 or 4. `edge` (`r`, `E0`): `256 + ⌊256 · e / E0⌋` with `e` the window mean of the Sobel magnitude `|g_x| + |g_y|` of that plane. `luma` (`r`, `L0`): `⌊256 · (μ + L0) / (128 + L0)⌋` with `μ` the window mean of the BT.601 luma (Weber-like: brighter areas get more). A flat window weighs 256 under `variance` and `edge`; a window of mean luma 128 under `luma`.
- **Amplitude and rounding to 8 bits.** With the gain `g` in 256ths of a level, a pixel gets `min(8, ⌊(g · W + d) / 65536⌋)` levels, where `d` is a fixed 16-bit threshold hashed from the pixel's coordinates (not from the key, the ID or the image). The wanted amplitude `g · W / 65536` is usually not a whole number, and at `L` it is near 1; rounding down, as texture masking does, gives flat areas 0 below one level. The threshold rounds the fraction up in that share of the pixels, so the mean follows the weight. Where `W = 256`, a whole number of levels is embedded exactly, so on a flat image a mask equals the uniform embedding. The change is added and clamped to `[0, 255]` as in the uniform embedding; a marked value differs from the original by at most 8 levels.
- **The same visual budget, image by image (`--equal ssim`).** For every image and level, the reference is the uniform embedding of the level (`A` = 1, 2 or 4, with the level's chip size, channel and parity packet). Each mask's gain is the largest, found by bisection over 0 to 15.94 levels in steps of 1/256 (1/16 for texture masking), whose SSIM against the original is at least the reference's. A masked image therefore never has a lower SSIM than the uniform one. With steps of 1/256 the SSIM exceeds the reference's by at most 0.0005 (0.00005 at `L`); texture masking, with whole levels per pixel and steps of 1/16, exceeds it by up to 0.003 at `L`, 0.021 at `M` and 0.039 at `H`, which is in its favour visually and against it in reads. No gain reached the upper end. PSNR is reported next to SSIM; it was not equalized.
- **Equal readability (`--equal zmin`).** The converse: the smallest gain, by the same bisection, whose `Z_min` on the untransformed image (read with the level's detector, right ID) reaches the reference's; SSIM is then compared. Images whose reference is not read get no mark and are left out. `Z_min` does not always grow with the gain (the variance that `wiener` divides by includes the pattern itself), so the gain found is one where the condition starts to hold, not necessarily the smallest.
- **Reading margin.** `Z_min` of the best passing hypothesis (section 6 of the spec), the statistic the earlier reports give as the median of detected trials. Because the images differ widely (a median of 138 on the synthetic images and of 6 to 21 on the real ones), the tables give the per-image ratio masked / uniform on the untransformed image, over the images both read: its median and its range.
- **Levels with a mask.** `--level` is not accepted with `--masking`, so the runs spell out the flags that `--level` stands for; the uniform rows are the same embedding and detector as `--level L`, `M` and `H`. The uniform `L` and `M` rows on the synthetic set reproduce `2026-12-01-levels.md` (300 and 1,299 of 1,500).
- **Conditions.** The standard 15: none, crops to 75 % and 50 %, resizes to 75 % and 50 % (as is, and restored to the original size), JPEG 95, 85, 75 and 50 with 4:2:0 and 4:4:4. The tables show JPEG with 4:2:0.

### Tuning, on other images

The numbers of each mask were chosen on images that the tables do not use: 24 synthetic and 24 periodic images generated with image seed `0x7e57` (the tables use the default seed `0x5eed5`). No real image was used for tuning. The rule, fixed before the runs: for each mask, the numbers with the largest sum, over the two tuning sets and the levels `L` and `M`, of (detections over the 15 conditions at equal SSIM) / (the uniform embedding's detections); ties by the larger mean `Z_min` ratio. `H` shares `M`'s pattern and was not tuned separately.

| Mask | Values tried | Chosen | Score (uniform = 4) | Mean `Z_min` ratio | Lowest score in the grid |
|---|---|---|---|---|---|
| `variance` (`r`, `V0`, `q`) | `r` 1, 3, 6; `V0` 29, 100, 400; `q` 2, 4 (18) | 1, 100, 4 | 4.004 | 0.98 | 3.885 (3, 29, 2) |
| `edge` (`r`, `E0`) | `r` 0, 2, 5; `E0` 16, 64, 256 (9) | 5, 256 | 4.000 | 0.97 | 3.876 (2, 16) |
| `luma` (`r`, `L0`) | `r` 0, 3; `L0` 32, 128, 512 (6) | 3, 512 | 4.000 | 0.97 | 3.990 (0, 32) |

The rule chose, for every mask, numbers at or next to the weak end of its grid: the largest knee for `edge` and `luma`, the fourth root for `variance`. Within each grid the score falls as the mask gets stronger, so a weaker grid would have moved the choice further towards the uniform embedding, which is the limit of every mask. To show what a mask of the usual strength does, the tables also carry one strong setting per mask, fixed before the evaluation and not selected on it: `variance` (3, 29, 2), which is texture masking's weight; `edge` (2, 16); `luma` (3, 32). On the tuning images texture masking scored 3.159.

## Levels

Each row is one run. SSIM and PSNR: mean over the images, between the original and the marked PNG, over R, G and B. Mean gain: in levels, at weight 256. Cells: detected with the right ID. "Lost / gained": trials the uniform embedding read and the row did not, and the reverse, over the 15 conditions. No wrong ID and no `unknown` result in any marked trial of any run in this report.

### `L` (`A = 1`, `c = 1`, blue, parity, `t = 0`, `wiener`)

`L` reads no JPEG and no resize with any embedding (0 in every such cell, not shown).

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | Crop 75 % | Crop 50 % | All 15 conditions | Lost / gained | Z_min ratio, median (min–max) |
|---|---|---|---|---|---|---|---|---|---|---|
| real (7) | uniform | 0.9974 | 52.98 | – | 7 | 7 | 7 | 21 | – | – |
| real (7) | texture masking | 0.9982 | 48.47 | 0.78 | 2 | 3 | 3 | 8 | 13 / 0 | 0.10 (0.04–0.17) |
| real (7) | `variance` (1, 100, 4) | 0.9974 | 52.01 | 0.92 | 7 | 7 | 7 | 21 | 0 / 0 | 0.93 (0.88–0.99) |
| real (7) | `edge` (5, 256) | 0.9974 | 52.01 | 0.84 | 7 | 7 | 7 | 21 | 0 / 0 | 0.89 (0.78–0.95) |
| real (7) | `luma` (3, 512) | 0.9974 | 53.17 | 0.94 | 7 | 7 | 7 | 21 | 0 / 0 | 0.97 (0.93–1.00) |
| real (7) | `variance` (3, 29, 2), strong | 0.9974 | 49.12 | 0.56 | 7 | 7 | 6 | 20 | 1 / 0 | 0.56 (0.34–0.79) |
| real (7) | `edge` (2, 16), strong | 0.9975 | 48.69 | 0.28 | 7 | 7 | 6 | 20 | 1 / 0 | 0.40 (0.20–0.61) |
| real (7) | `luma` (3, 32), strong | 0.9974 | 53.65 | 0.80 | 7 | 7 | 7 | 21 | 0 / 0 | 0.91 (0.68–0.99) |
| synthetic (100) | uniform | 0.9951 | 52.90 | – | 100 | 100 | 100 | 300 | – | – |
| synthetic (100) | texture masking | 0.9959 | 50.90 | 1.40 | 75 | 75 | 75 | 225 | 75 / 0 | 1.00 (0.34–1.00) |
| synthetic (100) | `variance` (1, 100, 4) | 0.9951 | 52.72 | 0.99 | 100 | 100 | 100 | 300 | 0 / 0 | 0.99 (0.94–1.00) |
| synthetic (100) | `edge` (5, 256) | 0.9951 | 52.76 | 0.96 | 100 | 100 | 100 | 300 | 0 / 0 | 0.97 (0.76–1.00) |
| synthetic (100) | `luma` (3, 512) | 0.9951 | 52.92 | 1.00 | 100 | 100 | 100 | 300 | 0 / 0 | 0.95 (0.72–0.99) |
| synthetic (100) | `variance` (3, 29, 2), strong | 0.9951 | 50.91 | 0.86 | 100 | 100 | 100 | 300 | 0 / 0 | 0.89 (0.38–1.00) |
| synthetic (100) | `edge` (2, 16), strong | 0.9951 | 50.80 | 0.71 | 100 | 100 | 100 | 300 | 0 / 0 | 0.76 (0.34–0.99) |
| synthetic (100) | `luma` (3, 32), strong | 0.9951 | 52.91 | 1.02 | 100 | 100 | 100 | 300 | 0 / 0 | 0.82 (0.42–0.98) |
| periodic (100) | uniform | 0.9983 | 52.91 | – | 92 | 89 | 82 | 269 | – | – |
| periodic (100) | texture masking | 0.9985 | 50.49 | 0.55 | 35 | 30 | 23 | 94 | 175 / 0 | 1.00 (0.01–1.00) |
| periodic (100) | `variance` (1, 100, 4) | 0.9983 | 51.99 | 0.84 | 90 | 87 | 80 | 263 | 6 / 0 | 0.92 (0.09–1.00) |
| periodic (100) | `edge` (5, 256) | 0.9983 | 52.57 | 0.72 | 92 | 89 | 82 | 269 | 0 / 0 | 0.91 (0.39–1.06) |
| periodic (100) | `luma` (3, 512) | 0.9983 | 52.91 | 0.99 | 92 | 89 | 82 | 269 | 0 / 0 | 0.98 (0.69–1.02) |
| periodic (100) | `variance` (3, 29, 2), strong | 0.9983 | 50.55 | 0.36 | 79 | 76 | 58 | 219 | 50 / 0 | 0.46 (0.01–1.00) |
| periodic (100) | `edge` (2, 16), strong | 0.9983 | 50.35 | 0.21 | 77 | 75 | 59 | 216 | 53 / 0 | 0.44 (0.01–0.98) |
| periodic (100) | `luma` (3, 32), strong | 0.9983 | 52.88 | 1.01 | 92 | 88 | 81 | 267 | 2 / 0 | 0.94 (0.04–1.02) |

### `M` (`A = 2`, `c = 4`, luma, parity, `t = 1`, `wiener`)

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | Crop 50 % | JPEG 75 | JPEG 50 | Resize 75 %, restored | Resize 50 %, restored | All 15 conditions | Lost / gained | Z_min ratio, median (min–max) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (7) | uniform | 0.9798 | 42.20 | – | 7 | 5 | 7 | 7 | 7 | 7 | 87 | – | – |
| real (7) | texture masking | 0.9820 | 37.69 | 1.35 | 6 | 4 | 6 | 3 | 5 | 5 | 67 | 20 / 0 | 0.66 (0.20–0.91) |
| real (7) | `variance` (1, 100, 4) | 0.9798 | 41.18 | 1.86 | 7 | 5 | 7 | 7 | 7 | 7 | 87 | 0 / 0 | 0.99 (0.95–0.99) |
| real (7) | `edge` (5, 256) | 0.9798 | 41.14 | 1.70 | 7 | 5 | 7 | 6 | 7 | 6 | 84 | 3 / 0 | 0.98 (0.87–0.99) |
| real (7) | `luma` (3, 512) | 0.9798 | 42.45 | 1.93 | 7 | 5 | 7 | 7 | 7 | 6 | 86 | 1 / 0 | 0.98 (0.75–1.03) |
| real (7) | `variance` (3, 29, 2), strong | 0.9798 | 37.93 | 1.12 | 7 | 4 | 6 | 5 | 7 | 6 | 79 | 8 / 0 | 0.80 (0.14–0.93) |
| real (7) | `edge` (2, 16), strong | 0.9799 | 37.56 | 0.57 | 7 | 3 | 5 | 4 | 6 | 4 | 69 | 18 / 0 | 0.56 (0.20–0.82) |
| real (7) | `luma` (3, 32), strong | 0.9798 | 42.96 | 1.77 | 6 | 3 | 6 | 5 | 6 | 6 | 72 | 15 / 0 | 0.91 (0.81–0.97) |
| synthetic (100) | uniform | 0.9614 | 42.11 | – | 100 | 100 | 100 | 100 | 100 | 99 | 1299 | – | – |
| synthetic (100) | texture masking | 0.9667 | 41.56 | 2.42 | 100 | 100 | 99 | 75 | 100 | 99 | 1247 | 52 / 0 | 0.98 (0.72–1.00) |
| synthetic (100) | `variance` (1, 100, 4) | 0.9614 | 42.03 | 1.99 | 100 | 100 | 100 | 100 | 100 | 99 | 1299 | 0 / 0 | 1.00 (0.99–1.00) |
| synthetic (100) | `edge` (5, 256) | 0.9615 | 42.06 | 1.95 | 100 | 100 | 100 | 100 | 100 | 99 | 1299 | 0 / 0 | 1.00 (0.98–1.01) |
| synthetic (100) | `luma` (3, 512) | 0.9615 | 42.14 | 2.00 | 100 | 100 | 100 | 100 | 100 | 99 | 1299 | 0 / 0 | 0.99 (0.91–1.05) |
| synthetic (100) | `variance` (3, 29, 2), strong | 0.9614 | 41.24 | 1.82 | 100 | 100 | 100 | 92 | 100 | 99 | 1282 | 17 / 0 | 0.98 (0.90–1.00) |
| synthetic (100) | `edge` (2, 16), strong | 0.9615 | 41.15 | 1.58 | 100 | 100 | 100 | 84 | 100 | 99 | 1267 | 32 / 0 | 0.95 (0.78–1.02) |
| synthetic (100) | `luma` (3, 32), strong | 0.9615 | 42.16 | 2.10 | 100 | 100 | 100 | 100 | 100 | 99 | 1299 | 0 / 0 | 0.96 (0.67–1.01) |
| periodic (100) | uniform | 0.9851 | 42.13 | – | 75 | 53 | 75 | 74 | 74 | 68 | 936 | – | – |
| periodic (100) | texture masking | 0.9862 | 41.18 | 1.25 | 75 | 53 | 74 | 74 | 74 | 66 | 929 | 10 / 3 | 1.00 (0.18–1.98) |
| periodic (100) | `variance` (1, 100, 4) | 0.9851 | 41.88 | 1.80 | 75 | 53 | 75 | 75 | 74 | 68 | 938 | 0 / 2 | 1.00 (0.85–1.33) |
| periodic (100) | `edge` (5, 256) | 0.9851 | 42.03 | 1.63 | 75 | 53 | 75 | 74 | 74 | 67 | 934 | 2 / 0 | 1.00 (0.93–1.19) |
| periodic (100) | `luma` (3, 512) | 0.9851 | 42.14 | 1.99 | 75 | 53 | 75 | 74 | 74 | 68 | 935 | 1 / 0 | 0.99 (0.95–1.06) |
| periodic (100) | `variance` (3, 29, 2), strong | 0.9851 | 41.04 | 1.02 | 75 | 53 | 75 | 75 | 74 | 68 | 938 | 2 / 4 | 1.03 (0.45–1.90) |
| periodic (100) | `edge` (2, 16), strong | 0.9852 | 40.88 | 0.57 | 75 | 53 | 75 | 75 | 74 | 68 | 937 | 3 / 4 | 1.04 (0.57–2.11) |
| periodic (100) | `luma` (3, 32), strong | 0.9851 | 42.12 | 2.06 | 75 | 52 | 75 | 75 | 74 | 67 | 933 | 5 / 2 | 0.98 (0.49–1.30) |

### `H` (`A = 4`, `c = 4`, luma, parity, `t = 1`, synchronization, `wiener`)

The synthetic and periodic sets are the first 40 images of the sets above, because a run of `H` takes about ten times as long. The strong settings were run at `H` on the real images only.

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | Crop 50 % | JPEG 75 | JPEG 50 | Resize 75 %, restored | Resize 50 %, restored | Resize 75 %, as is | Resize 50 %, as is | All 15 conditions | Lost / gained | Z_min ratio, median (min–max) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (7) | uniform | 0.9275 | 36.20 | – | 7 | 5 | 7 | 7 | 7 | 7 | 7 | 6 | 101 | – | – |
| real (7) | texture masking | 0.9309 | 33.52 | 2.83 | 7 | 6 | 7 | 7 | 7 | 7 | 6 | 6 | 102 | 1 / 2 | 0.94 (0.70–0.96) |
| real (7) | `variance` (1, 100, 4) | 0.9276 | 35.23 | 3.74 | 7 | 5 | 7 | 7 | 7 | 7 | 7 | 6 | 101 | 0 / 0 | 1.00 (0.98–1.01) |
| real (7) | `edge` (5, 256) | 0.9275 | 35.14 | 3.43 | 7 | 5 | 7 | 7 | 7 | 7 | 7 | 6 | 102 | 0 / 1 | 0.99 (0.94–1.01) |
| real (7) | `luma` (3, 512) | 0.9275 | 36.35 | 3.95 | 7 | 5 | 7 | 7 | 7 | 7 | 7 | 6 | 101 | 0 / 0 | 0.98 (0.94–1.04) |
| real (7) | `variance` (3, 29, 2), strong | 0.9275 | 33.53 | 2.50 | 7 | 6 | 7 | 7 | 7 | 7 | 7 | 6 | 103 | 0 / 2 | 0.96 (0.81–0.99) |
| real (7) | `edge` (2, 16), strong | 0.9276 | 33.31 | 1.35 | 7 | 6 | 6 | 7 | 7 | 7 | 7 | 6 | 101 | 2 / 2 | 0.88 (0.67–0.95) |
| real (7) | `luma` (3, 32), strong | 0.9275 | 36.57 | 3.80 | 7 | 5 | 7 | 7 | 7 | 7 | 7 | 5 | 99 | 2 / 0 | 0.86 (0.64–0.98) |
| synthetic (40) | uniform | 0.8649 | 36.09 | – | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 600 | – | – |
| synthetic (40) | texture masking | 0.8767 | 36.14 | 4.40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 600 | 0 / 0 | 0.99 (0.91–1.00) |
| synthetic (40) | `variance` (1, 100, 4) | 0.8649 | 36.02 | 3.98 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 600 | 0 / 0 | 1.00 (1.00–1.00) |
| synthetic (40) | `edge` (5, 256) | 0.8650 | 36.04 | 3.92 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 600 | 0 / 0 | 1.00 (0.99–1.01) |
| synthetic (40) | `luma` (3, 512) | 0.8650 | 36.10 | 4.03 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 40 | 600 | 0 / 0 | 1.00 (0.93–1.01) |
| periodic (40) | uniform | 0.9480 | 36.10 | – | 34 | 32 | 34 | 34 | 34 | 32 | 32 | 31 | 498 | – | – |
| periodic (40) | texture masking | 0.9500 | 35.33 | 2.36 | 35 | 32 | 35 | 35 | 35 | 32 | 32 | 27 | 504 | 5 / 11 | 1.03 (0.89–1.39) |
| periodic (40) | `variance` (1, 100, 4) | 0.9480 | 35.85 | 3.65 | 35 | 32 | 35 | 35 | 35 | 32 | 32 | 31 | 508 | 0 / 10 | 1.01 (0.91–1.16) |
| periodic (40) | `edge` (5, 256) | 0.9480 | 36.00 | 3.28 | 34 | 32 | 34 | 34 | 34 | 32 | 32 | 31 | 498 | 0 / 0 | 1.00 (0.97–1.08) |
| periodic (40) | `luma` (3, 512) | 0.9480 | 36.09 | 4.01 | 34 | 32 | 34 | 34 | 34 | 32 | 32 | 31 | 498 | 0 / 0 | 1.00 (0.98–1.02) |

**Reading the tables.**

- **Synthetic images.** Every tuned mask reads exactly the trials the uniform embedding reads, at every level. These images are mostly smooth, so a mask is nearly constant on them and the embedding nearly the uniform one; the strong `variance` and `edge` masks still lose JPEG 50 at `M` (92 and 84 of 100 against 100).
- **Real images (7).** At `L` and `M` no mask reads a trial the uniform embedding does not, and the strong masks and texture masking lose up to 20 of 87 at `M`. At `H` the differences are within 2 trials of 101 in both directions, all on two images.
- **Periodic textures.** The largest gains: `variance` reads 2 more trials at `M` (one image) and 10 more at `H` (one image, in 10 conditions), and loses 6 at `L`. `edge` and `luma` change at most 2 trials. With 100 and 40 procedural images, one image decides these differences.
- **Margin.** At `L` the median `Z_min` ratio is below 1 for each of the three masks on every set (tuned: 0.89 to 0.99; strong: 0.40 to 0.94). At `M` and `H` the tuned masks are at 0.98 to 1.01, so the margin is not raised there either.
- **Texture masking** is the lowest row at `L` on every set: below one level it leaves flat areas unmarked (mean gain 0.78 on the real and 0.55 on the periodic images). The strong `variance` row is the same weight with the threshold rounding.
- **PSNR.** `variance` and `edge` lower the PSNR at equal SSIM (by about 1 dB tuned and 2.7 to 4.6 dB strong on the real images); `luma` raises it by up to 0.8 dB.

## The detector's prefilter

The same embeddings (the gains depend only on the image, not on the detector), read with `highpass` instead of `wiener`: the same window, without the division by the local variance. Levels `L` and `M` otherwise.

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | Crop 75 % | Crop 50 % | All 15 conditions | Lost / gained | Z_min ratio, median (min–max) |
|---|---|---|---|---|---|---|---|---|---|---|
| real (7) | uniform | 0.9974 | 52.98 | – | 6 | 6 | 4 | 16 | – | – |
| real (7) | texture masking | 0.9982 | 48.47 | 0.78 | 6 | 6 | 6 | 18 | 0 / 2 | 1.38 (0.28–1.97) |
| real (7) | `variance` (3, 29, 2), strong | 0.9974 | 49.12 | 0.56 | 6 | 6 | 6 | 18 | 0 / 2 | 1.38 (1.03–1.94) |
| real (7) | `edge` (2, 16), strong | 0.9975 | 48.69 | 0.28 | 6 | 6 | 6 | 18 | 0 / 2 | 1.42 (0.99–2.08) |
| real (7) | `luma` (3, 32), strong | 0.9974 | 53.65 | 0.80 | 5 | 3 | 3 | 11 | 5 / 0 | 0.60 (0.33–0.93) |
| synthetic (100) | uniform | 0.9951 | 52.90 | – | 85 | 81 | 67 | 233 | – | – |
| synthetic (100) | texture masking | 0.9959 | 50.90 | 1.40 | 77 | 77 | 66 | 221 | 13 / 1 | 1.00 (0.18–1.05) |
| synthetic (100) | `variance` (3, 29, 2), strong | 0.9951 | 50.91 | 0.86 | 92 | 83 | 73 | 248 | 1 / 16 | 1.00 (0.86–23.40) |
| synthetic (100) | `edge` (2, 16), strong | 0.9951 | 50.80 | 0.71 | 92 | 84 | 75 | 251 | 0 / 18 | 0.85 (0.48–25.39) |
| synthetic (100) | `luma` (3, 32), strong | 0.9951 | 52.91 | 1.02 | 80 | 80 | 66 | 226 | 7 / 0 | 0.83 (0.23–0.98) |
| periodic (100) | uniform | 0.9983 | 52.91 | – | 87 | 84 | 71 | 255 | – | – |
| periodic (100) | texture masking | 0.9985 | 50.49 | 0.55 | 87 | 83 | 76 | 260 | 3 / 8 | 1.00 (0.01–13.18) |
| periodic (100) | `variance` (3, 29, 2), strong | 0.9983 | 50.55 | 0.36 | 87 | 85 | 76 | 264 | 2 / 11 | 1.07 (0.86–18.97) |
| periodic (100) | `edge` (2, 16), strong | 0.9983 | 50.35 | 0.21 | 88 | 85 | 77 | 267 | 3 / 15 | 1.09 (0.50–18.93) |
| periodic (100) | `luma` (3, 32), strong | 0.9983 | 52.88 | 1.01 | 86 | 83 | 72 | 255 | 2 / 2 | 0.96 (0.79–1.76) |

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | Crop 50 % | JPEG 75 | JPEG 50 | Resize 75 %, restored | Resize 50 %, restored | All 15 conditions | Lost / gained | Z_min ratio, median (min–max) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (7) | uniform | 0.9798 | 42.20 | – | 4 | 1 | 4 | 4 | 4 | 0 | 43 | – | – |
| real (7) | texture masking | 0.9820 | 37.69 | 1.35 | 5 | 2 | 5 | 5 | 5 | 3 | 59 | 0 / 16 | 2.61 (1.27–5.36) |
| real (7) | `variance` (3, 29, 2), strong | 0.9798 | 37.93 | 1.12 | 5 | 2 | 5 | 5 | 5 | 3 | 59 | 0 / 16 | 2.52 (1.80–5.41) |
| real (7) | `edge` (2, 16), strong | 0.9799 | 37.56 | 0.57 | 5 | 2 | 5 | 5 | 5 | 3 | 60 | 0 / 17 | 2.71 (2.06–5.64) |
| real (7) | `luma` (3, 32), strong | 0.9798 | 42.96 | 1.77 | 4 | 0 | 3 | 3 | 2 | 0 | 30 | 13 / 0 | 0.51 (0.03–0.80) |
| synthetic (100) | uniform | 0.9614 | 42.11 | – | 83 | 70 | 78 | 80 | 80 | 67 | 1022 | – | – |
| synthetic (100) | texture masking | 0.9667 | 41.56 | 2.42 | 82 | 67 | 76 | 74 | 78 | 66 | 988 | 36 / 2 | 1.00 (0.04–1.74) |
| synthetic (100) | `variance` (3, 29, 2), strong | 0.9614 | 41.24 | 1.82 | 86 | 70 | 82 | 80 | 81 | 68 | 1045 | 7 / 30 | 1.00 (0.82–2.57) |
| synthetic (100) | `edge` (2, 16), strong | 0.9615 | 41.15 | 1.58 | 86 | 70 | 83 | 79 | 81 | 68 | 1045 | 8 / 31 | 0.95 (0.71–2.65) |
| synthetic (100) | `luma` (3, 32), strong | 0.9615 | 42.16 | 2.10 | 83 | 71 | 79 | 79 | 79 | 68 | 1019 | 11 / 8 | 0.94 (0.31–3.61) |
| periodic (100) | uniform | 0.9851 | 42.13 | – | 76 | 52 | 75 | 74 | 73 | 67 | 935 | – | – |
| periodic (100) | texture masking | 0.9862 | 41.18 | 1.25 | 76 | 53 | 76 | 75 | 74 | 68 | 942 | 5 / 12 | 1.00 (0.76–14.17) |
| periodic (100) | `variance` (3, 29, 2), strong | 0.9851 | 41.04 | 1.02 | 76 | 52 | 76 | 76 | 75 | 69 | 948 | 1 / 14 | 1.01 (0.88–12.15) |
| periodic (100) | `edge` (2, 16), strong | 0.9852 | 40.88 | 0.57 | 76 | 52 | 76 | 76 | 75 | 69 | 948 | 1 / 14 | 1.02 (0.87–12.14) |
| periodic (100) | `luma` (3, 32), strong | 0.9851 | 42.12 | 2.06 | 75 | 51 | 74 | 75 | 73 | 66 | 929 | 8 / 2 | 0.98 (0.75–1.23) |

- **Why** (supported by the `highpass` runs, not isolated further). `wiener` divides each pixel by the variance of its `8c × 8c` window, so a bit's sum grows with `Σ a / v` over its pixels. `variance`, `edge` and texture masking put the amplitude where `v` is large, and SSIM charges little for it there, so at equal SSIM they take amplitude out of the flat areas the detector relies on. With `highpass` every pixel counts alike and the extra amplitude in textured areas is read: strong `variance` and `edge` gain on all three sets at both levels.
- **`luma` does not gain under either prefilter.** Brightness is not what SSIM or the prefilters respond to, so the mask only moves amplitude between areas; in bright areas the clamp at 255 can also remove part of it (not measured).
- **The detector is the better place for the adaptation, except on periodic textures at `M`.** The uniform embedding read with `wiener` reads more than any mask read with `highpass` on the real and synthetic images at both levels (real, `M`: 87 against at most 60; synthetic, `M`: 1,299 against at most 1,045) and on the periodic textures at `L` (269 against at most 267). On the periodic textures at `M` the strong `variance` and `edge` masks with `highpass` read 948 against 936. `wiener` already does on the detector's side what a mask would do on the embedder's: it discounts the pixels where the content hides the pattern.
- **A mask matched to `wiener` would point the other way** (argued, not measured). If SSIM charges about `a² / (2v + C2)` per pixel and `wiener` credits about `a / max(v, 1)`, the amplitude that reads most at a given SSIM grows towards flat areas. That is the opposite of masking, and it relies on SSIM undercounting changes in flat areas, where they are seen most easily. It was not implemented.

## Equal readability

Gains chosen so that `Z_min` on the untransformed image equals the uniform one's (`--equal zmin`), levels `L` and `M`, `wiener`. "Not reached": images where the chosen gain is the largest allowed and `Z_min` stayed below the uniform one's. The last column compares the reads over the 15 conditions on the images that got a gain.

| Set | Embedding | Images with a gain | Not reached | Mean gain | SSIM, uniform → masked (mean) | Images with higher SSIM | PSNR dB, uniform → masked | All 15 conditions, uniform → masked (those images) |
|---|---|---|---|---|---|---|---|---|
| real (7) | texture masking | 7 of 7 | 0 | 0.99 | 0.9974 → 0.9953 | 0 | 52.98 → 45.68 | 21 → 21 |
| real (7) | `variance` (1, 100, 4) | 7 of 7 | 0 | 0.99 | 0.9974 → 0.9972 | 0 | 52.98 → 51.45 | 21 → 21 |
| real (7) | `edge` (5, 256) | 7 of 7 | 0 | 0.95 | 0.9974 → 0.9969 | 0 | 52.98 → 51.01 | 21 → 21 |
| real (7) | `luma` (3, 512) | 7 of 7 | 0 | 0.98 | 0.9974 → 0.9972 | 0 | 52.98 → 52.86 | 21 → 21 |
| real (7) | `variance` (3, 29, 2), strong | 7 of 7 | 0 | 0.90 | 0.9974 → 0.9946 | 0 | 52.98 → 45.34 | 21 → 21 |
| real (7) | `edge` (2, 16), strong | 7 of 7 | 0 | 0.60 | 0.9974 → 0.9910 | 0 | 52.98 → 43.09 | 21 → 21 |
| real (7) | `luma` (3, 32), strong | 7 of 7 | 0 | 0.98 | 0.9974 → 0.9965 | 0 | 52.98 → 52.33 | 21 → 21 |
| synthetic (100) | texture masking | 100 of 100 | 1 | 1.89 | 0.9951 → 0.9802 | 0 | 52.90 → 48.57 | 300 → 300 |
| synthetic (100) | `variance` (1, 100, 4) | 100 of 100 | 1 | 1.73 | 0.9951 → 0.9852 | 0 | 52.90 → 48.71 | 300 → 300 |
| synthetic (100) | `edge` (5, 256) | 100 of 100 | 1 | 1.79 | 0.9951 → 0.9835 | 1 | 52.90 → 48.45 | 300 → 300 |
| synthetic (100) | `luma` (3, 512) | 100 of 100 | 1 | 2.21 | 0.9951 → 0.9753 | 0 | 52.90 → 47.51 | 300 → 300 |
| synthetic (100) | `variance` (3, 29, 2), strong | 100 of 100 | 1 | 2.11 | 0.9951 → 0.9757 | 0 | 52.90 → 46.48 | 300 → 300 |
| synthetic (100) | `edge` (2, 16), strong | 100 of 100 | 1 | 1.95 | 0.9951 → 0.9755 | 0 | 52.90 → 46.39 | 300 → 300 |
| synthetic (100) | `luma` (3, 32), strong | 100 of 100 | 1 | 3.79 | 0.9951 → 0.9543 | 0 | 52.90 → 45.64 | 300 → 300 |
| periodic (100) | texture masking | 92 of 100 | 0 | 0.92 | 0.9982 → 0.9937 | 3 | 52.91 → 44.77 | 269 → 278 |
| periodic (100) | `variance` (1, 100, 4) | 92 of 100 | 0 | 0.93 | 0.9982 → 0.9981 | 1 | 52.91 → 51.33 | 269 → 270 |
| periodic (100) | `edge` (5, 256) | 92 of 100 | 0 | 0.79 | 0.9982 → 0.9980 | 2 | 52.91 → 51.86 | 269 → 269 |
| periodic (100) | `luma` (3, 512) | 92 of 100 | 0 | 1.01 | 0.9982 → 0.9981 | 5 | 52.91 → 52.74 | 269 → 269 |
| periodic (100) | `variance` (3, 29, 2), strong | 92 of 100 | 0 | 0.68 | 0.9982 → 0.9947 | 0 | 52.91 → 45.74 | 269 → 275 |
| periodic (100) | `edge` (2, 16), strong | 92 of 100 | 0 | 0.41 | 0.9982 → 0.9947 | 0 | 52.91 → 45.41 | 269 → 274 |
| periodic (100) | `luma` (3, 32), strong | 92 of 100 | 0 | 1.10 | 0.9982 → 0.9979 | 3 | 52.91 → 52.27 | 269 → 269 |

| Set | Embedding | Images with a gain | Not reached | Mean gain | SSIM, uniform → masked (mean) | Images with higher SSIM | PSNR dB, uniform → masked | All 15 conditions, uniform → masked (those images) |
|---|---|---|---|---|---|---|---|---|
| real (7) | texture masking | 7 of 7 | 0 | 1.90 | 0.9798 → 0.9614 | 0 | 42.20 → 35.39 | 87 → 87 |
| real (7) | `variance` (1, 100, 4) | 7 of 7 | 0 | 1.90 | 0.9798 → 0.9791 | 0 | 42.20 → 40.98 | 87 → 87 |
| real (7) | `edge` (5, 256) | 7 of 7 | 0 | 1.80 | 0.9798 → 0.9782 | 0 | 42.20 → 40.66 | 87 → 87 |
| real (7) | `luma` (3, 512) | 7 of 7 | 0 | 2.04 | 0.9798 → 0.9780 | 1 | 42.20 → 41.98 | 87 → 87 |
| real (7) | `variance` (3, 29, 2), strong | 7 of 7 | 0 | 1.53 | 0.9798 → 0.9671 | 0 | 42.20 → 36.07 | 87 → 86 |
| real (7) | `edge` (2, 16), strong | 7 of 7 | 0 | 1.05 | 0.9798 → 0.9534 | 0 | 42.20 → 34.85 | 87 → 87 |
| real (7) | `luma` (3, 32), strong | 7 of 7 | 0 | 2.83 | 0.9798 → 0.9615 | 0 | 42.20 → 39.57 | 87 → 86 |
| synthetic (100) | texture masking | 100 of 100 | 0 | 2.29 | 0.9614 → 0.9457 | 0 | 42.11 → 40.19 | 1299 → 1299 |
| synthetic (100) | `variance` (1, 100, 4) | 100 of 100 | 0 | 2.01 | 0.9614 → 0.9606 | 4 | 42.11 → 41.94 | 1299 → 1299 |
| synthetic (100) | `edge` (5, 256) | 100 of 100 | 0 | 1.99 | 0.9614 → 0.9602 | 8 | 42.11 → 41.91 | 1299 → 1299 |
| synthetic (100) | `luma` (3, 512) | 100 of 100 | 0 | 2.08 | 0.9614 → 0.9583 | 4 | 42.11 → 41.81 | 1299 → 1299 |
| synthetic (100) | `variance` (3, 29, 2), strong | 100 of 100 | 0 | 2.01 | 0.9614 → 0.9552 | 4 | 42.11 → 40.68 | 1299 → 1299 |
| synthetic (100) | `edge` (2, 16), strong | 100 of 100 | 0 | 1.85 | 0.9614 → 0.9515 | 2 | 42.11 → 40.27 | 1299 → 1299 |
| synthetic (100) | `luma` (3, 32), strong | 100 of 100 | 0 | 2.89 | 0.9614 → 0.9278 | 2 | 42.11 → 39.90 | 1299 → 1299 |
| periodic (100) | texture masking | 75 of 100 | 0 | 1.28 | 0.9854 → 0.9857 | 37 | 42.13 → 41.18 | 935 → 938 |
| periodic (100) | `variance` (1, 100, 4) | 75 of 100 | 0 | 1.80 | 0.9854 → 0.9856 | 38 | 42.13 → 41.99 | 935 → 937 |
| periodic (100) | `edge` (5, 256) | 75 of 100 | 0 | 1.64 | 0.9854 → 0.9855 | 31 | 42.13 → 42.08 | 935 → 934 |
| periodic (100) | `luma` (3, 512) | 75 of 100 | 0 | 2.00 | 0.9854 → 0.9852 | 9 | 42.13 → 42.09 | 935 → 934 |
| periodic (100) | `variance` (3, 29, 2), strong | 75 of 100 | 0 | 1.02 | 0.9854 → 0.9866 | 46 | 42.13 → 41.69 | 935 → 937 |
| periodic (100) | `edge` (2, 16), strong | 75 of 100 | 0 | 0.56 | 0.9854 → 0.9867 | 45 | 42.13 → 41.55 | 935 → 936 |
| periodic (100) | `luma` (3, 32), strong | 75 of 100 | 0 | 2.08 | 0.9854 → 0.9846 | 11 | 42.13 → 41.96 | 935 → 937 |

- On the real images every mask needs a lower SSIM than the uniform embedding for the same `Z_min`, at both levels, and a lower PSNR.
- On the synthetic images at `L`, the uniform `Z_min` is far above what a read needs (median 138), and it stops growing with the gain because the pattern itself raises the variance that `wiener` divides by; the masks reach it only at 1.7 to 3.8 levels. That comparison says little about visibility at the strength `L` uses.
- On the periodic textures at `M`, `variance`, `edge` and texture masking reach the uniform `Z_min` at a slightly higher mean SSIM (up to 0.9867 against 0.9854), in 31 to 46 of the 75 images. The reads over the 15 conditions change by at most 3 of 935.

## Unmarked trials and the false-positive bound

The masks are computed from the image, but only by the embedder: an unmarked image is not embedded, and the detector, its hypotheses and its decision are unchanged. The unmarked trials of a masked run are therefore the same computation as those of the uniform run, and the fair-coin bound of each level is unchanged. The threshold of the rounding does not depend on the key or the ID, and no candidate is constructed on the detector's side, so no hypothesis is added.

| Set | Level, prefilter | Runs (uniform + masked) | Unmarked trials per run | Hypotheses per image, at most | Fair-coin bound per image | Detected | `unknown` | Head matches / decodable hypotheses (fair coins) |
|---|---|---|---|---|---|---|---|---|
| real (7) | `L`, `wiener` | 1 + 14 | 105 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 0 / 6,720 (0.1) |
| synthetic (100) | `L`, `wiener` | 1 + 14 | 1,500 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 1 / 95,997 (1.5) |
| periodic (100) | `L`, `wiener` | 1 + 14 | 1,500 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 1 / 96,000 (1.5) |
| real (7) | `M`, `wiener` | 1 + 14 | 105 | 1,024 | 1.5 · 10⁻⁵ | 0 | 0 | 0 / 107,520 (1.6) |
| synthetic (100) | `M`, `wiener` | 1 + 14 | 1,500 | 1,024 | 1.5 · 10⁻⁵ | 0 | 2 | 19 / 1,533,952 (23.4) |
| periodic (100) | `M`, `wiener` | 1 + 14 | 1,500 | 1,024 | 1.5 · 10⁻⁵ | 0 | 0 | 11 / 1,536,000 (23.4) |
| real (7) | `H`, `wiener` | 1 + 7 | 105 | 4,096 | 6.2 · 10⁻⁵ | 0 | 0 | 0 / 189,440 (2.9) |
| synthetic (40) | `H`, `wiener` | 1 + 4 | 600 | 4,096 | 6.2 · 10⁻⁵ | 0 | 2 | 8 / 1,213,440 (18.5) |
| periodic (40) | `H`, `wiener` | 1 + 4 | 600 | 4,096 | 6.2 · 10⁻⁵ | 0 | 0 | 9 / 2,075,648 (31.7) |
| real (7) | `L`, `highpass` | 1 + 4 | 105 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 0 / 6,720 (0.1) |
| synthetic (100) | `L`, `highpass` | 1 + 4 | 1,500 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 1 / 95,995 (1.5) |
| periodic (100) | `L`, `highpass` | 1 + 4 | 1,500 | 64 | 1.5 · 10⁻⁸ | 0 | 0 | 0 / 95,998 (1.5) |
| real (7) | `M`, `highpass` | 1 + 4 | 105 | 1,024 | 1.5 · 10⁻⁵ | 0 | 0 | 1 / 107,520 (1.6) |
| synthetic (100) | `M`, `highpass` | 1 + 4 | 1,500 | 1,024 | 1.5 · 10⁻⁵ | 0 | 2 | 18 / 1,533,952 (23.4) |
| periodic (100) | `M`, `highpass` | 1 + 4 | 1,500 | 1,024 | 1.5 · 10⁻⁵ | 0 | 0 | 16 / 1,536,000 (23.4) |

- Checked: the unmarked records of each of the 123 masked runs equal those of the uniform run of the same set, level and prefilter, line by line (for `H` apart from the recorded detection time).
- 0 detections in every run. With no event, `n` unmarked trials bound the rate at `3 / n` (95 %): 0.2 % for the sets of 100 images, 0.5 % for 40 and 2.9 % for the 7 real images, far above the fair-coin bounds.
- The `unknown` unmarked trials (2 per run on the synthetic images at `M` and `H`: JPEG 50 on a flat image, no decodable hypothesis) are those of the earlier reports.
- Marked trials: no wrong ID and no `unknown` in any run, so no mask turned a read into another ID.

## Recommendation

**Do not add any of the masks to a level, and keep the uniform amplitude at `L`, `M` and `H`.**

- At equal SSIM the tuned masks read within a few trials of the uniform embedding, with a lower margin at `L` and the same margin at `M` and `H`; the strong ones and texture masking read less at `L` and `M`. The gains that exist (2 trials of 936 at `M` and 10 of 498 at `H`, on periodic textures, and 1 to 2 of 101 on the real images at `H`) each come from one image, which another image set could reverse.
- The reason is structural, not a matter of tuning: the levels' detector already discounts textured areas. Tuning moved every mask towards the uniform embedding.
- A mask would pay only together with a detector that does not weight by the inverse variance, and that pair read less than the uniform embedding with `wiener` on the real and synthetic images (on the periodic textures at `M` it read 12 trials of 1,500 more).
- The masks stay behind `--masking variance|edge|luma`, off by default, as experiments. Texture masking stays as it is; its shader is unchanged.
- Open decisions: whether to keep these experimental options in the tree at all, and whether a viewing test is worth running before the question is closed, since SSIM is the only visibility measure here. No change to the default output of `L` is proposed.

## Run

- Commands (from this directory; `$L`, `$M` and `$H` are the flags of the levels without the prefilter):

  ```
  cargo build --release --locked
  DELAY=60 datasets/wallpaper-pd-cc0/fetch.sh    # ended on HTTP 429 after 7 images, see below
  E=./target/release/rakkan-eval
  L="--amplitudes 1 --chip 1 --channel blue --code parity --correct 0"
  M="--amplitudes 2 --chip 4 --channel luma --code parity --correct 1"
  H="--amplitudes 4 --chip 4 --channel luma --code parity --correct 1 --sync 2 --sync-whiten 6,3,20 \
     --sync-min-score 0.015 --sync-windows 3 --sync-scales 0.45,1.25 --sync-dense --sync-harmonic --sync-vote"
  # Tuning: $lv is $L or $M; $set is "--synthetic 24 --image-seed 7e57" or "--periodic 24 --image-seed 7e57"
  $E $set $lv --prefilter wiener --ssim --out runs/tune/...                       # uniform
  $E $set $lv --prefilter wiener --masking texture --equal ssim --ssim --out runs/tune/...
  $E $set $lv --prefilter wiener --masking variance --mask-params $r,$k,$q --equal ssim --ssim --out runs/tune/...
  $E $set $lv --prefilter wiener --masking edge --mask-params $r,$k --equal ssim --ssim --out runs/tune/...
  $E $set $lv --prefilter wiener --masking luma --mask-params $r,$k --equal ssim --ssim --out runs/tune/...
  # Evaluation: $set is "--images DIR" (the 7 PNGs), "--synthetic 100" or "--periodic 100"; for $H, 40 instead of 100
  $E $set $lv --prefilter $f --ssim --p-value --out runs/ev/...                   # uniform
  $E $set $lv --prefilter $f --masking $mask [--mask-params ...] --equal ssim --ssim --p-value --out runs/ev/...
  $E $set $lv --prefilter wiener --masking $mask [--mask-params ...] --equal zmin --ssim --p-value --out runs/ev/...
  ```

  `$mask` is `texture`, `variance`, `edge` or `luma`; the strong settings are `--masking variance --mask-params 3,29,2`, `--masking edge --mask-params 2,16` and `--masking luma --mask-params 3,32`. `$f` is `wiener` (levels `L`, `M`, `H`) or `highpass` (`L`, `M`; uniform, texture masking and the strong settings). `--equal zmin` was run for `L` and `M`. Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4).
- PoC source: commit `17e7ccd` plus the changes of this report. Environment: Linux 6.18 x86_64, 4 × Intel Xeon; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `f454b707…44854878`. No dependency was added.
- **Real images: 7 of 40.** `fetch.sh` with `DELAY=60` was started once (and restarted once after 3 images, for a reason unrelated to the download; it resumes from the files already present). Wikimedia Commons answered HTTP 429 16 times; `curl` retried, and the script ended on a 429 after 7 images (`01-landscape` to `05-landscape`, `06-sky`, `07-sky`), each equal to its recorded SHA-256. It was not run again. The 7 images are the first of the manifest, five landscapes and two skies, not a sample of the set; the other kinds were not measured.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives the digests of `results/default-synthetic-100.sha256` (`summary.md` `e0908deb…fcab`, `trials.jsonl` `f278a6b3…8619`, `images.jsonl` `664c039f…9446`). `--masking texture` without `--code` still embeds the plain packet, and `texture_amplitudes` with `embed_amplitudes` gives the bytes of `embed_masked` (test).
- Tests: the 102 earlier tests pass, with 9 new ones (111, `cargo test --release --locked`): constant per-pixel amplitudes give the uniform embedding; texture masking through `embed_amplitudes`; each mask on a flat image gives the uniform embedding; determinism and bounds; the weights against their formulas; the cap, the channels and the signs of the marked image; the evenness of the rounding threshold; the masks with the parity packet read back by the unchanged detector; and the bisection. `bash check.sh quick` passes. On this machine `bash check.sh full` stops at its clippy step, because the clippy component is not installed for rustc 1.97.1; its other steps were run by hand (every test, and the digests of the default run, above), and clippy 0.1.97 of rustc 1.97.0, run with `--ignore-rust-version`, reports no warning in the changed lines.
- Wall time: a run of `L` or `M` on 100 images about 1 minute, on the 7 real images 3 to 7 seconds; a run of `H` on 40 images about 6.5 minutes (another evaluation shared the 4 cores). The gain search adds about 12 embeddings and SSIM evaluations per image. 140 tuning runs and 138 evaluation runs. No run failed. One run of `H` on 100 synthetic images was stopped unfinished because of its duration and replaced by the runs on 40 images; its output was discarded.

## Claims

| Claim | Status | Scope |
|---|---|---|
| Every weight lies within the mask's stated bounds, and every amplitude between `⌊g · W_min / 65536⌋` and the cap | tested | 4 sizes, 5 masks, both planes, 5 gains (test `masks_are_deterministic_and_within_their_bounds`); argued for all inputs from the formulas, not proven |
| The masks are deterministic | tested (repeated calls); integer arithmetic only | the same test |
| A mask whose weights are all 256 gives the uniform embedding at a whole number of levels; constant per-pixel amplitudes give `embed_coded` | tested | flat images, 5 masks, both planes, both packet codes, chip sizes 1 and 3 |
| A marked value differs from the original by at most the cap, only in the pattern's channels, with the uniform signs | tested | 5 masks, both planes, 3 gains and caps |
| The weights equal their formulas | tested against `local_variance`, a direct window sum and a step edge worked out by hand | one random image per plane, two parameter sets |
| The rounding threshold is spread evenly over the tile positions | tested at half a level | 256 × 256 pixels |
| At equal SSIM with `wiener`, the tuned masks read within 6 trials below and 10 above the uniform embedding per set and level, and no mask reads more than it on the synthetic images | measured | 7 real, 100 synthetic and 100 periodic images (40 for `H`), levels `L`, `M`, `H` |
| At equal SSIM with `wiener`, the strong masks and texture masking read less than the uniform embedding at `L` and `M` on the real and synthetic images | measured | the same sets; the strong settings were run at `H` on the real images only |
| With `highpass`, strong `variance` and `edge` read more than the uniform embedding at equal SSIM | measured | the same sets, levels `L` and `M` |
| The masks do not change the false-positive rate | argued (the detector and the unmarked computation are unchanged) and checked: unmarked records identical, 0 detections | the runs of this report |
| A mask is less visible than the uniform embedding at the same SSIM | unknown | no viewing test |

## What this run does not show

- **Visibility.** SSIM is the only measure of the visual budget, with PSNR next to it. SSIM looks at each channel on its own, has no model of colour or of the eye's sensitivity to spatial frequency, and undercounts changes in flat areas. On synthetic images, which are mostly smooth, and on procedural textures, equal SSIM is weak evidence that two embeddings look alike; on 7 real images it is thin. No viewing test was run.
- **33 of the 40 real images**, and any real image in the tuning.
- `H` on the full sets of 100 images, and the downscale, geometric and perspective condition sets with a mask; the standard set includes JPEG 75 and 50 and resizes to 75 % and 50 %.
- How much of each mask's change the clamp to `[0, 255]` removes; only its effect on the reads is in the tables.
- Other chip sizes and channels than the levels', other caps than 8 levels, masks on the chip block instead of the pixel, an error-diffusion or blue-noise rounding instead of the hashed threshold, and combinations of masks.
- A detector matched to a mask, or a mask matched to `wiener` (amplitude growing towards flat areas).
- A GPU implementation of the masks; they run on the CPU only.
- Platforms other than the one above. The masks are integer-only; SSIM, and therefore the chosen gains, are computed in `f64`.
