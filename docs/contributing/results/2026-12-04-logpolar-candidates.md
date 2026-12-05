# Rotation-and-scale candidates from the log-polar spectrum (2026-12-04)

> **Removed after this experiment** (2026-12-04): the option `--sync-logpolar` (`Sync::logpolar`) is no longer in the tree; the numbers below were measured at commit `9200db4`, in the development history before this repository.

**An experimental option of the lattice estimate (`Sync::logpolar`, harness `--sync-logpolar`) maps the whitened power spectrum to log-polar coordinates, correlates it (phase only) with the comb of the tile's harmonics, and hands the 4 highest peaks, as rotation-and-scale maps, to the existing refinement, where they compete for the same `K = 2` places. It finds the rotation and scale accurately, but level `H` hardly needs it: within the same budget (at most 4,096 hypotheses, 6.2 · 10⁻⁵ per image) it read 5,717 of the 7,140 marked trials of this report against 5,708 without it. Apart from rotations by 45°, where either variant reads by the rounding of a tie, it gained 8 reads, all on periodic textures with JPEG 75 (8 of the 3,768 marked periodic trials other than 45°, 0.2 %), and lost 1: a real photograph scaled to 70 %. The recommendation is not to include it in level `H`.** Under rotations of ±15° to ±30° and scales of 50 to 120 %, the current `H` already estimates the tile's map on synthetic images (map found in 879 of 880 such trials, 876 read), so its candidates do not miss there; what it does not read is a rotation by exactly 45° (the square lattice is ambiguous by 90°), a scale of 140 % (outside its range), one combination (60 % turned by −20° without JPEG, where a sublattice of the tile outscores the tile) and periodic textures whose map is found but whose bits are spoiled. A new source of candidates addresses none of these. Every unmarked trial got the same decision with and without the option, none was detected, and detection took about 5 to 7 % longer. The option is off by default and in every level; the default level `L` and its output are unchanged, byte for byte.

**Question.** Level `H` estimates the tile lattice from the autocorrelation (spec section 15). Earlier reports left trials unread under geometric distortions, most of them on periodic textures and textile photographs (`2026-12-01-perspective.md`, `2026-12-01-sync-periodic.md`, `2026-12-02-scale-default.md`, `2026-12-03-lattice-scoring.md`), and none measured rotations beyond ±10° or scales other than the downscales to 75 % and 50 %. An older published technique finds a rotation and an isotropic scale between an image and a reference: in log-polar coordinates of the magnitude spectrum both become shifts, and phase-only correlation finds the shift. Does it, as a source of initial candidates for the existing estimate, read more under large rotations and scales, within the same hypothesis budget and without losing reads?

It is a detector-only change: the embedding and the format are untouched. It cannot describe a shear, a change of aspect or perspective, so it adds candidates and replaces nothing.

## The mechanism

Spec section 15, "Rotation and scale: log-polar candidates" (`rakkan_detect::logpolar_candidates`).

- **What is correlated against what.** There is no reference image. The reference is a template: the ideal comb of the undistorted tile, weight 1 at every harmonic `n / 8c` (`n` an integer vector, `n ≠ 0`) below the Nyquist frequency, except the zeros of the chip's spectrum (`n_x` or `n_y` a nonzero multiple of 8). Under `M = s · R(θ)` every harmonic moves to `R(θ) n / (s · 8c)`, a shift by `(−ln s, θ)` in the coordinates `(ln ρ, φ)`; for the square lattice `φ` counts modulo 90°.
- **Why the template depends on neither key nor ID.** The key and the ID decide the 64 signs of the tile, and so the amplitude and phase of each harmonic, but not where the harmonics are: every pattern that repeats with period `8c` has its spectrum on these points, and the whitening clamps the amplitudes. The template is computed from the period `8c` and the chip size alone. The candidates therefore do not look at the key or the ID, like the rest of the estimate.
- **Observed.** The whitened power spectrum that the estimate already computes (ring of 6 bins, floor 3, cap 20). Every bin with a positive weight and a frequency of length in `[0.9 / (1.25 · 8c), 1/2)` adds its weight to a grid of 256 columns over 90° and rows of the same relative size (0.61 %, 0.35°), spread over the four nearest cells. The bins are mapped forward, so that no line is lost where the cells are wider than the bins.
- **Correlation and peaks.** Both grids, zero-padded along the scale axis, are transformed; the cross spectrum is divided by its magnitude and transformed back. The 4 highest local maxima at scales within the range of the estimate (0.45 to 1.25 at level `H`) are refined by a parabola and become the maps `s · R(θ)`, `θ` in `(−45°, 45°]`.
- **Hand-over.** Each is refined on the autocorrelation, range-checked and scored like the maps from peak pairs and from the voting, and then selected by the unchanged rules (score floors, harmonic order, the place of the default range). At most `K` maps are searched, as before. The windows of the homography do not use the candidates.

