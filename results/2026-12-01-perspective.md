# Perspective by a homography from windows (2026-12-01)

**A homography fitted to lattice estimates from a 3 × 3 grid of windows reads perspective that the affine synchronization misses, loses no read anywhere, and detected no unmarked image; level `H` now includes it.** At level `H` (`A = 4`, `c = 4`, luma, `wiener`, parity code with 1 corrected bit, `K = 2`, whitening and score floor), under keystones from 2 to 12 % along either axis with and without JPEG 75, the read trials rose from 1,248 to 1,594 of 1,600 on the 100 synthetic images, from 314 to 502 of 768 on the 48 periodic textures, and from 479 to 535 of 640 on the 40 real images (keystone 4 %, the condition of the issue: 33 → 35 of 40; 12 %: 24 → 27; left edge 8 % with JPEG 75: 18 → 32). Under the geometric and standard conditions it read 1 to 26 trials more per run, and in no run did a trial read without the windows fail to read with them. No unmarked image was detected in any of the 10,340 unmarked trials of these runs, with or without the windows. The cost: one more map, so at most 4,096 hypotheses per image instead of 3,072 and a fair-coin bound of 6.2 · 10⁻⁵ per image instead of 4.6 · 10⁻⁵; the mean number of maps searched per unmarked trial rose by 0 % on real images (no homography was fitted on any unmarked real trial), 1.4–4.1 % on synthetic images and 18–24 % on periodic textures, whose own lattice fits a homography in half the windows; and detection takes 3 to 3.6 times as long (median about 1.0 s against 0.28 s per trial on a 512-pixel image, with 4 trials in parallel). The p-values stay calibrated: at every `α` the count of unmarked trials with `p ≤ α` moved by at most 2 with the windows. The default, level `L`, is unchanged byte for byte.

**Question.** The synchronization of section 15 fits one affine map to the whole image, so a keystone (perspective) is only approximated; level `H` read 33 of 40 real images at a 4 % keystone. Does a homography fitted to lattice estimates from several windows read stronger perspective, at what cost in hypotheses and false positives, without losing what the affine synchronization reads, also on periodic images? And should level `H` include it?

The images, IDs and the detector code apart from the windows are those of `2026-12-01-levels.md` and `2026-12-01-sync-periodic.md`. Raw output is not committed; the commands below regenerate it.

## Method (spec section 15, "PoC choice: a homography from windows")

`Sync::windows = N` (harness `--sync-windows N`; off in `Sync::default()`, `N = 3` in level `H` since this report): the lattice is estimated in an `N × N` grid of half-overlapping windows; in each window the refined map nearest to the whole plane's best map is kept; a homography `x ↦ A x / (1 + gᵀ x)` is fitted to the local maps as Jacobians (Gauss–Newton, score-weighted); it is accepted with at least 3 windows, an RMS residual of at most 0.01 and `√det A` in range; the phase search then also runs on the plane resampled under it. The fit does not look at the key or the ID.

Conditions (`--perspective`): none, JPEG 75, keystones with the top edge 2, 4, 6, 8 and 12 % shorter and with the left edge 4 and 8 % shorter, each also followed by JPEG 75 (4:2:0). Also the geometric conditions of `--geometric` (rotations, aspect 1.1, keystones 2 and 4 %, each with and without JPEG 75) and the standard ones (crops, resizes, JPEG). "`H`" below is level `H` before this report (affine synchronization only), "`H` + windows" is `H` with `--sync-windows 3`, which is level `H` now. Read means detected with the right ID at `τ = 0`.

## Perspective conditions

| Condition | Synthetic (of 100) `H` → `H` + windows | Periodic (of 48) | Real (of 40) |
|---|---|---|---|
| none | 100 → 100 | 41 → 41 | 40 → 40 |
| JPEG 75 | 100 → 100 | 40 → 40 | 40 → 40 |
| keystone 2 % | 100 → 100 | 37 → 38 | 36 → 36 |
| keystone 4 % | 95 → 100 | 25 → 33 | 33 → 35 |
| keystone 6 % | 71 → 100 | 11 → 31 | 31 → 35 |
| keystone 8 % | 82 → 100 | 13 → 30 | 29 → 33 |
| keystone 12 % | 79 → 96 | 5 → 25 | 24 → 27 |
| left keystone 4 % | 93 → 100 | 28 → 35 | 30 → 36 |
| left keystone 8 % | 84 → 100 | 10 → 30 | 24 → 30 |
| keystone 2 % + JPEG 75 | 100 → 100 | 37 → 37 | 35 → 35 |
| keystone 4 % + JPEG 75 | 91 → 99 | 23 → 30 | 36 → 37 |
| keystone 6 % + JPEG 75 | 37 → 100 | 4 → 27 | 28 → 31 |
| keystone 8 % + JPEG 75 | 58 → 100 | 10 → 27 | 27 → 31 |
| keystone 12 % + JPEG 75 | 26 → 100 | 2 → 21 | 20 → 24 |
| left keystone 4 % + JPEG 75 | 90 → 99 | 24 → 32 | 28 → 33 |
| left keystone 8 % + JPEG 75 | 42 → 100 | 4 → 25 | 18 → 32 |
| all 16 conditions | 1,248 → 1,594 of 1,600 | 314 → 502 of 768 | 479 → 535 of 640 |

