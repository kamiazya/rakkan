# The scale search under the robustness levels (2026-12-01)

**The scale search of section 11 now runs under a level, with the level's prefilter, decoder and, for `H`, its synchronization at every scale factor, and its extra hypotheses are counted in the p-value and the fair-coin bound. With it, images downscaled to 75 % and 50 % without the original size read at about the rate of the untransformed image: level `M` (70 factors) 100 and 99 of 100 synthetic images and 36 and 33 of 40 real ones, level `H` with only 3 factors (its synchronization takes up the scale left between them) 99 and 100 synthetic and 39 and 39 real. Without the search every level read 0. No unmarked trial was detected in 840 unmarked trials of `H` and `L`; level `M` detected one unmarked synthetic image (1 of 300 trials), at the rate its fair-coin bound of 1.1 · 10⁻³ per image predicts. No read of the untransformed images was lost, trial by trial. No level includes the scale search by default: it multiplies the detection time by about 7 to 80 and the bound by 3 to 70, `M`'s fine grid does not read a 75 % downscale at phone wallpaper sizes, and the other condition sets of the levels were not rerun with it. The default level `L` and its outputs are unchanged.**

**Question.** The capacity report found that no level reads an image downscaled without the original size known (75 % and 50 %), at any image size, because no level searches the scale. The scale search of section 11 existed only for the plain detector, without a prefilter, a decoder that corrects, or the synchronization. Can it run under the levels, what does it read and cost there, and should any level include it by default?

## What changed

- **Detector** (`rakkan_detect::detect_scaled_with`, `LevelDetector::with_scales`, `rakkan_detect::scale_grid`). For each factor `s` the plane is resampled to `round(W / s) × round(H / s)` (section 11), and the whole search of the level runs on the result: the `wiener` prefilter at the level's chip size (computed after resampling), the level's decoder, and for `H` the lattice estimate, the up to 2 estimated maps and the homography from windows (section 15). The factor 1 is the plane as it is, so `with_scales(vec![1.0])` equals the level's detection exactly (tested). Counts are pooled over the factors and each pass records its factor and its map.
- **p-value and bound.** Nothing new was needed in the p-value: it already sums `N_t · 2⁻³²` over every decodable hypothesis it is given (section 6), so every hypothesis of every factor and every map is counted, exactly as the maps of the synchronization are. `LevelDetector::hypotheses` and `fair_coin_bound` now multiply by the number of factors: at most `|S| · (1 + K + h) · 64c²` hypotheses and `|S| · (1 + K + h) · 64c² · N_t · 2⁻³²` per image.
- **Harness.** `--level X --scale-search STEP` is now accepted (it was refused) and runs the level's search at every factor; `--prefilter` and `--sync` are now accepted with `--scale-search`. Without `--level`, `--scale-search` behaves as before (no prefilter unless given), byte for byte (checked below). `--any-level` and `--geometric` are still refused with it.
- **Defaults unchanged.** No level's own search changes. `rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619`, `images.jsonl` `664c039f1654d8fe1f1e5fca3a5b6f764257809c2302ad9ca2027388c12d9446`, and `--images datasets/wallpaper-pd-cc0/png` gives `b46d409c…10dd`, `d16c4c55…56e3`, `df58abd5…ad0f`, all as in `2026-12-01-levels.md`. Against a build of the previous commit, these runs gave the same three files (trials apart from `detect_ms`): `--synthetic 6 --legacy --chip 4 --channel luma --scale-search 0.02`, `--synthetic 6 --chip 4 --channel luma --scale-search 0.05 --code parity --correct 1`, `--synthetic 6 --level M --p-value`, `--synthetic 6 --level H --p-value` and `--periodic 4 --level H --geometric`.

## Grids

| Grid | Factors | Use |
|---|---|---|
| step 0.01 | 70: `0.99^i` from 1 to 0.4998 (nearest to 0.75: 0.7472) | `L`, `M` (no synchronization): the factor must be within about `c / W` of the true one (section 11) |
| step 0.2 | 5: 1, 0.8, 0.64, 0.512, 0.4096 | `H`: the synchronization accepts a residual scale in `[0.8, 1.25]`, so each factor covers `[0.8 s, 1.25 s]` |
| step 0.36 | 3: 1, 0.64, 0.4096 | `H`: the fewest factors that cover 0.33 to 1.25 with that range (the residual is at most 1.22) |

