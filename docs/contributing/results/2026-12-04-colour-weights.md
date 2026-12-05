# Colour-weighted embedding: the pattern spread over R, G and B by the region's colour (2026-12-04)

> **Removed after this experiment** (2026-12-04): the option `--embed-channel colour` (with `--colour-params`) is no longer in the tree; the numbers below were measured at commit `a2c9a05`, in the development history before this repository.

## Hypothesis and falsification criteria (written before any measurement)

**Hypothesis.** Level `L` puts the pattern in blue everywhere, and `M` and `H` add the same amplitude to R, G and B. A change may blend in better where it follows the colours that dominate the region around it ("hide a tree in a forest"). The embedding tested here weights the three channels by the proportions of the region's mean colour, embeds a little in each, and the detector computes the same weights from the image it receives and reads the weighted sum of the channels. The weights are computed over a large window and are continuous in the colour, so that compression, a colour shift or the mark itself moves them a little instead of switching a region from one channel to another. At the same visual budget (SSIM against the original equal to that of the level's uniform embedding, image by image), it reads more than blue-only under JPEG (4:2:0 and 4:4:4) and under global colour corrections, without changing the false-positive behaviour.

**Falsified if** any of the following holds; each criterion was fixed before the evaluation runs.

1. **Reads.** At equal SSIM, summed over the synthetic, periodic and real sets, the colour-weighted embedding reads no more trials than blue-only under the JPEG conditions and the colour-correction conditions at each of `L`, `M` and `H`. (Blue-only at `L` is the level itself; at `M` and `H` it is blue at the level's chip size and detector, at the SSIM of the level's luma embedding.) For adoption into a level, the bar is higher: it must also read more than the level's own embedding (luma at `M` and `H`).
2. **Margin.** The median over images of `Z_min` (colour) / `Z_min` (blue-only) on the untransformed image is at most 1 at every level.
3. **Fair coins.** Because the detector's weights come from the image, the read bits of an unmarked image might stop behaving like fair coins. The hypothesis fails if an unmarked image is detected, if the syndrome weights of the unmarked trials depart from `B(32, 1/2)` more than those of the blue and luma planes on the same images (cumulative ratio of observed to expected at small `w`), or if more unmarked trials have `p ≤ α` than `α · n` allows beyond the blue and luma runs.
4. **Weight drift.** The premise that the weights survive the mark fails if marking moves any pixel's weight by more than 2/256 (about 0.8 % of the total) on more than 1 % of the pixels of an image, at the amplitude of any level.

Tuning (the window radius and the floor of the weights) is done on generated images with another image seed; no real image is used for tuning, and the tuned values are not changed after the evaluation runs.