- No wrong ID and no marked `unknown` in any run. Every trial read by `H` was also read by `H` + windows (checked trial by trial); the gains are 346, 188 and 56 trials.
- The synthetic numbers reproduce the earlier partial run of this report exactly.
- **What the real images still miss.** Over the 14 distorted conditions with the windows, the five `texture` images (four textiles and a macro of flower buds) fail 52 of their 70 trials, and a homography was fitted in only 15 of them; the other kinds fail 1–16 of 70 (landscape 12, sky 9, dark 16, space 12, gradient 1, night 1, illustration 2). The windows inherit the limits of the lattice estimate on periodic content (`2026-12-01-sync-periodic.md`): a window of 256 pixels holds fewer periods of the tile, and in a textile it is dominated by the texture's own lattice.
- **Periodic textures** gain the most in relative terms, but still read only 25–35 of 48 at keystones of 4 % and more; textures with the tile's period (32 pixels) cannot be read even undistorted (`2026-12-01-sync-periodic.md`).

## No regression under the geometric and standard conditions

| Set, conditions | `H` | `H` + windows | Lost / gained trials |
|---|---|---|---|
| Synthetic (100), geometric (24) | 2,386 of 2,400 | 2,399 | 0 / 13 (keystone 4 % 95 → 100, with JPEG 75 91 → 99) |
| Synthetic, standard (15) | 1,300 of 1,500 | 1,300 | 0 / 0 |
| Periodic (48), geometric | 835 of 1,152 | 861 | 0 / 26 (rotations ±5° 35, 34 → 37, 36; ±10° 37 → 38; aspect 36 → 39; keystone 2 % 37 → 38; 4 % 25 → 33, with JPEG 75 23 → 30; aspect with JPEG 75 36 → 37) |
| Periodic, standard | 517 of 720 | 518 | 0 / 1 (assisted 50 % resize) |
| Real (40), geometric | 873 of 960 | 877 | 0 / 4 (rotation +5° 36 → 37, keystone 4 % 33 → 35, with JPEG 75 36 → 37) |
| Real, standard | 507 of 600 | 507 | 0 / 0 (every cell the same) |

The `H` columns equal those of `2026-12-01-levels.md` and `2026-12-01-sync-periodic.md` (real 873 and 507, synthetic 2,386 and 1,300, periodic 835 and 517). The whitening and the score floor of `2026-12-01-sync-periodic.md` apply in every window, and the window keeps the local map nearest the whole plane's best map, so a window does not switch to the texture's own lattice when the whole plane did not; on the periodic set the windows changed no read for the worse.

## Unmarked trials, false positives and the p-value

Under the fair-coin model of section 6 the exposure follows the number of maps searched: about `(1 + n + h) · 1,024 · 65 · 2⁻³²` per image, with `n ≤ 2` the estimated maps and `h` 1 when a homography is fitted and searched. The fit does not look at the key or the ID, so the model is unchanged. `1 + n + h` is measured as the decodable hypotheses per unmarked trial divided by 1,024 (every searched map gave 1,024 decodable hypotheses on these images, checked: all counts are multiples of 1,024 except in 3 of the 2,400 synthetic geometric trials, and 2 synthetic standard trials had nothing decodable).