## Read rates (unknown-size downscales)

Images read with the embedded ID at `τ = 0`, out of 100 synthetic (`--synthetic 100`, 512 × 512) and 40 real (`datasets/wallpaper-pd-cc0`, 512 × 512, fetched again for this report, all 40 downloads and PNGs matching the SHA-256 of `manifest.tsv`). Resizes are the harness's (`image` `resize`, Triangle filter), not restored. "Without" is the level's own run (`--level X`, the 15 standard conditions), whose `none`, `resize-75` and `resize-50` rows are shown.

| Level, search | Hypotheses per image, at most | Fair-coin bound per image | Synthetic: none · 75 % · 50 % | Real: none · 75 % · 50 % |
|---|---|---|---|---|
| `L` without | 64 | 1.5 · 10⁻⁸ | 100 · 0 · 0 | 39 · 0 · 0 |
| `L`, step 0.01 (control) | 4,480 | 1.0 · 10⁻⁶ | 100 · 0 · 0 | 39 · 0 · 0 |
| `M` without | 1,024 | 1.5 · 10⁻⁵ | 100 · 0 · 0 | 37 · 0 · 0 |
| `M`, step 0.01 | 71,680 | 1.1 · 10⁻³ | 100 · **100** · **99** | 37 · **36** · **33** |
| `H` without | 4,096 | 6.2 · 10⁻⁵ | 100 · 0 · 0 | 40 · 0 · 0 |
| `H`, step 0.2 | 20,480 | 3.1 · 10⁻⁴ | 100 · **99** · **100** | 40 · **40** · **39** |
| `H`, step 0.36 | 12,288 | 1.9 · 10⁻⁴ | 100 · **99** · **100** | 40 · **39** · **39** |

