# Key-free first stages measured: the lattice stage made decisive (X1) and the chip grid from the image (X2) (2026-12-05)

**Summary. The two detector-only first stages proposed in `2026-12-05-prestage-detection.md` were measured as `π_miss`, the share of today's reads that a search restricted by the stage would lose, on 7,586 marked and as many unmarked trials (11 runs, levels `M` and `H`, synthetic, periodic and real images; the plan below was fixed before the runs). Both stages are key-free in the code, so the selection lemma's bound `B = C · N_t · a · 2⁻³²` applies to them with the `C` they keep; no restriction created a wrong ID or an `unknown` in any trial. By the decision guide fixed beforehand, no variant is "promising" on every set. (1) X1, the lattice stage made decisive at `H` (`C` 4,096 → 1,024 or 2,048, `B` 6.2 · 10⁻⁵ → 1.55 or 3.1 · 10⁻⁵): `π_miss` 0–2.3 % on synthetic and real images, but 5.6 % on periodic textures (22 of 392 reads, which came only from the second map or the homography); keeping the identity besides the top map saved 3 reads in all. (2) X2, the chip grid from the image: at `M` (`C` 1,024 → 64 or 256) the best offset per axis loses 9.6–34 % of the periodic and 3.6–28 % of the real reads, two offsets per axis 5.0–7.8 % and 3.2–8.5 % (synthetic 0–1.4 %). The JPEG 8 × 8 grid pulls the estimate, as feared: after a shift that moves the chip grid off the JPEG grid, 94–98 % of the wrong estimates sit at the JPEG grid's offset, and on unmarked JPEG images the estimate is that offset on 81–99 % of the axes (15–43 % without JPEG, 25 % with no pull). At `H`, whose amplitude is twice `M`'s, the mark's edges dominate: two offsets per axis (`C ≤ 1,024`, the same `C` as X1's top map alone) lose 0–0.43 % on synthetic and real sets and 2.3 % on periodic textures, the guide's "in between" band; one offset per axis loses up to 5.4 %. Whether that variant is worth a factor of 4 in `B` is an open decision; nothing in a level changed. The new harness options `--chip-grid` and `--shifts` are off by default and in every level.**

## Plan (fixed before any measurement)

This section was written and saved before the first evaluation run. Anything decided later is in "Decided after the plan" below, not here.

### Questions

`2026-12-05-prestage-detection.md` (sections 3.1, 3.2 and 6) proposes two detector-only first stages and leaves their cost in reads unknown:

- **X1, stage (c).** Level `H` searches the identity, at most `K = 2` estimated maps and at most one homography, each under all `64c² = 1,024` phases. If it searched only the top-ranked estimated map (variant `c1`, `C = 1,024` hypotheses per image) or the identity and the top-ranked map (variant `c2`, `C = 2,048`), how many of today's reads would be lost?
- **X2, stage (d).** At `c = 4` (levels `M` and `H`), a key-free statistic of the plane estimates the sub-chip offset `(dx mod c, dy mod c)`. If the ID stage searched only the `k` best offsets per axis (`k = 1`: `C = 64` per map; `k = 2`: `C = 256` per map), how many reads would be lost, and does the JPEG 8 × 8 block grid pull the estimate?

Both are measured as `π_miss = P(the restricted search does not read the embedded ID | the full search reads it)`, per set. The restricted searches are evaluated after the fact on the full search's records; no decision of the runs depends on them.

### The chip-grid statistic (fixed here, not tuned)

For one searched plane `P` (`w × h` bytes) and chip size `c`:

1. `Q = prefilter(P, w, h, c, F)` with the level's prefilter `F` (Wiener at `M` and `H`), as the detector filters the plane before its search.
2. Column energies: `e_col[r] = mean over all rows y and all x ≥ 1 with x mod c = r of (Q[y][x] − Q[y][x−1])²`, for `r = 0 … c−1`. Row energies `e_row[r]` likewise with `y`.
3. The detector's sub-chip offset `qx = dx mod c` puts chip-block edges between columns `x − 1` and `x` for `x ≡ qx (mod c)` (`rakkan-detect`, `detect_values`). So the estimate of `qx` is `argmax_r e_col[r]` (`k = 1`), or the two largest (`k = 2`); ties go to the smaller `r`. Likewise `qy` from `e_row`.
4. At `H`, the statistic is computed on the plane of each searched map: the read plane for the identity, `warp(plane, map)` for each estimated map, and `warp_homography(plane, h)` for the homography, the same planes the detector searches.

