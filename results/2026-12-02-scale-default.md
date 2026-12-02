# Reading unknown-size downscales by default (2026-12-02)

**Level `H` now reads images downscaled to 75 % and 50 % without the original size, by default, at the same hypotheses and fair-coin bound as before (4,096 and 6.2 · 10⁻⁵ per image).** Its synchronization's scale range goes down to 0.45 (was 0.8), with four rules that keep what the narrower range found: the densest of the lattices that explain the same peaks is kept, one lattice takes at most one of the `K` places, the peaks are chosen apart above and below 0.8, and the homography from windows is fitted as before whenever the old range yields a map. Over the downscale conditions (75 % and 50 %, by the harness's Triangle filter and by Lanczos3, each also followed by JPEG 75), `H` read 921 of 1,000 synthetic, 360 of 400 real and, at the phone wallpaper size 1080 × 2400, 186 of 200 synthetic and 384 of 400 real trials, against 200, 80, 40 and 80 before (the controls none and JPEG 75 only). Without JPEG after the downscale it read 100 % of the synthetic and 35–40 of 40 real images per condition. In every condition set that was measured before (the 15 standard conditions, geometric, perspective, flips, periodic textures, the pooled detector of `--any-level`), compared trial by trial against the previous `H`, **one** of 11,855 previously-correct reads was lost (a woven periodic texture under a 4 % keystone from the left with JPEG 75) and 2,203 were gained; no unmarked image was detected and no wrong ID or marked `unknown` appeared. The two-stage reader (the level, then a scale search only if nothing passed) reads about as much but raises the bound for every unread image, unmarked ones included, to 3 times (`H`) or 70 times (`M`), multiplies the time of every such image by 10 to 25, and under `M` detected 3 of 1,000 unmarked synthetic trials; it is not adopted. Level `M` keeps no scale search: without a synchronization it needs a grid whose step shrinks with the image size, and its two-stage reader is too costly in false positives. Level `H`'s `summary.md` changes (the decoder line now counts the homography, and the conditions it now reads); the default level `L` and its outputs are unchanged, byte for byte.

**Question.** `2026-12-01-scale-levels.md` made the scale search of section 11 run under the levels, but kept it out of every level's default: the bound rose 3 to 70 times on every image and the time 7 to 80 times. Wallpapers are often downscaled, so a QR-like quality target wants them read by default. Which of three candidates does that without those costs: (a) a two-stage read, (b) a wider scale range of the synchronization, (c) a scale grid that works at phone size? Should any level include it?

The images, IDs, transformations and detector code apart from the changes below are those of `2026-12-01-levels.md`, `2026-12-01-perspective.md` and `2026-12-01-scale-levels.md`. Raw output is not committed; the commands below regenerate it.

## The candidates

- **(b) A wider scale range** (adopted for `H`; spec section 15, "Downscales: a wider scale range and the densest lattice"). The lattice estimate accepts maps with scales from 0.45 to 1.25. It adds no hypotheses: at most `K = 2` maps and one homography are searched either way, so the bound of `H` is unchanged. Four rules came out of the measurements:
  1. *Densest lattice* (`Sync::dense`): at 0.5 every sublattice of the tile's lattice that is still in range scores like the tile's lattice, and the tile's own basis peaks may not be among the 8 highest. The index-2 superlattices of every refined map (twice) are refined too, and a map whose lattice is a sublattice of index ≥ 2 of a map scoring at least 0.75 times as much is dropped.
  2. *One lattice, one place*: a map whose lattice is that of an earlier map in another basis (`B⁻¹ A` an integer matrix of determinant ±1 other than ±I) is dropped. Without it a woven texture at 45° gave two bases of its lattice, which pushed the tile's map out of the `K` places on one periodic image (keystone 2 % with JPEG 75). A first version also dropped nearby estimates of one basis (`B⁻¹ A` near I); that lost 3 real keystone reads (12 % keystones of 13-gradient and 21-dark and a 4 % keystone from the left with JPEG of 33-space), where the second of two nearby estimates was the one that read, so they are kept as before.
  3. *Peaks chosen apart* (`CORE_MIN_SCALE` = 0.8): the 8 highest peaks within the old range are kept exactly, and separately the 8 highest below it. Without it, the content's short lags took the places of the tile's peaks: the first version lost both ±3° rotations of the real image 01-landscape and the 4 % keystone with JPEG of 19-texture.
  4. *Homography from the old range first*: the windows' reference map and range are those of the old range whenever it yields a map for the whole plane. Without it, one window of 22-dark found a small-scale map of its content and spoiled the fit (the 4 % keystone, with and without JPEG, lost).
