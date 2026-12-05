# A rectangular lattice estimate for level `H` (2026-12-05)

**Conclusion. At level `H`, estimating a rectangular tile's lattice on the image as it is, instead of on a plane stretched to make the tile square, reads what the stretch loses, at the same budget of at most 4,096 hypotheses per read. The stretch is exactly a change of basis (checked against the code), and taking its map back multiplies an off-diagonal error by up to `ρ = max(w, h) / min(w, h)` (4 for 4 × 16, 16 for 2 × 32). On 200 new generated images (400 paired trials per cell, 16 conditions), under six rotations from ±5° to ±20°: 2 × 32 read 2,136 of 2,400 directly against 12 through the stretch (+88.5 points, 2,125 gained, 1 lost), and 4 × 16 read +4.2 points more (102 gained, 0 lost). By the rules fixed before the run, the direct estimate is better for 2 × 32; for 4 × 16 the gain is significant but below the planned +5 points, and under the significance criterion adopted on 2026-12-05 it is significant (31 images better, 0 worse). No unmarked image was detected and no wrong ID was read. With one thread, the direct estimate takes 371 ms (4 × 16) and 341 ms (2 × 32) per image against the stretch's 243 ms and 87 ms, both below the library's 770 ms for 8 × 8. On 22 photographs 2 × 32 still reads 18–36 points less than 8 × 8, because of the read, not the estimate. It was decided on 2026-12-05 that the direct estimate is to become part of the library and that 2 × 32 is not added as a format; nothing in the library changed with this report.**

## Question

Level `H` synchronizes with the library's lattice estimate, which assumes the square tile lattice `8c · Z²`. `rakkan-tiles sync` reaches a tile of another shape `w × h` (`w · h = 64`) by resampling the plane so that the tile becomes square, estimating there, and taking the map back (`2026-12-04-tile-shapes.md`, C; `tile_frame` for the choice of basis). `2026-12-05-format-count.md` found that 2 × 32 loses most rotations, the stretch in x and the 50 % downscale at `H`, all losses of the estimate. This report

1. writes the stretch as a change of basis with the tile's sides as variables, checks the code against it, and derives how much an error of the estimate grows when it is taken back;
2. builds an estimate of the rectangular lattice on the plane as it is (research tool only), from the library's parts;
3. compares the two on the same hypothesis budget, with 8 × 8 as the reference, for the shapes 8 × 8, 4 × 16 and 2 × 32 at level `H`;
4. evaluates rotations up to ±20° under a plan fixed before the measurements.

A format's tile shape is a variable of the model here: `w × h` with `w · h = 64` and chip `c`. The shapes 4 × 16 and 2 × 32 are examples of it, not a list of supported formats.

## Plan, fixed before the measurements

Written before the rectangular estimate was implemented and before any image of this report was read by an estimate. The images were generated just before this plan was written (by the harness, image seeds below); none of them had been read. Things decided after this plan are listed under "Decided after the plan".

### Estimators compared (the same hypothesis budget)

- **Reference, 8 × 8**: level `H` as in the library (`rakkan-tiles` reproduces `detect_synced` bit for bit at 8 × 8; test `level_h_square_is_the_library_and_a_rectangle_is_synchronized`).
- **Stretch** (for 4 × 16 and 2 × 32): `rakkan-tiles sync` with the maps in the tile's frame (`frame`), as measured in `2026-12-05-format-count.md`.
- **Direct** (for 4 × 16 and 2 × 32): the global maps from the new rectangular estimate on the plane as it is; the homography from windows is the stretch variant's (unchanged), so that the two variants differ only in the global maps.
- **Budget**: both search the plane as it is, at most `sync.candidates = 2` estimated maps and at most one homography, each with the `64c²` phases of the tile: at most `4 · 64 · 16 = 4,096` hypotheses per read at `c = 4`, the bound of level `H`. The mean number of planes searched is reported per variant. Neither variant looks at the key or the ID.

### Samples

- **Generated, new**: 100 synthetic images (image seed `0x5eed80`) and 100 periodic images (image seed `0x5eed80`), 512 × 512, from `rakkan-eval --synthetic/--periodic --write-sources`. Not used in any earlier report.
- **Real, reused**: the 22 photographs of `datasets/wallpaper-pd-cc0` (512 × 512). Every one of them was used in earlier reports, so they are descriptive only and not part of any decision rule.
- **Tuning**: 20 synthetic and 20 periodic images with image seed `0x5eed7e`. Every choice made while building the direct estimate is made on these alone; they are not reported as results.
- **Marks**: 2 IDs per image from the stream of `ID_SEED`, the mark of family member 1, read by member 1's own reader: 400 paired trials per cell on the generated images (200 per kind), 44 on the real ones.
- **Unmarked**: every image, read by members 0 and 1 of each shape and variant under none, JPEG 75, rotations +5°, −15° and +20°, and the 50 % downscale.

### Conditions

Level `H`'s existing conditions of `rakkan-tiles sync` (none; JPEG 75 4:2:0; rotations +3°, −10°, +3° with JPEG 75; stretches 110 % × 100 % and 100 % × 110 %; keystone 4 %; downscales 75 % and 50 %) and the rotations **+5°, −5°, +15°, −15°, +20°, −20°** (about the centre, bilinear, the largest centred rectangle of the original's aspect, as the existing rotations). 16 conditions.

### What is measured