The statistic is a function of the plane, the chip size, the prefilter and the key-free lattice estimate only; its code takes no key and no ID (checked in the code, see "Key-free").

### Restricted searches (fixed here)

For a trial whose full search read the embedded ID (`Detected(embedded)` at `τ = 0`), the restricted search keeps the passing hypotheses whose map and offset are in its set `S`, and decides on them by the detector's rule (none: not read; all the same ID: that ID; otherwise `unknown`):

| Variant | `S` (per image) | `C` at `H` | `C` at `M` |
|---|---|---|---|
| full (today) | identity, estimated maps, homography; all offsets | ≤ 4,096 | 1,024 |
| `c1` | the top-ranked estimated map (the first in the record); the identity if there is none; all offsets | 1,024 | — |
| `c2` | identity and the top-ranked estimated map; all offsets | ≤ 2,048 | — |
| `d1` | every map of today; offsets `(qx, qy)` = the best per axis on that map's plane | ≤ 256 | 64 |
| `d2` | every map of today; the 2 best per axis | ≤ 1,024 | 256 |
| `c2+d1`, `c2+d2` | both restrictions (secondary) | ≤ 128, ≤ 512 | — |

A passing hypothesis's map is matched to the record by equality of the written map (identity `[1, 0, 0, 1]`, an entry of `estimates`, or else the homography's centre Jacobian).

### Sample and conditions (fixed here)

Synthetic and periodic images from the harness with the new image seed `0x5eed90`, 512 × 512, IDs from the default evaluation seed; the 22 real images of `datasets/wallpaper-pd-cc0/png` (512 × 512). One ID per image. Debugging only on image seed `0x5eed91` (5 images); nothing is tuned there or anywhere else.

| Run | Level | Set | Conditions | Marked trials |
|---|---|---|---|---|
| H1 | `H` | synthetic 24 | `--geometric` (26) | 624 |
| H2 | `H` | synthetic 13 | `--rotscale` (48) | 624 |
| H3 | `H` | periodic 24 | `--geometric` | 624 |
| H4 | `H` | real 22 | `--geometric` | 572 |
| H5 | `H` | real 22 | `--shifts` (8, new) | 176 |
| M1–M3 | `M` | synthetic 100, periodic 100, real 22 | standard (15) | 1,500, 1,500, 330 |
| M4–M6 | `M` | the same | `--shifts` (8, new) | 800, 800, 176 |

Each run also runs the same number of unmarked trials. `--shifts` (new, off by default) removes `(ox, oy)` ∈ {(0, 0), (1, 3), (2, 1), (3, 2)} columns and rows at the top left, each without and with JPEG 75 (4:2:0). It exists because every standard and geometric condition on a 512 × 512 image leaves the chip edges at `x ≡ 0 (mod 4)` or warps them, and so does the JPEG grid; only a shift separates the two.

X1 uses H1–H5. X2 uses M1–M6 (the main result) and H1–H5 (per map).

### What is reported (fixed here)

- Per run and variant: full-search reads, reads kept, `π_miss` with its count and a 95 % Clopper–Pearson upper bound, wrong IDs and `unknown`s the restriction creates, reads it gains (full `unknown` → restricted read).
- X2 by condition group: no JPEG, JPEG; for `--shifts`, per shift with and without JPEG.
- JPEG bias: among the misses of `d1` on JPEG conditions, the share whose estimate is the JPEG grid's offset (0 on an axis whose true offset is not 0; chance about 1/3); on unmarked `--shifts` trials, the share of estimates equal to 0 with and without JPEG (25 % without a pull).
- Unmarked trials: detections of the full search (expected none).

### Decision guide (fixed here; the decision is not made here)

For each stage and variant, over the sets that the stage applies to:

- **Promising**: `π_miss ≤ 1 %` in every set (pooled over conditions) and no wrong ID created.
- **Not promising**: `π_miss > 5 %` in any set, or any wrong ID created.
- In between: the gain in the fair-coin bound against the reads lost is to be weighed as a separate decision.
- JPEG bias is called **present** if more than 2/3 of the `d1` misses on JPEG conditions with a nonzero true offset sit at the JPEG grid's offset, or if the share of 0 estimates on unmarked JPEG `--shifts` trials exceeds 50 %.

No prediction was made for the numbers.

## Decided after the plan

Each of these was decided after the plan was saved; none was decided after looking at a result it affects, except where said.

1. **Trial counts.** `--geometric` has 24 conditions (2 controls and 11 distortions, each with and without JPEG), not 26 as the plan's table says. The image counts were kept, so H1 and H3 have 576 marked trials and H4 528 (noticed in the debugging run, before the reported runs).
2. **Debugging run.** 3 images (not 5) of seed `0x5eed91`, level `H`, `--geometric`, with and without `--chip-grid`: the 144 trials were identical apart from the `chip_grid` field and the detection time, so the option does not change detection. The counting script was checked on it. Nothing was tuned.
3. **The JPEG-bias count** uses only reads whose best hypothesis is under the identity map, since the JPEG grid is aligned with the image's columns only there (decided while writing the script, before the reported runs).
4. **Two descriptive counts were added** after the first results: which maps carry the passing hypotheses of each read (X1), and how often the `k = 1` estimate equals the offset of the best passing hypothesis, per axis (X2). Neither enters the decision guide.

## Key-free

The stages evaluated choose their set `S` from the image and from key-free estimates only; the key and the ID enter only the evaluation (which hypotheses passed).

- `c1`, `c2`: the order of the estimated maps is that of `rakkan_detect::estimate(plane, width, height, chip, sync)`, the same call `detect_synced` makes before it uses the key; its signature has no key.
- `d1`, `d2`: `chip_grid(plane, w, h, chip, filter, sync, estimates)` in `crates/rakkan-eval/src/main.rs` has no key or ID parameter and calls only `rakkan_detect::prefilter`, `warp`, `estimate_homography` and `warp_homography`, whose signatures have none either. The offsets kept are the largest entries of its output.
- The restricted search's passing set is exactly the full search's passing set intersected with `S`, since each hypothesis is decoded on its own; so the counts below are what a detector searching only `S` would decide at `τ = 0`, not an approximation.

So the selection lemma of `2026-12-05-prestage-detection.md` (section 2) applies with the `C` of each variant, provided that a stage which keeps nothing ends in `not_detected` and never falls back to the full search.

## Results

`π_miss` = reads lost / reads of the full search, with the 95 % Clopper–Pearson upper bound in brackets. No restriction created a wrong ID or an `unknown`, and none gained a read, in any run (every restricted decision was the embedded ID or nothing). No unmarked trial was detected by the full search in any run (2 unmarked trials of M1 were `unknown` because no hypothesis was decodable, the same kind as in earlier records).

### X1: the lattice stage made decisive (level `H`)

| Run | Reads (full) | `c1`: top map only | `c2`: identity and top map |
|---|---|---|---|
| H1 synthetic, geometric | 576 of 576 | 4: 0.69 % (≤ 1.8 %) | 4: 0.69 % (≤ 1.8 %) |
| H2 synthetic, rotation and scale | 571 of 624 | 13: 2.3 % (≤ 3.9 %) | 13: 2.3 % (≤ 3.9 %) |
| H3 periodic, geometric | 392 of 576 | 22: 5.6 % (≤ 8.4 %) | 22: 5.6 % (≤ 8.4 %) |
| H4 real, geometric | 465 of 528 | 4: 0.86 % (≤ 2.2 %) | 3: 0.65 % (≤ 1.9 %) |
| H5 real, shifts | 159 of 176 | 2: 1.3 % (≤ 4.5 %) | 0 (≤ 2.3 %) |

Which maps carry the passing hypotheses of each read (`I` identity, `E0` the top-ranked map, `E1` the second, `Hom` the homography):

| Run | `E0` among them (of which `E0` alone) | `I`, no `E0` | neither `I` nor `E0` (`E1` or `Hom` only) |
|---|---|---|---|
| H1 | 517 (10) | 55 | 4 |
| H2 | 532 (153) | 26 | 13 |
| H3 | 328 (44) | 42 | 22 |
| H4 | 418 (55) | 44 | 3 |
| H5 | 1 (0) | 158 | 0 |