## Choosing on separate images

Two things were chosen on images not used for evaluation (12 synthetic images and 16 periodic textures with image seed `0x7e57`; the evaluation sets use `0x5eed5`), under the conditions below, with `--sync-diagnose`, which records the candidates. Everything else (256 angle cells, 4 candidates, the frequency range) was set before any run and not changed.

| Template (tuning images) | True rotation and scale among the 4 candidates, synthetic (of 576 marked) | First | Periodic (of 768) | First | Reads, synthetic | Reads, periodic |
|---|---|---|---|---|---|---|
| none (`H`) | — | — | — | — | 534 | 529 |
| harmonics inside the chip's first zero, `0 < |n|∞ < 8` | 281 | 205 | 381 | 260 | 533 | 534 |
| every harmonic below the Nyquist frequency (chosen) | 452 | 366 | 577 | 501 | 533 | 540 |

"Among the candidates": within 1° and 2 % of the rotation and scale of the applied map at the centre. The counts include conditions where no rotation-and-scale candidate can be right (shears, aspect changes, 140 %).

- **The template.** The short comb is what the harmonic order uses, and it is what remains of the tile after JPEG. An uncompressed tile also has power in the side lobes of the chip, and after whitening every line weighs alike, so the observed comb is the full lattice; the short comb then matches it as well at half the true scale (and at `1/√2` turned by 45°, `1/√5` turned by 26.6°) as at the true one. With the short comb the true rotation was among the candidates in 16 of 84 synthetic trials rotated without JPEG, and in all 84 with it; with the full comb in 84 and 84.
- **No floor on the correlation.** A first version kept a candidate only if its peak was at least 6 times the root mean square of the correlation surface. On the tuning images that threshold never acted (the lowest highest peak of an unmarked trial was 7.1), and no threshold separates the two kinds: the highest peak of unmarked trials had a median of 11 (synthetic) and 17 (periodic), and the true candidate's peak a 10th percentile of 20 and 18. The floor was removed; a candidate without a lattice is dropped later by the score floor 0.015 of the estimate, like any map of noise.

The frozen version (the evaluated binary) on the same tuning images gave the same decisions, decoded IDs, estimated maps and log-polar candidates as the chosen row of the table in all 1,152 synthetic and 1,536 periodic trials, as expected, since the removed floor never acted there.

## Method

