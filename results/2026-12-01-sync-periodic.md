# Synchronization on periodic images (2026-12-01)

> **Note (2026-12-01): level `H` now includes the homography from windows** (`2026-12-01-perspective.md`): at most 4,096 hypotheses and a fair-coin bound of 6.2 · 10⁻⁵ per image instead of 3,072 and 4.6 · 10⁻⁵. The `H` numbers below were measured before that change and were not repeated; `--level H` now runs with the windows, and the earlier `H` is the explicit flags `--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015`.

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are.

**The lattice estimate failed on periodic images because the image's own autocorrelation peaks were 30 to 60 times higher than the tile's; whitening the power spectrum before the autocorrelation, and dropping estimated maps that score below 0.015, fixes most of it without more hypotheses.** At level `H` (`A = 4`, `c = 4`, luma, `wiener`, parity code with 1 corrected bit, `K = 2`), on 48 procedural periodic textures under the geometric conditions, the applied map was among the estimates in 154 of 1,056 distorted trials before and 966 after, and the mark was read in 168 before and 754 after. On the five `texture` images of the real set (four textiles and a macro of flower buds), after rotations and the aspect change, the map was found in 42 of 90 trials before and 63 after, and the mark read in 31 before and 53 after. The other 35 real images read 3 of those trials fewer (603 → 600 of 630), all real images over every geometric condition 21 more (852 → 873 of 960), and the synthetic images one fewer (2,387 → 2,386 of 2,400). No unmarked image was detected after the change in any run, and the maps searched per unmarked trial fell, from 2.37 to 1.23 on real images and from 1.90 to 1.47 on synthetic ones, so the fair-coin false-positive estimate fell too. A texture whose period equals the tile's (32 pixels at `c = 4`) still cannot be read, even undistorted: it folds into the tile means, and no estimate separates them. Level `H` now uses both changes; `Sync::default()` and every default output are unchanged.

**Question.** The synchronization of `docs/poc-algorithm.md`, section 15, estimates the linear map from the peaks of the autocorrelation of the `wiener`-filtered plane. `2026-12-01-sync.md` found it failing on textile images (the map found in 46 of 90 trials at `A = 4`, read in 29). Why, measured by the peak heights, and what countermeasure reads periodic images without adding false positives?

## Result in short