- **No wrong ID** in any marked trial. One marked trial was `unknown`: synthetic image 68 after the 75 % resize under `H` (both grids), where besides 48 passes with the embedded ID one hypothesis at factor 0.64, identity map, phase (8, 3), passed with another ID after correcting 1 bit, with `Z_min` 0.04. This is the false pass on a marked image that the capacity report saw twice under `M` after JPEG: a hypothesis next to the aligned one reads a shifted mixture of the embedded chips. A `τ` of even 0.1 would have removed it (the embedded ID's best `Z_min` was 68.9).
- **Where the rest failed (real).** `M` missed 16- and 17-texture and 22-dark at every scale (they are not read untransformed either), 18-texture after both resizes, and after the 50 % resize also 19-texture, 21-dark and 34-space. `H` missed 18-texture at 50 % (both grids) and, with step 0.36, 17-texture at 75 %.
- **Factor found.** Under `M` the best hypothesis was the factor nearest the true scale (0.7472 or 0.4998) in all synthetic reads and in 33 of 36 real reads at 75 % (3 at the neighbour 0.7547). Under `H` the best factor was mostly not the nearest: at 75 %, 0.64 with an estimated map of about 1.17 (91 of 99 synthetic, step 0.2), and at 50 %, 0.4096 with a map of about 1.22; the synchronization corrected the rest, near the top of its range.
- **`L` does not read a resize** with or without the search (single-pixel chips do not survive the resampling; section 11 and the capacity report). Its run is the control for false positives and calibration.
- **Margins.** Median `Z_min` of the reads, none · 75 % · 50 %: `M` 17.3 · 13.1 · 9.3 synthetic and 6.4 · 4.0 · 3.1 real; `H` (step 0.2) 25.0 · 15.9 · 13.2 and 8.8 · 5.3 · 3.8.

## Nothing read before was lost

For every run with the search, the `none` trials (marked and unmarked) were compared one by one with the `none` trials of the level's run without it: the decision and the ID were the same in all 200 synthetic and 80 real trials of `L`, `M`, `H` (step 0.2) and `H` (step 0.36). Adding hypotheses can lose a read only through another passing ID (`unknown`), which happened only on the resized image 68 above, which no level read without the search. This was checked on `none` only, not on the other 14 standard conditions, nor the geometric, perspective and flip conditions (see what was not verified).

## False positives and the p-value

**Unmarked trials detected:** `L` 0 of 300 synthetic and 0 of 120 real; `H` 0 of 300 and 0 of 120 with each grid; `M` **1 of 300 synthetic** and 0 of 120 real. The `M` event was synthetic image 1 after the 75 % resize: one hypothesis at factor 0.5696, phase (17, 18), passed with 1 corrected bit and `Z_min` 0.012; its p-value was 1.1 · 10⁻³, the bound. The fair-coin model expects `300 · 71,680 · 65 · 2⁻³² = 0.33` such events in that run (and 0.13 in the real one); one is not an excess (a Poisson count of at least 1 has probability 0.28 at 0.33), but it is what a bound of 10⁻³ per image means in practice. With no event observed, 300 and 120 trials bound the rate only at 1 % and 2.5 % (95 %).

**Per hypothesis: syndrome weights of the unmarked hypotheses against `B(32, 1/2)`** (observed / expected, hypotheses with weight at most `w`):

| Run | Hypotheses | Mean per trial | `w ≤ 2` | `w ≤ 3` | `w ≤ 4` | `w ≤ 6` |
|---|---|---|---|---|---|---|
| synthetic `L`, 0.01 | 1,343,902 | 4,480 | 0 / 0.17 | 2 / 1.7 | 11 / 13.0 | 346 / 360 |
| synthetic `M`, 0.01 | 21,503,998 | 71,680 | 2 / 2.65 | 19 / 27.5 | 183 / 208 | 5,447 / 5,753 |
| synthetic `H`, 0.2 | 2,711,552 | 9,039 | 0 / 0.33 | 4 / 3.5 | 22 / 26.2 | 676 / 725 |
| synthetic `H`, 0.36 | 1,644,544 | 5,482 | 0 / 0.20 | 2 / 2.1 | 14 / 15.9 | 411 / 440 |
| real `L`, 0.01 | 537,600 | 4,480 | 0 / 0.07 | 1 / 0.7 | **10 / 5.2** | 167 / 144 |
| real `M`, 0.01 | 8,601,600 | 71,680 | 0 / 1.06 | 11 / 11.0 | 79 / 83 | 2,295 / 2,301 |
| real `H`, 0.2 | 859,136 | 7,159 | 0 / 0.11 | 1 / 1.1 | 5 / 8.3 | 202 / 230 |
| real `H`, 0.36 | 520,192 | 4,335 | 0 / 0.06 | 0 / 0.7 | 3 / 5.0 | 136 / 139 |

Under `H` fewer hypotheses are decodable than the maximum (on average 44 % of 20,480 and 45 % of 12,288 on synthetic images), because many factors yield no estimated map or no homography. The model held within the noise of these counts except real `L` at `w ≤ 4` (10 against 5.2, a Poisson tail probability of about 0.04); those 10 hypotheses come from a few images and conditions, and `L` does not read resizes anyway.

**Per trial: unmarked trials with `p ≤ α`, against `α · n`** (n = 300 synthetic, 120 real):

| Run | 0.5 | 0.2 | 0.1 | 0.05 | 0.01 | 0.001 | Smallest p |
|---|---|---|---|---|---|---|---|
| synthetic `L`, 0.01 | 76 / 150 | 11 / 60 | 11 / 30 | 11 / 15 | 2 / 3 | 0 / 0.3 | 5.7 · 10⁻³ |
| synthetic `M`, 0.01 | 20 / 150 | 20 / 60 | 20 / 30 | 3 / 15 | 3 / 3 | 0 / 0.3 | 1.1 · 10⁻³ (the detection) |
| synthetic `H`, 0.2 | 52 / 150 | 20 / 60 | 15 / 30 | 7 / 15 | 1 / 3 | 0 / 0.3 | 6.6 · 10⁻³ |
| synthetic `H`, 0.36 | 50 / 150 | 23 / 60 | 13 / 30 | 9 / 15 | 2 / 3 | 0 / 0.3 | 4.0 · 10⁻³ |
| real `L`, 0.01 | 33 / 60 | 10 / 24 | 10 / 12 | **10 / 6** | 1 / 1.2 | 0 / 0.12 | 5.7 · 10⁻³ |
| real `M`, 0.01 | 10 / 60 | 10 / 24 | 10 / 12 | 0 / 6 | 0 / 1.2 | 0 / 0.12 | 9.3 · 10⁻² |
| real `H`, 0.2 | 24 / 60 | 5 / 24 | 5 / 12 | 1 / 6 | 0 / 1.2 | 0 / 0.12 | 1.1 · 10⁻² |
| real `H`, 0.36 | 19 / 60 | 10 / 24 | 3 / 12 | 3 / 6 | 0 / 1.2 | 0 / 0.12 | 4.0 · 10⁻² |

The one count above `α · n` is real `L` at `α = 0.05`: 10 against 6, all at the same discrete value `p` = 0.043 (one hypothesis at `w = 4` among 4,480), from 7 images (01, 08, 15, 23, 27, 30 and 37, some under two conditions). That is 1.6 binomial standard deviations, and trials of one image are not independent, so it is not clear evidence against calibration; it is the same small excess at `w ≤ 4` as above. The marked reads had p-values of at most the level's bound with the search (1.0 · 10⁻⁶ for `L`, 1.1 · 10⁻³ for `M`, 2.6 · 10⁻⁴ and 1.5 · 10⁻⁴ for `H`).

## Cost

Median detection time of one trial, 4 trials at a time on 4 cores (Intel Xeon @ 2.10 GHz):

| Image | Condition | `H` without | `H`, 0.36 | `H`, 0.2 | `M`, 0.01 | `L`, 0.01 |
|---|---|---|---|---|---|---|
| 512 × 512 synthetic | none | 0.96 s | 6.7 s | 10.5 s | 5.2 s | 5.1 s |
| | 75 % (384 px) | | 4.0 s | 6.1 s | 2.8 s | 2.7 s |
| | 50 % (256 px) | | 2.1 s | 3.3 s | 1.2 s | 1.2 s |
| 1080 × 2400 synthetic (2 images, 2 at a time) | none | 3.0–3.2 s | 33–37 s | 49–56 s | 56–58 s | |
| | 75 % | | 8–21 s | 24–41 s | 30–43 s | |
| | 50 % | | 7–8 s | 10–14 s | 12–13 s | |

`M` without the search takes about 0.06 s per trial at 512 × 512 (the whole run of 1,500 trials took 24 s), so the fine grid costs about 80 times as much. Each factor below 1 enlarges the plane by `1 / s²` (up to 6 times at 0.4096), which is why the factor 1 is not the expensive one. Run wall times (100 synthetic / 40 real images): `M` 0.01 539 s / 179 s, `H` 0.2 981 s / 405 s, `H` 0.36 631 s / 279 s, `L` 0.01 453 s / 178 s; `H` without, all 15 conditions, 569 s / 228 s.

**At the phone wallpaper size, `M`'s fine grid does not read a 75 % downscale** (0 of 2 synthetic images at 1080 × 2400, while both read at 50 % and `H` with either grid read both at 75 % and 50 %). The nearest factor, 0.7472, is 0.37 % off, which moves the tile grid by up to about 4 pixels at the edges of a 2,400-pixel image, more than half a chip (`c / 2 = 2`); at 512 pixels it is under 1 pixel. Without synchronization the step must shrink with the image (about `c / W`: roughly 0.002, 350 factors, at 2,400 pixels), so the cost and the bound grow with the size too. The synchronization of `H` removes this dependence.

## Decision: no level includes the scale search by default

The default level `L` cannot use it: its single-pixel chips do not survive a resampling, so the search would only add hypotheses (`L` with it still read 0 resized images). For `M` and `H` the search is an option of the detector (`LevelDetector::with_scales`, `--level X --scale-search STEP`), recommended as step 0.36 for `H` and step 0.01 for `M` at about 512 pixels. It is not made part of either level, for these reasons:

1. **The guarantee of a level would change for every image.** A level's bound is what every pass of that level reports. With the search, `H`'s bound rises from 6.2 · 10⁻⁵ to 1.9 · 10⁻⁴ (step 0.36) or 3.1 · 10⁻⁴ (step 0.2), and `M`'s from 1.5 · 10⁻⁵ to 1.1 · 10⁻³, whether or not the image was resized; `M`'s run showed one unmarked image detected at that rate. Detection without knowing the level would pay the sum.
2. **The time grows by 7 to 80 times**, to half a minute or more per image at phone sizes on one core, for every image, including the far more common ones that were not resized.
3. **`M`'s grid does not hold at phone sizes** (above): a fixed step reads 75 % at 512 pixels and not at 2,400, and a step that holds there would cost five times more again.
4. **What a default change must show was not shown.** The levels' guarantees were measured on the 15 standard conditions and the geometric, perspective, flip and periodic sets. With the search, only the untransformed control was compared trial by trial (nothing lost); one resized marked image already became `unknown` through an extra pass. Rerunning all those sets under `H` with the search would take about 7 times the hours they took.
5. **Nothing is lost by keeping it an option.** The search is a policy of the detector, not of the embedding: images embedded at `M` or `H` today can be read with the search later. A reader that expects resized images (for example after a share through a service that resizes) can turn it on and report the larger bound with its p-value.

What would change the decision: a cheaper way for `H` to reach the downscales, such as widening the synchronization's scale range below 0.8 (no extra factors, so no extra hypotheses, but the JPEG grid of 16 pixels then falls inside the lattice search at `c = 4`), or a two-stage reader that runs the level and, only when nothing passes, the search, with the p-value of both stages; and the full condition sets rerun with whichever is chosen.

## What was not verified

- The 15 standard conditions, the geometric, perspective, flip and periodic sets with the search on (only none, 75 % and 50 % as is were run).
- Downscales by other filters (Lanczos, area averaging as phones and services use), factors other than 75 % and 50 %, upscales, and a downscale followed by JPEG, which is the usual case after sharing.
- Real images at phone sizes, and more than 2 synthetic images there; the phone-size times come from 2 images, 2 trials at a time.
- The p-value at a pass (10⁻⁴ to 10⁻³ here) cannot be checked by these counts, as in the p-value report; the observed `M` false positive is consistent with the model but is one event.
- Step 0.36 for `H` puts the residual scale near the edges of the synchronization's range (1.17 at 75 %, 1.22 at 50 %); scales just outside `[0.33, 1.25]` and residuals at the edge were not probed.
- The decoder line of `summary.md` under level `H` counts `(1 + K)` maps per factor, not `(2 + K)` with the homography (an existing undercount, left unchanged so that `H`'s outputs stay byte for byte); the level line and `LevelDetector::hypotheses` count it.

## Tests

Three new tests: `levels_read_a_halved_image_only_with_the_scale_search` (`M` with a fine grid and `H` with step 0.2 read a halved image that the level alone does not; it fails if the search is removed from either), `level_scale_search_counts_its_hypotheses` (the bound and hypotheses multiply by the number of factors, the p-value sums `N_t · 2⁻³²` over every decodable hypothesis, the factor 1 alone equals the level, no unmarked image is detected) and, in the harness, `harness_scale_search_under_a_level_is_the_level_detector` (the harness path equals `LevelDetector::detect` with the scales); `the_default_run_is_level_l_and_legacy_is_explicit` now also checks that `--scale-search` is accepted with `--level` and still unsets the default level without it. `cargo test --release` passes for the workspace.

## Commands

```
cargo build --release
E=./target/release/rakkan-eval
DELAY=30 datasets/wallpaper-pd-cc0/fetch.sh            # rerun after 429 answers
for d in "--synthetic 100" "--images datasets/wallpaper-pd-cc0/png"; do
  $E $d --level M --scale-search 0.01 --p-value --out runs/M-s0.01
  $E $d --level H --scale-search 0.2 --p-value --out runs/H-s0.2
  $E $d --level H --scale-search 0.36 --p-value --out runs/H-s0.36
  $E $d --level L --scale-search 0.01 --p-value --out runs/L-s0.01
  $E $d --level M --p-value --out runs/M
  $E $d --level H --p-value --out runs/H
done
$E --synthetic 2 --fit 1080x2400 --level H --scale-search 0.36 --out runs/phone-H-s0.36   # also H, H 0.2, M 0.01
```

(Each pair of runs went to its own directory.) Rust 1.97.1, `Cargo.lock` unchanged (`81f0a3a2…`), 4 threads, Intel Xeon @ 2.10 GHz. Raw output is not committed; the commands regenerate it, apart from `detect_ms`.