- **(a) Two stages** (harness `--scale-fallback STEP`; spec section 11, "Two stages"). The level runs as it is; only if no hypothesis passes, the same search runs again under the factors of the grid below 1 (`H`: 0.64 and 0.4096, step 0.36; `M`: 69 factors, step 0.01), and the counts of both stages are pooled. **How the p-value and the bound count the stages:** a pass in the first stage reports the first stage's sum `Σ N_t · 2⁻³²` (the level's own p-value); otherwise the reported p-value is the sum over both stages, plus the tail of section 6 if nothing passes. This is a valid p-value for the ordering "first-stage pass, then second-stage pass, then no pass": an unmarked image passes in the first stage with probability at most the first sum, and at all with probability at most the sum of both. So an image read in the first stage keeps the level's bound (6.2 · 10⁻⁵ for `H`, 1.5 · 10⁻⁵ for `M`), and every image that is not, which includes every unmarked image, pays the sum: 1.9 · 10⁻⁴ for `H` (12,288 hypotheses) and 1.1 · 10⁻³ for `M` (71,680). The measured marked reads had p-values of at most 1.7 · 10⁻⁴ (`H`) and 1.1 · 10⁻³ (`M`).
- **(c) A grid for the phone size.** For `H` the wider range makes a grid unnecessary at every size measured, since the synchronization estimates the scale from the image. For `M` (no synchronization) the step must stay below about `c / W` (`2026-12-01-scale-levels.md`); the harness option `--scale-window PX` searches each factor `s` only on the central `round(PX · s)` pixels, so that a step for 512 pixels holds whatever the image size. It was measured under the two-stage reader of `M` with a window of 512.

Also fixed: the decoder line of `summary.md` under level `H` counted `(1 + K)` maps per scale, not `(2 + K)` with the homography. It now reads "an image (4096 hypotheses) with about 6.199e-5", as the level line and `LevelDetector::hypotheses` already did; this changes `H`'s `summary.md`.

## Downscales

`--downscales` runs: none and JPEG 75 (controls), and downscales to 75 % and 50 % of each side without the original size, by the Triangle filter (`resize-*`, as in earlier reports) and by Lanczos3 (`resize-lanczos-*`), each also followed by JPEG 75 with 4:2:0. Detected with the right ID at `τ = 0`. "H before" is the level `H` of `2026-12-01-perspective.md`, "H after" the level of this report.

#### Synthetic, 512 × 512 (100 images)

| Condition | H before | H after | H two-stage | M | M two-stage |
|---|---|---|---|---|---|
| none | 100 | 100 | 100 | 100 | 100 |
| jpeg-75-420 | 100 | 100 | 100 | 100 | 100 |
| resize-75 | 0 | 100 | 99 | 0 | 100 |
| resize-50 | 0 | 100 | 100 | 0 | 99 |
| resize-75+jpeg-75-420 | 0 | 99 | 100 | 0 | 85 |
| resize-50+jpeg-75-420 | 0 | 44 | 42 | 0 | 1 |
| resize-lanczos-75 | 0 | 100 | 100 | 0 | 100 |
| resize-lanczos-50 | 0 | 100 | 100 | 0 | 100 |
| resize-lanczos-75+jpeg-75-420 | 0 | 100 | 99 | 0 | 94 |
| resize-lanczos-50+jpeg-75-420 | 0 | 78 | 80 | 0 | 6 |
| all | 200 / 1000 | 921 / 1000 | 920 / 1000 | 200 / 1000 | 785 / 1000 |
| unmarked detected / n | 0 / 1000 | 0 / 1000 | 0 / 1000 | 0 / 1000 | 3 / 1000 |
| median detection ms (all trials) | 438 | 195 | 4892 | 0 | 2013 |

#### Real, 512 × 512 (40 images)