- **Variants.** "Before" is level `H` as it is (`--level H`); "after" is `--level H --sync-logpolar`, the same binary. Both search at most `(2 + K) · 64c²` = 4,096 hypotheses per image (identity, `K = 2` maps, the homography from windows), fair-coin bound 4,096 · 65 · 2⁻³² = 6.2 · 10⁻⁵. The option adds no place and no hypothesis: its candidates enter the list of refined maps from which the same `K` are chosen. No variant with a larger budget was run.
- **New conditions** (`--rotscale`, 48 conditions; the existing sets are unchanged). None and JPEG 75 (4:2:0) as controls; rotations by ±15°, ±20°, ±30° and 45°; isotropic scales to 50, 60, 70, 80, 120 and 140 %; shears of 5 and 10 %; 1.2 times the width; keystones of 4 and 8 %; the combinations 70 % turned by 20°, 120 % by −30°, 60 % by −20°, 1.1 times the width turned by 15°, and 90 % with a 5 % shear turned by 10°; each also followed by JPEG 75. Distortions are sampled bilinearly, without a low-pass filter before a downscale, and cropped to the largest centred rectangle of the original's aspect that holds no pixel from outside. 140 % is outside the scale range of `H` (up to 1.25) on purpose.
- **Images.** 40 synthetic images and 48 periodic textures (`--periodic`), 512 × 512, image seed `0x5eed5`, and 8 real photographs (below). Each image gives one marked and one unmarked trial per condition.
- **Existing condition sets**, for the trial-by-trial check that nothing is lost: geometric (24 conditions), perspective (16), downscales (10) and the 15 standard conditions, on 24 periodic textures and 12 synthetic images, and the geometric set on the 8 photographs. These are smaller than the sets of `2026-12-03-lattice-scoring.md` (48 and 100 images); the runs shared the machine with other work and were cut to fit.
- **Real images: 8 of 40.** `datasets/wallpaper-pd-cc0/fetch.sh` was run with `DELAY=30`; Wikimedia Commons answered 429 until `curl` gave up, twice, and 8 downloads completed (`01-landscape` to `05-landscape`, `06-sky` to `08-sky`; their PNGs match the SHA-256 of the manifest). The other 32, among them every textile photograph, where earlier reports found the misses, were **not measured**.
- **Counted.** Reads: detected with the embedded ID at `τ = 0`. "Map found": the identity or an estimated map within 0.005 of the applied map (`attack_map`, the map at the image centre) in every entry; "map error": the largest entry difference of the nearest of them. Raw output is not committed; the commands below regenerate it.

## Results under rotation and scale

All marked trials of the `--rotscale` conditions, before → after.

| Conditions (each row without JPEG, then with JPEG 75) | Synthetic 40: reads | Map found | Periodic 48: reads | Map found | Real 8: reads | Map found |
|---|---|---|---|---|---|---|
| Controls (none, JPEG 75) | 80 → 80 of 80 | — | 81 → 81 of 96 | — | 16 → 16 of 16 | — |
| Rotation ±15°, ±20°, ±30° | 240 → 240 of 240 | 240 → 240 | 201 → 201 of 288 | 282 → 282 | 36 → 36 of 48 | 43 → 47 |
| — with JPEG 75 | 240 → 240 of 240 | 240 → 240 | 196 → 198 of 288 | 275 → 280 | 36 → 36 of 48 | 43 → 43 |
| Rotation 45° | 24 → 27 of 40 | 22 → 23 | 15 → 13 of 48 | 20 → 22 | 4 → 4 of 8 | 5 → 5 |
| — with JPEG 75 | 17 → 17 of 40 | 17 → 17 | 12 → 14 of 48 | 20 → 22 | 4 → 3 of 8 | 4 → 3 |
| Scale 50, 60, 70, 80, 120 % | 200 → 200 of 200 | 200 → 200 | 185 → 185 of 240 | 232 → 232 | 38 → 37 of 40 | 38 → 37 |
| — with JPEG 75 | 196 → 196 of 200 | 199 → 199 | 169 → 169 of 240 | 209 → 209 | 38 → 38 of 40 | 39 → 38 |
| Scale 140 % (outside the range) | 0 → 0 of 40 | 0 → 0 | 0 → 0 of 48 | 0 → 0 | 0 → 0 of 8 | 0 → 0 |
| — with JPEG 75 | 0 → 0 of 40 | 0 → 0 | 0 → 0 of 48 | 0 → 0 | 0 → 0 of 8 | 0 → 0 |
| Shear 5 and 10 %, width × 1.2 | 120 → 120 of 120 | 120 → 120 | 108 → 108 of 144 | 140 → 140 | 21 → 21 of 24 | 24 → 24 |
| — with JPEG 75 | 120 → 120 of 120 | 119 → 119 | 105 → 106 of 144 | 133 → 134 | 20 → 20 of 24 | 23 → 23 |
| Keystone 4 and 8 % | 80 → 80 of 80 | 24 → 24 | 63 → 63 of 96 | 45 → 45 | 14 → 14 of 16 | 1 → 1 |
| — with JPEG 75 | 80 → 80 of 80 | 13 → 13 | 58 → 59 of 96 | 26 → 28 | 14 → 14 of 16 | 1 → 1 |
| Rotation with scale (3 combinations) | 96 → 96 of 120 | 96 → 96 | 91 → 91 of 144 | 130 → 130 | 18 → 18 of 24 | 24 → 24 |
| — with JPEG 75 | 120 → 120 of 120 | 120 → 120 | 83 → 83 of 144 | 129 → 129 | 18 → 18 of 24 | 21 → 22 |
| Rotation with aspect or shear (2) | 80 → 80 of 80 | 80 → 80 | 73 → 73 of 96 | 94 → 94 | 12 → 12 of 16 | 15 → 15 |
| — with JPEG 75 | 80 → 80 of 80 | 80 → 80 | 68 → 69 of 96 | 91 → 92 | 12 → 12 of 16 | 15 → 15 |
| **All** | 1,773 → 1,776 of 1,920 | 1,570 → 1,571 of 1,840 | 1,508 → 1,513 of 2,304 | 1,826 → 1,839 of 2,208 | 301 → 299 of 384 | 296 → 298 of 368 |
| Lost / gained | 6 / 9 | | 7 / 12 | | 4 / 2 | |
| Lost / gained, without the 45° rows | 0 / 0 | | 0 / 5 | | 1 / 0 | |

