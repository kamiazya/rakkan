# Fixing the pixel count of one side (2026-12-05)

**Summary. Embedding on a grey canvas whose shorter side is `P = 512` pixels, resizing the change to the image, and reading after resizing the image so that its shorter side is 512 (`--fixed-px 512`, a harness option off by default) makes uniform downscales readable at level `M` and loses every centred crop, as derived. The side fixed was changed from the longer to the shorter side by a decision of 2026-12-05, before the runs reported here. Measured on 100 synthetic and 100 periodic generated images and 22 photographs at 768 × 576 and 512 × 512 (one ID each, as many unmarked trials): resizes read as is went from 0 to 146–200 of 200 (34–35 of 44 photographs), and the eight downscales of `--downscales` from 0 to 543–641 of 800 (117–120 of 176), significantly by image in every set; centred crops went from 132–200 of 200 (28–32 of 44) to 0. Untouched, JPEG and shifted images were read about as before on generated images, but at 768 × 576 the photographs lost 26 of 198 untouched trials and 28 of 166 shifted ones (six images; the shifts significantly, `p = 0.0078`). One hypothesis per image (phase `(0, 0)` of the resampled plane, `C = 1` instead of 1,024) kept every read of the uncropped synthetic images and photographs but 0.68 %, and lost 0.64–6.71 % on periodic ones, so the plan's 1 % criterion is not met. At level `H` on the photographs at 768 × 576, `fixed` with one phase per map (`C ≤ 4`) lost no uncropped read and every centred crop. Leaving the JPEG block edges out of the chip-grid statistic (`j`) removes the JPEG grid's pull (at most 32.4 % of estimates at 0 on unmarked JPEG trials, against 76–98 % for `d`) but loses up to 31.6 % (one offset per axis) and 8.8 % (two) of some set's reads: not promising by the plan. `--fixed-px` passed on no unmarked trial (15,202); the level as it is passed on the same unmarked image as before (synthetic image 15 at 768 × 576 under 50 % downscales, 2 distinct trials of 20,308). Under the significance criterion adopted on 2026-12-05 the loss criteria become non-inferiority tests; their verdict is pending: margin not yet set, and every loss is given with its 95 % interval. Nothing in a level changed.**

## Plan (fixed before any measurement)

This section was written and saved before the first evaluation run. Anything decided later is in "Decided after the plan" below, not here.

### Questions

The question is whether fixing the number of pixels of the width or the height would help. The question answers two results of `2026-12-05-prestage-experiments.md`: at `H`, keeping two sub-chip offsets per axis (`d2`) loses 2.3 % of the reads on periodic textures, above the 1 % of its decision guide; at `M`, keeping one offset per axis (`d1`) loses up to 34 %, because the JPEG 8 × 8 block grid pulls the estimate. Three readings of the idea are evaluated:

- **(i) Reader normalization.** Before reading, the reader resizes the image so that one side is `P` pixels.
- **(ii) Embedder normalization.** The embedder places the tile on a canvas whose side is `P` pixels and resizes it to the image, so that the tile's period is a fixed share of that side; the reader does (i). Chips are `c · L₀ / P` pixels of an image whose fixed side has `L₀` pixels.
- **(iii) Grids in multiples of 8.** Chips or tiles are aligned with the JPEG block grid, or kept away from it on purpose. Its reader-side form: the reader knows where the JPEG grid of the image it holds lies (at multiples of 8 from the top-left pixel), and can leave those edges out of the chip-grid statistic.

For each: the hypotheses kept `C` and the bound `B = C · N_t · a · 2⁻³²`, whether the JPEG pull goes away, what crops and resizes do, and the link with the aspect-ratio note.

### What is measured (fixed here)

**Harness options (new, off by default and in every level).** `--fixed-px P` embeds on a grey canvas whose longer side is `P` (the other side scaled with it and rounded), adds the change resized to the image with the harness's Triangle filter, and detects after resizing the image so that its longer side is `P`, which is one factor `s = max(W, H) / P` of the scale search of section 11 (the level's whole search runs on the resampled plane). `--chip-grid` now also records the column and row energies per `x mod lcm(c, 8)` (`cols8`, `rows8`); its earlier fields are unchanged. With `--fixed-px`, `--chip-grid` is taken on the resampled plane.