| Condition | H before | H after | H two-stage | M | M two-stage |
|---|---|---|---|---|---|
| none | 40 | 40 | 40 | 37 | 37 |
| jpeg-75-420 | 40 | 40 | 40 | 37 | 37 |
| resize-75 | 0 | 40 | 39 | 0 | 36 |
| resize-50 | 0 | 35 | 39 | 0 | 33 |
| resize-75+jpeg-75-420 | 0 | 38 | 38 | 0 | 30 |
| resize-50+jpeg-75-420 | 0 | 21 | 23 | 0 | 4 |
| resize-lanczos-75 | 0 | 40 | 40 | 0 | 36 |
| resize-lanczos-50 | 0 | 35 | 39 | 0 | 36 |
| resize-lanczos-75+jpeg-75-420 | 0 | 38 | 37 | 0 | 33 |
| resize-lanczos-50+jpeg-75-420 | 0 | 33 | 36 | 0 | 14 |
| all | 80 / 400 | 360 / 400 | 371 / 400 | 74 / 400 | 296 / 400 |
| unmarked detected / n | 0 / 400 | 0 / 400 | 0 / 400 | 0 / 400 | 0 / 400 |
| median detection ms (all trials) | 210 | 426 | 3888 | 0 | 2234 |

#### Phone size 1080 × 2400

| Condition | syn H before (20) | syn H after (20) | syn H two-stage (6) | syn M two-stage, window (20) | real H before (40) | real H after (40) | real H two-stage (10) | real M two-stage, window (10) |
|---|---|---|---|---|---|---|---|---|
| none | 20 | 20 | 6 | 20 | 40 | 40 | 10 | 10 |
| jpeg-75-420 | 20 | 20 | 6 | 20 | 40 | 40 | 10 | 10 |
| resize-75 | 0 | 20 | 6 | 20 | 0 | 40 | 10 | 9 |
| resize-50 | 0 | 20 | 6 | 19 | 0 | 40 | 10 | 8 |
| resize-75+jpeg-75-420 | 0 | 20 | 6 | 16 | 0 | 38 | 10 | 7 |
| resize-50+jpeg-75-420 | 0 | 11 | 0 | 0 | 0 | 31 | 6 | 1 |
| resize-lanczos-75 | 0 | 20 | 6 | 20 | 0 | 40 | 10 | 9 |
| resize-lanczos-50 | 0 | 20 | 6 | 20 | 0 | 40 | 10 | 8 |
| resize-lanczos-75+jpeg-75-420 | 0 | 20 | 6 | 17 | 0 | 38 | 10 | 8 |
| resize-lanczos-50+jpeg-75-420 | 0 | 15 | 3 | 2 | 0 | 37 | 9 | 7 |
| all | 40 / 200 | 186 / 200 | 51 / 60 | 154 / 200 | 80 / 400 | 384 / 400 | 95 / 100 | 77 / 100 |
| unmarked detected / n | 0 / 200 | 0 / 200 | 0 / 60 | 0 / 200 | 0 / 400 | 0 / 400 | 0 / 100 | 0 / 100 |
| median detection ms (all trials) | 2057 | 2232 | 9183 | 3223 | 2292 | 2362 | 15887 | 2926 |

On the same 6 synthetic and 10 real phone-size images as the two-stage `H`, the new `H` read 54 of 60 and 95 of 100 (two-stage 51 and 95).

- **No wrong ID** in any marked trial of these runs. One marked trial was `unknown`: synthetic image 68 after the 75 % resize under the two-stage `H`, the same extra pass at factor 0.64 that `2026-12-01-scale-levels.md` reported for the scale search. The new `H` read it.
- **Where the new `H` fails.** At 50 % on real images it misses 01-landscape, 18-texture, 27-night, 33-space and 16-texture (Triangle) or 17-texture (Lanczos); the two-stage `H` misses only 18-texture there. JPEG 75 after a 50 % downscale is the hardest case for every reader (`H` 44 % synthetic, 21–33 of 40 real); `M` reads almost none of it. At phone size the new `H` reads more than at 512 pixels (more tiles), all 75 % and 50 % downscales without JPEG.
- **`M` two-stage at phone size with a 512-pixel window** reads 154 of 200 synthetic and 77 of 100 real trials, including the 75 % downscales that the fixed grid without a window did not read at this size (synthetic 20 of 20 without JPEG). The window holds the step, but the cost of 70 factors stays, and the bound is that of the two-stage `M`.

## Nothing read before was lost (trial by trial)