No marked trial gave a wrong ID or `unknown` in either variant. The keystones are read through the homography from windows, which is recorded by its own map; "map found" counts only maps within 0.005 of the map at the centre.

- **Rotations of ±15° to ±30° and scales of 50 to 120 % are not where the current candidates miss.** On synthetic images `H` found the map in 879 of the 880 trials of those four rows and read 876 (the 4 unread are halvings with JPEG 75); the median map error is 0.0002 to 0.0015 in each of them and does not change with the option. On periodic textures it found the map in 998 of the 1,056 trials of the same rows, and the option in 1,003.
- **Where the map is found, the option has nothing to add.** Over the periodic trials other than 45°, 140 % and the keystones, the map was found in 1,818 of 1,920 with the option and read in 1,357 of those; 461 were not read although the map was searched, and of the 102 without the map, 95 were not read and 7 were read under a map further than 0.005 from the applied one.
- **The 5 gains** are periodic textures with JPEG 75: texture 8 (a weave of period 34) under a 5 % shear, texture 10 (checks of period 28) under an 8 % keystone, texture 26 (a weave of period 33) rotated by 15°, texture 37 (checks of period 20) rotated by −30°, and texture 38 (a weave of period 20) under the combination with a shear. In each, the tile's map was not among the two maps searched before and is with the option. Three of them are not pure rotations and scales: the candidate was near enough for the refinement to reach the sheared map.
- **The loss** is `01-landscape` scaled to 70 % (no JPEG). Before, the two places held a sheared lattice (score 0.092) and the tile's map (0.121), and the second read. With the option a candidate refined to a lattice at scale 0.94 turned by −35° with score 0.056: below the relative floor of the whole range, but the only map of the default range 0.8–1.25 above the absolute floor, so the rule that keeps one place for that range gave it the last place, in place of the tile's map. Any added source of candidates can feed that reserved place this way; this one did on 1 of 8 photographs.
- **45°.** A rotation by 45° leaves the square lattice ambiguous by 90°: the bases turned by +45° and −45° are equally far from the identity, the estimate returns the one that rounding favours, and the pattern is read only under the right one. Both variants read about half of these trials (synthetic: 41 and 44 of 80), and which half changes with any change to the list of refined maps: 16 of the 17 losses and 18 of the 23 gains of the table are 45° trials. They say nothing about the option.
- **What `H` does not read here, with or without the option.** Scale 140 % (192 of 192 unread; outside the range by design). 60 % turned by −20° without JPEG on synthetic images (24 of 40 unread): the lattice of every second tile along both axes (index 4, at twice the scale) scores about twice the tile's own lattice (0.73 against 0.37 on a tuning image), so the tile's map falls below the relative floor of 0.75 and the densest-lattice rule, which needs the denser lattice to score at least 0.75 of the sparser, does not apply; the top log-polar candidate was the true rotation and scale in all of these trials on the tuning images, and its harmonic coverage was 0.98 against 0.25, but the option leaves the floors as they are. Periodic textures whose map is found and searched but whose bits the texture spoils (the largest group, as in `2026-12-03-lattice-scoring.md`).