The reads that `c2` loses are exactly those of the last column. `c1` and `c2` differ in only 3 reads: when the identity reads, the lattice stage usually finds no map other than the identity (the undistorted and the shifted conditions), and then `c1` searches the identity as well. In H3 the 22 lost reads are periodic textures where the texture's lattice outranks the tile's (11 read under `E1`) or only the homography fits (11).

### X2: the chip grid from the image

Level `M` (identity map only; `C` per image 64 for `d1`, 256 for `d2`):

| Run | Reads (full) | `d1`: best offset per axis | `d2`: two best per axis |
|---|---|---|---|
| M1 synthetic, standard | 1,299 | 0 (≤ 0.28 %) | 0 (≤ 0.28 %) |
| M2 periodic, standard | 918 | 88: 9.6 % (≤ 11.7 %) | 46: 5.0 % (≤ 6.6 %) |
| M3 real, standard | 250 | 9: 3.6 % (≤ 6.7 %) | 8: 3.2 % (≤ 6.2 %) |
| M4 synthetic, shifts | 800 | 90: 11.3 % (≤ 13.7 %) | 11: 1.4 % (≤ 2.5 %) |
| M5 periodic, shifts | 578 | 199: 34.4 % (≤ 38.5 %) | 45: 7.8 % (≤ 10.3 %) |
| M6 real, shifts | 141 | 40: 28.4 % (≤ 36.6 %) | 12: 8.5 % (≤ 14.4 %) |

Under the standard conditions every crop and every JPEG of a 512 × 512 image leaves the chip grid at offset 0, where the JPEG grid also lies, so M1–M3 cannot show a pull of the JPEG grid; M4–M6 can. `--shifts` by condition, `d1` reads lost / reads (the shifts without JPEG and the unshifted JPEG behave alike, so they are pooled):

| Run | No JPEG (4 shifts) | JPEG, shift (0, 0) | JPEG, (1, 3) | JPEG, (2, 1) | JPEG, (3, 2) |
|---|---|---|---|---|---|
| M4 synthetic | 0 / 400 | 0 / 100 | 42 / 100 | 27 / 100 | 21 / 100 |
| M5 periodic | 23 / 290 | 7 / 74 | 34 / 71 | 65 / 71 | 70 / 72 |
| M6 real | 4 / 72 | 1 / 20 | 10 / 16 | 13 / 17 | 12 / 16 |
| H5 real (level `H`) | 0 / 79 | 0 / 22 | 2 / 20 | 1 / 19 | 2 / 19 |

With `d2` the JPEG shifts lose 0–10 % (synthetic), 13–14 % (periodic) and 6–19 % (real, 1–3 of 16–17) at `M`, and none at `H`.

**JPEG bias: present**, by both criteria of the plan. Among the axes that `d1` got wrong on JPEG conditions with a nonzero true offset (identity map), the estimate was the JPEG grid's offset 0 in 426 of 435 (M4), 367 of 389 (M5) and 86 of 88 (M6) axes, against about 1/3 by chance. On unmarked images, the estimate per axis is 0:

| Run | Without JPEG | With JPEG |
|---|---|---|
| M1 / M2 / M3 (standard) | 29.0 / 43.1 / 29.2 % | 92.7 / 80.9 / 87.5 % |
| M4 / M5 / M6 (shifts) | 23.1 / 23.5 / 16.5 % | 96.2 / 82.0 / 96.0 % |
| H1 – H5 | 15.2 – 26.7 % | 94.4 – 98.8 % |

(25 % without a pull; the periodic standard set's 43 % without JPEG is the textures' own edges.)

Level `H` (every map of today, each with its own estimate; `C` ≤ 256 for `d1`, ≤ 1,024 for `d2`, and with `c2` ≤ 128 and ≤ 512):