Each run of the new `H` was compared trial by trial with the same run of the previous `H` (a build of the previous commit, `2026-12-01-perspective.md`'s level, or for the downscale conditions the new harness with the previous `H`'s flags, which is the same detector). Reads: detected with the right ID at `τ = 0`.

| Set | Images | Marked trials | Reads before → after | Lost | Gained | Unmarked trials, same decision | Mean maps per unmarked trial (decodable / 1,024) |
|---|---|---|---|---|---|---|---|
| Standard (15 conditions) | synthetic 100 | 1,500 | 1,300 → 1,500 | 0 | 200 | 1,500 of 1,500 | 1.78 → 1.89 |
| | real 40 | 600 | 507 → 582 | 0 | 75 | 600 of 600 | 1.55 → 1.71 |
| | periodic 48 | 720 | 518 → 593 | 0 | 75 | 720 of 720 | 3.02 → 3.05 |
| | phone synthetic 20 | 300 | 260 → 300 | 0 | 40 | 300 of 300 | 1.41 → 1.58 |
| | phone real 40 | 600 | 520 → 600 | 0 | 80 | 600 of 600 | 1.17 → 1.19 |
| Geometric (24) | synthetic 100 | 2,400 | 2,399 → 2,399 | 0 | 0 | 2,400 of 2,400 | 1.52 → 1.61 |
| | real 40 | 960 | 877 → 877 | 0 | 0 | 960 of 960 | 1.23 → 1.29 |
| | periodic 48 | 1,152 | 861 → 861 | 0 | 0 | 1,152 of 1,152 | 2.90 → 2.98 |
| Perspective (16) | synthetic 100 | 1,600 | 1,594 → 1,594 | 0 | 0 | 1,600 of 1,600 | 1.50 → 1.57 |
| | real 40 | 640 | 535 → 535 | 0 | 0 | 640 of 640 | 1.23 → 1.30 |
| | periodic 48 | 768 | 502 → 505 | **1** | 4 | 768 of 768 | 2.57 → 2.72 |
| Flips (15) | synthetic 100 | 1,500 | 1,125 → 1,125 | 0 | 0 | 100 of 100 | 1.49 → 1.55 |
| | real 40 | 600 | 376 → 376 | 0 | 0 | 40 of 40 | 1.23 → 1.27 |
| Downscales (10) | synthetic 100 | 1,000 | 200 → 921 | 0 | 721 | 1,000 of 1,000 | 2.27 → 2.41 |
| | real 40 | 400 | 80 → 360 | 0 | 280 | 400 of 400 | 1.97 → 2.31 |
| | periodic 48 | 480 | 81 → 359 | 0 | 278 | 480 of 480 | 3.11 → 3.10 |
| | phone synthetic 20 | 200 | 40 → 186 | 0 | 146 | 200 of 200 | 1.58 → 1.73 |
| | phone real 40 | 400 | 80 → 384 | 0 | 304 | 400 of 400 | 1.16 → 1.20 |
| **All level runs** | | 15,820 | 11,855 → 14,057 | **1** | 2,203 | 13,860 of 13,860 | |
| `--any-level`, `L` standard | synthetic 100 / real 40 | 1,500 / 600 | 300 → 300 / 113 → 113 | 0 | 0 | 2,100 of 2,100 | 1.84 → 1.96 / 1.61 → 1.77 |
| `--any-level`, `H` geometric | synthetic 100 / real 40 | 2,400 / 960 | 2,399 → 2,399 / 877 → 877 | 0 | 0 | 3,360 of 3,360 | 1.58 → 1.67 / 1.29 → 1.36 |

- **The one loss** is periodic texture 8 (a plain weave of period 34 turned by 13.8°) under a 4 % keystone from the left followed by JPEG 75. Its weave has a lattice at scale 0.76, inside the new range and outside the old; it scored 0.065 against the tile's 0.063 and two estimates of it, 0.003 apart, took both `K` places. The previous `H` read it at the tile's map with `Z_min` 0.29. This is the risk the spec already named for periodic content near `8c`, now extended down to 0.45 · `8c`: a texture with a period between 0.45 and 0.8 times the tile's can outscore the tile. It was the only loss in 11,855 previously-read trials of the level runs. A rule that reserves one of the `K` places for the best map of the old range would have kept it; it was not tried, because every such rule needs all the sets rerun (about 5 hours here).
- **Gained reads** are the resizes as is (`resize-75`, `resize-50`) of the standard set, the downscales, and 4 periodic perspective trials; no other condition gained or lost on real or synthetic images.
- **The pooled detector** (`--any-level`, which runs `L`'s and `H`'s searches) gave the same decision as before on every trial: `L` 300 / 1,500 synthetic and 113 / 600 real, `H` geometric 2,399 / 2,400 and 877 / 960.