## Existing condition sets (trial by trial)

The existing conditions, before → after, every marked trial compared with the same trial of the other variant (same image, condition and SHA-256 of the image):

| Set (level `H`) | Marked | Reads before → after | Lost | Gained | Map found before → after |
|---|---|---|---|---|---|
| periodic 24, standard | 360 | 293 → 293 | 0 | 0 | — |
| synthetic 12, standard | 180 | 180 → 180 | 0 | 0 | — |
| periodic 24, geometric | 576 | 446 → 448 | 0 | 2 | 487 → 489 of 528 |
| synthetic 12, geometric | 288 | 288 → 288 | 0 | 0 | 235 → 235 of 264 |
| real 8, geometric | 192 | 173 → 173 | 0 | 0 | 147 → 148 of 176 |
| periodic 24, perspective | 384 | 264 → 265 | 0 | 1 | 128 → 129 of 336 |
| synthetic 12, perspective | 192 | 192 → 192 | 0 | 0 | 44 → 44 of 168 |
| periodic 24, downscales | 240 | 181 → 181 | 0 | 0 | — |
| synthetic 12, downscales | 120 | 109 → 109 | 0 | 0 | — |
| **All** | 2,532 | 2,126 → 2,129 | 0 | 3 | |

No read was lost on these sets. The 3 gains are periodic textures with JPEG 75, two of them already among the gains above: texture 8 (the weave of period 34) at 1.1 times the width, texture 10 (the checks of period 28) rotated by 3°, and texture 10 under the 8 % keystone of the perspective set. No marked trial gave a wrong ID or `unknown` in either variant.

## Hypotheses and false positives

The bound is unchanged: at most 4,096 hypotheses and 6.2 · 10⁻⁵ per image under the fair-coin model, since `K` and the windows are unchanged and the candidates do not look at the key or the ID. No trial of either variant had more than 4,096 decodable hypotheses. The expected exposure follows the maps searched per unmarked trial, whose mean rose by 0.5 % (1.354 → 1.361 over the 7,140 unmarked trials of all sets of this report), and the mean decodable hypotheses per unmarked trial from 2,744 to 2,750.

Syndrome weights of the unmarked hypotheses against `B(32, 1/2)`, all sets pooled (observed / expected number with weight at most `w`):

| Build | Decodable hypotheses | `w ≤ 3` | `w ≤ 4` | `w ≤ 6` | Smallest p (unmarked) | Expected passes (fair coins) |
|---|---|---|---|---|---|---|
| `H` | 19,589,278 | 21 / 25.0 | 138 / 189.0 | 4,131 / 5,240.6 | 4.3 · 10⁻⁴ | 0.30 |
| `H` with `--sync-logpolar` | 19,638,110 | 21 / 25.1 | 139 / 189.5 | 4,118 / 5,253.7 | 4.3 · 10⁻⁴ | 0.30 |

Observed counts stay at or below the model's expectation. All 7,140 unmarked trials got the same decision in both variants: none detected, none `unknown`. 0 events bound the rate only at about `3 / n`; none of this measures a rate near the bound.

## Cost

Single thread, the two variants of each run at the same time (so that they saw the same load from the other jobs on the machine), detection time per trial (`detect_ms`, the detector alone, without the embedding and the distortion):