- **Cause.** The mark adds little to the normalized autocorrelation at the tile's lags, and a periodic image's own peaks in the searched annulus (lengths 0.8–1.25 times the tile period) are far higher. Median over the trials of each kind, at `A = 4`, the peak at the true tile lags of the marked image minus that of the unmarked image (the mark's share), and the highest annulus peak of the unmarked image:

  | Images | Mark's share at the tile lags | Image's own highest peak | Ratio | Map found (geometric trials) |
  |---|---|---|---|---|
  | periodic textures, checks | 0.011 | 0.986 | 64 | 44 of 352 |
  | periodic textures, stripes | 0.010 | 0.971 | 30 | 64 of 352 |
  | periodic textures, weave | 0.018 | 0.942 | 51 | 46 of 352 |
  | real, `texture` (16–20) | 0.071 | 0.070 | 2.2 | 44 of 110 |
  | real, the 35 others, by kind | 0.16–0.62 | 0.04–0.17 | 0.08–0.31 | 90–96 of 110 per kind |

  The ratio identifies the periodic images of the real set: it is above 1 for the four textiles 16–19 (1.6, 2.2, 3.6 and 2.9) and for 21-dark (a log pile, 1.4), and 0.03–0.58 for every other image, including 20-texture (dried flower buds, 0.11). The estimate then builds its candidates from the image's lattice: before the change, the true map was among all refined maps (before the score floor and the limit `K`) in only 167 of the 1,056 periodic trials where 154 were kept, so keeping more candidates could not have helped.
- **Countermeasure** (section 15 of the spec, "Periodic content"). (1) Whitening: each bin of the power spectrum is replaced by its ratio to the mean power of the ring of bins around it (out to 6 bins, without its own 3 × 3), minus 3, clamped to `[0, 20]`, before the inverse transform. A texture's few strong lines then weigh no more than the tile's many weaker ones, and the background weighs 0. (2) A score floor of 0.015 for estimated maps: after whitening, maps from noise score about 0.01.
- **Before and after, level `H`.** Read with the right ID at `τ = 0`; maps are `1 + n` per unmarked trial.

  | Set, conditions | Read before | Read after | Wrong ID | False positives (unmarked trials) | Maps per unmarked trial, before → after |
  |---|---|---|---|---|---|
  | Periodic textures (48), geometric | 249 of 1,152 | 835 | 0 | 0 of 1,152 | 2.455 → 2.375 |
  | Periodic textures (48), standard | 517 of 720 | 517 | 0 | 0 of 720 | 2.540 → 2.432 |
  | Real (40), geometric | 852 of 960 | 873 | 0 | 0 of 960 | 2.366 → 1.228 |
  | Real (40), standard | 507 of 600 | 507 | 0 | 0 of 600 | 2.358 → 1.548 |
  | Synthetic (100), geometric | 2,387 of 2,400 | 2,386 | 0 | 0 of 2,400 | 1.900 → 1.466 |
  | Synthetic (100), standard | 1,300 of 1,500 | 1,300 | 0 | 0 of 1,500 | 1.927 → 1.709 |

  The hypotheses per image are still at most `(1 + K) · 1,024` = 3,072, and the fair-coin bound of `H` (4.6 · 10⁻⁵ per image) is unchanged; the expected exposure, which follows the mean number of maps, fell by 3–48 %.
- **The score floor is needed.** Whitening alone (without the floor) read the same on real images but searched 2.65 maps per unmarked real trial instead of 2.37, and one unmarked real image was detected: 34-space after a rotation by −5° and JPEG 75, under a map estimated from noise (score 0.0106, determinant 0.64), with 1 corrected bit and `Z_min` 0.039. The fair-coin expectation of that run was about 0.035 events, so one event is unusual but not impossible. The floor removes that map and 86 % of the maps whitening gave unmarked real trials.
- **What remains.** Under the found map a periodic texture can still fold partly into the tile means and spoil the bits: on the periodic set the map was found in 966 trials and the mark read in 754. Textures with the tile's period (32 pixels, and 33) read 0 and 19 of 66 even with the map, and their undistorted controls 0 and 2 of 6.

## Method

### Diagnosis

`rakkan-eval --sync-diagnose` records, for every trial, from the estimate's own autocorrelation (`rakkan_detect::lattices`, the steps 1–3 of the estimate exposed for diagnosis): the autocorrelation peaks next to `8c · M e₁` and `8c · M e₂` for the true map `M` (the attack map, or the identity for the controls and unmarked trials), the score of `M`, the 8 annulus peaks the coarse bases come from, the rank of the first one at the true tile lags, and the rank of `M` among all refined maps. The mark's share is the tile-lag value of a marked trial minus that of the unmarked trial of the same image and condition. It needs no change to the detection.

### Periodic textures

`rakkan-eval --periodic N` generates `N` textures of 512 × 512 (image seed `0x5eed5`): kind `i mod 3` (stripes, checks, plain weave), period `PERIODS[(i / 3) mod 16]` in pixels, that is 32, 30, 34, 28, 36, 26, 40, 31, 33, 8, 12, 16, 20, 24, 48 and 64 (the tile period 32 of `c = 4` and its neighbours inside the range 26–40, the tile period 8 of `c = 1`, and others); turned by an angle drawn from ±20° (0 for every fourth period); two random colours; edges of random sharpness (tanh of the sine); the weave's two thread periods in a ratio of 1 to 1.15; a grain of ±3 levels. 48 images cover each kind at each period once. No real image was added; the real set is `datasets/wallpaper-pd-cc0`, whose periodic images are identified above.

### Countermeasures tried

| Countermeasure | Result on the periodic set (map found / read, of 1,056 distorted trials) | Exposure | Adopted |
|---|---|---|---|
| None (level `H` before) | 154 / 168 | 2.455 maps per unmarked trial | — |
| More candidates (`K > 2`), no relative floor | at most 167 found (the true map's rank among all refined maps) | `1 + n` grows with `K` | no |
| Keyed ranking (a partial decode under each candidate) | not run: every map whose bits are looked at is searched, so it is a larger `K` with the same exposure | as above | no |
| Narrower scale range | not run: textures with periods within a few percent of `8c` stay, and rotations with an aspect change of 1.1 need the range | — | no |
| Whitening, ratio to the box mean, clamp to 4 (bins near ratio 1 kept) | 1 / 69: every background bin weighs about 1, and the million bins of the padded spectrum bury the tile's lines (peaks about 0.004) | 2.47 | no |
| Whitening, ratio to the ring, minus 3, clamp to 20 | 966 / 754 | 2.459 | yes |
| Whitening, ratio to the ring, minus 2, clamp to 50 | 961 / 748 | 2.474 | no (no better) |
| The adopted whitening and score floor 0.015 | 966 / 754 | 2.375 | yes (level `H`) |

The floor was chosen from the score distributions of the real-image and periodic runs with whitening: at 0.015 no true map (within 0.005 of the applied one) of either run scored below it (lowest 0.017 on real images), and it removed 1,367 of 1,586 maps of unmarked real trials. It was then checked on the synthetic images, which were not used to choose it: there no true map scored below 0.094, and 2,812 of 3,930 maps of unmarked trials scored below 0.015.

## Real images, level `H`, geometric conditions

Rotations by ±1°, ±3°, ±5°, ±10° and the aspect change 1.1, each with and without JPEG 75 (18 conditions; the keystones are counted separately because the estimate is a weighted average there, not the map at the centre). Map found (within 0.005 of the applied map) and read, before → after:

| Kind | Map found, of 90 | Read, of 90 |
|---|---|---|
| texture | 42 → 63 | 31 → 53 |
| landscape | 90 → 86 | 83 → 82 |
| sky | 88 → 90 | 80 → 78 |
| gradient, night, illustration, dark | 90 → 90 each | 90, 90, 90, 86 → the same |
| space | 90 → 89 | 84 → 84 |

All 24 conditions together (keystones and controls included): 852 → 873 of 960; per condition, rotations ±1° to ±10° read 35–39 of 40 after (33–38 before), rotation with JPEG 75 34–37 (33–38), aspect 1.1 38 (36), with JPEG 75 37 (36), keystone 2 % 36 and 35 with JPEG 75 (36 and 35), keystone 4 % 33 and 36 with JPEG 75 (35 and 32). The landscape and sky losses are maps found before and not after; they were not examined further.

## Periodic textures, level `H`, geometric conditions, by period

Each period has 3 images (stripes, checks, weave); distorted trials 66 per period, controls (none and JPEG 75) 6.

| Period | Controls read (of 6) | Map found, before / after (of 66) | Read, before / after (of 66) | Maps per unmarked trial, before / after |
|---|---|---|---|---|
| 8 | 6 | 2 / 65 | 6 / 44 | 2.75 / 2.29 |
| 12 | 6 | 44 / 63 | 44 / 64 | 3.00 / 2.50 |
| 16 | 6 | 22 / 65 | 26 / 66 | 3.00 / 2.35 |
| 20 | 6 | 0 / 65 | 2 / 37 | 2.72 / 2.35 |
| 24 | 4 | 0 / 61 | 4 / 42 | 2.86 / 2.51 |
| 26 | 6 | 22 / 65 | 26 / 62 | 2.71 / 2.54 |
| 28 | 6 | 0 / 62 | 6 / 62 | 2.92 / 2.51 |
| 30 | 6 | 0 / 66 | 6 / 64 | 2.31 / 2.47 |
| 31 | 6 | 22 / 66 | 25 / 63 | 2.31 / 2.21 |
| 32 | 0 | 42 / 61 | 0 / 0 | 2.08 / 2.40 |
| 33 | 2 | 0 / 60 | 0 / 19 | 2.14 / 2.33 |
| 34 | 6 | 0 / 51 | 6 / 52 | 2.25 / 2.29 |
| 36 | 6 | 0 / 59 | 2 / 33 | 2.39 / 2.49 |
| 40 | 4 | 0 / 44 | 5 / 43 | 2.50 / 2.15 |
| 48 | 5 | 0 / 63 | 4 / 42 | 1.67 / 2.29 |
| 64 | 6 | 0 / 50 | 6 / 61 | 1.68 / 2.31 |
| all | 81 of 96 | 154 / 966 | 168 / 754 | 2.455 / 2.375 |

By kind, after: checks found 333 and read 298 of 352, stripes 332 and 238, weave 301 and 218. The controls do not depend on the estimate (the identity is always searched) and read the same before and after. Where the map is found and the mark not read, the texture's residue in the tile means is the likely cause (it is total at period 32); this was not examined image by image.

Under the standard conditions (crops, resizes, JPEG) the periodic set read 517 of 720 before and after, cell for cell.

## Unmarked trials and the false-positive estimate

The estimate still does not look at the key or the ID, so under the fair-coin model of section 6 the exposure follows the number of maps searched: about `(1 + n̄) · 1,024 · 65 · 2⁻³²` per image.

| Run (level `H`) | Unmarked trials | `1 + n̄` before → after | Expected (fair coins), after | Observed after | Head matches / decodable hypotheses, after (fair coins) |
|---|---|---|---|---|---|
| Real, standard | 600 | 2.358 → 1.548 | 0.014 | 0 | 8 / 951,296 (14.5) |
| Real, geometric | 960 | 2.366 → 1.228 | 0.018 | 0 | 17 / 1,207,296 (18.4) |
| Synthetic, standard | 1,500 | 1.927 → 1.709 | 0.040 | 0 | 47 / 2,623,488 (40.0) |
| Synthetic, geometric | 2,400 | 1.900 → 1.466 | 0.055 | 0 | 38 / 3,602,426 (55.0) |
| Periodic, standard | 720 | 2.540 → 2.432 | 0.027 | 0 | 58 / 1,793,024 (27.4) |
| Periodic, geometric | 1,152 | 2.455 → 2.375 | 0.042 | 0 | 55 / 2,801,664 (42.8) |

- The head-match proxy (the 16 parity bits agreeing with the ID and CRC as read, `2⁻¹⁶` for fair coins) stays at or below the fair-coin count on the real images and near it on the synthetic ones (47 against 40, about one standard deviation).
- **On periodic textures it exceeds the fair-coin count, before and after**: 75 against 44.2 before and 55 against 42.8 after under the geometric conditions; 8 against 28.6 before and 58 against 27.4 after under the standard ones. The matches are concentrated in a few images (after, standard: 28 in checks-p28-a-18.3 and 24 in checks-p12-a-10.0 of 58; before, geometric: 48 in checks-p12-a-10.0 of 75). Under a map that aligns a texture's own lattice with the tile, the bits read are a fixed function of the texture, so the trials of one image are not independent and the same hypothesis matches in many conditions. The fair-coin estimate per image then holds only if the bits of different textures behave like independent draws, which these runs do not show. No full pass occurred.
- 0 events bound the rate only at `3 / n` per configuration (0.13–0.5 %).

## Effect on level `H` (and `results/2026-12-01-levels.md`)

`LevelDetector::new(Level::H)` now sets the whitening and the floor; `--level H` stands for `--sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015` besides its other flags. With the commands of the levels report:

| Run | Before | After |
|---|---|---|
| `H`, standard, real / synthetic | 507 / 1,300 | 507 / 1,300 (every cell the same) |
| `H`, geometric, real / synthetic | 852 / 2,387 | 873 / 2,386 |
| `H`, flips, real / synthetic | 375 / 1,122 | 373 / 1,121 (random 30 %: 34 → 33; 75 % removed: 25 → 24 real, 97 → 96 synthetic) |
| `--any-level`, `L`, real / synthetic | 113 / 300 | 113 / 300 |
| `--any-level`, `M`, real / synthetic | 457 / 1,299 | 456 / 1,299 |
| `--any-level`, `H` geometric, real / synthetic | 852 / 2,387 | 873 / 2,386 (every decision the same as `H` alone) |
| Mean maps per unmarked trial, `H` real / synthetic | 2.358 / 1.927 | 1.548 / 1.709 |

No wrong ID, no marked `unknown`, and no unmarked detection in any of these runs. The `M` loss under `--any-level` is the image the levels report noted as read only by the pooled detector (34-space, assisted 50 % resize, read under an estimated map near the identity); the pooled detector now reads exactly what the level's own detector reads. The levels report is updated with these numbers.

## Run

- Commands (from this directory):

  ```
  cargo build --release --locked
  DELAY=25 datasets/wallpaper-pd-cc0/fetch.sh
  OLDH="--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2"  # level H before
  ./target/release/rakkan-eval --periodic 48 $OLDH --geometric --out runs/per-H-geo-old
  ./target/release/rakkan-eval --periodic 48 $OLDH --out runs/per-H-old
  ./target/release/rakkan-eval --periodic 48 --level H --geometric --sync-diagnose --out runs/per-H-geo-new
  ./target/release/rakkan-eval --periodic 48 --level H --out runs/per-H-new
  for set in "real:--images datasets/wallpaper-pd-cc0/png" "syn:--synthetic 100"; do
    ./target/release/rakkan-eval ${set#*:} $OLDH --geometric --sync-diagnose --out runs/${set%%:*}-H-geo
    ./target/release/rakkan-eval ${set#*:} $OLDH --geometric --sync-whiten 6,3,20 --sync-diagnose --out runs/${set%%:*}-H-geo-w
    for r in "H:--level H" "H-geo:--level H --geometric --sync-diagnose" "H-flips:--level H --flips" \
             "any-L:--level L --any-level" "any-M:--level M --any-level" "any-H-geo:--level H --any-level --geometric"; do
      ./target/release/rakkan-eval ${set#*:} ${r#*:} --out runs/${set%%:*}-new-${r%%:*}
    done
  done
  # the whitening variants of the table: --periodic 48 $OLDH --geometric --sync-diagnose --sync-whiten R,F,C
  ```

  Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4). The "before" runs of the real and synthetic images and the whitening variants were made with `--level H` before it changed, that is with the flags of `$OLDH`; for the periodic set, `$OLDH` with the final binary gave the same trials as that earlier `--level H` (2,304 trials, apart from the detection times and the diagnosis fields).
- PoC source: commit `4fe7e5e` plus the changes of this report. The final runs used a binary with SHA-256 `23f5de0e…d28b`. Environment: Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `81f0a3a2…6225`. No dependency was added; `rakkan-detect` still depends only on `rakkan-format`.
- Images: `fetch.sh` with `DELAY=25` reported all 40 downloads and prepared PNGs equal to their recorded SHA-256; Commons answered 429 several times and `curl` retried. The first periodic runs started while it was still downloading; no run read the image directory while it was being written.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives `summary.md` `537bbcea…31ba` and `trials.jsonl` `439e0b9a…8b48`. `Sync::default()` has no whitening and a floor of 0, which is the earlier rule (the relative floor is never below 0), so `--sync K` without the new flags runs the estimate of `2026-12-01-sync.md`; the summary prints the new lines only when the options are used.
- Tests: the 68 earlier tests pass, with 4 new ones (72, `cargo test --release --locked`): `whitening_finds_the_tile_under_periodic_content` (a check pattern of period 15 against a tile period of 16 hides a 3° rotation from the plain estimate; the whitened estimate finds it and the mark is read), `whitening_weights_lines_by_their_ratio_to_the_ring`, `score_floor_drops_the_maps_of_noise` and `periodic_textures_repeat_with_their_period`. Three deliberate breaks were each caught: dropping the clamp at the cap (the weights test), skipping the whitening (the periodic-content test) and shrinking the ring to the 3 × 3 (both).
- Wall time of the final runs: periodic 82–353 s, real 75–443 s, synthetic 126–790 s. No run failed or was aborted.

## What this run does not show

- Real periodic images beyond the four textiles (and one log pile) of the set; no real image was added. The synthetic textures are idealized (sharp sines, one lattice, uniform contrast), and wallpapers with weaker or several superposed periodicities were not tried.
- Why the map, once found, still did not read in about a fifth of the periodic trials, image by image; nor why 4 landscape and 2 sky trials lost the map.
- The parameters were tuned on the periodic and real runs (the ring radius, floor and cap on two variants each; the score floor from the same runs) and checked only on the synthetic set. Other chip sizes than 4, the blue channel, `K` other than 2 and the scale search with whitening were not run.
- A false-positive rate near the estimates, and whether the bits of different periodic textures under their own lattices behave like independent draws (the head-match proxy above suggests the trials of one texture do not).
- Other platforms; the whitening adds `+`, `−`, `×`, `÷` in a fixed order and no new math-library call, so the determinism note of section 15 is unchanged.