| Run | Reads | `d1` | `d2` | `c2 + d1` | `c2 + d2` |
|---|---|---|---|---|---|
| H1 synthetic, geometric | 576 | 4: 0.69 % (≤ 1.8 %) | 1: 0.17 % (≤ 0.96 %) | 23: 4.0 % (≤ 5.9 %) | 5: 0.87 % (≤ 2.0 %) |
| H2 synthetic, rotation and scale | 571 | 2: 0.35 % (≤ 1.3 %) | 1: 0.18 % (≤ 0.97 %) | 23: 4.0 % (≤ 6.0 %) | 14: 2.5 % (≤ 4.1 %) |
| H3 periodic, geometric | 392 | 18: 4.6 % (≤ 7.2 %) | 9: 2.3 % (≤ 4.3 %) | 37: 9.4 % (≤ 12.8 %) | 24: 6.1 % (≤ 9.0 %) |
| H4 real, geometric | 465 | 25: 5.4 % (≤ 7.8 %) | 2: 0.43 % (≤ 1.5 %) | 34: 7.3 % (≤ 10.1 %) | 7: 1.5 % (≤ 3.1 %) |
| H5 real, shifts | 159 | 5: 3.1 % (≤ 7.2 %) | 0 (≤ 2.3 %) | 10: 6.3 % (≤ 11.3 %) | 0 (≤ 2.3 %) |

`H` embeds at amplitude 4 (`M`: 2), and on the same real images and shifts it loses 3.1 % with `d1` where `M` loses 28.4 %. The `k = 1` estimate equals the offset of the best passing hypothesis on 74–86 % of the axes at `H` under warps, yet `d1` keeps most reads, because hypotheses one pixel off also pass after resampling.

### Against the decision guide

| Stage | Variant | Largest `π_miss` (set) | Verdict by the guide |
|---|---|---|---|
| (c) | `c1`, `c2` at `H` | 5.6 % (periodic) | not promising (above 5 % on periodic textures; 0–2.3 % on the others) |
| (d) | `d1` at `M` | 34.4 % (periodic, shifts) | not promising |
| (d) | `d2` at `M` | 8.5 % (real, shifts) | not promising |
| (d) | `d1` at `H` | 5.4 % (real, geometric) | not promising |
| (d) | `d2` at `H` | 2.3 % (periodic) | in between: to be weighed |
| (c) + (d) | `c2 + d1`, `c2 + d2` at `H` | 9.4 %, 6.1 % (periodic) | not promising |

## The error budget with these numbers (an example)

Per image and per format, without orientation search, `B = C · N_t · a · 2⁻³²` with `N_t` the syndromes accepted and `a` the share of IDs issued; the reads become `R_full · (1 − π_miss)`. `C`, `N_t`, `a` and `π_miss` are variables; the values below are this report's example (`t = 1`, so `N_t = 65`; `a = 1`; `65 · 2⁻³² = 1.51 · 10⁻⁸`), and `π_miss` is the range measured over the sets above, a measurement on these images and conditions, not a bound.

| Level | Variant | `C` | `B` per image | `π_miss` measured (synthetic / real / periodic) |
|---|---|---|---|---|
| `M` | today | 1,024 | 1.55 · 10⁻⁵ | 0 |
| `M` | `d1` | 64 | 9.7 · 10⁻⁷ | 0–11 % / 3.6–28 % / 9.6–34 % |
| `M` | `d2` | 256 | 3.9 · 10⁻⁶ | 0–1.4 % / 3.2–8.5 % / 5.0–7.8 % |
| `H` | today | ≤ 4,096 | ≤ 6.2 · 10⁻⁵ | 0 |
| `H` | `c1` | 1,024 | 1.55 · 10⁻⁵ | 0.69–2.3 % / 0.86–1.3 % / 5.6 % |
| `H` | `c2` | ≤ 2,048 | ≤ 3.1 · 10⁻⁵ | 0.69–2.3 % / 0–0.65 % / 5.6 % |
| `H` | `d1` | ≤ 256 | ≤ 3.9 · 10⁻⁶ | 0.35–0.69 % / 3.1–5.4 % / 4.6 % |
| `H` | `d2` | ≤ 1,024 | ≤ 1.55 · 10⁻⁵ | 0.17–0.18 % / 0–0.43 % / 2.3 % |
| `H` | `c2 + d1` | ≤ 128 | ≤ 1.9 · 10⁻⁶ | 4.0 % / 6.3–7.3 % / 9.4 % |
| `H` | `c2 + d2` | ≤ 512 | ≤ 7.8 · 10⁻⁶ | 0.87–2.5 % / 0–1.5 % / 6.1 % |