**Tuning rule, fixed before the tuning runs.** Grid: window radius `r` 8, 32 and 128 pixels; floor `F` 4 and 32 (6 settings). Tuning images: 24 synthetic and 24 periodic images with image seed `0x7e57` (the evaluation uses the default seed `0x5eed5` and the real images). Levels `L` and `M`, both condition sets (the standard 15 and the colour corrections). Score of a setting: the sum over the two sets and the two levels of (detections of the colour embedding at equal SSIM, over both condition sets) / (detections of the level's own embedding over the same trials). Ties by the larger mean `Z_min` ratio to the level's embedding on the untransformed image. `H` shares `M`'s pattern and is not tuned separately.

## Outcome

**The colour-weighted embedding should not become part of a level, and the line should stop here.** Against blue-only at equal SSIM it reads far more at `M` and `H` (5,613 against 3,626 detections at `M` and 2,918 against 2,135 at `H`, over the 31 conditions and the three sets), so criterion 1 does not falsify it there; the gain comes from JPEG with 4:2:0, where blue-only loses most of its reads. At `L` it reads less than blue under the colour corrections (1,146 against 1,267). The margin criterion falsifies the hypothesis at every level: the median over all images of `Z_min` (colour) / `Z_min` (blue-only) is 0.25 at `L`, 0.83 at `M` and 0.79 at `H`. Against the levels' own embedding (luma at `M` and `H`), the bar for adoption, it is not ahead: 5,613 against 5,604 at `M` (111 trials lost, 120 gained) and 2,918 against 2,957 at `H` (69 lost, 30 gained), with most of the differences, in both directions, on the periodic textures. The reason, read from the chosen gains: on these images the region's colour proportions are close to equal, so the weighted embedding is a small perturbation of luma. The mark moves the weights by less than 2/256 at every pixel of every image; no unmarked image was detected in 16,926 unmarked trials of the colour detector, and its syndrome weights and p-values look like those of the blue and luma planes, with one cell over the criterion's limit by 4 trials (below). SSIM, the only visibility measure used, does not model colour, so the premise "blends in better" was not measured at all.

## Result in short

- **Criterion 1 (reads), against blue-only.** `L`: under JPEG the colour embedding reads 18 trials against 6 (all on periodic textures; `L` reads almost no JPEG with either), under the six colour corrections 1,146 against 1,267, under all 31 conditions 1,890 against 2,108: falsified at `L`. `M`: JPEG 4:2:0 779 against 248, 4:4:4 776 against 657, colour corrections 1,179 against 1,179, colour corrections followed by JPEG 75 1,170 against 168. `H`: 380 against 180, 380 against 380, 568 against 575, 567 against 129. Not falsified at `M` and `H`.
- **Adoption bar, against the level.** Luma at `M`: JPEG 4:2:0 780, 4:4:4 780, colour corrections 1,173, with JPEG 1,166; at `H`: 384, 384, 576, 577. Over all 31 conditions the colour embedding reads 0.2 % more than luma at `M` and 1.3 % less at `H`; on the real and synthetic images it loses at most 18 and gains at most 2 trials against luma at `M` and `H`.
- **Criterion 2 (margin) falsifies the hypothesis.** The median over all images of the `Z_min` ratio to blue-only is 0.25 at `L` (192 images read by both), 0.83 at `M` (192) and 0.79 at `H` (94), at most 1 at every level. By set it is 0.24 to 0.29 at `L`, and at `M` and `H` 0.56 and 0.59 on the real images, 0.83 and 0.85 on the synthetic and 1.26 and 1.36 on the periodic ones. Blue-only at `M` and `H` has the larger margin on the untransformed image and still reads less, because that margin is lost under 4:2:0; the criterion measures the untransformed image only. Against the level (luma) the median ratio by set is 0.94 to 1.16.
- **Criterion 4 (drift) does not falsify it.** No pixel of any image moved by more than 2/256 when marked; the largest mean change is 0.34/256 (periodic, `H`). The colour corrections move the weights far more (every pixel by more than 2/256 under the white balances, 3 to 4/256 on average) and the colour embedding still reads them as luma does.
- **Criterion 3 (fair coins), borderline.** No detection, no `unknown`, syndrome weights within the spread of the blue and luma planes; at `M` on the periodic set 35 unmarked trials have `p ≤ 0.01` where `α · n = 31` and the luma plane has 32. That is within the binomial spread (standard deviation about 5.5) and luma on the synthetic set has 34, but it is above the limit the criterion named, which had no tolerance. The fair-coin bound is unchanged in form; that its model holds for this plane is supported by these counts, not shown.

## Method

- **Weights, embedding and detection** as in `docs/poc-algorithm.md`, section 10, "Colour weights": every pixel gets the proportions `w_R`, `w_G`, `w_B` (in 256ths) of the mean colour of the `(2r + 1)²` window around it, with a floor `F` added to every channel; channel `c` gets `⌊(g · 3 w_c + d) / 65536⌋ · s_k` levels, with `g` the gain in 256ths of a level and `d` the per-pixel threshold of the content-adaptive masks; the detector recomputes the weights from the image it receives, reads `⌊(Σ w_c · channel_c + 128) / 256⌋` and runs the level's search unchanged. `r = 32`, `F = 32` (tuning below).
- **Equal SSIM** (`--equal ssim`): per image, the gain is the largest (0 to 15.94 levels in 256ths) whose SSIM against the original is at least that of the level's own uniform embedding (blue at `L`, luma at `M` and `H`), as in `2026-12-04-adaptive-masks.md`. The baselines go through the same path: `--embed-channel blue` at `M` and `H` and `--embed-channel luma` at `L`, each at the SSIM of the level's embedding, so blue-only, luma and colour are compared at one budget per level. SSIM is the mean of R, G and B; it is blind to colour. No colour-aware measure (such as a CIELAB difference) exists in the tree, and none was added.
- **Levels**: `--level L|M|H` with `--embed-channel`; the detector of each run is the level's (chip size, `wiener`, decoder, synchronization at `H`) on the plane of the embedded channel. Each run searches one plane, so the hypotheses per image are the level's: 64, 1,024 and at most 4,096; fair-coin bounds 1.5 · 10⁻⁸, 1.5 · 10⁻⁵ and 6.2 · 10⁻⁵. The weights depend on the image only, not on the key or the ID. A detector that searched several planes would add their hypotheses; none does here.
- **Conditions.** The standard 15 (none, crops, resizes, JPEG 95 to 50 with 4:2:0 and 4:4:4) and a new set, `--colour-shifts` (16): none, JPEG 75 (4:2:0 and 4:4:4), JPEG 50 (4:2:0), gamma 0.8 and 1.25, white balance R × 1.08 / B × 0.92 and the reverse, saturation 1.25 and 0.8 about BT.601 luma, each alone and followed by JPEG 75 with 4:2:0. The two sets share none, JPEG 75 and JPEG 50, which "All 16" counts again.
- **Images.** 100 synthetic and 100 periodic images (default image seed; 40 of each at `H`, as in the earlier reports, because `H` takes about ten times as long) and the 22 real images of `datasets/wallpaper-pd-cc0` already present in this checkout (512 × 512; landscapes, skies, gradients, textures and dark images; 22 of the 40 in the manifest; not fetched again). No real image was used for tuning.

### Tuning, on other images

Rule as fixed above. Score: uniform = 4; the cells are colour / level detections over both condition sets.

| `r`, `F` | Score | Mean `Z_min` ratio to the level | synthetic `L` | synthetic `M` | periodic `L` | periodic `M` |
|---|---|---|---|---|---|---|
| 32, 32 (chosen) | 3.780 | 0.96 | 240 / 240 | 687 / 696 | 203 / 226 | 535 / 598 |
| 32, 4 | 3.770 | 1.11 | 240 / 240 | 686 / 696 | 204 / 226 | 527 / 598 |
| 128, 32 | 3.762 | 0.97 | 240 / 240 | 690 / 696 | 204 / 226 | 519 / 598 |
| 128, 4 | 3.745 | 1.18 | 240 / 240 | 687 / 696 | 206 / 226 | 506 / 598 |
| 8, 32 | 3.690 | 0.94 | 240 / 240 | 686 / 696 | 186 / 226 | 527 / 598 |
| 8, 4 | 3.634 | 1.07 | 240 / 240 | 684 / 696 | 176 / 226 | 522 / 598 |

Every setting scored below the level's own embedding on the tuning images; the evaluation used the best one.

## Levels

Each row is one run on the standard set and one on the colour set. SSIM and PSNR: means over the images (standard run). Mean gain: in levels per channel, at a weight of 256. "Lost / gained vs blue": trials blue-only read and the row did not, and the reverse, over both condition sets. `Z_min` ratios: per image on the untransformed image, over images both read. No wrong ID and no `unknown` in any marked trial of any run.

### `L` (`A = 1`, `c = 1`, parity, `t = 0`, `wiener`; the level embeds in blue)

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | JPEG 4:2:0 (4) | JPEG 4:4:4 (4) | All 15 | Colour only (6) | Colour + JPEG 75 (6) | All 16 colour-set | Lost / gained vs blue | Z_min / blue, median (min–max) | Z_min / level |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (22) | blue (level) | 0.9976 | 52.94 | – | 21 | 0 | 0 | 59 | 126 | 0 | 147 | – | – | – |
| real (22) | luma, equal SSIM | 0.9976 | 52.95 | 0.33 | 20 | 0 | 0 | 46 | 118 | 0 | 138 | 22 / 0 | 0.29 (0.01–0.42) | 0.29 (0.01–0.42) |
| real (22) | colour, equal SSIM | 0.9976 | 52.92 | 0.33 | 20 | 0 | 0 | 45 | 115 | 0 | 135 | 26 / 0 | 0.29 (0.01–0.40) | 0.29 (0.01–0.40) |
| synthetic (100) | blue (level) | 0.9951 | 52.90 | – | 100 | 0 | 0 | 300 | 600 | 0 | 700 | – | – | – |
| synthetic (100) | luma, equal SSIM | 0.9951 | 52.98 | 0.33 | 100 | 0 | 0 | 300 | 600 | 0 | 700 | 0 / 0 | 0.25 (0.05–0.45) | 0.25 (0.05–0.45) |
| synthetic (100) | colour, equal SSIM | 0.9951 | 52.98 | 0.33 | 100 | 0 | 0 | 300 | 600 | 0 | 700 | 0 / 0 | 0.24 (0.05–0.55) | 0.24 (0.05–0.55) |
| periodic (100) | blue (level) | 0.9983 | 52.91 | – | 92 | 0 | 6 | 269 | 541 | 0 | 633 | – | – | – |
| periodic (100) | luma, equal SSIM | 0.9983 | 54.64 | 0.29 | 63 | 7 | 7 | 174 | 386 | 0 | 449 | 300 / 21 | 0.22 (0.00–4.62) | 0.22 (0.00–4.62) |
| periodic (100) | colour, equal SSIM | 0.9983 | 54.52 | 0.30 | 72 | 9 | 9 | 207 | 431 | 0 | 503 | 219 / 27 | 0.28 (0.00–4.89) | 0.28 (0.00–4.89) |

### `M` (`A = 2`, `c = 4`, parity, `t = 1`, `wiener`; the level embeds in luma)

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | JPEG 4:2:0 (4) | JPEG 4:4:4 (4) | All 15 | Colour only (6) | Colour + JPEG 75 (6) | All 16 colour-set | Lost / gained vs blue | Z_min / blue, median (min–max) | Z_min / level |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (22) | luma (level) | 0.9812 | 42.16 | – | 21 | 81 | 81 | 250 | 124 | 119 | 324 | 31 / 241 | 0.61 (0.02–0.90) | – |
| real (22) | blue, equal SSIM | 0.9812 | 41.96 | 3.52 | 22 | 19 | 69 | 191 | 131 | 0 | 173 | – | – | 1.63 (1.11–44.04) |
| real (22) | colour, equal SSIM | 0.9813 | 42.15 | 1.95 | 21 | 81 | 80 | 247 | 123 | 118 | 321 | 35 / 239 | 0.56 (0.04–0.90) | 1.00 (0.61–7.59) |
| synthetic (100) | luma (level) | 0.9614 | 42.11 | – | 100 | 400 | 400 | 1299 | 600 | 600 | 1600 | 1 / 1209 | 0.93 (0.09–3.07) | – |
| synthetic (100) | blue, equal SSIM | 0.9614 | 41.68 | 3.61 | 100 | 86 | 305 | 891 | 600 | 0 | 800 | – | – | 1.07 (0.33–11.20) |
| synthetic (100) | colour, equal SSIM | 0.9615 | 42.13 | 1.88 | 100 | 395 | 393 | 1288 | 600 | 599 | 1594 | 0 / 1191 | 0.83 (0.16–2.15) | 0.95 (0.32–2.53) |
| periodic (100) | luma (level) | 0.9851 | 42.13 | – | 75 | 299 | 299 | 936 | 449 | 447 | 1195 | 62 / 622 | 1.09 (0.01–26.75) | – |
| periodic (100) | blue, equal SSIM | 0.9852 | 40.31 | 4.69 | 75 | 143 | 283 | 770 | 448 | 168 | 801 | – | – | 0.91 (0.04–124.83) |
| periodic (100) | colour, equal SSIM | 0.9851 | 41.96 | 1.94 | 76 | 303 | 303 | 951 | 456 | 453 | 1212 | 88 / 680 | 1.26 (0.02–93.11) | 1.31 (0.02–62.81) |

### `H` (`A = 4`, `c = 4`, parity, `t = 1`, synchronization, `wiener`; the level embeds in luma)

| Set | Embedding | SSIM | PSNR dB | Mean gain | None | JPEG 4:2:0 (4) | JPEG 4:4:4 (4) | All 15 | Colour only (6) | Colour + JPEG 75 (6) | All 16 colour-set | Lost / gained vs blue | Z_min / blue, median (min–max) | Z_min / level |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| real (22) | luma (level) | 0.9326 | 36.15 | – | 22 | 88 | 88 | 322 | 132 | 132 | 352 | 6 / 226 | 0.58 (0.30–0.80) | – |
| real (22) | blue, equal SSIM | 0.9326 | 35.05 | 7.91 | 22 | 33 | 87 | 272 | 132 | 6 | 182 | – | – | 1.71 (1.24–3.36) |
| real (22) | colour, equal SSIM | 0.9327 | 36.08 | 3.98 | 22 | 88 | 88 | 321 | 132 | 132 | 352 | 7 / 226 | 0.59 (0.32–0.80) | 1.02 (0.77–1.20) |
| synthetic (40) | luma (level) | 0.8649 | 36.09 | – | 40 | 160 | 160 | 600 | 240 | 240 | 640 | 0 / 414 | 0.90 (0.27–2.49) | – |
| synthetic (40) | blue, equal SSIM | 0.8649 | 33.97 | 8.86 | 40 | 59 | 160 | 498 | 240 | 7 | 328 | – | – | 1.12 (0.40–3.65) |
| synthetic (40) | colour, equal SSIM | 0.8650 | 35.86 | 3.92 | 40 | 160 | 160 | 600 | 240 | 240 | 640 | 0 / 414 | 0.85 (0.33–1.73) | 0.94 (0.44–1.49) |
| periodic (40) | luma (level) | 0.9480 | 36.10 | – | 34 | 136 | 136 | 498 | 204 | 205 | 545 | 39 / 227 | 1.10 (0.02–22.65) | – |
| periodic (40) | blue, equal SSIM | 0.9514 | 33.39 | 10.10 | 34 | 88 | 133 | 441 | 203 | 116 | 414 | – | – | 0.91 (0.04–50.73) |
| periodic (40) | colour, equal SSIM | 0.9480 | 35.90 | 3.96 | 33 | 132 | 132 | 483 | 196 | 195 | 522 | 36 / 186 | 1.36 (0.03–27.48) | 1.16 (0.04–20.57) |

**Reading the tables.**

- **At `L` spreading costs signal.** At one level per pixel the cost in SSIM grows with the number of channel values changed, and each changed value adds only its weight (about 1/3) to the plane read. At equal SSIM the colour and the luma embedding change about a third of the values of each channel (mean gain 0.30 to 0.33) and reach about a quarter of the blue margin. On the synthetic images every embedding still reads all 700 trials; on the real images the colour embedding loses 26 trials and on the periodic textures 219.
- **At `M` and `H` blue-only loses JPEG 4:2:0.** Blue at equal SSIM needs 3.5 to 10 levels (it changes one channel), and most of a blue-only change is chroma, which 4:2:0 halves in both directions and JPEG quantizes coarsely. Colour and luma put most of the change into luma. Six periodic images at `H` and two at `M` reached the largest gain with blue (SSIM still above the reference), so blue-only is slightly favoured there in SSIM.
- **Colour against luma** differs mostly on the periodic textures (85 lost and 117 gained at `M`, 68 lost and 30 gained at `H`); on the real and synthetic images it loses 8 and 18 trials and gains 2 and 1 at `M`, and loses 1 at `H`. The chosen gains are 1.88 to 1.95 levels at `M` (luma: 2) and 3.92 to 3.98 at `H` (luma: 4). If SSIM were charged by the sum of squared channel changes, equal SSIM would give a gain of `A / √(3 Σ w_c²)` and a plane signal `√(3 Σ w_c²)` times luma's (argued, not measured); the mean gains imply `3 Σ w_c² ≈ 1.01 to 1.13` (1 for equal weights, 3 for one channel), so the weights are nearly equal and the matched-filter gain at most a few per cent, which the rounding of the colour plane and the clamp can take back.

## Weight drift

The drift of the colour weights from the original to the marked image (recorded per image), and to each image read at the original size (per trial, marked images).

| Set | Level | Marked: images with > 1 % of pixels moved by > 2/256 | Marked: share moved, max | Marked: mean change, max (256ths) | Condition: share moved, median (max) |
|---|---|---|---|---|---|
| real | L | 0 of 22 | 0.0000 | 0.006 | balance-108 1.000 (1.000); gamma-80 0.209 (0.777); jpeg-50-420 0.000 (0.123); jpeg-75-420 0.000 (0.092); resize-50-restored 0.000 (0.000); saturation-125 0.530 (0.999) |
| synthetic | L | 0 of 100 | 0.0000 | 0.013 | balance-108 1.000 (1.000); gamma-80 0.852 (1.000); jpeg-50-420 0.000 (0.043); jpeg-75-420 0.000 (0.015); resize-50-restored 0.000 (0.014); saturation-125 0.936 (1.000) |
| periodic | L | 0 of 100 | 0.0000 | 0.019 | balance-108 1.000 (1.000); gamma-80 1.000 (1.000); jpeg-50-420 0.002 (0.808); jpeg-75-420 0.000 (0.062); resize-50-restored 0.000 (0.073); saturation-125 1.000 (1.000) |
| real | M | 0 of 22 | 0.0000 | 0.040 | balance-108 1.000 (1.000); gamma-80 0.209 (0.780); jpeg-50-420 0.000 (0.132); jpeg-75-420 0.000 (0.093); resize-50-restored 0.000 (0.000); saturation-125 0.529 (0.999) |
| synthetic | M | 0 of 100 | 0.0000 | 0.032 | balance-108 1.000 (1.000); gamma-80 0.852 (1.000); jpeg-50-420 0.000 (0.017); jpeg-75-420 0.000 (0.015); resize-50-restored 0.000 (0.014); saturation-125 0.936 (1.000) |
| periodic | M | 0 of 100 | 0.0000 | 0.064 | balance-108 1.000 (1.000); gamma-80 1.000 (1.000); jpeg-50-420 0.002 (0.857); jpeg-75-420 0.000 (0.068); resize-50-restored 0.000 (0.073); saturation-125 1.000 (1.000) |
| real | H | 0 of 22 | 0.0000 | 0.125 | balance-108 1.000 (1.000); gamma-80 0.211 (0.784); jpeg-50-420 0.000 (0.143); jpeg-75-420 0.000 (0.125); resize-50-restored 0.000 (0.000); saturation-125 0.528 (0.999) |
| synthetic | H | 0 of 40 | 0.0000 | 0.054 | balance-108 1.000 (1.000); gamma-80 0.853 (1.000); jpeg-50-420 0.000 (0.010); jpeg-75-420 0.000 (0.010); resize-50-restored 0.000 (0.010); saturation-125 0.925 (1.000) |
| periodic | H | 0 of 40 | 0.0000 | 0.337 | balance-108 1.000 (1.000); gamma-80 1.000 (1.000); jpeg-50-420 0.002 (0.085); jpeg-75-420 0.000 (0.052); resize-50-restored 0.000 (0.072); saturation-125 1.000 (1.000) |
marked wrong ID total 0 unknown 0

## Unmarked trials and the false-positive bound

Each run's unmarked trials are both condition sets (31 per image). "w ≤ k obs / exp": decodable hypotheses whose 32 check bits disagree in at most `k` places, against `B(32, 1/2)`. "p ≤ α": unmarked trials, with `α · n` in brackets. Rows other than the colour ones are the controls on the same images. The hypotheses within one image are correlated, so the ratios have more spread than a Poisson count would suggest; the same holds for the trials of one image.

| Set | Level | Embedding (plane) | Unmarked trials | Detected | unknown | Decodable hyps | w ≤ 8 obs / exp | w ≤ 10 obs / exp | p ≤ 0.05 (α·n) | p ≤ 0.01 (α·n) | smallest p |
|---|---|---|---|---|---|---|---|---|---|---|---|
| real | L | blue (level) | 682 | 0 | 0 | 43648 | 153 / 152.8 | 1004 / 1093.4 | 19 (34.1) | 4 (6.8) | 3.62e-03 |
| real | L | luma, equal SSIM | 682 | 0 | 0 | 43648 | 157 / 152.8 | 1108 / 1093.4 | 15 (34.1) | 5 (6.8) | 8.18e-05 |
| real | L | colour, equal SSIM | 682 | 0 | 0 | 43648 | 156 / 152.8 | 1077 / 1093.4 | 9 (34.1) | 3 (6.8) | 3.62e-03 |
| synthetic | L | blue (level) | 3100 | 0 | 1 | 198328 | 694 / 694.2 | 4718 / 4968.4 | 64 (155.0) | 15 (31.0) | 6.18e-04 |
| synthetic | L | luma, equal SSIM | 3100 | 0 | 7 | 197943 | 649 / 692.8 | 4654 / 4958.7 | 49 (155.0) | 12 (31.0) | 6.18e-04 |
| synthetic | L | colour, equal SSIM | 3100 | 0 | 0 | 198400 | 742 / 694.4 | 4787 / 4970.2 | 64 (155.0) | 16 (31.0) | 6.18e-04 |
| periodic | L | blue (level) | 3100 | 0 | 0 | 198400 | 635 / 694.4 | 4545 / 4970.2 | 45 (155.0) | 8 (31.0) | 6.18e-04 |
| periodic | L | luma, equal SSIM | 3100 | 0 | 0 | 198400 | 630 / 694.4 | 4706 / 4970.2 | 53 (155.0) | 5 (31.0) | 6.18e-04 |
| periodic | L | colour, equal SSIM | 3100 | 0 | 0 | 198400 | 658 / 694.4 | 4855 / 4970.2 | 74 (155.0) | 12 (31.0) | 6.18e-04 |
| real | M | luma (level) | 682 | 0 | 0 | 698368 | 2430 / 2444.4 | 17789 / 17495.0 | 1 (34.1) | 1 (6.8) | 9.90e-03 |
| real | M | blue, equal SSIM | 682 | 0 | 0 | 698368 | 2720 / 2444.4 | 17716 / 17495.0 | 7 (34.1) | 7 (6.8) | 9.90e-03 |
| real | M | colour, equal SSIM | 682 | 0 | 0 | 698368 | 2446 / 2444.4 | 17220 / 17495.0 | 6 (34.1) | 6 (6.8) | 1.32e-03 |
| synthetic | M | luma (level) | 3100 | 0 | 3 | 3171328 | 10509 / 11100.2 | 76087 / 79445.7 | 34 (155.0) | 34 (31.0) | 1.32e-03 |
| synthetic | M | blue, equal SSIM | 3100 | 0 | 1 | 3173376 | 10354 / 11107.4 | 77680 / 79497.0 | 19 (155.0) | 19 (31.0) | 9.90e-03 |
| synthetic | M | colour, equal SSIM | 3100 | 0 | 0 | 3174400 | 10809 / 11111.0 | 77604 / 79522.6 | 20 (155.0) | 20 (31.0) | 9.90e-03 |
| periodic | M | luma (level) | 3100 | 0 | 0 | 3174400 | 8513 / 11111.0 | 62584 / 79522.6 | 32 (155.0) | 32 (31.0) | 1.32e-03 |
| periodic | M | blue, equal SSIM | 3100 | 0 | 0 | 3174400 | 8316 / 11111.0 | 62265 / 79522.6 | 20 (155.0) | 20 (31.0) | 1.32e-03 |
| periodic | M | colour, equal SSIM | 3100 | 0 | 0 | 3174400 | 8555 / 11111.0 | 63958 / 79522.6 | 35 (155.0) | 35 (31.0) | 1.32e-03 |
| real | H | luma (level) | 682 | 0 | 0 | 1072128 | 3852 / 3752.6 | 27313 / 26858.1 | 4 (34.1) | 1 (6.8) | 9.90e-03 |
| real | H | blue, equal SSIM | 682 | 0 | 0 | 1137664 | 4331 / 3982.0 | 28745 / 28499.9 | 12 (34.1) | 5 (6.8) | 2.65e-03 |
| real | H | colour, equal SSIM | 682 | 0 | 0 | 1113088 | 3926 / 3896.0 | 27599 / 27884.2 | 8 (34.1) | 6 (6.8) | 1.32e-03 |
| synthetic | H | luma (level) | 1240 | 0 | 3 | 2299903 | 7854 / 8050.1 | 54468 / 57615.4 | 33 (62.0) | 15 (12.4) | 4.25e-04 |
| synthetic | H | blue, equal SSIM | 1240 | 0 | 0 | 2291051 | 8492 / 8019.1 | 55164 / 57393.6 | 10 (62.0) | 3 (12.4) | 9.90e-03 |
| synthetic | H | colour, equal SSIM | 1240 | 0 | 0 | 2069493 | 6802 / 7243.6 | 49680 / 51843.3 | 13 (62.0) | 3 (12.4) | 9.90e-03 |
| periodic | H | luma (level) | 1240 | 0 | 0 | 4243456 | 9255 / 14852.9 | 77018 / 106303.8 | 6 (62.0) | 3 (12.4) | 4.25e-04 |
| periodic | H | blue, equal SSIM | 1240 | 0 | 0 | 4111360 | 9689 / 14390.5 | 75713 / 102994.6 | 9 (62.0) | 1 (12.4) | 5.30e-03 |
| periodic | H | colour, equal SSIM | 1240 | 0 | 0 | 4250624 | 10320 / 14878.0 | 77941 / 106483.4 | 8 (62.0) | 3 (12.4) | 3.97e-03 |

- 0 detections in all 54 runs (16,926 unmarked trials of the colour plane). With no event, `n` trials bound the rate only at about `3 / n`.
- **Syndrome weights.** The observed/expected ratio at `w ≤ 8` for the colour plane is 0.69 to 1.07 across sets and levels; the blue and luma planes give 0.62 to 1.11 on the same images. The low ratios on the periodic textures at `M` and `H` are shared by all three planes.
- **p-values.** The colour plane exceeds `α · n` once: periodic, `M`, `α = 0.01`, 35 against 31.0 (luma 32 on the same images, luma on the synthetic set 34). At `M` the smallest p-values are discrete (`9.90 · 10⁻³` and `1.32 · 10⁻³` recur), so `p ≤ 0.05` and `p ≤ 0.01` count the same trials. Criterion 3 named no tolerance, so it is formally met by 4 trials in one of the 18 cells of the colour plane; it is not read here as a failure of the fair-coin model, and more images would be needed to tell.
- **Bound.** The hypotheses per image and the decoder are the level's, so the fair-coin bound is the level's estimate. The weights come from the image, so whether this plane's bits are fair coins is an empirical question; the counts above agree with it on these images and do not prove it.

## Recommendation

**Stop: do not add the colour weights to a level, and do not merge them into the content-adaptive amplitude line.**

- At `L`, where the default must stay blue, the colour embedding reads less at equal SSIM and has about a quarter of the margin.
- At `M` and `H`, it is as good as luma, not better, and on these images it is almost luma. Its only differences are on procedural periodic textures, in both directions.
- It is a different axis from the amplitude masks (which channel, not how much), and like them it gives no gain under `wiener`; combining the two would add a second image-dependent computation to the detector for no measured benefit.
- A by-product: blue-only at `M` and `H`, at the budget of luma, loses most JPEG 4:2:0 reads, which supports the levels' choice of luma there.
- **Open decisions:** whether to keep `--embed-channel` and `--colour-shifts` in the tree as experiments (both are off by default and in no level; the colour-correction conditions may be useful for other measurements), and whether the visibility premise deserves a colour-aware measure or a viewing test before the question is closed. No change to the default output of `L` is proposed.

## Run

- Commands (from this directory):

  ```
  cargo build --release --locked
  E=./target/release/rakkan-eval
  # Tuning: $set is synthetic or periodic, $lv is L or M, $cs is empty or --colour-shifts
  $E --$set 24 --image-seed 7e57 --level $lv $cs --ssim --p-value --out runs/tune/...
  $E --$set 24 --image-seed 7e57 --level $lv $cs --embed-channel colour --colour-params $r,$f --equal ssim --ssim --p-value --out runs/tune/...
  # Evaluation: $src is "--images datasets/wallpaper-pd-cc0/png", "--synthetic N" or "--periodic N" (N = 100; 40 at H)
  $E $src --level $lv $cs --ssim --p-value --out runs/ev/...                                   # the level
  $E $src --level $lv $cs --embed-channel $ch --equal ssim --ssim --p-value --out runs/ev/...  # $ch: luma at L, blue at M and H
  $E $src --level $lv $cs --embed-channel colour --equal ssim --ssim --p-value --out runs/ev/...
  ```

  Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4), `--colour-params 32,32`.