Per (shape, variant, condition): right IDs, wrong IDs, `unknown`; trial by trial against the stretch variant: trials only the direct variant reads (gained) and trials only the stretch variant reads (lost); the error of the estimate (the largest entry difference between the condition's map and the nearest searched map, the identity included); the planes searched; time per image (single thread): estimate (maps and homography) and the whole read (estimate, resampling, phase sums, decoding).

### Decision rules (generated images, 400 paired trials per cell)

- **"Direct is better under rotation" for a shape** if both: (a) pooled over the six new rotation conditions (2,400 paired trials), the exact two-sided McNemar test on the discordant trials gives `p < 0.01` with more gains than losses, and the difference is at least +5 points; (b) in none of the six rotation conditions are there more losses than gains with McNemar `p < 0.05 / 6`.
- **"No loss elsewhere"** for a shape if both: (c) summed over all 16 conditions, the direct variant loses at most 1 % of the trials that the stretch variant reads; (d) in no condition does the 95 % interval of the difference lie below −5 points (the rule of `2026-12-05-format-count.md`, interval `d ± 1.96 √((n₁₀ + n₀₁) / n² − d² / n)`).
- **"Direct is better than stretch"** for a shape only if (a) to (d) all hold. Otherwise the result is reported as it is (better under rotation only, not better, or worse).
- **Against 8 × 8**, each rectangle's variants are also compared with 8 × 8 trial by trial with the ±5 rule (descriptive).
- **False detections**: unmarked detections and `unknown`s of each variant against the sum of their fair-coin expectations (one-sided Poisson tail); a wrong ID read by a mark's own reader is reported one by one. An excess at `P < 0.01` in either variant is reported as a failure of that variant, whatever its gains.
- **Time**: descriptive. A direct estimate that takes more than twice the stretch's time per image is reported as a cost.
- **Real photographs**: descriptive only (reused, 44 trials per cell).

### If the time is short

The 16 conditions, both variants and both rectangles are kept; the number of IDs per image is cut first (to 1), then the periodic images; any cut is stated with the reason.

## Decided after the plan

- **The details of the direct estimate** were fixed while building it, on the tuning images only (two runs of `rect` on them, 1 ID per image): the refined basis is put in the tile's frame again (the integer peaks' direction is too rough to reduce the long vector against the short one: on a tuning image at +3° the first version returned the basis `(a, b − a)`); a fit that makes the basis nearly collinear or shorter than a pixel is dropped, and a coarse basis outside the annuli is not refined (one tuning read took 528 s through the index-2 superlattices of `dense`; with the check, its slowest read took 1.8 s and no read of the tuning run changed its result). The lag rule (the library's with the longer side) and the vote's vectors (16 per annulus) were chosen before the first tuning run and not changed.
- **The McNemar test was fixed after the evaluation run had been read.** The first summary computed it as twice `binomial_at_least`, which underflows for thousands of trials (2,125 gained against 1 lost gave `p = 1`, so rule (a) printed "false" for 2 × 32) and cancels to 0 or 10⁻¹⁵ for hundreds. It is now summed in logarithms (test `mcnemar_is_the_binomial_tail`), and both summaries were written again from the unchanged reads (`rect-summary`). With the fixed test, rule (a) holds for 2 × 32; for 4 × 16 it still fails, on the 5-point margin, not on `p`. No threshold of the plan was changed.
- **Time** was also measured in a separate run with one worker thread on the first 10 synthetic and 10 periodic evaluation images, because the evaluation runs four workers on a machine shared with other work (the tuning runs' times differed by up to 1.7 times between two runs of the same code).

### Note added on 2026-12-05: the acceptance criterion was changed after the evaluation

The plan above is left as it was written. After the evaluation had been read, it was decided on 2026-12-05 that a change is accepted on a statistically significant difference instead of a fixed margin in points, for every comparison, not only for 4 × 16. Both verdicts are kept here:

- **Under the original criterion:** for 4 × 16, rule (a) does not hold (+4.2 points < +5), so "the direct estimate is better" is not established. For 2 × 32, rules (a) to (d) all hold (section 3).
- **Under the new criterion:** an exact two-sided sign test with the image as the unit, over the six new rotation conditions (per image, the difference of its 12 paired trials: the trials only the direct variant read minus those only the stretch read, divided by 12). For 4 × 16: 31 images better and 0 worse, `p = 9.3 · 10⁻¹⁰`, significant. The mean difference is +4.25 points, 95 % interval +2.4 to +6.1 (t approximation) and +2.5 to +6.2 (bootstrap over the images, 20,000 resamples); +0.17 points on the synthetic images and +8.3 on the periodic ones. For 2 × 32 the same count gives 185 images better and 0 worse, `p = 4.1 · 10⁻⁵⁶`, +88.5 points (95 % interval +84.5 to +92.5).
- **Limits of the recount.** The periodic images come from one generator, and the count was not repeated with the images grouped by kind of pattern. The recount was computed from the evaluation run's `reads.jsonl` (pairs of the direct and the stretch variant by image, condition and ID); the script that computed it is not part of the repository.

The earlier note on the McNemar test (it was corrected after the evaluation had been read) stands as written.

## 1. The stretch as a change of basis

### Model (variables)

A tile of `w × h` positions (`w · h = 64`) with chip `c` pixels has the basis `B₀ = c · D`, `D = diag(w, h)`; its lattice on the image as embedded is `B₀ Z²`. A linear distortion `A` (the convention of `rakkan_detect::Estimate::map`: a point `x` of the image as embedded, relative to its centre, lies at `A x`) makes the lattice `A B₀ Z²`. The library estimates a map `M'` with the lattice `8c · M' Z²`, so it can only see the tile's lattice when that is square.

**Normalization.** Stretch the plane by `S₀ = 8 D⁻¹ = diag(8 / w, 8 / h)` (determinant 1). The tile's lattice there is `S₀ A B₀ Z² = (S₀ A S₀⁻¹) · (S₀ B₀) Z² = (S₀ A S₀⁻¹) · 8c Z²`, so the library estimates `A' = S₀ A S₀⁻¹ = D⁻¹ A D` (the factor 8 cancels), and the map is restored as `A = D A' D⁻¹`.

**Entry by entry** (`A = [a, b; c, d]`): `A' = [a, (h / w) b; (w / h) c, d]`. An error `E'` of the estimate in the stretched plane comes back as `D E' D⁻¹`: the entries `a` and `d` unchanged, `b` times `w / h`, `c` times `h / w`. So an error grows by up to `ρ = max(w, h) / min(w, h)` (the condition number of `D`, also the bound `‖D E' D⁻¹‖ ≤ ρ ‖E'‖` in the operator norm, reached by an error in one off-diagonal entry): 1 for 8 × 8, 4 for 4 × 16, 16 for 2 × 32, 64 for 1 × 64. With `w · h = 64` and `h ≥ w`, `ρ = h² / 64`.

**What the error allows.** A map error `δ` (operator norm) moves the grid by at most `δ · r` pixels at distance `r` from the centre; to stay within half a chip at the border of an image of side `N`, `δ < c / N` (0.0078 at `c = 4`, `N = 512`). The stretched estimate must therefore reach `|δc'| < (w / h) · c / N` in its entry `c'` (0.00049 for 2 × 32), 16 times finer than an estimate on the plane as it is needs.

**A rotation** `A = s R(θ)` becomes `A' = s [cos θ, −(h / w) sin θ; (w / h) sin θ, cos θ]` in the stretched plane: a shear. Its columns are not the reduced basis there, so the library's step 3 (reduce, then choose the basis nearest a scaled identity) returns `A' U` for some integer `U ≠ I`, and `D A' U D⁻¹ = A · (B₀ U B₀⁻¹)` is the same lattice in a basis that is not the tile's. `tile_frame` reduces the lattice in the tile's own frame and chooses among `(±a, ±b)`, `(±b, ±a)` the basis whose `L B₀⁻¹ / √det` is nearest the identity. For `A = s R(θ)` the tile's own basis is orthogonal, hence reduced, and its distance is `‖R(θ) − I‖²_F = 4 (1 − cos θ) < 4` for `|θ| < 90°`; the negated basis has `4 (1 + cos θ) > 4`, and the two swapped bases with a positive determinant have at least `(ρ − 1)²`. So **for `ρ ≥ 3` and `|θ| < 90°`, `tile_frame` returns `s R(θ)` itself** (derived by hand here; not machine-checked).

### The code against the model (checked)

- **Restoring the map.** `sync_maps` resamples the plane to `(W', H') = (round(W · 8 / w), round(H · 8 / h))`, so the stretch applied is `S = diag(W' / W, H' / H)`, not exactly `S₀`. The lattice there is `S A B₀ Z² = (S A S₀⁻¹) · 8c Z²`, and the code returns `M = S⁻¹ M' S₀` (`from_stretched`, the former closure `back`), which is `A` exactly; with `S = S₀` it is `D M' D⁻¹`. The resampler (`rakkan_detect::resample`) samples output pixel `i` at `(i + 0.5) · W / W' − 0.5`: an affine map whose linear part is exactly `S⁻¹`; its offset is a translation, which the autocorrelation does not see. **Test** `stretched_maps_come_back_by_the_change_of_basis`: for 4 × 16, 2 × 32, 16 × 4, 1 × 64 and 8 × 8, image sizes 512 × 512, 509 × 381 and 256 × 255 (rounded stretches), and maps combining a rotation (0°, 3°, −10°, 20°), a stretch and a shear, `M'` built from the stretched basis vectors themselves comes back as `A` to within 10⁻¹²; and an error `ε` in `c'` (in `b'`) comes back as `(h / w) ε` (`(w / h) ε`).
- **The homography** `(A', g')` of the stretched plane is restored as `(S⁻¹ A' S₀, S₀ g')`: from `S A x / (1 + gᵀ x) = A' S₀ x / (1 + g'ᵀ S₀ x)` for all `x`, `g = S₀ g'` (derived; covered only end to end by the existing test `level_h_square_is_the_library_and_a_rectangle_is_synchronized`).
- **The choice of basis.** The existing test `tile_frame_restores_the_tiles_basis` checks that maps `s R(θ)` (θ = 10°, −3°, 20°, 5° for 4 × 16, 2 × 32, 16 × 4, 8 × 8) given as `(a, b + k a)` or `(a + k b, b)` come back to the tile's basis, and are returned bit for bit when already in it.

So the implementation agrees with the change of basis; nothing was found where it differs.

### What is not the change of basis (separate problems)

These are properties of the resampling and of the library's estimator on the stretched plane, not of the algebra above (from the code; their effects are not separated by measurement here):

- **Resampling.** The stretch resamples bilinearly without a low-pass filter. For 2 × 32 it shrinks the rows by 4 (a chip becomes one row) and widens the columns by 4; detail along y aliases.
- **The window.** The library takes the central `512 × 512` pixels of the stretched plane. For a 512 × 512 image and 2 × 32 the stretched plane is 2048 × 128, so the estimate sees 512 × 128 stretched pixels, a 128 × 512 strip of the image (a quarter of it); for 4 × 16, 256 × 512 (half). The direct estimate sees all 512 × 512.
- **The lags.** The library needs `max_lag + 2 < ` the window's shorter side, with `max_lag ≥ ⌈1.5 · s_max · 8c⌉ + 2` (62 at `c = 4`, `s_max = 1.25`), so the stretched plane needs at least 65 rows: `N · s · 8 / h ≥ 65`, i.e. `N · s ≥ 8.1 h` (260 pixels for 2 × 32). The direct estimate uses the same rule with the longer side, `⌈1.5 · s_max · max(w, h) c⌉ + 2` (242 for 2 × 32), and needs `N · s ≥ 245`. **The two limits are nearly the same** (`(h / 8)(⌈15c⌉ + 5)` against `⌈1.875 h c⌉ + 5`); a 512-pixel image downscaled to 50 % (256) lies between them, so the direct estimate reaches it by 11 pixels, not by a different scaling law.
- **The scale range** is checked on `A'` (its reduced basis lengths and determinant), not on `A`. For a rotation the reduced basis of the sheared lattice has lengths near 1 (the second at most about `√(cos² θ + 1/4)`), so the range accepts it; it is a different set of maps from the range on `A`, not compared further.
- **Precision.** The stretch does not make the estimate in the stretched plane `ρ` times more precise to make up for the factor `ρ`: the information about `c'` lies along y, where the stretched plane has `8 / h` times as many rows as the image (a quarter for 2 × 32) and the window holds a quarter of the image. Whether the restored error `ρ ε'` is larger than the direct estimate's error is measured below, not derived.

## 2. The direct estimate (`rect_estimate`, research tool only)

The library's steps of `rakkan_detect::estimate` with the square lattice `8c · Z²` replaced by the tile's `B₀ Z²`, all in `crates/rakkan-eval/src/bin/rakkan-tiles.rs`; the library is not changed. What is reused and what is new:

| Step | Library part reused | Generalized here |
|---|---|---|
| Window, Wiener prefilter, whitened autocorrelation, whitened spectrum | `lattices` (called with an empty annulus, so it computes only these) | lags up to `max(⌊min side / 3⌋, ⌈1.5 · s_max · max(w, h) c⌉ + 2)` |
| Candidate peaks | the local-maximum rule, `PEAKS` = 8 per part of the range, the split at `CORE_MIN_SCALE` | two annuli, `[s_min, s_max] · min(w, h) c ± 1` and `[s_min, s_max] · max(w, h) c ± 1`; a basis is one short and one long peak |
| Reduce and orient | — | `tile_frame` (Lagrange reduction and the nearest-identity choice in the tile's frame), before and after the refinement |
| Refinement | `Autocorrelation::peak_near`, the weighted least squares, two passes per radius | the short vector first from its multiples, then both; lattice points bounded per index (`rect_points`) |
| Score, range | the mean autocorrelation at the lattice points (bilinear, re-implemented because it is private) | range on the columns of `M = L B₀⁻¹` |
| Vote | `vote_bases` (period 1, i.e. in pixels) | its vectors: the 16 highest peaks of each annulus |
| Dense | `drop_sublattices` | the index-2 superlattices as the library's |
| Harmonic order | — | `rect_coverage`: the reciprocal lattice points `L⁻ᵀ n` with `|n₁| < w`, `|n₂| < h` (the library's `harmonic_coverage` at `w = h = 8`) |
| Selection | the floors, `same_map`, the place kept for the best map of the range of section 15 | — |

For a square tile it returns the library's estimate itself (test `the_direct_estimate_finds_a_rectangular_lattice` checks this on images). `vote_bases` counts a lattice's points with a reach that assumes a near-square lattice, so for a long tile it counts fewer points than lie in the annulus and the shares are larger than the library's for squares; it is used as it is. The homography from windows is not generalized: both rectangular variants use the stretched plane's.

**Hypotheses.** The direct estimate replaces only the global maps: the plane as it is, at most 2 estimated maps and at most 1 homography, each searched over the tile's `64c² = 1,024` phases, at most **4,096 hypotheses per read** as for the stretch and for level `H` (fair-coin bound `4,096 · 65 · 2⁻³² = 6.2 · 10⁻⁵` per read). The estimate looks at neither the key nor the ID. The mean planes searched are in the tables.

**Test** `the_direct_estimate_finds_a_rectangular_lattice`: 2 × 32 and 4 × 16 marks at level `H` on a 320 × 320 noise image, rotated by +5° and −15° and stretched to 110 % in x: some estimated map is within 0.003 of the condition's map in every entry.

## Statements for a proof assistant (variables, not done)

Stated with the tile's sides as variables; none is machine-checked here. The first three are linear algebra over `ℝ` on `2 × 2` matrices (within reach of mathlib's `Matrix`); the fourth needs inequalities on `cos` and `sin`.

1. **Change of basis.** For `w, h, c > 0`, `D = diag(w, h)`, `B₀ = c D`, `S₀ = t D⁻¹` (`t > 0`) and any `A`: `S₀ (A B₀) = (D⁻¹ A D)(t c I)`; so the lattice `A B₀ Z²` seen through `S₀` is `(D⁻¹ A D) · tc Z²`, and `D (D⁻¹ A D) D⁻¹ = A`. With a stretch `S = diag(s₁, s₂)` applied in place of `S₀`: `S A B₀ = (S A S₀⁻¹)(t c I)` and `S⁻¹ (S A S₀⁻¹) S₀ = A`.
2. **Error growth.** `(D E D⁻¹)ᵢⱼ = (dᵢ / dⱼ) Eᵢⱼ`; hence `max |(D E D⁻¹)ᵢⱼ| ≤ ρ · max |Eᵢⱼ|` with `ρ = max(w, h) / min(w, h)`, with equality for `E = e₂₁` (if `h ≥ w`); in the operator norm `‖D E D⁻¹‖ ≤ ρ ‖E‖`.
3. **Grid displacement.** `‖(A + δA) x − A x‖ ≤ ‖δA‖ · ‖x‖`; with `‖x‖ ≤ N / 2` and the requirement `< c / 2`, `‖δA‖ < c / N` suffices, so the stretched estimate suffices with `‖δA'‖ < c / (ρ N)`.
4. **The tile's frame.** For `ρ ≥ 3`, `s > 0` and `|θ| < π / 2`, the basis `s R(θ) B₀` is Lagrange-reduced and, among its eight signed and swapped versions with a positive determinant, the unique one minimizing `‖L B₀⁻¹ / √det − I‖_F`; so the choice of `tile_frame` returns `s R(θ)`.

Out of reach of such statements: the resampling, the autocorrelation of real content, the sub-pixel peaks and every measured number below.

## 3. Direct against stretch on the generated images (as planned)

`rakkan-tiles rect` on the 200 new images (100 synthetic, 100 periodic), 2 IDs each: 400 paired trials per cell, 16 conditions, 6,400 marked reads per shape and variant. Run time 84 minutes with 4 worker threads. Cells: right IDs; trial by trial against the stretch; the difference with its 95 % interval and the exact McNemar p; and each variant against 8 × 8 (difference in points, ±5 rule).

### 2 × 32

| Condition | 8×8 | Stretch | Direct | Direct only | Stretch only | Difference [95 %] | McNemar p | Direct − 8×8 |
|---|---|---|---|---|---|---|---|---|
| none | 370 | 391 | 391 | 0 | 0 | 0 | 1 | +5.2 (inconclusive) |
| JPEG 75 | 369 | 391 | 391 | 0 | 0 | 0 | 1 | +5.5 (inconclusive) |
| rotate +3° | 353 | 92 | 329 | 243 | 6 | +59.2 [+54.1, +64.4] | 7 · 10⁻⁶⁴ | −6.0 (inconclusive) |
| rotate −10° | 348 | 100 | 358 | 258 | 0 | +64.5 [+59.8, +69.2] | 4 · 10⁻⁷⁸ | +2.5 (inconclusive) |
| rotate +3°, JPEG 75 | 346 | 52 | 333 | 284 | 3 | +70.2 [+65.6, +74.9] | 3 · 10⁻⁸⁰ | −3.2 (inconclusive) |
| stretch 110 % × 100 % | 363 | 3 | 362 | 359 | 0 | +89.8 [+86.8, +92.7] | 2 · 10⁻¹⁰⁸ | −0.2 (within ±5) |
| stretch 100 % × 110 % | 362 | 289 | 357 | 74 | 6 | +17.0 [+12.9, +21.1] | 5 · 10⁻¹⁶ | −1.2 (inconclusive) |
| keystone 4 % | 344 | 368 | 368 | 0 | 0 | 0 | 1 | +6.0 (inconclusive) |
| downscale 75 % | 362 | 295 | 366 | 72 | 1 | +17.8 [+13.9, +21.6] | 2 · 10⁻²⁰ | +1.0 (within ±5) |
| downscale 50 % | 360 | 0 | 346 | 346 | 0 | +86.5 [+83.2, +89.8] | 10⁻¹⁰⁴ | −3.5 (inconclusive) |
| **rotate +5°** | 343 | 1 | 356 | 355 | 0 | +88.8 [+85.7, +91.8] | 3 · 10⁻¹⁰⁷ | +3.2 (inconclusive) |
| **rotate −5°** | 345 | 1 | 355 | 354 | 0 | +88.5 [+85.4, +91.6] | 5 · 10⁻¹⁰⁷ | +2.5 (inconclusive) |
| **rotate +15°** | 345 | 2 | 355 | 353 | 0 | +88.2 [+85.1, +91.4] | 10⁻¹⁰⁶ | +2.5 (inconclusive) |
| **rotate −15°** | 348 | 4 | 359 | 355 | 0 | +88.8 [+85.7, +91.8] | 3 · 10⁻¹⁰⁷ | +2.8 (inconclusive) |
| **rotate +20°** | 328 | 3 | 357 | 355 | 1 | +88.5 [+85.3, +91.7] | 5 · 10⁻¹⁰⁵ | +7.2 (inconclusive) |
| **rotate −20°** | 324 | 1 | 354 | 353 | 0 | +88.2 [+85.1, +91.4] | 10⁻¹⁰⁶ | +7.5 (inconclusive) |

**Decision rules (2 × 32): all four hold.** (a) The six new rotations pooled: 2,125 gained, 1 lost of 2,400, +88.5 points, McNemar `p` below 10⁻³⁰⁰ (the tool prints 0); (b) no rotation with more losses than gains; (c) 17 losses over all conditions, 0.85 % of the 1,993 trials the stretch read (limit 1 %); (d) no condition lower by more than 5. **So the direct estimate is better than the stretch for 2 × 32 by the rule fixed before the run.** Against 8 × 8 it is not lower by more than 5 points in any of the 16 conditions (−6.0 to +7.5; the stretch is lower by 17 to 90 points in 13 of them).

The 17 losses: 6 at +3° (6 synthetic "gradient" images, where no searched map was within 0.01 of the rotation: the direct estimate missed the lattice), 3 at +3° with JPEG 75 (three periodic images, misses), 1 at +20° (a synthetic image, a miss), 6 at the stretch 100 % × 110 % (three periodic images, both IDs each: on two a map within 0.001 was searched and the read still failed, on one the estimate missed) and 1 at the 75 % downscale (map within 0.0001, read failed). Why the estimate misses the 3° rotation on some gradient images was not analysed.

### 4 × 16

| Condition | 8×8 | Stretch | Direct | Direct only | Stretch only | Difference [95 %] | McNemar p | Direct − 8×8 |
|---|---|---|---|---|---|---|---|---|
| none, JPEG 75 | 370, 369 | 386, 388 | 386, 388 | 0 | 0 | 0 | 1 | +4.0, +4.8 (inconclusive) |
| rotate +3° | 353 | 347 | 370 | 23 | 0 | +5.8 [+3.5, +8.0] | 2.4 · 10⁻⁷ | +4.2 (inconclusive) |
| rotate −10° | 348 | 345 | 365 | 21 | 1 | +5.0 [+2.8, +7.2] | 1.1 · 10⁻⁵ | +4.2 (inconclusive) |
| rotate +3°, JPEG 75 | 346 | 336 | 364 | 33 | 5 | +7.0 [+4.1, +9.9] | 4.3 · 10⁻⁶ | +4.5 (inconclusive) |
| stretch 110 % × 100 % | 363 | 353 | 371 | 19 | 1 | +4.5 [+2.4, +6.6] | 4.0 · 10⁻⁵ | +2.0 (inconclusive) |
| stretch 100 % × 110 % | 362 | 366 | 372 | 7 | 1 | +1.5 [+0.1, +2.9] | 0.070 | +2.5 (inconclusive) |
| keystone 4 % | 344 | 369 | 369 | 0 | 0 | 0 | 1 | +6.2 (inconclusive) |
| downscale 75 % | 362 | 354 | 376 | 22 | 0 | +5.5 [+3.3, +7.7] | 4.8 · 10⁻⁷ | +3.5 (inconclusive) |
| downscale 50 % | 360 | 335 | 370 | 35 | 0 | +8.8 [+6.0, +11.5] | 5.8 · 10⁻¹¹ | +2.5 (inconclusive) |
| **rotate +5°, −5°** | 343, 345 | 352, 353 | 370, 367 | 18, 14 | 0, 0 | +4.5, +3.5 | 7.6 · 10⁻⁶, 1.2 · 10⁻⁴ | +6.8, +5.5 (inconclusive) |
| **rotate +15°, −15°** | 345, 348 | 342, 341 | 362, 365 | 20, 24 | 0, 0 | +5.0, +6.0 | 1.9 · 10⁻⁶, 1.2 · 10⁻⁷ | +4.2, +4.2 (inconclusive) |
| **rotate +20°, −20°** | 328, 324 | 344, 348 | 358, 360 | 14, 12 | 0, 0 | +3.5, +3.0 | 1.2 · 10⁻⁴, 4.9 · 10⁻⁴ | +7.5 (inconclusive), +9.0 (higher) |

**Decision rules (4 × 16): (a) fails, (b) to (d) hold; so "direct is better" is not established by the rule.** The six rotations pooled: 102 gained, 0 lost of 2,400, McNemar `p` = 3.9 · 10⁻³¹, but +4.2 points, below the +5 the rule asks. Losses over all conditions: 8 of 5,659 (0.14 %). The gains are real but small because the stretch already reads 4 × 16 about as well as 8 × 8 (`ρ = 4`).

### Error of the estimate

Median over the 400 trials of the largest entry difference between the condition's map and the nearest searched map (the identity included), and the number of trials below 0.01:

| Condition | 8×8 library | 4×16 stretch | 4×16 direct | 2×32 stretch | 2×32 direct |
|---|---|---|---|---|---|
| rotate +3° | 0.0003 (398) | 0.0012 (365) | 0.0004 (393) | 0.0194 (46) | 0.0006 (349) |
| rotate −10° | 0.0002 (396) | 0.0063 (327) | 0.0004 (396) | 0.0158 (34) | 0.0001 (377) |
| stretch 110 % × 100 % | 0.0001 (399) | 0.0005 (372) | 0.0003 (393) | 0.0260 (1) | 0.0005 (380) |
| stretch 100 % × 110 % | 0.0001 (399) | 0.0016 (376) | 0.0002 (389) | 0.0050 (281) | 0.0006 (373) |
| downscale 75 % | 0.0000 (397) | 0.0003 (372) | 0.0001 (396) | 0.0015 (314) | 0.0000 (391) |
| downscale 50 % | 0.0001 (400) | 0.0002 (356) | 0.0001 (394) | no map (0) | 0.0001 (393) |
| rotate ±5° | 0.0003 (398, 399) | 0.0047, 0.0050 | 0.0004 (390, 387) | 0.0637 (0, 0) | 0.0002 (380, 378) |
| rotate ±15° | 0.0001 (396, 397) | 0.0049, 0.0051 | 0.0003 (390, 392) | 0.18, 0.19 (0, 0) | 0.0002 (382, 383) |
| rotate ±20° | 0.0016 (396, 397) | 0.0073, 0.0077 | 0.0012 (389, 391) | 0.15, 0.21 (1, 1) | 0.0002 (377, 378) |

The direct estimate's error for both rectangles is of the size of 8 × 8's (median at most 0.0022 in any condition), against medians up to 0.0077 (4 × 16) and up to 0.21 (2 × 32, 0.016–0.21 under the rotations and the stretch in x) through the stretch. For 2 × 32 under the rotations the stretch's nearest map is mostly not the rotation at all (no trial within 0.01 at ±5° to ±20°), so this is the failure of the estimate on the stretched plane, not only the factor 16 of section 1; the factor's share of the error was not separated. The 50 % downscale of 2 × 32 is estimated directly (393 of 400 within 0.01) and not through the stretch (no map; section 1, "The lags").

**Planes searched** (mean, generated images): the direct variant searched fewer planes than the stretch in most conditions, more where the stretch found fewer maps (2 × 32 at 50 %: 2.89 against 1.00; 4 × 16 under the keystone 3.34 against 2.80 and the downscales 3.27 and 3.00 against 3.25 and 2.95); ranges 1.07–2.89 against 1.00–2.97 (2 × 32) and 1.90–3.34 against 2.04–3.36 (4 × 16), within the same bound of 4.

## 4. Rotations (the planned evaluation)

The rotation conditions ±5°, ±15° and ±20° are the rows in bold above. Summary per shape on the generated images (2,400 paired trials over the six conditions):

| Shape | 8×8 right | Stretch right | Direct right | Gained | Lost | Difference | McNemar p | Rule (a)–(d) |
|---|---|---|---|---|---|---|---|---|
| 2 × 32 | 2,033 | 12 | 2,136 | 2,125 | 1 | +88.5 | < 10⁻³⁰⁰ | all hold: better |
| 4 × 16 | 2,033 | 2,080 | 2,182 | 102 | 0 | +4.2 | 3.9 · 10⁻³¹ | (a) fails (< +5 points) |

By image kind (descriptive): 2 × 32 direct read 1,194 of 1,200 synthetic and 942 of 1,200 periodic rotation trials (stretch 6 and 6); 4 × 16 direct 1,200 and 982 (stretch 1,198 and 882). 8 × 8 itself loses about as many periodic trials under these rotations, so what remains below 1,200 is not a loss of the rectangular estimate.

**Time per read of one image** (512 × 512, one thread; the estimate is the maps and the homography, the whole read adds the resampling, the phase sums of each plane and the decoding for one key):

| Shape | Variant | Estimate, mean (median) | Whole read, mean |
|---|---|---|---|
| 8 × 8 | library | 770 ms (811) | 836 ms |
| 4 × 16 | stretch | 243 ms (252) | 304 ms |
| 4 × 16 | direct | 371 ms (393) | 433 ms |
| 2 × 32 | stretch | 87 ms (87) | 128 ms |
| 2 × 32 | direct | 341 ms (343) | 380 ms |

Measured on the first 10 synthetic and 10 periodic evaluation images, 1 ID each, one worker thread (`rect timing`, 909 s in all), over the 16 conditions of the marked reads; no other measurement or build ran on the machine (4 cores) during it. The direct estimate costs 1.5 times the stretch's estimate for 4 × 16 (+128 ms per image) and 3.9 times for 2 × 32 (+254 ms); the whole read, 1.4 and 3.0 times. For 2 × 32 this exceeds the plan's "twice the stretch's time" and is reported as a cost. Both are below the library's own estimate for 8 × 8, which fits the homography in windows on the whole plane. The four-thread evaluation run, on a machine shared with other work, gave estimate means of the same order (2 × 32: stretch 98 ms, direct 432 ms; 4 × 16: 297 ms and 455 ms; 8 × 8: 946 ms); those are not used for the comparison.

## Real photographs (descriptive, reused)

The 22 photographs of `datasets/wallpaper-pd-cc0`, used in earlier reports, 2 IDs each (44 trials per cell). Run time 12 minutes on 4 threads.

| Shape | Right over 16 conditions (704 trials): 8×8 / stretch / direct | Rotations ±5°, ±15°, ±20° (264): stretch / direct, gained / lost | Losses over all conditions |
|---|---|---|---|
| 2 × 32 | 600 / 164 / 428 | 4 / 134, 130 / 0 | 1 of 164 |
| 4 × 16 | 600 / 521 / 544 | 176 / 184, 11 / 3 | 11 of 521 (2.1 %) |

On the photographs the direct estimate gains for 2 × 32 in every distortion but the keystone (+13.6 to +72.7 points; the keystone 0; 22 to 32 trials of 44 under each rotation, against 0 to 6), but 2 × 32 still reads 18 to 36 points less than 8 × 8 in every condition, already without a distortion (36 of 44 against 44): what remains is the read on photographs that `2026-12-05-format-count.md` found at `M`, not the estimate (the direct estimate is within 0.01 of the map in 31–44 of 44 trials per condition). For 4 × 16 the differences are within the noise of 44 trials (−2.3 to +11.4 points), and the 11 losses would exceed the generated images' 1 % limit if it applied (it does not: the photographs are descriptive).

## False-positive accounting

- **Hypotheses.** Every variant searches at most 4 planes × 1,024 phases = 4,096 hypotheses per read (level `H`'s bound, fair-coin bound 6.2 · 10⁻⁵ per read); the direct estimate replaces which maps are searched, not how many, and looks at neither the key nor the ID. The mean planes searched are above (the direct variant searched fewer).
- **Unmarked images** (members 0 and 1, six conditions: none, JPEG 75, rotations +5°, −15°, +20°, 50 % downscale): 2,400 reads per shape and variant on the generated images and 264 on the photographs; **no detection and no `unknown` in any of the 13,320 reads**, against expectations of 0.071–0.111 per variant (generated) and 0.006–0.011 (photographs).
- **Marked images**: no wrong ID and no `unknown` by a mark's own reader in the 32,000 marked reads on the generated images (6,400 per shape and variant) and the 3,520 on the photographs.
- These counts cannot show a difference between the variants at the size of the bound; they only show no excess.

## Decisions (2026-12-05)

The points left open by the measurements were decided on 2026-12-05. Nothing in the library, the formats or the default changed with this report.

1. **The direct rectangular lattice estimate is to become part of the library**, for formats with a non-square tile. It is not built yet: `rect_estimate` lives in the research tool only. No current format has a non-square tile, so the default and the levels `L`, `M` and `H` are not affected. Its homography would still be the stretched plane's (not generalized here).
2. **2 × 32 is not added as a format.** With the direct estimate it reads within −6.0 to +7.5 points of 8 × 8 on the generated images, but on the 22 photographs it still reads 18–36 points less than 8 × 8, because of the read, not the estimate.
3. **A change is accepted on a statistically significant difference**, in general, instead of a fixed margin in points. The verdicts of this report under both criteria are in "Note added on 2026-12-05" above.

## Open decisions

1. **The time.** The direct estimate costs 1.5 times the stretch's estimate for 4 × 16 and 3.9 times for 2 × 32 (section 4), though less than the library's estimate for 8 × 8; whether that is acceptable for the formats that would use it is not decided here.
2. **A re-check of patents before a new tile shape or the rectangular estimate becomes part of the method** (required by `2026-12-04-tile-shapes.md`) was not done here; nothing in this report is an assessment of patents.

## What was not measured

- A rectangular homography from windows (both variants use the stretched plane's); the keystone results therefore say nothing about the direct estimate.
- Why the direct estimate misses a 3° rotation on some synthetic gradient images (6 + 3 lost trials), and why reads fail with a map within 0.001 under the stretch in y on two periodic images.
- The separate shares of the factor `ρ`, the resampling and the window in the stretch's error (section 1 lists them; no ablation was run).
- 1 × 64, the transposed shapes (16 × 4, 32 × 2), chip sizes other than 4 and image sizes other than 512 × 512 (the 50 % downscale of a smaller image would fail for both estimates; section 1).
- Statistical false detections at the rate of the bound: the expectations (at most 0.11 per variant) are too small to count.
- Rotations beyond ±20°, other content than the generated sets and the 22 reused photographs.

## Default level `L` unchanged

The library crates were not changed. `rakkan-tiles` gained the subcommands `rect` and `rect-summary`, the functions `rect_estimate` (with `rect_refine`, `rect_points`, `rect_score`, `rect_coverage`, `rect_in_range`), `from_stretched` (the former closure of `sync_maps`, unchanged in effect), `sync_maps_with` and `sums_under` (`sync_maps` and `sync_sums` call them as before), and the tests `stretched_maps_come_back_by_the_change_of_basis`, `the_direct_estimate_finds_a_rectangular_lattice` and `mcnemar_is_the_binomial_tail`. `cargo test --all-features --locked` passes, and `rakkan-eval --synthetic 100` writes the digests recorded in `crates/rakkan-eval/default-output.sha256` (all three match).

## Run

```
cargo build --release --locked -p rakkan-eval --bins
mkdir -p runs/rect && cd runs/rect
R=../../target/release/rakkan-tiles; E=../../target/release/rakkan-eval
for k in synthetic periodic; do $E --$k 100 --image-seed 5eed80 --write-sources --out src-$k; $E --$k 20 --image-seed 5eed7e --write-sources --out tune-$k; done
mkdir -p eval tune real timing
for k in synthetic periodic; do for f in src-$k/*.png; do ln -s ../$f eval/${k:0:1}-${f##*/}; done; for f in tune-$k/*.png; do ln -s ../$f tune/${k:0:1}-${f##*/}; done; for f in $(ls src-$k | head -10); do ln -s ../src-$k/$f timing/${k:0:1}-$f; done; done
for f in ../../datasets/wallpaper-pd-cc0/png/*.png; do ln -s ../$f real/; done
$R rect tune out-tune 1 4        # tuning only, not reported (13 minutes)
$R rect eval out-eval 2 4        # sections 3 and 4 (84 minutes)
$R rect real out-real 2 4        # photographs, descriptive (12 minutes)
$R rect timing out-timing 1 1    # time, one worker (15 minutes)
$R rect-summary out-eval         # the summary again from reads.jsonl
```

Rust 1.97.1, a 4-core machine shared with other work. The raw output is not committed. The summaries of the first `eval` and `real` runs printed McNemar `p` values that underflowed (2,125 : 1 gave 1) or cancelled (gave 0 or 10⁻¹⁵); the test was fixed and both summaries were written again from the same reads with `rect-summary`; no read changed.