| Run (level `H`) | Unmarked trials | Detected | `1 + n + h`, `H` → + windows | Homography searched (unmarked trials) | Expected passes (fair coins), + windows | Head matches / decodable hypotheses, + windows (fair coins) |
|---|---|---|---|---|---|---|
| Synthetic, perspective | 1,600 | 0 / 0 | 1.478 → 1.499 | 34 | 0.037 | 31 / 2,455,552 (37.5) |
| Synthetic, geometric | 2,400 | 0 / 0 | 1.466 → 1.519 | 128 | 0.057 | 39 / 3,733,498 (57.0) |
| Synthetic, standard | 1,500 | 0 / 0 | 1.708 → 1.778 | 105 | 0.041 | 47 / 2,731,008 (41.7) |
| Periodic, perspective | 768 | 0 / 0 | 2.182 → 2.565 | 294 | 0.031 | 34 / 2,017,280 (30.8) |
| Periodic, geometric | 1,152 | 0 / 0 | 2.375 → 2.898 | 603 | 0.052 | 59 / 3,419,136 (52.2) |
| Periodic, standard | 720 | 0 / 0 | 2.432 → 3.018 | 422 | 0.034 | 60 / 2,225,152 (34.0) |
| Real, perspective | 640 | 0 / 0 | 1.228 → 1.228 | 0 | 0.012 | 9 / 804,864 (12.3) |
| Real, geometric | 960 | 0 / 0 | 1.228 → 1.228 | 0 | 0.018 | 17 / 1,207,296 (18.4) |
| Real, standard | 600 | 0 / 0 | 1.548 → 1.548 | 0 | 0.014 | 8 / 951,296 (14.5) |

- **No unmarked trial was detected** with or without the windows: 0 of 10,340 with them (and 0 of the same 10,340 without), which bounds the rate only at `3 / n`, 0.13–0.5 % per run, far above the fair-coin estimates.
- **Hypotheses.** At most `(2 + K) · 64c²` = 4,096 per image (3,072 before), so level `H`'s fair-coin bound rises from 4.6 · 10⁻⁵ to 6.2 · 10⁻⁵ per image (`4,096 · 65 · 2⁻³²`). The expected exposure, which follows the mean number of maps, rose by 0 % (real), 1.4–4.1 % (synthetic) and 18–24 % (periodic). A homography is fitted on an unmarked image when a lattice is consistent across windows: never on the real images, on 2–7 % of the synthetic trials (mostly a few images with near-periodic content) and on 38–59 % of the periodic ones (the texture's own lattice).
- **Head matches** (the 16 parity bits agreeing with the ID and CRC as read, `2⁻¹⁶` for fair coins) stay at or below the fair-coin count in every run with the windows.
- **p-values** (`--p-value`; `2026-12-01-p-value.md`). Unmarked trials with `p ≤ α` against `α · n`:

  | Run, with the windows (without) | `α` = 0.1 | 0.05 | 0.01 | 0.001 | Smallest unmarked p | Largest p of a detected marked trial |
  |---|---|---|---|---|---|---|
  | Synthetic, perspective | 70 (68) / 160 | 18 (16) / 80 | 12 (12) / 16 | 0 (0) / 1.6 | 4.0 · 10⁻³ | 6.2 · 10⁻⁵ |
  | Synthetic, geometric | 118 (116) / 240 | 38 (36) / 120 | **27 (27)** / 24 | 1 (1) / 2.4 | 1.4 · 10⁻⁴ | 6.2 · 10⁻⁵ |
  | Synthetic, standard | 68 (67) / 150 | 30 (29) / 75 | 12 (12) / 15 | 0 (0) / 1.5 | 1.3 · 10⁻³ | 4.6 · 10⁻⁵ |
  | Periodic, perspective | 17 (18) / 77 | 9 (9) / 38 | 5 (5) / 7.7 | **1 (1)** / 0.77 | 2.8 · 10⁻⁴ | 6.2 · 10⁻⁵ |
  | Periodic, geometric | 20 (20) / 115 | 13 (13) / 58 | 8 (8) / 11.5 | 0 (0) / 1.2 | 4.0 · 10⁻³ | 6.2 · 10⁻⁵ |
  | Periodic, standard | 8 (9) / 72 | 5 (4) / 36 | 0 (0) / 7.2 | 0 (0) / 0.7 | 2.0 · 10⁻² | 6.2 · 10⁻⁵ |
  | Real, perspective | 34 (34) / 64 | 6 (6) / 32 | 5 (5) / 6.4 | **1 (1)** / 0.64 | 4.3 · 10⁻⁴ | 6.2 · 10⁻⁵ |
  | Real, geometric | 61 (61) / 96 | 10 (10) / 48 | 5 (5) / 9.6 | 0 (0) / 0.96 | 1.3 · 10⁻³ | 6.2 · 10⁻⁵ |
  | Real, standard | 31 (31) / 60 | 12 (12) / 30 | 5 (5) / 6 | 0 (0) / 0.6 | 9.9 · 10⁻³ | 4.6 · 10⁻⁵ |

  The three counts above `α · n` (bold) are the same with and without the windows and within one binomial standard deviation (27 against 24 with a standard deviation of 4.9; 1 against 0.64 and 0.77). The windows moved no count by more than 2, so the p-value is not found too small with them. The largest p-value of a detected marked trial rises from 4.6 · 10⁻⁵ to 6.2 · 10⁻⁵, the cost of the extra map.