| Run (level `H`, one thread) | Trials | `H`: median, total | With `--sync-logpolar`: median, total |
|---|---|---|---|
| synthetic 6, `--rotscale` | 576 | 710 ms, 331 s | 754 ms, 353 s (+6 %, +7 %) |
| periodic 6, `--geometric` | 288 | 812 ms, 237 s | 854 ms, 250 s (+5 %, +5 %) |

The option adds four grids of 256 × 1,024 cells at `c = 4` (two forward transforms and one inverse), the forward mapping of every bin of the whitened spectrum, and up to 4 refinements, on the whole plane only. Over all evaluation runs, which shared the machine with other work, the median detection time was 1,493 ms before and 1,560 ms with the option (+4 %); those wall times are not comparable between runs.

## Recommendation

**Do not include the log-polar candidates in level `H`.** Keep the option as an experiment, off by default.

1. **It does not address what `H` misses.** Under large rotations and scales the tile's map is already among the refined maps almost always; the unread trials are a 90° ambiguity at 45°, a scale outside the range, a sublattice that outscores the tile, and spoiled bits. Outside the 45° rows the option gained 5 of the 2,112 distorted periodic trials of the new conditions (0.2 %), 2 of 576 periodic trials of the geometric set and 1 of 384 of the perspective set, and nothing on synthetic images or photographs.
2. **It lost a read on real images** (1 of the 301 trials read before on 8 photographs, not a 45° trial), through the place reserved for the default range. Earlier changes were adopted only with no read lost.
3. **Real images are not measured**: 8 of 40, none of them a textile. The gains of the earlier reports came from textile photographs, and so could a gain or a loss here.
4. **It costs time** (about 5 to 7 %) and adds `ln`, `atan2` and `exp` from the platform's math library to the estimate.

Open decisions: whether to keep the experimental option in the tree; and which of the follow-ups below, if any, to pursue.

- **45°.** Reading a rotation near 45° needs both bases of the lattice (turned by 90° from each other) to be searched, which takes a place or adds `64c²` hypotheses; it is a decision about the budget, not about candidates.
- **The sublattice at combined rotation and scale.** The log-polar peak and the harmonic coverage both single out the tile's lattice where the score prefers its index-4 sublattice. A rule that lets such a map pass the relative floor would need its own measurement of what it loses.
- **The reserved place.** The place kept for the default range accepts any map of that range above the absolute floor; the loss above suggests ordering or filtering what may take it (for example by harmonic coverage) before adding any further source of candidates.
- **Scales above 1.25** are outside `H`'s range; widening it upward was not tried.

## Default level `L` unchanged

With the final binary, `rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619`, `images.jsonl` `664c039f1654d8fe1f1e5fca3a5b6f764257809c2302ad9ca2027388c12d9446`, the digests recorded in `default-synthetic-100.sha256`. `L` has no synchronization, and the option is in no level (test `level_flags_spell_out_the_level`). The default run on the real-image set was not repeated: only 8 of its 40 images are present, so its recorded digests do not apply.

With the option off, level `H` is unchanged: the evaluated binary without `--sync-logpolar` and a binary built before the change gave the same 384 trial records, apart from detection times, on 8 periodic textures under the geometric conditions (`--level H --geometric --p-value`). The unit tests of the level (`level_h_synchronization_is_the_measured_one`) fix its settings.

## Tests

`cargo test --release --locked`, all 107 pass. New or changed:

- `logpolar_recovers_rotation_and_scale_from_the_harmonics` (sync): on spectra built by hand (lines at the harmonics of a tile under `s · R(θ)`, placed by Cramer's rule, not by the code under test), the highest peak is that rotation and scale within 0.1° and 0.2 %, with the sign of the angle, for 7 maps from 0.5 to 1.2 and −41° to 30°; a spectrum without lines gives no candidate.
- `logpolar_candidates_hold_the_rotation_and_scale_of_a_distorted_tile` (sync): on tiles sampled under 9 rotations and scales with noise (`c = 4` on 512 pixels and `c = 2` on 256), the true rotation and scale is among the candidates within 0.25° and 0.5 % (first at `c = 4`), and the existing refinement started from it lands within 0.002 of the applied map; without the option nothing is computed.
- `logpolar_candidates_of_noise_do_not_pass_the_score_floor` (sync), **the negative control**: on 6 unmarked noise planes the correlation still yields candidates, but every map refined from them scores below the floor 0.015, the estimate with the option is empty as without it, and the detector with the option does not detect.
- `a_wider_range_keeps_the_homography_of_the_narrow_one` (sync) now also checks that the windows and the fit of the homography are the same with the option on.
- `logpolar_candidates_read_rotations_level_h_misses_on_a_weave` (harness): on texture 8 of the tuning set (image seed `0x7e57`, a weave of period 34), rotated by 15° or −20° with JPEG 75, level `H` does not read the mark and with the option does, within the level's 2 maps and hypothesis count.
- `linear_distortions_scale_shear_and_turn_as_named` (harness): the maps and names of the `--rotscale` distortions, a rotation equal to `Geo::Rotate`, a halving equal to the mean of each 2 × 2 block, the output sizes, and 48 distinct conditions.
- `level_h_synchronization_is_the_measured_one` and `level_flags_spell_out_the_level`: the option is off in level `H` and in no level's flags, and `--sync-logpolar` is accepted with `--level H`.

## Run

```
cargo build --release --locked
E=target/release/rakkan-eval
# Choosing the template (image seed 7e57; two builds that differed only in the template):
$E --synthetic 12 --image-seed 7e57 --level H --rotscale --sync-diagnose --p-value [--sync-logpolar] --out runs/tune/...
$E --periodic 16  --image-seed 7e57 --level H --rotscale --sync-diagnose --p-value [--sync-logpolar] --out runs/tune/...
# Evaluation, each without and with --sync-logpolar:
for s in "--synthetic 40" "--periodic 48" "--images runs/real8"; do
  $E $s --level H --rotscale --p-value [--sync-logpolar] --out runs/eval/...
done
for c in --geometric --downscales --perspective ""; do
  $E --periodic 24  --level H $c --p-value [--sync-logpolar] --out runs/eval/...
  $E --synthetic 12 --level H $c --p-value [--sync-logpolar] --out runs/eval/...
done
$E --images runs/real8 --level H --geometric --p-value [--sync-logpolar] --out runs/eval/...
# The frozen version on the tuning images: the two tuning commands above with --sync-logpolar
# Option off equals level H before the change (the second binary built from the parent commit):
$E --periodic 8 --level H --geometric --p-value --out runs/post/same-noflag
# Timing: both variants at the same time, one thread each
$E --synthetic 6 --rotscale --level H --threads 1 [--sync-logpolar] --out runs/post/...
$E --periodic 6 --geometric --level H --threads 1 [--sync-logpolar] --out runs/post/...
$E --synthetic 100                                             # the default
```

- `runs/real8` holds the 8 prepared PNGs that `datasets/wallpaper-pd-cc0/fetch.sh` completed (`01-landscape` to `05-landscape`, `06-sky` to `08-sky`).
- The tuning runs used a build with a switch between the two templates and the threshold of 6 on the correlation; the evaluation used the final code, in which the template is fixed and the threshold removed.
- Rust 1.97.1, `Cargo.lock` unchanged, no new dependency. 4 cores, shared with other jobs during the runs, so wall times are not comparable between runs.

## What was not verified

- Real images beyond 8 photographs of landscapes and skies: the other 32 of the set, the textiles among them, could not be downloaded.
- The existing condition sets at the sizes of the earlier reports (48 periodic and 100 synthetic images), the flips, the phone size 1080 × 2400, `--any-level` and the scale search with the option.
- A variant with a larger budget (a third map, 5,120 hypotheses, 7.7 · 10⁻⁵ per image), and any change to the floors or the reserved place.
- Other parameters of the candidates (the number of angle cells and of candidates, the frequency range), chip sizes other than 4, and plain correlation instead of phase-only correlation.
- Downscales with a low-pass filter combined with rotations (the `--rotscale` scales are bilinear without one; the `--downscales` set has no rotation).
- Reproducibility across machines of the new floating-point operations.