On unmarked images the stage's own errors do not enter `B` (the selection lemma). On marked images they enter only as `π_miss`, since no turned or transposed reader is involved here, and the measured restrictions created no wrong ID. The ID stage's other terms (`r_C(x)` of `2026-12-05-prestage-detection.md`, section 4) are sums over fewer hypotheses and so at most today's. With `--correct 2` (`N_t = 2,081`) every `B` above is 32 times larger: at `H`, `c2 + d1` at `t = 2` has the `B` of today's `H` at `t = 1` (6.2 · 10⁻⁵); at `M`, `d1` at `t = 2` has twice today's `M` at `t = 1` (3.1 · 10⁻⁵). Reads at radius 2 were not measured here.

## Hypotheses and false positives

The runs used the levels' searches unchanged: `M` 1,024 hypotheses per image, `H` at most 4,096 (mean maps per trial 2.0–3.2 at `H`, from the `chip_grid` records), each counted in the p-value as before. The variants were evaluated after the fact and changed no decision of the runs. Their `C` is in the tables above; by the selection lemma it replaces today's count only for a detector whose stage is key-free (checked above) and never falls back. No unmarked trial was detected in any run (7,586 unmarked trials), which bounds nothing near the rates of `B`.

## Cost

Wall time with 2 threads, on a 4-core machine shared with another run: M1–M6 together 2.6 minutes; H1–H5 756, 638, 784, 691 and 222 s, about 52 minutes, or about 100 core-minutes, against the 55 estimated in the proposal: the sets are larger than the proposal's, and `--chip-grid` fits the homography a second time per trial (in the debugging run it raised the CPU time by about 70 %). The statistic itself is one pass over each searched plane plus a prefilter; a detector that used it would not need the second fit. Detection time of a restricted search was not measured.

## What was not measured

- Detection time and reads of a detector built with either stage; the counts are exact for decisions at `τ = 0` but no such detector exists.
- Orientation, format or scale searches (the factors `8`, `F`, `S`), radius 2, `--any-level`, the phone-sized images, the perspective, downscale, flip and colour sets, chip sizes other than 4.
- Other statistics for the chip grid (for example one that discounts edges at multiples of 8, or the raw instead of the prefiltered plane): the plan fixed one, and none was tried afterwards.
- `π_miss` on the 40 real images of earlier records (22 are available here); real periodic photographs beyond the textures in the 22.
- The counting script is not part of the repository; its rules are those of the plan, and its output was checked by hand against the trial records for a few trials.

## Default level `L` unchanged

Only `crates/rakkan-eval/src/main.rs` changed (the options `--chip-grid` and `--shifts`, both off by default and in every level, and the test `shifts_move_the_chip_grid_and_the_edge_energies_find_it`), and this report was added. `bash check.sh quick` passes, `cargo test --release --locked` passes (127 tests), and `rakkan-eval --synthetic 100` writes the digests of `results/default-synthetic-100.sha256` (all three match).

## Run

```
cargo build --release --locked -p rakkan-eval --bins
E=./target/release/rakkan-eval; R=datasets/wallpaper-pd-cc0/png; G="--chip-grid --threads 2"
$E --synthetic 3 --image-seed 5eed91 --level H --geometric [--chip-grid] --out runs/px/dev-...   # debugging only
$E --synthetic 100 --image-seed 5eed90 --level M [--shifts] $G --out runs/px/M1   # M4 with --shifts
$E --periodic 100 --image-seed 5eed90 --level M [--shifts] $G --out runs/px/M2    # M5
$E --images $R --level M [--shifts] $G --out runs/px/M3                           # M6
$E --images $R --level H --shifts $G --out runs/px/H5
$E --images $R --level H --geometric $G --out runs/px/H4
$E --synthetic 24 --image-seed 5eed90 --level H --geometric $G --out runs/px/H1
$E --periodic 24 --image-seed 5eed90 --level H --geometric $G --out runs/px/H3
$E --synthetic 13 --image-seed 5eed90 --level H --rotscale $G --out runs/px/H2
```

Rust 1.97.1, `Cargo.lock` unchanged, no new dependency. The 22 real images were the prepared PNGs already in `datasets/wallpaper-pd-cc0/png`; they were not fetched again.