- **Near misses come in clusters.** Per hypothesis, the syndrome weights of unmarked hypotheses follow `B(32, 1/2)` within the ratios of the earlier reports, except on synthetic geometric trials, where the weight ≤ 5 count is 454 against 204 expected without the windows and 561 against 211 with them. The 107 added come from 12 trials of 6 images (32 in one trial), that is from neighbouring phases under one map reading nearly the same bits; those trials' p-values are 0.04 to 0.23. The p-value's union bound allows such dependence.

## Considered and not adopted: skipping a homography that repeats a searched map

On periodic textures the homography is fitted on half the unmarked trials, mostly from the texture's own lattice, where it is nearly the affine map already searched. A rule that skipped the homography when, at the corners of the image, it lay within a quarter chip (`c / 4` pixels) of the identity or an estimated map lowered the mean maps per unmarked periodic trial from 3.018 to 2.674 (standard) and from 2.898 to 2.720 (geometric), but read 9 fewer periodic geometric trials (852 against 861: rotations by ±5° and ±10° and the aspect change on four images) and 1 fewer standard trial. There the homography lay within a quarter chip of an estimated affine map and only the homography read: on these low-margin images a sub-pixel difference decides. It saves 6–11 % of the expected exposure on periodic images and nothing on the 4,096-hypothesis bound, so it was not adopted.

## Level `H` includes the windows (decided here, 2026-12-01)

`LevelDetector::new(Level::H)` now sets `windows: 3` (`Level::sync_windows`), and `--level H` stands for `--sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015 --sync-windows 3` besides its other flags. Reasons, from the tables above:

- **It reads more and loses nothing**: perspective +346, +188 and +56 trials on synthetic, periodic and real images, the geometric and standard conditions +0 to +26, and no trial lost in any of the 9 comparisons (a trial-by-trial check, not only per cell).
- **No false positive**, and the p-values stay calibrated; the fair-coin bound grows by a third (4.6 → 6.2 · 10⁻⁵ per image), and the mean exposure on real images did not grow at all.
- **Cost**: 3 to 3.6 times the detection time of `H` (the 9 window estimates and one more resample and phase search). `H` is the level chosen for robustness, not speed.

With the windows, level `H` was also run under the chip flips and without knowing the level (`--any-level`):

- **Chip flips** (`--level H --flips`): 376 of 600 real and 1,125 of 1,500 synthetic trials read, against 373 and 1,121 before; the left strip of 40 % negated read 23 and 98 (20 and 95), every other cell the same. Whole positions still follow the bit guarantee: one negated position reads 40 and 100, two 5 and 3 (5 and 2), three 1 and 0; the added synthetic read passed under a homography near the identity at a phase two pixels off the alignment with 1 corrected bit, the mechanism the levels report describes for reads beyond the radius. No wrong ID, and 0 of 140 unmarked trials detected.
- **Without knowing the level** (`--any-level`): with `H` geometric, every decision, marked and unmarked, equals that of `H` alone (877 of 960 real, 2,399 of 2,400 synthetic); `L` and `M` marked images read 113 of 600 and 456 of 600 real, 300 and 1,299 of 1,500 synthetic, as before. The pooled bound becomes `64 + 4,096 · 65` hypothesis-syndromes, 6.20 · 10⁻⁵ per image (4.65 · 10⁻⁵ before), 1.0002 times `H` alone. No unmarked trial was detected (0 of 2,160 real and 5,400 synthetic).

Levels `L` (the default) and `M` are unchanged. The updated numbers of level `H` are in `2026-12-01-levels.md`.

## Run