- PoC source: commit `89a42df` plus the changes of this report. Environment: Linux 6.18 x86_64, 4 cores; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `f454b707…44854878`. No dependency was added.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives the digests of `results/default-synthetic-100.sha256` (`summary.md` `e0908deb…fcab`, `trials.jsonl` `f278a6b3…8619`, `images.jsonl` `664c039f…9446`).
- Tests: `cargo test --release --locked` passes 119 tests, 3 of them new: the colour weights against a direct window sum and the plane against its formula; `embed_channels` with blue and luma weights equals `embed_coded`, and with colour weights stays within each channel's share with the uniform signs; the colour embedding is read on its own plane, also after a white balance, and an unmarked image is not. `bash check.sh quick` and `bash check.sh self-test` pass. `bash check.sh full` stops at its clippy step on this machine, because rustc 1.97.1 has no clippy component installed; its other steps were run by hand (every test and the digests above). Clippy was not run. `bash check.sh gpu` (lavapipe) was not run; the change adds functions to `rakkan-format` and `rakkan-embed` and leaves the ones the shaders are compared with unchanged.
- Wall time: 56 tuning runs in about 30 minutes, 54 evaluation runs in about 75 minutes (other jobs shared the cores). No run failed and no run was repeated or discarded.

## Claims

| Claim | Status | Scope |
|---|---|---|
| The weights equal their formula; the three sum to 256 | tested against a direct window sum | 3 radii and floors on a random 13 × 9 image; the sum by construction |
| Blue and luma weights at whole levels give the blue and luma embeddings | tested | both codes, chip sizes 1 and 4, `A` 0 to 4 |
| At equal SSIM the colour embedding reads more than blue-only at `M` and `H` and less at `L` | measured | 22 real, 100 synthetic, 100 periodic images (40 at `H`), 31 conditions |
| At equal SSIM it reads as luma does at `M` (0.2 % more) and 1.3 % less at `H` | measured | the same |
| Its median `Z_min` on the untransformed image is below blue-only's at every level | measured | the same |
| The mark moves the weights by at most 2/256 | measured: no pixel above it | the images above, at the levels' amplitudes |
| The colour plane keeps the fair-coin behaviour of unmarked images | measured counts consistent with it; not shown | the unmarked trials above |
| The colour embedding is less visible than blue or luma at equal SSIM | unknown | no colour-aware measure, no viewing test |

## What this run does not show

- **Visibility**, which is the hypothesis's premise: SSIM and PSNR are computed per channel and are blind to colour and to the eye's lower sensitivity to blue. Equal SSIM is the frame of the comparison, not evidence that the embeddings look alike. No CIELAB or other colour-aware difference and no viewing test.
- Images with strongly coloured regions in larger number: the real set is 22 wallpapers, and their regional colours are close to grey in proportion; a set chosen for saturated colour could give larger weights and a different result.
- Other weight rules (powers of the proportions, weights from chroma), other windows than square ones, weights on the chip block, and a detector that searches both the level's plane and the colour plane (which would add hypotheses).
- `H` on 100 generated images, and the geometric, perspective and downscale condition sets; local colour edits, tone curves other than gamma, and colour-space conversions.
- A GPU implementation; the colour weights run on the CPU only.