## False positives and the p-value

No unmarked trial of `H` (before, after or two-stage) was detected in any run: 13,860 unmarked trials of the new `H`. The two-stage `M` detected **3 of 1,000** unmarked synthetic trials (images 1, 4 and 65 after the 75 % downscale, two with JPEG after it), each at a factor of its second stage with 1 corrected bit and `Z_min` 0.01–0.02, and each with p-value 1.08 · 10⁻³, its bound. The fair-coin model expects `1,000 · 70 · 1,024 · 65 · 2⁻³² = 1.08` such events; 3 is not a clear excess (a Poisson count of at least 3 has probability 0.10 at 1.08), but it is what a bound of 10⁻³ per image means in practice.

Syndrome weights of the unmarked hypotheses against `B(32, 1/2)` (observed / expected number of hypotheses with weight at most `w`):

| Run | Unmarked trials | Decodable hypotheses | Mean maps per trial | `w ≤ 3` obs / exp | `w ≤ 4` obs / exp | `w ≤ 6` obs / exp | Detected | Smallest p |
|---|---|---|---|---|---|---|---|---|
| syn-H0-down | 1000 | 2,328,192 | 2.27 | 1 / 3.0 | 14 / 22.5 | 575 / 622.9 | 0 | 0.004 |
| syn-H1-down | 1000 | 2,467,776 | 2.41 | 1 / 3.2 | 16 / 23.8 | 618 / 660.2 | 0 | 0.004 |
| syn-Ha-down | 1000 | 5,846,656 | 5.71 | 6 / 7.5 | 43 / 56.4 | 1478 / 1564.1 | 0 | 0.004 |
| syn-M-down | 1000 | 1,024,000 | 1.00 | 0 / 1.3 | 9 / 9.9 | 229 / 273.9 | 0 | 0.0099 |
| syn-Ma-down | 1000 | 71,679,991 | 70.00 | 83 / 91.6 | 645 / 691.8 | 18728 / 19176.3 | 3 | 0.0011 |
| real-H0-down | 400 | 804,864 | 1.97 | 0 / 1.0 | 7 / 7.8 | 207 / 215.3 | 0 | 0.0099 |
| real-H1-down | 400 | 944,128 | 2.31 | 0 / 1.2 | 11 / 9.1 | 246 / 252.6 | 0 | 0.03 |
| real-Ha-down | 400 | 1,862,656 | 4.55 | 0 / 2.4 | 15 / 18.0 | 499 / 498.3 | 0 | 0.03 |
| real-M-down | 400 | 409,600 | 1.00 | 0 / 0.5 | 3 / 4.0 | 109 / 109.6 | 0 | 0.0099 |
| real-Ma-down | 400 | 28,672,000 | 70.00 | 27 / 36.6 | 244 / 276.7 | 7601 / 7670.5 | 0 | 0.0099 |
| phs-H1-down | 200 | 354,304 | 1.73 | 1 / 0.5 | 2 / 3.4 | 69 / 94.8 | 0 | 0.0013 |
| phr-H1-down | 400 | 489,472 | 1.20 | 1 / 0.6 | 4 / 4.7 | 132 / 130.9 | 0 | 0.0013 |
| phs-Ha-down | 60 | 281,600 | 4.58 | 1 / 0.4 | 3 / 2.7 | 76 / 75.3 | 0 | 0.0079 |
| phr-Ha-down | 100 | 358,400 | 3.50 | 0 / 0.5 | 4 / 3.5 | 95 / 95.9 | 0 | 0.03 |
| phs-Ma-down | 200 | 13,661,241 | 66.71 | 14 / 17.5 | 105 / 131.8 | 3360 / 3654.7 | 0 | 0.0099 |
| phr-Ma-down | 100 | 7,168,000 | 70.00 | 9 / 9.2 | 83 / 69.2 | 1950 / 1917.6 | 0 | 0.093 |
| syn-H0-std | 1500 | 2,731,008 | 1.78 | 4 / 3.5 | 31 / 26.4 | 682 / 730.6 | 0 | 0.0013 |
| syn-H1-std | 1500 | 2,910,208 | 1.89 | 4 / 3.7 | 37 / 28.1 | 755 / 778.6 | 0 | 0.0013 |
| real-H0-std | 600 | 951,296 | 1.55 | 0 / 1.2 | 14 / 9.2 | 224 / 254.5 | 0 | 0.0099 |
| real-H1-std | 600 | 1,051,648 | 1.71 | 0 / 1.3 | 15 / 10.1 | 270 / 281.3 | 0 | 0.0099 |
| per-H0-std | 720 | 2,225,152 | 3.02 | 0 / 2.8 | 5 / 21.5 | 327 / 595.3 | 0 | 0.02 |
| per-H1-std | 720 | 2,246,656 | 3.05 | 1 / 2.9 | 2 / 21.7 | 308 / 601.0 | 0 | 0.00028 |
| syn-H0-geo | 2400 | 3,733,498 | 1.52 | 3 / 4.8 | 56 / 36.0 | 1374 / 998.8 | 0 | 0.00014 |
| syn-H1-geo | 2400 | 3,951,291 | 1.61 | 5 / 5.0 | 50 / 38.1 | 1273 / 1057.1 | 0 | 0.00014 |
| per-H0-geo | 1152 | 3,419,136 | 2.90 | 6 / 4.4 | 15 / 33.0 | 429 / 914.7 | 0 | 0.004 |
| per-H1-geo | 1152 | 3,516,416 | 2.98 | 6 / 4.5 | 14 / 33.9 | 452 / 940.7 | 0 | 0.0026 |
| syn-H0-persp | 1600 | 2,455,552 | 1.50 | 1 / 3.1 | 20 / 23.7 | 669 / 656.9 | 0 | 0.004 |
| syn-H1-persp | 1600 | 2,569,856 | 1.57 | 1 / 3.3 | 25 / 24.8 | 741 / 687.5 | 0 | 0.004 |
| per-H0-persp | 768 | 2,017,280 | 2.57 | 4 / 2.6 | 11 / 19.5 | 239 / 539.7 | 0 | 0.00028 |
| per-H1-persp | 768 | 2,141,184 | 2.72 | 4 / 2.7 | 13 / 20.7 | 273 / 572.8 | 0 | 0.00042 |