- Commands (from this directory):

  ```
  cargo build --release --locked
  DELAY=30 datasets/wallpaper-pd-cc0/fetch.sh   # repeated with DELAY=60 and 90, see below
  # "H" (before this report): the binary of commit 116ea79, whose --level H has no windows; with the
  # current binary, the same is --amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity
  # --correct 1 --sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015
  for set in "syn:--synthetic 100" "per:--periodic 48" "real:--images datasets/wallpaper-pd-cc0/png"; do
    for c in "std:" "geo:--geometric" "persp:--perspective"; do
      $OLD_BIN ${set#*:} --level H ${c#*:} --p-value --out runs/${set%%:*}-H-${c%%:*}
      ./target/release/rakkan-eval ${set#*:} --level H ${c#*:} --p-value --out runs/${set%%:*}-new-${c%%:*}
    done
  done
  for set in "syn:--synthetic 100" "real:--images datasets/wallpaper-pd-cc0/png"; do
    for r in "new-flips:--level H --flips" "any-H-geo:--level H --any-level --geometric" \
             "any-L:--level L --any-level" "any-M:--level M --any-level"; do
      ./target/release/rakkan-eval ${set#*:} ${r#*:} --p-value --out runs/${set%%:*}-${r%%:*}
    done
  done
  # the variant that skips duplicates (not adopted) was a temporary change to detect_synced, not kept
  ```

  The synthetic and periodic runs with the windows were made with the binary of commit 116ea79 and `--level H --sync-windows 3`, which is the current `--level H`: the periodic standard run with the current binary gave the same 1,440 trials as that run apart from the detection times, and the same `summary.md` apart from the level's line (now 4,096 hypotheses and 6.199 · 10⁻⁵). The real-image runs with the windows used the current binary. Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4).
- PoC source: commit `116ea79` plus the changes of this report. Environment: Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `81f0a3a2…6225`. No dependency was added; `rakkan-detect` still depends only on `rakkan-format`.
- Images: `fetch.sh` with `DELAY=30` stopped after 15 images when Wikimedia Commons kept answering HTTP 429 beyond `curl`'s retries; after a pause of 5 minutes, `DELAY=60` stopped at 25 the same way; after 10 minutes, `DELAY=90` completed the set (one more 429, retried). The last run reported all 40 downloads and prepared PNGs equal to their recorded SHA-256, and a separate `sha256sum -c` of the 40 PNGs against `manifest.tsv` agreed. No run read the image directory while it was being written.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619` and `images.jsonl` `664c039f…9446`, and `rakkan-eval --images datasets/wallpaper-pd-cc0/png` gives `b46d409c…10dd`, `d16c4c55…56e3` and `df58abd5…ad0f`, as in `2026-12-01-levels.md`. The final binary had SHA-256 `db4e47fc…b052`.
- Tests (`cargo test --release --locked`): the 85 earlier tests pass, two of them updated (`detectors_and_bounds_of_the_levels`: `H` has 4,096 hypotheses, the pooled bound `64 + 4,096 · 65` hypothesis-syndromes; `level_flags_spell_out_the_level`: `--sync-windows 3`), with 1 new one (86): `level_h_synchronization_is_the_measured_one`, which spells out every field of level `H`'s `Sync` and the fit's residual limit, so a change to them fails until it is measured. A deliberate break (level `H` without windows) was caught by two tests. The earlier tests of the windows (the homography's Jacobian, a known homography recovered and read only with the windows, noise not detected with the windows) are unchanged.
- Wall time: synthetic runs 180–1,558 s, periodic 107–968 s, real 99–605 s. No run failed or was aborted, apart from the duplicate-skipping variant's periodic perspective run, which was stopped when that variant was dropped.

## What this run does not show

- **Camera photographs.** The keystones are synthetic homographies of a flat image with bilinear sampling; a photograph adds lens distortion (not a homography), blur, noise, uneven light and moiré from the screen or print, none of which was tried.
- Stronger perspective than 12 %, perspective combined with rotation, other window grids than 3 × 3, other chip sizes than 4, and images larger or smaller than 512 pixels: `2026-12-01-capacity.md` measured level `H` before it took the windows, and was not repeated.
- Why the textile images still fail with the windows, image by image; the per-kind counts above suggest the lattice estimate on periodic content, not the fit.
- A false-positive rate near the estimates: 0 events in 600–2,400 unmarked trials per run bound the rate at 0.13–0.5 %.
- Other platforms. The fit and the resample add `+`, `−`, `×`, `÷`, `sqrt`, `powi(2)`, `abs`, `floor` and `round` in a fixed order and no new transcendental call (no `sin_cos`, `exp` or `hypot`), so the determinism note of section 15 is unchanged; `powi` is not an IEEE 754 operation, but with the constant exponent 2 used here it is expected to compile to one multiplication (not checked in the binary).