**E1 and E2: reading (ii) with (i), level `M`.** `P = 512`. Sizes at embedding: 768 × 576 (`--fit 768x576`: chips of 6 pixels, embedding factor 1.5) and 512 × 512 (the canvas is the image: the embedding is the level's own, and only conditions that change the size are read differently). Sets: 100 synthetic and 100 periodic images of the new image seed `0x5eed92`, and the 22 real images of `datasets/wallpaper-pd-cc0/png` (512 × 512; at 768 × 576 they are upscaled by `--fit`, so their content is smoother than that of a photograph of that size). For each set, size and condition set (standard 15, `--downscales` 10, `--shifts` 8), two runs: the level as it is (`native`) and `--fixed-px 512` (`fixed`), both with `--chip-grid`. 36 runs, one ID per image, as many unmarked as marked trials.

Variants evaluated after the fact on the `fixed` runs (passing hypotheses filtered by phase `(dx, dy)` in the resampled plane; the decision rule as in the detector):

| Variant | Hypotheses kept | `C` at `M` |
|---|---|---|
| `n-full` | the level's search on the resampled plane | 1,024 |
| `n-sub0` | sub-chip offset `(dx mod 4, dy mod 4) = (0, 0)` by convention, tile phase searched | 64 |
| `n-0` | phase `(0, 0)` only: the grid is anchored at the top-left corner | 1 |
| `n-d1`, `n-d2` | sub-chip offsets estimated by the statistic of `2026-12-05-prestage-experiments.md` on the resampled plane, best one or two per axis | 64, 256 |

**E3: reading (iii) on the reader side, level `M`.** The runs M1–M6 of `2026-12-05-prestage-experiments.md` repeated with the same commands (image seed `0x5eed90`), now recording `cols8` and `rows8`. Statistic `j` (fixed here, not tuned): for `c = 4`, `e_j[r] = cols8[4]` for `r = 0` and `(cols8[r] + cols8[r + 4]) / 2` for `r = 1, 2, 3`, so that no difference across a column `x ≡ 0 (mod 8)` enters; likewise for rows; the best one (`j1`, `C = 64`) or two (`j2`, `C = 256`) per axis, ties to the smaller `r`. Compared with `d1`, `d2` on the same trials. The native runs of E2 give a second sample of the same comparison.

**H (secondary).** Level `H` on the 22 real images at 768 × 576, standard and `--downscales`, `native` and `fixed`, without `--chip-grid`: 4 runs. Variants `n-full` (`C ≤ 4,096`), `n-sub0` (`≤ 256`) and `n-0` (`≤ 4`: one phase under each map).

Debugging only on image seed `0x5eed91` (3 images); nothing is tuned.

### What is reported (fixed here)

- Per run and condition group: reads of the full search, and for each variant the reads lost with the 95 % Clopper–Pearson upper bound, wrong IDs and `unknown`s created. Groups: *untouched* (none and the 8 JPEG conditions), *resized* (resize 75 % and 50 % as is and restored; the 8 downscales of `--downscales`), *cropped* (crop 75 % and 50 %), *shifted* (the 8 shift conditions).
- `fixed` against `native`, trial by trial (same image, ID and condition): reads gained and lost per group.
- JPEG pull: the share of unmarked JPEG trials whose estimate is 0 per axis, for `d` and `j` (native) and for `n-d` (fixed); 25 % without a pull.
- PSNR of the marked images, `native` and `fixed`.
- Unmarked trials detected by the full search (expected none).

### Decision guide (fixed here; the decision is not made here)

- **A convention replaces the phase search for images that were not cropped** if `n-0` (or `n-sub0`) loses at most 1 % of the full search's reads in the untouched and resized groups of every set, and creates no wrong ID.
- **The JPEG pull is absent** for a statistic if the share of 0 estimates on unmarked JPEG trials is at most 35 %; **present** above 50 % (the criterion of the earlier record).
- For `j1`, `j2`: promising if `π_miss ≤ 1 %` in every run and no wrong ID; not promising above 5 % in any run; in between otherwise.

### Predictions (derived before the runs, not measured)

1. `fixed` reads uniform downscales without a crop (resize as is, the downscales of `--downscales`) at about the rate at which `native` reads the restored resizes; `native` reads none of them.
2. `fixed` loses the centred crops at `M` (the resampled scale is off by `1 / 0.75` and `1 / 0.5`) and reads the shifts with a small loss (scale off by at most `3 / 768`).
3. At 768 × 576 the JPEG grid falls at multiples of `8 · 512 / 768 = 5.33` pixels in the resampled plane, so `n-d` is not pulled; at 512 × 512 untouched images keep the JPEG grid at multiples of 8 and the pull stays.
4. `n-0` keeps nearly every read in the untouched and resized groups.
5. `j` removes most of the pull.

### Note added on 2026-12-05: the side fixed was changed before these runs

The plan above is left as it was written, with its criteria. Before any run of this record, it was decided on 2026-12-05 that the side to fix is the **shorter** side, not the longer one. Every run below fixes the shorter side: `--fixed-px P` embeds on a grey canvas whose shorter side is `P` and detects after resizing the image so that its shorter side is `P`. Wherever the plan says "the longer side", read "the shorter side"; nothing else in the plan changed (the sets, sizes, conditions, variants, statistics, groups and the decision guide). What the change does to the plan's numbers, derived the same way as the plan's and before the counts were read:

- At 768 × 576 the canvas is 683 × 512 (`s_e = 576 / 512 = 1.125`, chips of 4.5 pixels), not 512 × 384 (chips of 6 pixels, factor 1.5). At 512 × 512 the canvas is still the image, but a shift by 1 to 3 pixels on one axis makes the image non-square, and the side then fixed is the shorter one.
- Prediction 2: the shifts' scale is off by at most `3 / 576`. Prediction 3: at 768 × 576 the JPEG grid falls at multiples of `8 · 512 / 576 = 7.11` pixels of the resampled plane, and the resampling's own pattern has period 8 there (section 2.2). Predictions 1, 4 and 5 are unchanged.

## Decided after the plan

1. **The side fixed** was changed to the shorter side before the runs (the note above).
2. **Debugging runs.** Before the reported runs of the first version of this record (which fixed the longer side), 3 synthetic images of seed `0x5eed91` at 768 × 576, level `M`, `native` and `fixed`, standard conditions, checked the counting script. That run showed that the bilinear resampling from 768 to 512 pixels gives the edge energies of unmarked images a period of 2 in the resampled plane, which can pull `n-d` toward odd offsets. With the shorter side fixed, one synthetic image of seed `0x5eed91` at 768 × 576 was run at level `H` with `--fixed-px 512` to check that path. Nothing was tuned.
3. **Condition groups in the tables.** The *resized* group mixes the resizes read as is with the restored ones, which `native` reads at their original size; the tables below split them (decided while writing the script, before the reported runs).
4. **The photographs** were fetched with `datasets/wallpaper-pd-cc0/fetch.sh` on 2026-12-05. The 22 used are the first 22 of the manifest (`01-landscape` to `22-dark`), the 22 of the earlier records. Every one of their prepared PNGs matched its recorded SHA-256. For `11-gradient` the downloaded JPEG did not match its recorded digest, so the script did not prepare it; preparing it by hand with `rakkan-prepare` gave a PNG that matched its recorded digest (`5cabdcec…2679`), so the pixels evaluated are the recorded ones.
5. **The acceptance criterion** was changed on 2026-12-05, after this plan was written: a change is accepted on a statistically significant difference instead of a fixed threshold. A loss criterion such as "at most 1 %" becomes a non-inferiority test, whose margin has not been set. Section 4 gives the verdicts under the plan's criteria as written and, under the new one, **pending: margin not yet set**, with the 95 % interval of each loss or difference so that any margin can be applied later.
6. **Statistics added for the new criterion** (not in the plan): for a variant against the full search, the two-sided 95 % Clopper–Pearson interval of the share of reads lost; for `fixed` against `native`, the image as the unit, as for the other comparisons under the new criterion: per image and group, (trials only `fixed` read − trials only `native` read) / trials, an exact two-sided sign test over the images whose difference is not 0, and a 95 % t interval of the mean difference. The counting script prints both.
7. **Detection time.** `--chip-grid` now also writes `detect_ms` (the detection time of a trial; with `--fixed-px` it includes the reader's resize), so that `M` can be timed; the reads do not depend on it. The 28 runs on generated images were made before this change and carry no `detect_ms`; the other runs and the timing runs carry it. Timing on one thread, with nothing else running: 20 synthetic images at 768 × 576 at `M` (standard conditions, `--chip-grid`), and 6 photographs (`01`, `05`, `09`, `13`, `17`, `21`: one or two of each kind among the 22) at 768 × 576 at `H` (standard conditions), each `native` and `fixed`.
8. **The comparison with `H`'s two candidates** of `2026-12-05-prestage-experiments.md` (the lattice stage made decisive, `c2`, and two sub-chip offsets per axis, `d2`) is made by their `C` and by their losses there, which are on other conditions; `c2` is also counted on the `H` runs of this record, since their trials carry the estimated maps (`d2` needs `--chip-grid`, which the plan left out at `H`).

## How to read this record

Tags as in `2026-12-05-error-budget.md`: **Recorded** (a number from an earlier record, with its source), **Derived** (a short argument given here; nothing is machine-checked), **Measured** (a count from the runs of this record, on the stated images and conditions, not a guarantee), **Proposal**, **Not checked**. Arithmetic by hand; `65 · 2⁻³² = 1.51 · 10⁻⁸`.

## 1. The model

| Variable | Meaning | Example value |
|---|---|---|
| `ν` | the normalization rule: none (today), the longer side, the shorter side, the width, the height, or both sides | the shorter side |
| `P` | pixels of the fixed side on the canvas (both sides: `P × Q`) | 512 |
| `L₀`, `L` | pixels of the fixed side at embedding and as read | 576, 432 |
| `s_e = L₀ / P` | the embedding factor: a chip is `c · s_e` pixels of the image | 1.125 |
| `c`, `8c` | chip and tile in canvas pixels | 4, 32 |
| `𝒦` | the transformation classes the reader covers, each with a hypothesis count `C_k` | below |
| `C`, `N_t`, `a` | hypotheses decoded per image, syndromes accepted, share of IDs accepted | `M`: 1,024, 65, 1 |

**Canvas coordinates (Derived).** Under `ν`, a canvas point `u` lies at `s_e · u` in the embedded image. After a uniform resize by `σ` and a crop that keeps the share `α` of the fixed side and removes `ℓ` pixels before it, it lies at `x = σ s_e u − ℓ`, and the current fixed side is `L = α σ L₀`. The reader of (i) maps `x` to `v = x · P / L`:

```
v = u / α − ℓ · P / L
```

So the normalized plane has the canvas's scale exactly when the fixed side was not cut (`α = 1`), whatever `σ`, and the canvas's phase exactly when, in addition, nothing was removed before the grid's origin (`ℓ = 0` on both axes). Rounding `L` to whole pixels moves the far edge by at most `P / (2L)` pixels.

## 2. The three readings

### 2.1 (i) The reader alone

**Derived.** Without (ii), the tile's period in the normalized plane is `8c · P / L₀` for an image that was only resized, and the reader does not know `L₀` (the aspect note: the reader does not know the original after a crop or a resize). So (i) alone is one factor of the scale search of section 11, the right one only for images whose fixed side was `P` when they were marked. It adds `64c²` hypotheses per map if searched besides today's reading (`B` doubles), and replaces nothing. It removes no JPEG pull and estimates nothing. (i) is useful only as the reader of (ii).

### 2.2 (ii) The embedder and the reader together

**Hypotheses by class (Derived from the canvas coordinates).**

| Class `k` | Transformations | What the reader knows | `C_k` per map | `B` at `M` (`t = 1`) |
|---|---|---|---|---|
| `U` | uniform resizes by any factor, JPEG, no crop | scale and phase `(0, 0)` | 1 | 1.5 · 10⁻⁸ |
| `X` | `U`, and crops or margins of the other side only | scale; the phase along the fixed side | `8c` (32) | 4.8 · 10⁻⁷ |
| `T` | small cuts or margins of the fixed side, within `|1/α − 1| · P ≲ c / 2` (2 pixels at `P = 512`) | scale nearly; no phase | `64c²` (1,024) | 1.55 · 10⁻⁵ |
| `F` | larger cuts of the fixed side, centred crops, rotations cropped to a rectangle | nothing | the full search with a scale factor `1/α` unknown: lost at `M`; at `H` read through the lattice stage if `1/α ≤ 1.25` (`α ≥ 0.8`), with `C ≤ 4,096` | 6.2 · 10⁻⁵ at `H` |

A reader covers a set `𝒦` of classes and decodes the union of their hypotheses; `X ⊃ U`, so a reader of `X` reads `U` at no extra cost. On an unmarked image every hypothesis of `𝒦` is decoded, so `B = C(𝒦) · N_t · a · 2⁻³²` with the largest class's count; reading `U` first and the rest only if nothing passed is the two-stage reader of section 11, whose bound for every unread and unmarked image is the sum. The hypotheses are chosen from the image size alone, without the key, so the selection lemma of `2026-12-05-prestage-detection.md` applies to each `C`.

**Today's level `M` in the same terms.** `M` covers crops of both sides and margins (any phase) and JPEG with `C = 1,024`, and no resize. (ii) with the reader of `X` covers every uniform resize, JPEG and crops of one side with `C = 32`, below `ε = 10⁻⁶` at `t = 1` (and at `t = 2`, 32 · 2,081 · 2⁻³² = 1.55 · 10⁻⁵, the bound of today's `M`), and loses every cut of the fixed side larger than about `c / 2` canvas pixels, including the centred crops of the standard conditions. It does not reduce the hypotheses of a reader that must also read crops of the fixed side; it changes which transformations are cheap.

**The JPEG pull (Derived).** A reader of `U` or `X` estimates no sub-chip offset: the convention fixes it (`U`), or the search covers all `c` values of the one free axis (`X`). The pull of `2026-12-05-prestage-experiments.md` acts on an estimate, so it does not arise. If a sub-chip estimate is still used in the normalized plane (for `T` or `F`), the JPEG grid of the image as held lies at multiples of `8 P / L` there: at multiples of 8, exactly as today, when `L = P`, and spread over the residues mod `c` when `8 P / L` is not a whole number (7.11 pixels for `L = 576`). The resampling itself then adds a pattern: its sample positions `(v + 0.5) · L / P − 0.5` repeat their fraction with period `P / gcd(P, L)` in `v` (8 for `L = 576`, the shorter side of the 768 × 576 images here; 2 for `L = 768`, seen in the debugging run; 64 for `L = 1,080`). A period that divides `c` pulls the estimate as the JPEG grid did; a period of `2c` can still weigh the residues mod `c` unequally, since `r` and `r + c` are different points of it (measured below).

**Crops and resizes (Derived).**

| Transformation | (ii), fixed side = shorter side | Today's `M` |
|---|---|---|
| uniform resize, any factor | read at `C = 1` (class `U`) | not read |
| resize, then JPEG | as `U` | not read |
| independent resizes of x and y | the other axis off by `σ_y / σ_x`: lost at `M` beyond about `c / (2P)` (0.4 %); `H` reads it through the lattice stage | lost beyond about 0.5 % (`2026-12-04-tile-shapes.md`: 22–30 of 40 real images read after 0.5 %) |
| crop of the other side, or a margin there (for example a centred square from a landscape image) | read at `C = 8c` | read |
| crop of the fixed side (for example 16 : 9 from 4 : 3) | lost at `M` beyond about 2 pixels; `H` within `α ≥ 0.8` | read |
| centred crop of both sides | lost at `M` | read |
| crop that makes the other side the shorter one | the reader normalizes the wrong side: lost, unless it tries both sides (`C × 2`) | read |
| quarter turn | the shorter side stays the shorter side; the tile is turned, as today (not read by any level) | not read |

**Which side to fix (Derived; decided on 2026-12-05: the shorter side).** The side fixed is the side whose crops are lost. Fixing the shorter side makes a crop to a squarer aspect on the long side (a square crop of a landscape photograph) a class-`X` crop; fixing the longer side does the same for crops that cut the short side (16 : 9 from 4 : 3). Which crops occur in use was not measured anywhere in these records.

**The aspect ratio (Derived; `2026-12-05-aspect-patterns.md`).** "The shorter side" is a rule with `K = 2` aspect bins (landscape, portrait) that the reader takes from the image as held, narrowed to `w = 0`: a crop that changes which side is longer loses the read, and searching both bins doubles `C`. Fixing both sides (a `P × Q` canvas, stretched to the image whatever its aspect) needs no aspect at all and makes independent resizes of x and y class `U`, but then every crop changes one scale, so only `U` without crops remains; the chips become rectangles of `c · W₀ / P × c · H₀ / Q` pixels. Neither carries the aspect into the pattern; the crop's offset modulo the tile period remains in the phase as before, now in canvas pixels.

**Costs (Derived; partly measured below).** (1) The number of tiles is fixed at about `(P / 8c) · (P / (8c r))` for an aspect `r ≤ 1` (256 at `P = 512` and a square, about 341 at 4 : 3), whatever the image size: a large image gets larger chips, not more tiles. Every pixel still carries one chip, so under white noise a bit's statistic is unchanged; content is stronger at the lower frequency of larger chips (not measured), and an image whose shorter side is below `P` gets chips smaller than `c` pixels. (2) The chips are resampled at embedding unless `s_e = 1`, which lowers their energy (PSNR below) and blurs their edges. (3) Images marked under `ν` are read only by a reader of `ν`; a detector that reads both the earlier marks and the new ones pools their hypotheses, like formats (`2026-12-05-format-count.md`). (4) Time: the search runs on a plane of about `P × P / r` pixels plus one resample, so it falls for images whose shorter side is larger than `P` and rises for smaller ones (measured below for 768 × 576 at `M` and `H`).

### 2.3 (iii) Grids in multiples of 8

**Recorded and derived.** Today's grid is already aligned with the JPEG grid at embedding: both start at the top-left pixel, the tile period `8c = 32` is a multiple of 8 and `c = 4` divides 8. That is why the standard conditions of `2026-12-05-prestage-experiments.md` (M1–M3, crops by multiples of 8) lost nothing to the pull. The JPEG grid is always that of the image as held, at multiples of 8 from its top-left pixel; the chip grid is that of the embedding. Any crop by a number of pixels that is not a multiple of `c` separates them, and no choice at embedding can keep them together afterwards:

- **Chips of 8 pixels** (`c = 8`), aligned at embedding, make the mark constant inside each JPEG block of an uncropped image, so it lives in the blocks' DC coefficients. After a crop that is not a multiple of 8 the pull returns at `c = 8` as at `c = 4`, the phases searched grow to `64c² = 4,096` (`B` × 4), and at equal PSNR `c = 8` read fewer real images than `c = 4` in every condition (Recorded, `2026-11-30-synthetic-chip-size.md`: 35 against 40 of 40 untransformed).
- **An offset on purpose** (the chip grid placed `c / 2` from the JPEG grid at embedding) makes the pull point away from the truth on every uncropped JPEG image, which today it points at: worse.
- **The reader side.** The reader knows where the JPEG grid of the image it holds lies, so it can leave the differences across `x ≡ 0 (mod 8)` and `y ≡ 0 (mod 8)` out of the chip-grid statistic (the statistic `j` of the plan). This keeps `C` (64 or 256 at `M`), needs no change of the embedding, and is measured below (E3). It does not apply to a JPEG compression made before a crop (the grid then moved with the crop), nor in a plane warped by `H`'s maps, where the JPEG grid is no longer on columns.

## 3. Results (Measured)

Level `M`, one ID per image, as many unmarked as marked trials, the shorter side fixed at `P = 512`: the 36 runs of E2 on the 100 synthetic and 100 periodic images of image seed `0x5eed92` and the 22 photographs, the six runs M1–M6 of E3 (image seed `0x5eed90`; M3 and M6 on the photographs), and the four runs at level `H` on the photographs at 768 × 576. Counts from `crates/rakkan-eval/fixed-pixels-count.py`. No variant created a wrong ID or an `unknown` in any run (every restricted decision was the embedded ID or nothing). The `native` runs and E3 repeat the commands of the first version of this record and gave the same counts; only the `fixed` runs depend on the side fixed.

### 3.1 E2: `fixed` against `native`, reads of the full search

Right IDs of the full search, `native` → `fixed`. *Untouched*: none and the 8 JPEG conditions (900 trials per 100 images); *resized as is*: resize 75 % and 50 % (200); *restored*: the same resized back to the original size (200); *downscales*: the 8 resize conditions of `--downscales` (bilinear and Lanczos, 75 % and 50 %, each also with JPEG 75; 800); *cropped*: crop 75 % and 50 % (200); *shifted*: the 8 conditions of `--shifts` (800). The photographs are 22 images, so their counts are of 198, 44, 44, 176, 44 and 176 trials.

| Size | Set | Untouched | Resized as is | Restored | Downscales | Cropped | Shifted |
|---|---|---|---|---|---|---|---|
| 768 × 576 | synthetic | 900 → 892 | 0 → 200 | 199 → 200 | 0 → 641 | 200 → 0 | 800 → 800 |
| 768 × 576 | periodic | 685 → 744 | 0 → 157 | 148 → 156 | 0 → 601 | 142 → 0 | 614 → 632 |
| 768 × 576 | photographs | 198 → 172 | 0 → 34 | 43 → 34 | 0 → 120 | 32 → 0 | 166 → 138 |
| 512 × 512 | synthetic | 900 → 900 | 0 → 199 | 199 → 199 | 0 → 592 | 200 → 0 | 800 → 796 |
| 512 × 512 | periodic | 702 → 702 | 0 → 146 | 149 → 149 | 0 → 543 | 132 → 0 | 614 → 591 |
| 512 × 512 | photographs | 171 → 171 | 0 → 35 | 35 → 35 | 0 → 117 | 28 → 0 | 137 → 131 |

The same comparison with the image as the unit (section "Decided after the plan", point 6): images better / worse, sign-test `p`, and the mean difference in points with its 95 % t interval. Groups in which no image differs are left out (the untouched and restored groups at 512 × 512, and every group the table shows unchanged).

| Size, set | Group | Better / worse | `p` | Mean difference (95 % interval) |
|---|---|---|---|---|
| 768, synthetic | untouched | 0 / 4 | 0.12 | −0.89 (−1.76 to −0.02) |
| 768, synthetic | resized as is, downscales | 100 / 0 | 1.6 · 10⁻³⁰ | +100.0; +80.1 (+78.5 to +81.7) |
| 768, synthetic | cropped | 0 / 100 | 1.6 · 10⁻³⁰ | −100.0 |
| 768, periodic | untouched | 14 / 8 | 0.29 | +6.6 (−2.0 to +15.1) |
| 768, periodic | restored | 15 / 11 | 0.56 | +4.0 (−4.9 to +12.9) |
| 768, periodic | downscales | 82 / 0 | 4.1 · 10⁻²⁵ | +75.1 (+67.7 to +82.6) |
| 768, periodic | cropped | 0 / 75 | 5.3 · 10⁻²³ | −71.0 (−79.6 to −62.4) |
| 768, periodic | shifted | 14 / 14 | 1 | +2.3 (−5.8 to +10.3) |
| 768, photographs | untouched | 0 / 4 | 0.12 | −13.1 (−27.2 to +0.9) |
| 768, photographs | resized as is | 18 / 0 | 7.6 · 10⁻⁶ | +77.3 (+59.5 to +95.0) |
| 768, photographs | restored | 0 / 5 | 0.062 | −20.5 (−38.1 to −2.8) |
| 768, photographs | downscales | 19 / 0 | 3.8 · 10⁻⁶ | +68.2 (+52.6 to +83.7) |
| 768, photographs | cropped | 0 / 19 | 3.8 · 10⁻⁶ | −72.7 (−89.1 to −56.4) |
| 768, photographs | shifted | 0 / 8 | 0.0078 | −15.9 (−27.8 to −4.0) |
| 512, synthetic | downscales | 100 / 0 | 1.6 · 10⁻³⁰ | +74.0 (+72.5 to +75.5) |
| 512, synthetic | shifted | 0 / 4 | 0.12 | −0.50 (−0.99 to −0.01) |
| 512, periodic | downscales | 78 / 0 | 6.6 · 10⁻²⁴ | +67.9 (+60.0 to +75.8) |
| 512, periodic | cropped | 0 / 72 | 4.2 · 10⁻²² | −66.0 (−74.8 to −57.2) |
| 512, periodic | shifted | 1 / 10 | 0.012 | −2.9 (−5.5 to −0.2) |
| 512, photographs | downscales | 19 / 0 | 3.8 · 10⁻⁶ | +66.5 (+53.2 to +79.8) |
| 512, photographs | cropped | 0 / 15 | 6.1 · 10⁻⁵ | −63.6 (−84.4 to −42.9) |
| 512, photographs | shifted | 0 / 2 | 0.5 | −3.4 (−8.3 to +1.5) |

The resized-as-is rows not shown are like the downscales (`p ≤ 3.8 · 10⁻⁶` and +73 to +100 points in every set and size).

- **Downscales without a crop are read** (prediction 1 holds): `native` reads none of the resizes as is, `fixed` reads them at about the rate at which `native` reads the restored ones, significantly in every set and size. The losses inside *downscales* are mostly the 50 % downscales followed by JPEG 75, where chips of 2 to 2.25 pixels are mostly erased.
- **Centred crops are lost** (prediction 2 holds): 0 in every `fixed` run, against 132–200 of 200 and 28–32 of 44 for `native`, significantly in every set.
- **Shifts** (at most 3 pixels removed) are read as before on synthetic images and at 768 × 576 on periodic ones; `fixed` loses significantly on the periodic images at 512 × 512 (27 trials lost, 4 gained) and on the photographs at 768 × 576 (28 lost, 0 gained).
- **The photographs at 768 × 576 lose reads that `native` has**: 26 of 198 untouched trials, 9 of 43 restored ones, 28 shifted ones; all on six images, by uncropped trials read of 13: `16-texture` and `18-texture` none, `07-sky` 3, `22-dark` 7, `19-texture` and `21-dark` 11. At 512 × 512, where the canvas is the image, nothing untouched is lost. The cause was not separated (section 5). On the periodic images at 768 × 576 `fixed` reads more untouched trials than `native` (+59 net), not significantly by image.
- **PSNR** (mean over the marked images): `native` 42.11–42.15 dB at both sizes; `fixed` 42.73–42.76 dB at 768 × 576 (minimum 42.60) and 42.12–42.15 dB at 512 × 512. The change resized from the canvas has less energy than the level's own chips, as derived (section 2.2, cost 2), less so than with the longer side fixed (43.24 dB in the first version, factor 1.5 instead of 1.125).

### 3.2 E2: conventions and estimates on the `fixed` runs

Reads of the full search lost by each restricted variant, in % of the full search's reads, with the two-sided 95 % Clopper–Pearson interval in brackets for `n-0`. `n-sub0` lost exactly the reads of `n-0` in every group of every run. *Std* is the standard set's untouched, resized-as-is and restored groups; *down* is the `--downscales` set's untouched and downscale groups.

| Size, set | Groups | `n-0` (`C = 1`) | `n-d1` (64) | `n-d2` (256) |
|---|---|---|---|---|
| 768, synthetic | std | 0, 0, 0 [0–0.41, 0–1.83, 0–1.83] | 0, 0, 0 | 0, 0, 0 |
| 768, synthetic | down | 0, 0 [0–1.83, 0–0.57] | 0, 0.78 | 0, 0.16 |
| 768, synthetic | shifted | 47.3 | 0 | 0 |
| 768, periodic | std | 2.82 [1.76–4.28], 0.64 [0.02–3.50], 2.56 [0.70–6.43] | 15.7, 5.73, 4.49 | 4.70, 1.27, 1.92 |
| 768, periodic | down | 3.59 [1.33–7.66], 1.00 [0.37–2.16] | 14.4, 12.3 | 4.79, 4.66 |
| 768, periodic | shifted | 53.8 | 17.7 | 6.33 |
| 768, photographs | std | 0, 0, 0 [0–2.12, 0–10.3, 0–10.3] | 0, 2.94, 2.94 | 0, 2.94, 2.94 |
| 768, photographs | down | 0, 0 [0–9.25, 0–3.03] | 0, 7.50 | 0, 2.50 |
| 768, photographs | shifted | 60.1 | 10.9 | 2.17 |
| 512, synthetic | std | 0, 0, 0 [0–0.41, 0–1.84, 0–1.84] | 0, 0, 0 | 0, 0, 0 |
| 512, synthetic | down | 0, 0.68 [0–1.83, 0.18–1.72] | 0, 0.68 | 0, 0.51 |
| 512, synthetic | shifted | 45.0 | 4.27 | 0.38 |
| 512, periodic | std | 5.98 [4.35–8.00], 4.79 [1.95–9.63], 6.71 [3.27–12.0] | 13.1, 11.0, 12.8 | 4.99, 2.05, 3.36 |
| 512, periodic | down | 5.77 [2.67–10.7], 5.34 [3.61–7.58] | 12.2, 12.3 | 5.13, 3.50 |
| 512, periodic | shifted | 47.9 | 22.5 | 9.31 |
| 512, photographs | std | 0, 0, 0 [0–2.13, 0–10.0, 0–10.0] | 4.09, 0, 0 | 4.09, 0, 0 |
| 512, photographs | down | 0, 0 [0–9.25, 0–3.10] | 5.26, 0.85 | 5.26, 0 |
| 512, photographs | shifted | 45.8 | 23.7 | 11.5 |

- **The convention `n-0`** (one hypothesis: phase `(0, 0)` of the resampled plane) keeps every read of the synthetic images and the photographs but 0.68 % (4 of 592 synthetic downscales at 512 × 512), and loses 0.64–6.71 % on the periodic ones (prediction 4 holds for the synthetic images and the photographs). Shifts move the phase, as derived (class `T`), and `n-0` loses 45–60 % of them.
- **The estimated offsets `n-d1`, `n-d2`** read most shifts of synthetic images (at most 4.3 % lost) but lose up to 23.7 % (`n-d1`) and 11.5 % (`n-d2`) on periodic images and photographs.

### 3.3 The JPEG pull

Share of unmarked trials whose best offset estimate is 0, per axis (25 % without a pull); the guide's "absent" is at most 35 %, "present" above 50 %.

| Statistic | Unmarked JPEG trials | Unmarked trials without JPEG |
|---|---|---|
| `d` (`native`, 24 runs: E3 and the `native` runs of E2) | 76.2–97.7 % | 11.4–43.1 % |
| `j` (`native`, same trials) | 4.1–32.4 % | 22.7–46.6 % |
| `n-d` (`fixed`, 768 × 576, 9 runs) | 19.3–44.3 % | 23.0–50.0 % |
| `n-d` (`fixed`, 512 × 512, 9 runs) | 27.8–90.8 % | 15.3–64.7 % |

- **`d` is pulled** in every run, as in `2026-12-05-prestage-experiments.md`.
- **`j` removes the pull by the guide's criterion** in every run (prediction 5 holds for the share of 0 estimates): at most 32.4 % on JPEG trials.
- **`n-d` at 768 × 576** is no longer pulled as strongly as with the longer side fixed (12.6–75.9 % there): with JPEG the share is 19.3–44.3 %, absent by the guide in 5 of the 9 runs and between the two thresholds in 4 (38.4–44.3 %: the standard and downscale runs of the synthetic images, the standard runs of the periodic images and the photographs); without JPEG it is about the same (23.0–50.0 %), so what remains is mostly not the JPEG grid's (prediction 3 holds in part). **At 512 × 512** untouched images keep the JPEG grid at multiples of 8, and the pull stays in the standard and downscale sets (76.2–90.8 %); in the shift sets the image is no longer square, the plane is resampled, and the share falls to 27.8–48.9 %.

### 3.4 E3: the statistic `j` against `d`

Reads lost (%) by restricting the full search of the `native` runs to the estimated offsets: the six runs of E3 and the 18 `native` runs of E2 (24 runs). *Untouched* includes the untouched conditions of the `--downscales` runs; *resized, cropped* is the standard set's resized and cropped groups.

| Group | `d1` | `j1` | `d2` | `j2` |
|---|---|---|---|---|
| synthetic, untouched, resized, cropped | 0 | 0–0.89 | 0 | 0 |
| synthetic, shifted | 11.3–11.9 | 3.0–3.1 | 1.1–1.4 | 0.25–0.38 |
| periodic, untouched | 6.6–13.1 | 21.1–31.6 | 0.7–5.1 | 1.3–8.3 |
| periodic, resized, cropped | 9.7–13.5 | 6.6–11.7 | 1.7–4.7 | 1.7–5.9 |
| periodic, shifted | 30.1–34.4 | 17.3–20.2 | 3.4–7.8 | 3.3–7.4 |
| photographs, untouched | 2.3–5.3 | 4.5–11.1 | 2.3–5.3 | 2.3–8.8 |
| photographs, resized, cropped | 0–1.3 | 0–1.6 | 0–1.3 | 0 |
| photographs, shifted | 24.1–27.1 | 8.4–8.8 | 4.8–8.0 | 3.6–6.6 |

`j` helps where the JPEG grid pulls `d` (the shifts) and hurts on untouched periodic textures and photographs, where leaving out every eighth difference also leaves out part of the mark's own edges: `j1` loses up to 31.6 % there.

### 3.5 Level `H` on the photographs at 768 × 576

| Set | Group | `native` → `fixed` | `n-0` (`C ≤ 4`) lost | `c2` lost (`native`; `fixed`) |
|---|---|---|---|---|
| standard | untouched | 198 → 198 of 198 | 0 [0–1.85 %] | 0; 0 |
| standard | resized as is | 43 → 44 of 44 | 0 [0–8.04 %] | 0; 0 |
| standard | restored | 44 → 44 of 44 | 0 [0–8.04 %] | 0; 0 |
| standard | cropped | 41 → 0 of 44 | — | 0; — |
| `--downscales` | untouched | 44 → 44 of 44 | 0 [0–8.04 %] | 0; 0 |
| `--downscales` | downscales | 165 → 171 of 176 | 0 [0–2.13 %] | 0; 0 |

- `H` today reads the downscales already (its lattice stage estimates the scale), so `fixed` changes little there: 8 trials gained and 2 lost (5 images better, 2 worse, `p = 0.45`, +3.4 points, 95 % interval −1.5 to +8.3).
- `fixed` loses the centred crops at `H` too (41 of 44 → 0; 21 images worse, `p = 9.5 · 10⁻⁷`): crops of 75 % and 50 % are beyond the `α ≥ 0.8` that the lattice stage could absorb (section 2.2, class `F`).
- **One phase per map** (`n-0`, `C ≤ 4`) lost no read of `fixed` in any uncropped group (the plan's secondary question, on these 22 photographs and conditions).
- PSNR: `native` 36.13 dB (minimum 36.09), `fixed` 36.76 dB (minimum 36.60).

**Against `H`'s two candidates** of `2026-12-05-prestage-experiments.md`, which keep the crops: `c2` (`C ≤ 2,048`) lost 0–0.65 % of the reads of the photographs there and 5.6 % of the periodic ones, and lost none here, `native` or `fixed`; `d2` (`C ≤ 1,024`) lost 0–0.43 % of the photographs' reads and 2.3 % of the periodic ones there (not counted here). `fixed` with `n-0` has `C ≤ 4`, 256 to 512 times fewer hypotheses, and lost nothing on the uncropped photographs here, but reads no centred crop. The conditions differ (geometric distortions and shifts there, the standard set and downscales here) and the periodic images were not run at `H`, so this is not a comparison on the same trials.

### 3.6 Time (one thread)

Median detection time per trial (`detect_ms`, including the reader's resize for `fixed`), one thread, nothing else running; `M` on 20 synthetic images, `H` on 6 photographs, both at 768 × 576 with the standard conditions (600 and 180 trials). *Smaller*: the resizes as is and the crops, which leave an image of 288 to 432 pixels on its shorter side.

| Level | Trials | `native` (ms) | `fixed` (ms) |
|---|---|---|---|
| `M` | 768 × 576 (untouched, restored), marked and unmarked | 44 | 38–39 |
| `M` | smaller | 19–20 | 37–40 |
| `H` | 768 × 576, marked / unmarked | 912–918 / 832–893 | 895–913 / 959–978 |
| `H` | smaller | 448–483 | 858–978 |

At `M` the resampled plane (683 × 512) has 79 % of the pixels of a 768 × 576 image, and `fixed` is about 12 % faster there; an image whose shorter side is below 512 is resized up to it, so a smaller image costs about twice what `native` spends on it. At `H`, at full size, `fixed` takes about the same on marked trials (1–2 % less) and 7–18 % more on unmarked ones, and smaller images again cost about twice as much. The whole runs took 34.0 s (`native`) and 35.7 s (`fixed`) at `M`, 144 s and 172 s at `H`. The restricted variants (`n-0`) were not timed: they decode fewer hypotheses but this harness always runs the full search.

### 3.7 Unmarked trials

- **`fixed`**: no detection and no `unknown` in the 15,202 unmarked trials of its 20 runs. The fair-coin expectation, from the bounds of today's levels (`1.55 · 10⁻⁵` per image at `M`, at most `6.2 · 10⁻⁵` at `H`), is at most 0.26.
- **`native`**: 3 detections in the 20,308 unmarked trials of its 26 runs (at most 0.34 expected), all on one image, as in the first version of this record: synthetic image 15 of image seed `0x5eed92` at 768 × 576, read as the ID `0xECC63E9B` at the phase `(13, 6)`, under the bilinear 50 % downscale (one trial, which the standard run and the `--downscales` run both contain) and the Lanczos 50 % downscale. So it is 2 distinct trials on one image, both under conditions in which `native` reads no marked image. It was not investigated further. `--fixed-px` reads that image's downscales on another plane, and did not pass on it.

  **Note added on 2026-12-05.** A later look at the same trials in `2026-12-05-level-m-image-15.md` found that the 2 distinct trials read one content word: the Lanczos 50 % downscale differs from the bilinear one in a single position, which the `t = 1` decoder corrects. The passing packet has smoothness 100, the smooth-packet mechanism of `2026-12-04-risky-ids.md`. The counts above are unchanged.

- Two unmarked trials of M1 were `unknown` because no hypothesis was decodable, as in `2026-12-05-prestage-experiments.md`.

## 4. Against the decision guide

Under the plan's criteria as written, on the generated images and the 22 photographs:

- **A convention replacing the phase search for images that were not cropped: not met.** `n-0` and `n-sub0` lose at most 0.68 % on the synthetic images and nothing on the photographs, but 0.64–6.71 % on the periodic ones, in the untouched and resized groups at both sizes; no wrong ID was created. At level `H` (photographs only) `n-0` lost nothing. Under the significance criterion this is a non-inferiority test: **pending: margin not yet set**; the intervals of section 3.2 reach up to 12.0 % on the periodic images and 10.3 % on the photographs' small groups.
- **The JPEG pull:** present for `d` in every run; absent for `j` in every run; for `n-d` at 768 × 576 absent in 5 of 9 runs and between the thresholds in 4 (38.4–44.3 %, about as high without JPEG); at 512 × 512 present wherever the image stays square.
- **`j1`, `j2`: not promising** (`j1` loses up to 31.6 % and `j2` up to 8.8 % in some run, above 5 %). Under the new criterion the 5 % and 1 % thresholds would also become a comparison with a margin: **pending: margin not yet set**.
- **`fixed` against `native`** (not a criterion of the plan, which compared the variants only): under the significance criterion, `fixed` reads significantly more uniform downscales and significantly fewer centred crops in every set; it also loses significantly on shifts of the periodic images at 512 × 512 and of the photographs at 768 × 576. Whether it may replace today's reading for some use is a non-inferiority question for the groups it does not improve: **pending: margin not yet set**.

## 5. What was not measured or not done

- **Causes not separated.** Why `fixed` loses six photographs at 768 × 576 (the resampling at embedding, the reader's resize, the content's own period: three of them are textures); why `n-0` loses 0.6–6.7 % of periodic reads; whether the period-8 pattern of the resampling from 576 to 512 pixels pulls `n-d` (section 3.3 cannot separate it from content).
- **`H` on generated images**, and `H` at 512 × 512; `c2 + n-0` and `d2` on the `H` runs (`d2` needs `--chip-grid`).
- **Time** of the restricted variants (`n-0`, `n-sub0`); time at 512 × 512 and on the full sets (one thread, on subsets only, section 3.6).
- **The form in the error-budget model** of `2026-12-05-error-budget.md` is only sketched in section 2.2 (a class-dependent `C`: 1 for `U`, `8c` for `X`, the level's for `T` and `F`); no budget was computed with the measured losses.
- Other `P`, other sizes and aspects (a portrait image, a crop that changes which side is shorter), fixing both sides, chip sizes other than 4, `t = 2`.

## Open decisions

1. **The non-inferiority margin** for the loss criteria of this plan and for `fixed` against `native` (section 4).
2. **The false detection of `native` level `M`** on synthetic image 15 at 768 × 576 (section 3.7) is recorded here; whether it needs its own investigation or record, like the recurring pairs of `2026-12-05-key-false-passes.md`, is open.
3. **Whether centred crops or uniform downscales matter more** for a use: `fixed` trades one for the other, at `M` and `H` alike.

## Default level `L` unchanged

Only `crates/rakkan-eval/src/main.rs` changed: the option `--fixed-px`, off by default and in every level; the fields `cols8` and `rows8` in the `chip_grid` records of `--chip-grid`, which now also writes `detect_ms` (its earlier fields are unchanged; the shape of its output records changes); and the test `fixed_pixels_read_at_the_canvas_phase_after_a_downscale`. The counting script `crates/rakkan-eval/fixed-pixels-count.py` was added. `cargo test --all-features --locked` passes, and `rakkan-eval --synthetic 100` writes the digests of `crates/rakkan-eval/default-output.sha256` (all three match).

## Run

```
datasets/wallpaper-pd-cc0/fetch.sh
mkdir -p runs/fp/real; for n in $(cut -f1 datasets/wallpaper-pd-cc0/manifest.tsv | sed -n 2,23p); do ln -s ../../../datasets/wallpaper-pd-cc0/png/$n.png runs/fp/real/; done
cargo build --release --locked -p rakkan-eval --bins
E=./target/release/rakkan-eval; R=runs/fp/real; G="--chip-grid --threads 2"
# E3: M1, M2, M3 (image seed 5eed90), and M4, M5, M6 with --shifts
$E --synthetic 100 --image-seed 5eed90 --level M [--shifts] $G --out runs/fp/E3-M1   # E3-M4
$E --periodic 100 --image-seed 5eed90 --level M [--shifts] $G --out runs/fp/E3-M2    # E3-M5
$E --images $R --level M [--shifts] $G --out runs/fp/E3-M3                           # E3-M6
# E2: for SRC in "--synthetic 100 --image-seed 5eed92", "--periodic 100 --image-seed 5eed92", "--images $R";
# FIT in "--fit 768x576", none (512); SET in none, --downscales, --shifts; each once as is (native)
# and once with --fixed-px 512 (fixed)
$E SRC FIT --level M SET $G [--fixed-px 512] --out runs/fp/M-...
# H: SET in none, --downscales; native and fixed
$E --images $R --fit 768x576 --level H SET --threads 2 [--fixed-px 512] --out runs/fp/H-...
# timing, one thread, nothing else running (T: the 6 photographs 01, 05, 09, 13, 17, 21)
$E --synthetic 20 --image-seed 5eed92 --fit 768x576 --level M --chip-grid --threads 1 [--fixed-px 512] --out runs/fp/T-M-...
$E --images T --fit 768x576 --level H --threads 1 [--fixed-px 512] --out runs/fp/T-H-...
# counts: one run, or a fixed run against its native run
python3 crates/rakkan-eval/fixed-pixels-count.py runs/fp/M-768-per-std-fixed runs/fp/M-768-per-std-native
```

Rust 1.97.1, `Cargo.lock` unchanged, no new dependency; a 4-core machine, two runs at a time with 2 threads each: about 13 minutes for the 28 runs on generated images and 11 minutes for the 18 runs on photographs. The raw output is not committed.