The wider range changes the maps per unmarked trial by −0.01 to +0.34 (the content's noise now yields estimates below 0.8 too), within the at most 4 maps the bound counts; the two-stage `H` adds 2.3 to 3.4. Observed counts stay near or below the model, with the same exceptions as before the change: real standard at `w ≤ 4` (15 against 10.1; previous `H` 14 against 9.2), synthetic geometric at `w ≤ 4` and `w ≤ 6` (50 against 38 and 1,273 against 1,057; previous `H` 56 against 36 and 1,374 against 999, so smaller now), and periodic geometric at `w ≤ 3` (6 against 4.5, as before). One excess is new in size: synthetic perspective at `w ≤ 6`, 741 against 688 (previous `H` 669 against 657), about 2 standard deviations of a Poisson count, with trials of one image not independent. One unmarked periodic trial of the new `H` had a hypothesis at weight 2 (texture 18 after JPEG 50, p-value 2.8 · 10⁻⁴); the model expects 0.28 such hypotheses in that run, so one is not an excess. None of this is a measurement of a rate near the bound.

## Cost

Median detection time of one trial (ms). The runs shared the machine with other work for part of the time, so the medians of the full runs vary by up to about 2 times between runs of the same detector; the single-thread runs below were made in a row on the same load.

| Image, trials | `H` before | `H` after | `H` two-stage |
|---|---|---|---|
| 512 × 512: `none` (marked and unmarked) | 915 | 1,035 | 3,416 |
| 512 × 512: unmarked, all 10 conditions | 160 | 194 | 3,522 |
| 512 × 512: marked 75 % downscales | 180 | 198 | 3,924 |
| 512 × 512: marked 50 % downscales | 179 | 202 | 2,342 |
| 512 × 512: whole run (200 trials) | 64 s | 72 s | 665 s |
| 1080 × 2400: `none` | 2,921 | 3,094 | 15,068 |
| 1080 × 2400: unmarked, all 10 conditions | 2,261 | 2,342 | 11,488 |
| 1080 × 2400: marked 75 % downscales | 2,417 | 2,865 | 16,576 |
| 1080 × 2400: whole run (40 trials) | 79 s | 90 s | 488 s |

Single thread, `--downscales`, 10 synthetic images at 512 × 512 and 2 at 1080 × 2400 (`tim-*` runs below). `M`'s two-stage reader took a median of 2.0 s per trial at 512 pixels (4 threads), against well under 0.1 s for `M` alone.

The wider range costs `H` more on images whose estimate now has more peaks to pair (16 instead of 8, 120 pairs instead of 28) and, for the homography, one more lattice estimate when the old range yields none; on downscaled images it is cheaper than the previous `H`, which searched the identity on a plane its maps could not reach. The two-stage reader costs every unread image the whole second stage: for `H` the planes at 0.64 and 0.4096 are 2.4 and 6 times larger.

## Decision

**Level `H` includes the wider range (candidate (b)) by default, from this report.** `LevelDetector::new(Level::H)` sets `min_scale: WIDE_MIN_SCALE` (0.45) and `dense: true`; the rest of the rules hold for any `Sync` whose range goes below 0.8. Reasons:

1. **It reads the downscales** that the scale search read, at 512 pixels and at phone size, by both filters, and with JPEG after them about as well as the two-stage reader (921 against 920 synthetic, 360 against 371 real, 50 % being the weak point on real images).
2. **The guarantee of the level does not change.** At most 4,096 hypotheses and 6.2 · 10⁻⁵ per image, as before; the maps still do not look at the key or the ID. The two-stage reader would make the bound depend on whether the image was read in the first stage, and raise it for every unmarked image.
3. **It keeps what `H` read**: one loss in 11,855 previously-read trials across every condition set the level was measured on, on an adversarial periodic texture, against 2,203 reads gained.
4. **It costs no search over factors**, so no grid has to follow the image size.

**Level `M` gets no scale reading by default.** Its two-stage reader with 70 factors reads the downscales without JPEG (99–100 % synthetic, 33–36 of 40 real) but not after JPEG, raises the bound of every unread image to 1.1 · 10⁻³, detected 3 of 1,000 unmarked trials, and costs about 2 seconds per unread 512-pixel image. A synchronization for `M` would bring `H`'s visible pattern and bound, which is what `H` is for. Images that must survive unknown downscales should be marked at `H`, or read at `M` with the scale search on (`LevelDetector::with_scales`), reporting its larger bound.

**`L` is unchanged**: its chips do not survive resampling (`2026-12-01-scale-levels.md`).

The decision changes `H`'s default output: reads of resized images in the standard set (`resize-75`, `resize-50` now 100 / 100 synthetic, 40 / 35 real), the downscale and phone-size rates above, the mean maps per trial, and the decoder line of `summary.md`. Spec sections 11, 15 and 16 and `2026-12-01-levels.md` are updated.

## Default level `L` unchanged

`rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619`, `images.jsonl` `664c039f1654d8fe1f1e5fca3a5b6f764257809c2302ad9ca2027388c12d9446`, and `--images datasets/wallpaper-pd-cc0/png` gives `b46d409c…10dd`, `d16c4c55…56e3`, `df58abd5…ad0f`, all as in `2026-12-01-levels.md` (checked with the final binary).

## Tests

New or changed tests (`cargo test --release --locked`, 94 tests, all pass):

- `level_h_reads_unknown_downscales_without_a_scale_search` (roundtrip): `H` reads a 50 % and a 75 % downscale of 4 noisy images at scale 1 with the right map, and the same detector with the old range reads none; without the densest-lattice rule not every halved image is read. Fails if the range or the rule is removed.
- `a_wider_range_keeps_every_map_of_the_narrow_one` (sync): under checks of 20 to 48 pixels, every map refined with the old range is refined with the new one. Fails if the peaks are chosen from the whole annulus (checked).
- `a_wider_range_keeps_the_homography_of_the_narrow_one` (sync): under a keystone with checks of 32 and 36 pixels, the homography (windows and fit) is that of the old range. Fails if the reference and windows take the full range (checked).
- `drop_sublattices_keeps_the_densest_lattice_once` (sync): sublattices dropped only for a comparable superlattice, another basis of the same lattice dropped, two nearby estimates of one basis kept. Fails without the same-lattice rule (checked).
- `levels_read_a_halved_image_with_the_scale_search` (renamed from `…only_with_the_scale_search`): `M` still does not read a halved image without the search; `H` reads it with and without.
- Harness: `downscale_conditions_scale_and_compress_as_named`, and `level_flags_spell_out_the_level` now also checks `--sync-scales 0.45,1.25 --sync-dense` and that they are refused with `--level`.

## Run

```
cargo build --release --locked
E=./target/release/rakkan-eval
OLDH="--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2 \
  --sync-whiten 6,3,20 --sync-min-score 0.015 --sync-windows 3"      # the previous H
for s in "syn:--synthetic 100" "per:--periodic 48" "real:--images datasets/wallpaper-pd-cc0/png"; do
  $E ${s#*:} --level H --downscales --p-value --out runs/${s%%:*}-H1-down
  $E ${s#*:} $OLDH --downscales --p-value --out runs/${s%%:*}-H0-down
  for c in "" --geometric --perspective --flips; do $E ${s#*:} --level H $c --p-value --out runs/...; done
done
$E --synthetic 100 $OLDH --scale-fallback 0.36 --downscales --p-value --out runs/syn-Ha-down   # also real
$E --synthetic 100 --level M --scale-fallback 0.01 --downscales --p-value --out runs/syn-Ma-down   # also real, and --level M alone
$E --synthetic 20 --fit 1080x2400 --level H --downscales --p-value --out runs/phs-H1-down         # also $OLDH, and the standard set
for f in datasets/wallpaper-pd-cc0/downloads/*.jpg; do ./target/release/rakkan-prepare $f runs/real-native/$(basename $f .jpg).png $(identify -format '%[fx:min(w,h)]' $f); done
$E --images runs/real-native --fit 1080x2400 --level H --downscales --p-value --out runs/phr-H1-down
$E --synthetic 20 --fit 1080x2400 --level M --scale-fallback 0.01 --scale-window 512 --downscales --p-value --out runs/phs-Ma-down
$E --synthetic 100 --level L --any-level --p-value; $E --synthetic 100 --level H --any-level --geometric --p-value   # and real
$E --synthetic 100; $E --images datasets/wallpaper-pd-cc0/png                                   # the default
```

- The previous `H` for the standard, geometric, perspective, flip and `--any-level` runs is a build of commit `35d0e9d` (the previous commit), whose `--level H` is the previous level; for the downscale and phone runs it is the new binary with `$OLDH`, which is the same detector (the new rules apply only below 0.8). The two builds gave identical trials (apart from `detect_ms`) on `--periodic 48 --level H`.
- `runs/real-native` holds the native-resolution squares of `2026-12-01-capacity.md`: `rakkan-prepare` of each of the 40 downloads at the side `min(W, H)` (715 to 1,280 pixels; all 40 rebuilt byte for byte), which `--fit 1080x2400` scales up and crops; `runs/real-native10` the first 10. The dataset was fetched with `DELAY=30 datasets/wallpaper-pd-cc0/fetch.sh` (Commons answered 429 several times; the script retried) and all 40 downloads and PNGs matched the SHA-256 of `manifest.tsv`.
- Rust 1.97.1, `Cargo.lock` unchanged (`81f0a3a2…`), no new dependency; `rakkan-detect` depends only on `rakkan-format`. 4 threads (the timing runs 1), Intel Xeon @ 2.10 GHz, shared with other work for part of the runs.
- The runs of the new `H` were made with four successive builds as the rules above were found (each fixing the losses of the one before); the numbers here are from the final build only, which made every run of the new `H` listed.

## What was not verified

- Downscales by other factors than 75 % and 50 % (between 0.45 and 0.8 the range covers them; below 0.45 nothing does), area-averaging filters, and upscales.
- Rotations, keystones or crops combined with a downscale.
- Real images at their native resolution without `--fit`, and more than 40 real images; the phone-size two-stage runs used only 6 synthetic and 10 real images.
- A rule that reserves a place for the old range's best map (would have kept the one periodic loss).
- The p-value at a pass and false-positive rates near the bounds, as in earlier reports.
