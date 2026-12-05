# How many formats: 256, 512 or 768 (2026-12-05)

**Written for a shape set `S` and a seed family of `n` members (`F = |S| · n` formats; 256, 512, 768 are `|S|` = 1, 2, 3 at `n = 256`; formulas in "The general form"): 768 formats are kept apart as well as 256 are, but they are not 768 equally robust formats, and 768 is the number of formats that can be assigned, not a guarantee of zero false detections. (1) Certain collisions (exact over all 2³² IDs, all 256 members of each shape, all 512 maps): for every pair of members, no ID of one shape is read alike on every image by a reader of another shape unless the two shapes are transposes. A format's certain collisions therefore come only from the 255 other seeds of its own shape and do not grow with the number of shapes: about 30,100 of its IDs (7.0 · 10⁻⁶) on images as embedded in every configuration, and over all turns and mirrors 258,000 (6.0 · 10⁻⁵), 193,000 and 149,000 (3.5 · 10⁻⁵) for 256, 512 and 768, because the rectangles have no quarter-turn collisions within a shape. One pair of members of a shape can share up to 65,672 such IDs at shifted phases, far more than the 78–194 seen for members 0–7. (2) Statistical misreads at level `M` (search over 8 orientations, 200 new generated images, all 256 members of each shape read): every configuration stayed at or below the fair-coin expectation, unmarked 15, 19 and 26 events against 12.7, 25.4 and 38.1, other formats' marks 9, 43 and 78 against 12.7, 50.7 and 114.1, and the marks' own formats read no wrong ID in 1,200 reads. (3) A detector that searches every format multiplies the hypotheses, so its fair-coin bound grows with the number of formats and exceeds the level's own bound in every configuration, 256 included: at `M` 4.0 · 10⁻³, 7.9 · 10⁻³ and 1.2 · 10⁻² per image against 1.5 · 10⁻⁵ (`L` up to 1.1 · 10⁻⁵ against 1.5 · 10⁻⁸; `H` up to 4.8 · 10⁻² against 6.2 · 10⁻⁵); measured with the 8-orientation search, such a detector passed on 24 of 400 unmarked image-conditions with the 768 set (14 with 256). (4) 2 × 32 against 8 × 8 (400 trials per cell on the 200 new images): at `M` within 5 points or better in every deciding condition (none +1.8, crops +5.8 and +0.8, JPEG +1.8 points), but on the 22 real photographs (44 trials, not new) 16–39 points lower (crops 13 and 15 against 30 and 28 reads), and at `H` lower by more than 5 points in 7 of the 10 conditions (rotations 33–118 against 340–351 reads, stretch in x 6 against 360, 50 % downscale 0 against 354). These are losses of the lattice estimate in the stretched plane, not of the read: with the condition's true map in place of the estimate 2 × 32 read 338–375 of 400, like 8 × 8. Rotations lose because the stretch back multiplies the estimate's error in one entry of the map by 16; the 50 % downscale loses because the stretched plane is 64 rows high and the estimate needs at least 65 (derived from its window rule); the stretch in x leaves the x scale 2.6 % off (not derived). (5)  Transposed pairs read each other's IDs under a quarter turn as two square formats do (404–628 IDs per pair of members); with level `M` as it is, 10 such IDs per pair were read as the predicted other ID in 175 of 200 (16 × 4 reading 4 × 16) and 199 of 200 (32 × 2 reading 2 × 32) turned trials, about as often as their own readers read them. So 768 is supported for keeping formats apart and by the statistical runs, not for robustness: the third shape, 2 × 32, reads less on real photographs at `M` and under `H`'s distortions. Nothing in the library, the formats or the default changed.**

## Question

The provisional recommendation of `2026-12-04-tile-shapes.md` is {8 × 8, 4 × 16, 2 × 32} × 256 seeds = 768 formats. Compare the three nested configurations

- **256**: 8 × 8 only (the seed family as it is),
- **512**: 8 × 8 and 4 × 16,
- **768**: 8 × 8, 4 × 16 and 2 × 32,

and decide whether 768 can be recommended, measuring separately:

1. **Certain collisions**: (format, ID) pairs that a reader of another format reads alike on every image, by exact counts over all 2³² IDs and all 256 members of every shape.
2. **Statistical misreads**: wrong IDs when a format's reader reads another format's mark, and detections on unmarked images, against the fair-coin expectation.
3. **The hypothesis budget of a search over all formats**: hypotheses per image and the fair-coin bound when every format's reader is applied to one image, per configuration, against the level's own bound.
4. **2 × 32 against 8 × 8** under level `M`'s crops and level `H`'s distortions on new images, and why 2 × 32 is not read at `H` after a stretch in x and a 50 % downscale.
5. **Transposed pairs** (4 × 16 with 16 × 4, 2 × 32 with 32 × 2): how often they are confused, as the reason to keep them out.

**768 is the number of formats that can be assigned, not a guarantee of zero false detections.** The seed family gives 256 seeds per tile shape, and the safe set of shapes gives 3 · 256 = 768 formats. What the shapes remove is the certain misreads across shapes (IDs read alike on every image); what remains is statistical: every format's reader passes on unmarked images and on other formats' marks at about the fair-coin rate, and a detector that searches every format adds their hypotheses, so its fair-coin bound grows with the number of formats searched (section 3).

## The general form: a set of shapes and a seed family

The three configurations are examples of two variables, not a fixed menu: a set `S` of tile shapes (each with 64 positions) and a seed family of `n` members (here `n = 256`, the span of 8 generators). Every pair (shape, member) is a format, so `F = |S| · n` (256, 512, 768 are `|S|` = 1, 2, 3 at `n = 256`). Written in these variables:

- **Certain collisions: when they can occur (proven, `2026-12-04-tile-shapes.md`, B).** A reader of shape `R` reads a mark of shape `K` turned by `g` as a permutation of the tile exactly when the turned shape equals `R`: `K = R` (for a square any turn; for a rectangle only the turns that keep the axes) or `K = Rᵀ` under the turns that swap them. Only then can IDs be read alike on every image. So `S` has no certain collisions across shapes if and only if it holds no shape together with its transpose (a square is its own transpose and has them within itself); this report checks the "if" for all `n² = 65,536` member pairs of the five shapes used.
- **Certain collisions: how many (counted; the average is measured, not proven).** Per format of shape `s`, the incidences across formats are about `ν · ((n − 1) · M_s + n · M_T · [sᵀ ∈ S, sᵀ ≠ s])`, with `M_s` the permutation maps between two members of shape `s` (as embedded: `64 − 1 = 63` shifts; over all turns: 511 for a square, 255 for a rectangle) and `M_T = 256` between a rectangle and its transpose (the four swapping turns × 64 phases); `ν` is the mean number of IDs one map accepts for one member pair, 1.9–2.0 in every count of section 1, with bursts of `2^(32 − rank)` on maps of low rank. The per-format count grows with `n`, not with `|S|`, as long as `S` has no transposed pair.
- **Hypothesis budget (derived).** A detector that searches `F` formats at a level with `h` hypotheses per format (`L` 64, `M` 1,024, `H` at most 4,096), `o` orientations (1, or 8 with a search over turns and mirrors) and correctable syndromes `N_t` (1 at `t = 0`, 65 at `t = 1`) has `F · h · o` hypotheses and the fair-coin bound `B = |S| · n · h · o · N_t · 2⁻³²` per image, an average over keys (`docs/poc-algorithm.md`, section 16). To keep `B` below a target `β` it can search at most `F ≤ β · 2³² / (h · o · N_t)` formats: at `M` without orientations about `β · 64,500` (64 formats for `β = 10⁻³`, one for the level's own `1.5 · 10⁻⁵`), at `L` `β · 6.7 · 10⁷`. The time grows with the number of distinct shapes searched (one pass over the pixels each, two for a rectangle with orientations) and the decodings with `F`.
- **Statistical misreads (measured against `B`).** The expected passes per image of such a detector, on unmarked images and on other formats' marks alike, are at most `B` averaged over keys; section 2 measures this for the examples `|S|` = 1, 2, 3 and finds no excess.

So choosing formats per use means choosing `S` (one shape of each transposed pair, and which shapes read well enough at the level) and `n`, and the detector's set of searched formats then fixes `B`.

## Plan, fixed before the measurements

Written before any of the new images was generated or read and before any count of this report was computed. Things decided later are listed under "Decided after the plan".

### 1. Certain collisions (exact)

- **Shapes**: 8 × 8, 4 × 16, 2 × 32 and the transposes 16 × 4 and 32 × 2; all 25 ordered pairs (reader shape R, mark shape K), all 256 × 256 ordered pairs of members (reader a, mark b), all 512 maps (the image's 8 turns and mirrors, each with the reader's 64 phases), radius `t = 0` (level `L`) and `t = 1` (`M`, `H`).
- **Counted** as in `2026-12-04-tile-shapes.md`, section B: where a map's read is a permutation of the tile, every ID of the mark that the reader accepts (`gf2::aliases`); where it averages, the IDs whose signs are equal within every class (`Unanimous`). Both are read alike on every image. The format's own reader (R = K, a = b) is counted apart, without the IDs it reads right.
- **Reported per configuration** (256, 512, 768, and for question 5 the configurations "8 × 8, 4 × 16, 16 × 4" (also 768 formats) and all five shapes (1,280)), for images as embedded (the 64 phases every level searches) and for all turns and mirrors (an image turned or mirrored, or a reader that searches orientations): the number of (reader format, mark format, ID, map) incidences across formats, and the number of distinct (mark format, ID) pairs that some other format's reader reads alike on every image, also as a fraction of the 2³² IDs of each format.
- **Check**: the fast count used for 65,536 member pairs must equal the existing slow functions (`gf2::aliases`, `Unanimous::count`, `own_reads`) on sampled member pairs (a test), and every enumerated ID must be accepted when its read word is decoded.

### 2. Statistical misreads (images)

- **Images**: new images from the harness's generators with image seed `0x5eed70`: 100 synthetic and 100 periodic, 512 × 512 (none of them used before). Images from image seed `0x5eed71` are used only to try the tool and are not reported.
- **Reads**: level `M` (`c = 4`, luma, parity code, `t = 1`, `wiener`, square window), with the search over the 8 turns and mirrors (8,192 hypotheses per read, as in the earlier runs, so that the expectation is large enough to count; level `M` itself searches 1,024). Conditions none and JPEG 75 (4:2:0). Per image and condition: the unmarked image, and one mark of each shape 8 × 8, 4 × 16, 2 × 32, with a member and an ID drawn from a fixed xorshift32 stream; each read by the readers of the three shapes with all 256 members (`rakkan-tiles cross`).
- **Event**: a read (image, condition, mark, reader shape, member) with a passing hypothesis, except a pass of the embedded ID by the mark's own format. Its fair-coin expectation is the read's `fair_coin_passes` (union bound). The mark's own reader is reported separately (right, wrong, `unknown`).
- **Per configuration** (reads whose mark and reader shapes are both in the configuration): events against the expectation, one-sided Poisson tail `P(X ≥ events)`. Six tests (3 configurations × unmarked and marked), Bonferroni: an excess is declared at `P < 0.05 / 6 = 0.0083`. The configurations are nested, so the tests are not independent. Per shape pair: descriptive.

### 3. Hypothesis budget (derived; measured hypotheses as a check)

- Hypotheses of a detector that runs every format's reader: `F` formats times the level's hypotheses per format (`L` 64, `M` 1,024, `H` 4,096; times 8 with a search over orientations), and the fair-coin bound `hypotheses · N_t · 2⁻³²`, for `F` = 256, 512, 768.
- **The level's target** is taken to be the level's own fair-coin bound per image in `docs/poc-algorithm.md`, section 16 (`L` 1.5 · 10⁻⁸, `M` 1.5 · 10⁻⁵, `H` 6.2 · 10⁻⁵); the specification states no other target. A configuration whose all-format search exceeds it is reported as exceeding it.
- The measured decodable hypotheses per read of question 2 give the hypotheses of the all-format search on those images.

### 4. 2 × 32 against 8 × 8

- **Images**: the same 200 new images; 2 IDs per image from the stream of `ID_SEED`, mark of member 1 (as in the earlier runs): **400 marked trials per cell**. Only the format's own reader of each shape (8 × 8, 2 × 32) reads (`images` and `sync` with a shape list).
- **Level `M`** (`rakkan-tiles images`, square window): the 16 conditions of the earlier runs, search as embedded (the three turned conditions with the search over 8 orientations, as before). **Level `H`** (`rakkan-tiles sync`, maps in the tile's frame, which lost no read against the estimated maps in `2026-12-04-tile-shapes.md`, C): the 10 conditions.
- **Decision rule.** Per condition, the paired difference `d` = (reads of 2 × 32 − reads of 8 × 8) / 400 on the same images and IDs, with a 95 % interval `d ± 1.96 · √((n₁₀ + n₀₁) / n² − d² / n)` (`n₁₀`, `n₀₁` the discordant trials). **"Within a few points" means that the interval lies within ±5 percentage points.** "Lower by more than a few points" means that the interval lies below −5 points; anything else is inconclusive. The conditions that decide are, at `M`: none, the two crops (75 % × 50 %, 50 % × 75 %), JPEG 75; at `H`: all 10. The strips and the resizes are reported but do not decide (strips depend on the shape by design; `L` is reported only as a table).
- **Diagnosis at `H`.** For every trial: the error of the estimated map nearest the condition's true map (largest absolute entry difference; for the keystone, not computed), and a read with the true map in place of the estimate (an oracle, not a detector: it looks at the condition, not at the key or the ID). A loss with an oracle read is a loss of the estimate; a loss without it is a loss of the read itself. The mechanism is then derived where possible.

### 5. Transposed pairs

- **Exact**: the counts of question 1 for 16 × 4 ← 4 × 16 and 32 × 2 ← 2 × 32 (and the reverse), and the configuration "8 × 8, 4 × 16, 16 × 4" against the 768 set (same number of formats).
- **On images**: 10 (reader, mark, ID) triples per pair 16 × 4 ← 4 × 16, 32 × 2 ← 2 × 32 and (for comparison) 8 × 8 ← 8 × 8, taken from the exact count's list of IDs read alike under a quarter turn (members different, `t = 1`), embedded at `M` on the first 10 synthetic and first 10 periodic new images, under each of the four turns that swap the axes, read by the reader with the search as embedded (level `M` as it is). **Prediction**: under the matching turn, the predicted other ID is read about as often as the mark's own reader reads it untransformed; it is never read under the other turns.

## Decided after the plan

- **The per-entry map error** at `H` (which entry of the map the estimate gets wrong) was added after the trial run on the `0x5eed71` images had shown that 2 × 32's losses there were losses of the estimate, before the evaluation run.
- **The examples of question 5 cycle through the four turns** (one per mark member, turns 4, 5, 6, 7 in turn); the first version of `formats` listed only the first turn found. Changed before the image run.
- **The 22 real photographs** (`datasets/wallpaper-pd-cc0`, all used in earlier reports, 2 IDs each, 44 trials per cell) were run with the same focused `images` and `sync` commands after the planned runs had been read, because the planned images are all generated and the earlier report had found 2 × 32's losses on real images. They are descriptive and do not enter the decision rule.
- **Why some pairs of members share tens of thousands of IDs** (section 1) was derived after the counts were read.
- **The section "The general form"** (the configurations as examples of a shape set `S` and a family size `n`, with the conditions, the budget and the bound as formulas in them) was added after the runs, at the request to treat the formats as a general mechanism; the plan, the measurements and their scope did not change.
- **The interval of question 4 is degenerate** where no trial is discordant (both shapes read the same trials, or none); such cells are reported as "within" by the rule. In the deciding conditions this happened only where both shapes read nothing.

## 1. Certain collisions (exact)

**Method.** `rakkan-tiles formats`. For each ordered pair of shapes, each of the 512 maps and each pair of members, the accepted IDs are counted as `gf2::aliases` (permutations) and `Unanimous::count` (averages) count them; both conditions are affine in the reader's chips and the mark's chips separately (the syndrome is affine), so each map is prepared once and each of the 65,536 member pairs is a table lookup. The test `fast_counts_are_the_slow_counts` checks the fast count against the slow functions for 16 member pairs on every map of four shape pairs (both radii), checks that every listed ID decodes when read, and finds the member pair with the most IDs at the shifted phases of 8 × 8 over all 65,280 pairs and recounts it slowly. The listed IDs (for the distinct counts) were all listed: no accepted ID was left unlisted. Radius 0 and 1 gave the same numbers in every cell (as in the earlier report: the masks have equal weight parity). Run time 57 s on 4 threads.

**Per pair of shapes** (sums over all ordered pairs of members across formats; in parentheses the smallest and largest count of one member pair):

| Reader ← mark | As embedded (64 phases) | Mirrors and half turn (192 maps) | Quarter turns and transposes (256 maps) | Own reader, all turns |
|---|---|---|---|---|
| 8×8 ← 8×8 | 7,704,064 (62–65,626) | 25,043,456 (234–978) | 33,361,920 (412–668) | 262,142 |
| 4×16 ← 4×16 | 7,959,040 (70–65,666) | 24,750,592 (234–2,450) | 0 | 140,288 |
| 2×32 ← 2×32 | 7,444,480 (60–65,672) | 24,129,536 (228–65,936) | 0 | 112,640 |
| 16×4 ← 4×16, 4×16 ← 16×4 | 0 | 0 | 33,554,432 (418–614) | — |
| 32×2 ← 2×32, 2×32 ← 32×2 | 0 | 0 | 33,554,432 (404–628) | — |
| every other pair of the five shapes (16 ordered pairs) | 0 | 0 | 0 | — |

**Per configuration** (radius 0 and 1 alike):

| Configuration | Formats | Scope | Incidences across formats | Distinct (format, ID) | Per format | Fraction of a format's IDs |
|---|---|---|---|---|---|---|
| 256: 8×8 | 256 | as embedded | 7,704,064 | 7,704,037 | 30,094 | 7.0 · 10⁻⁶ |
| | | all turns | 66,109,440 | 66,107,471 | 258,232 | 6.0 · 10⁻⁵ |
| 512: 8×8, 4×16 | 512 | as embedded | 15,663,104 | 15,663,055 | 30,592 | 7.1 · 10⁻⁶ |
| | | all turns | 98,819,072 | 98,816,165 | 193,000 | 4.5 · 10⁻⁵ |
| 768: 8×8, 4×16, 2×32 | 768 | as embedded | 23,107,584 | 23,107,520 | 30,088 | 7.0 · 10⁻⁶ |
| | | all turns | 130,393,088 | 114,603,056 | 149,223 | 3.5 · 10⁻⁵ |
| 768: 8×8, 4×16, 16×4 | 768 | as embedded | 23,628,288 | 23,628,209 | 30,766 | 7.2 · 10⁻⁶ |
| | | all turns | 198,646,784 | 198,638,726 | 258,644 | 6.0 · 10⁻⁵ |
| 1,280: all five | 1,280 | as embedded | 37,995,008 | 37,994,893 | 29,684 | 6.9 · 10⁻⁶ |
| | | all turns | 328,089,600 | 263,359,170 | 205,749 | 4.8 · 10⁻⁵ |

"As embedded" is what every level reads on every image (its 64 phases include 63 shifted ones); "all turns" adds what an image turned by 90° or 180° or mirrored exposes to a reader that does not search orientations, or every image to one that does. The own readers' misreads of their own format (another ID of the same format) are 29,184 (256), 65,536 (512) and 92,160 (768) incidences as embedded.

What this shows:

- **Across shapes that are not transposes there is no certain collision, for all 256 × 256 member pairs** (the earlier report had checked members 0–7). So the certain collisions of a format come only from the other 255 seeds of its shape, and their number per format (about 30,100 as embedded) is the same in the three configurations. Over all turns it falls from 258,232 to 149,223 per format, because 4 × 16 and 2 × 32 have no quarter-turn collisions within their shape.
- **They are not rare per pair of members.** On average a permutation map lets one member's reader accept about 2 IDs of another member's mark (the sums divided by pairs and maps: 2.0 under the turns, 1.9 at the shifts; 512 per pair for the 256 maps of a transposed pair). But a shifted phase whose map from the ID to the syndrome has a low rank accepts `2^(32 − rank)` IDs at once when it accepts any: at 8 × 8 the shifts by whole positions along a row or column have ranks 8 to 31 (16 for shifts by 2 or 6 positions in x and by 1 or 7 in y; 8 for 1 or 7 in x). Some member pairs hit a rank-16 map, which gives the 65,536-ID blocks behind the largest counts (65,626 for 8 × 8). No pair hit a rank-8 map, which would give 2²⁴ IDs (expected well below one pair). Members 0–7 hit none of these, which is why the earlier report saw 78–194. Derived after the counts were read, from the ranks of the maps.
- **The distinct count is below the incidences for 2 × 32** because a mirror of a tile 2 positions wide is a shift, so the same IDs are counted under two maps.
- **These IDs are known in advance** (from the seeds and the code alone), so an issuer could avoid them like the risky IDs of earlier reports, at a cost of about 7.0 · 10⁻⁶ of each format's IDs (as embedded) or 3.5 · 10⁻⁵ (all turns, 768 set). Not tested, and the list depends on which formats exist.

## 2. Statistical misreads

**Method.** `rakkan-tiles cross` on the 200 new images, as planned. 1,200 marked images (each of 3 shapes on 200 images, under 2 conditions), each read by 768 readers, and 400 unmarked image-conditions, each read by 768 readers: 1,536,000 reads at 8,192 hypotheses each (every hypothesis was decodable). Run time 29 minutes on 2 threads.

Per configuration (planned tests; P is the Poisson upper tail at the expectation):

| Configuration | Images | Reads | Fair-coin expectation | Events | P(≥ events) |
|---|---|---|---|---|---|
| 256: 8×8 | unmarked | 102,400 | 12.70 | 15 | 0.29 |
| | marked by another format | 102,000 | 12.65 | 9 | 0.88 |
| 512: 8×8, 4×16 | unmarked | 204,800 | 25.39 | 19 | 0.92 |
| | marked by another format | 408,800 | 50.68 | 43 | 0.88 |
| 768: 8×8, 4×16, 2×32 | unmarked | 307,200 | 38.09 | 26 | 0.98 |
| | marked by another format | 920,400 | 114.11 | 78 | 0.9999 |

No test rejects (threshold 0.0083). Per mark and reader shape (descriptive; expectation 12.7 in each cell), events were: unmarked 15, 4, 7 (readers 8 × 8, 4 × 16, 2 × 32); marks of 8 × 8: 9, 17, 5; of 4 × 16: 7, 10, 7; of 2 × 32: 7, 12, 4. The largest cell, 17 (4 × 16 reading 8 × 8 marks, P = 0.14), is within the model. **The marks' own formats** read 354 (8 × 8), 367 (4 × 16) and 364 (2 × 32) of 400 right, none wrong and none `unknown`.

Some events are the key-dependent recurring passes of `2026-12-05-key-false-passes.md`: the same member and ID on the same image under both conditions (member 198 with `0x18331ca6`, member 72 with `0xbb086673`, member 13 with `0x7f6cc6c6`), and member 38 with `0x4c819adf`, the pair that recurred on weaves in the earlier runs. They did not raise any configuration above the expectation here.

**Per image.** With every format of the configuration searched (8 orientations), the unmarked image-conditions with at least one pass were 14 (256), 17 (512) and 24 (768) of 400, against fair-coin expectations of 0.032, 0.063 and 0.095 per image; the marked ones 9 of 400, 42 of 800 and 74 of 1,200.

What these runs cannot show: the rate of single keys (the expectation per member and cell is about 0.05), and rates far below the ones counted (each configuration's expectation is 13–114 events). They show no excess on these images on average over the keys and no cross-shape effect beyond the fair-coin rate.

## 3. The hypothesis budget of a search over all formats

A detector that does not know the format runs every format's reader. The pass over the pixels is shared per shape (one per shape and orientation group), but every format decodes every hypothesis with its own chips, so the hypotheses add up (derived; counts):

| Formats searched | `L`: hypotheses, bound | `M`: hypotheses, bound | `H`: hypotheses, bound | `M` with 8 orientations: bound |
|---|---|---|---|---|
| 1 (as today) | 64, 1.5 · 10⁻⁸ | 1,024, 1.5 · 10⁻⁵ | 4,096, 6.2 · 10⁻⁵ | 1.2 · 10⁻⁴ |
| 256 | 16,384, 3.8 · 10⁻⁶ | 262,144, 4.0 · 10⁻³ | 1,048,576, 1.6 · 10⁻² | 3.2 · 10⁻² |
| 512 | 32,768, 7.6 · 10⁻⁶ | 524,288, 7.9 · 10⁻³ | 2,097,152, 3.2 · 10⁻² | 6.3 · 10⁻² |
| 768 | 49,152, 1.1 · 10⁻⁵ | 786,432, 1.2 · 10⁻² | 3,145,728, 4.8 · 10⁻² | 9.5 · 10⁻² |

The bound is `hypotheses · N_t · 2⁻³²` (`N_t` = 1 at `L`, 65 at `M` and `H`). **Every configuration's all-format search exceeds the level's own bound by the factor `F`**, already at 256 (the seed family alone). Measured on the images of section 2 (8 orientations at `M`, 8,192 decodable hypotheses per format and image): 6.3 million hypotheses per image for 768, and passes on 24 of 400 unmarked image-conditions, at or below the bound of 0.095.

A detector that searches only the formats it is asked for (for example the issuer's own) keeps the bound of those formats; the number of formats that exist does not change it. Which formats a detector searches is a detection policy (`docs/formats.md`), not part of this question.

## 4. 2 × 32 against 8 × 8

### Level `M` (and `L`)

`rakkan-tiles images` on the 200 new images with the shapes 8 × 8 and 2 × 32 (square window), as planned. Run time 23 minutes on 2 threads. Paired comparison, 400 trials per cell (2 × 32 minus 8 × 8, percentage points):

| Condition (`M`) | 8×8 | 2×32 | 2×32 only | 8×8 only | Difference | 95 % interval | Verdict |
|---|---|---|---|---|---|---|---|
| **none** | 360 | 367 | 24 | 17 | +1.8 | [−1.4, +4.9] | within ±5 |
| **crop 75 % × 50 %** | 324 | 347 | 43 | 20 | +5.8 | [+1.9, +9.6] | inconclusive (2 × 32 higher) |
| **crop 50 % × 75 %** | 330 | 333 | 34 | 31 | +0.8 | [−3.2, +4.7] | within ±5 |
| **JPEG 75 (4:2:0)** | 360 | 367 | 24 | 17 | +1.8 | [−1.4, +4.9] | within ±5 |
| strip full × 48 px | 0 | 0 | 0 | 0 | 0 | — | (no complete tile for either) |
| strip 48 px × full | 0 | 294 | 294 | 0 | +73.5 | [+69.2, +77.8] | higher |
| resize 100 × 99.5 % | 341 | 347 | 29 | 23 | +1.5 | [−2.0, +5.0] | inconclusive |
| resize 99.5 × 100 % | 341 | 353 | 38 | 26 | +3.0 | [−0.9, +6.9] | inconclusive |
| resize 100 × 75 %, restored | 360 | 366 | 23 | 17 | +1.5 | [−1.6, +4.6] | within ±5 |
| resize 75 × 100 %, restored | 361 | 365 | 22 | 18 | +1.0 | [−2.1, +4.1] | within ±5 |
| mirrored, turned 180°, turned 90° (8 orientations) | 360 | 368–369 | 24 | 15–16 | +2.0 to +2.2 | upper ends +5.1 to +5.3 | inconclusive |
| shifts (1, 0), (2, 2), (3, 1) px | 353–356 | 360–366 | 27 | 17–21 | +1.5 to +2.5 | upper ends +4.9 to +5.7 | within / inconclusive |

On these generated images 2 × 32 is not lower than 8 × 8 at `M` in any condition (the lowest end of any interval is −3.2 points); where the rule says "inconclusive", the interval reaches above +5, not below −5. JPEG 75 changed no trial against none for either shape. At `L` every condition except the horizontal strip (no complete 2 × 32 tile, −89.5) was within ±5.

**The real photographs disagree** (descriptive, 22 images, 44 trials per cell, all images used in earlier reports): at `M` 2 × 32 read 32 of 44 untransformed against 39, 13 and 15 after the crops against 30 and 28, 29 after JPEG against 38, and 24–31 under resizes, turns and shifts against 33–39 (differences −11 to −39 points; "lower by more than 5" in 12 of 16 conditions). At `L` it was within 3 trials of 8 × 8 except the strips. This repeats `2026-12-04-tile-shapes.md`, A (real images: crops 12 and 11 against 29 and 25). Why the long tile reads less on photographs than on the generated images at `M` was not analysed; the earlier report found the whole-tile prefilter window worse still.

### Level `H`

`rakkan-tiles sync` on the 200 new images with the shapes 8 × 8 and 2 × 32 (maps in the tile's frame), as planned. Run time 34 minutes on 2 threads. Paired comparison (400 trials per cell) and the diagnosis by the condition's true map (an oracle, section 4 of the plan):

| Condition (`H`) | 8×8 | 2×32 | Difference, 95 % interval | Verdict | 2×32 with the true map | 2×32: map error, median (largest entry) | Planes searched, 2×32 |
|---|---|---|---|---|---|---|---|
| none | 370 | 377 | +1.8 [−1.2, +4.7] | within ±5 | 377 | 0 | 1.55 |
| JPEG 75 | 369 | 377 | +2.0 [−1.0, +5.0] | inconclusive (higher) | 376 | 0 | 1.56 |
| rotate +3° | 351 | 84 | −66.8 [−71.5, −62.0] | lower | 359 | 0.020 (c) | 2.43 |
| rotate −10° | 340 | 118 | −55.5 [−60.9, −50.1] | lower | 362 | 0.017 (a, c) | 2.88 |
| rotate +3°, JPEG 75 | 345 | 33 | −78.0 [−82.1, −73.9] | lower | 357 | 0.025 (c) | 2.94 |
| stretch 110 % × 100 % | 360 | 6 | −88.5 [−91.7, −85.3] | lower | 360 | 0.026 (a) | 2.37 |
| stretch 100 % × 110 % | 362 | 279 | −20.8 [−25.1, −16.4] | lower | 363 | 0.005 (d) | 2.81 |
| keystone 4 % | 344 | 354 | +2.5 [−1.0, +6.0] | inconclusive (higher) | — | — | 2.30 |
| downscale 75 % | 361 | 290 | −17.8 [−22.1, −13.4] | lower | 375 | 0.002 | 2.94 |
| downscale 50 % | 354 | 0 | −88.5 [−91.6, −85.4] | lower | 338 | no map | 1.00 |

The map entries are `[a, b, c, d]`: a point `(x, y)` of the image as embedded lies at `(a x + b y, c x + d y)`. For 8 × 8 the nearest map was within 0.01 of the true one in 384–400 of 400 trials in every condition and the oracle read 345–369, as many as the detector. For 2 × 32 the oracle read 338–377, about as many, while the detector lost up to 354 trials that the oracle read: **every loss of 2 × 32 at `H` beyond 8 × 8's is a loss of the estimate.** Mechanisms:

- **Rotations (derived).** The estimate runs on the plane stretched by `S = diag(4, 1/4)` and its map `M'` is taken back as `S⁻¹ M' S`, which multiplies entry `c` by `16` (and `b` by `1/16`). A rotation by `θ` has `c = sin θ` here, so in the stretched plane it is a shear of `sin θ / 16`, and an error `ε` of the estimate there becomes `16 ε` here. The measured error sits in `c` (median 0.020–0.025 at +3°); a map error `δ` moves the grid by about `256 δ` pixels at the border of a 512-pixel image, against half a chip, 2 pixels, so `δ` must stay below about 0.008. The tile's frame (`tile_frame`) fixes the choice of basis, not this precision.
- **50 % downscale (derived).** The stretched plane is `512 · 0.5 / 4 = 64` rows high. The library's estimate takes lags up to `max(⌊min side / 3⌋, ⌈1.5 · s_max · 8c⌉ + 2) = 62` and returns no map when that plus 2 reaches the window's shorter side (`lattices` in `crates/rakkan-detect/src/sync.rs`), so it needs at least 65 rows: an image that is at most `4 · 64 = 256` pixels high after the distortion is never synchronized for 2 × 32 at `c = 4`. The 75 % downscale (96 rows) is estimated, with errors that lose 85 trials.
- **Stretch in x by 10 % (measured, not derived).** The estimate returns the x scale (`a`) 2.6 % off in the median trial (median absolute error of `a`, against 0.0001 for 8 × 8); the stretch in y is mostly right (279 read). Why the long tile's lattice gets the scale along its short side wrong was not analysed.

On the 22 real photographs (descriptive, 44 trials) 2 × 32 read 36 of 44 untransformed against 44 and lost every distortion by 18–93 points.

## 5. Transposed pairs

**Exact (section 1).** A reader of 16 × 4 reads a 4 × 16 mark as a permutation exactly under the four turns that swap the axes, and then accepts 418–614 of the mark's IDs per pair of members (404–628 for 32 × 2 and 2 × 32), summed over the 256 maps; 33,554,432 per ordered pair of shapes over all member pairs, as many as 8 × 8 reading 8 × 8 under quarter turns (33,361,920). Under the other turns the two average 4 positions per bit and accept nothing for certain. The configuration with a transposed pair (8 × 8, 4 × 16, 16 × 4; also 768 formats) has 258,644 distinct certain collisions per format over all turns, against 149,223 for the 768 set: the transposed pair brings back the quarter-turn collisions that the rectangles otherwise avoid, and adds 2 · 33.5 million incidences that no non-transposed shape adds. As embedded (no turn), the two configurations are alike (30,766 and 30,088 per format).

**On images** (`rakkan-tiles turned`, the first 10 synthetic and 10 periodic new images, level `M` as it is, 1,024 hypotheses): 10 listed (reader, mark, ID) triples per pair, embedded and read under each of the four axis-swapping turns.

| Reader ← mark | Predicted ID read under the predicted turn | The mark's own reader, as embedded | Detections or `unknown` under the other three turns |
|---|---|---|---|
| 8×8 ← 8×8 | 167 of 200 | 170 of 200 | 0 of 600 |
| 16×4 ← 4×16 | 175 of 200 | 180 of 200 | 0 of 600 |
| 32×2 ← 2×32 | 199 of 200 | 200 of 200 | 199 of 600 |

Every triple was read as its predicted other ID under its predicted turn on about as many images as the mark's own reader read the mark (each triple 16–20 of 20), with the turns of `algebra` matched to the image operations by the test `swap_turns_follow_the_convention_of_turn`. **The prediction "never under the other turns" failed for 32 × 2 ← 2 × 32**: each triple was read, as the same predicted ID, under one other turn as well (199 detections), always the turn that differs from the predicted one by a mirror along the tile's side of 2. A mirror of a 2-wide tile is a shift (section 1), so the two turns give the same read at another phase; this was derived after the run. No other ID and no `unknown` was read under any turn.

So a transposed pair behaves like two square formats under a quarter turn: a format's reader reads another format's specific IDs as its own on every turned image. Keeping one shape of each transposed pair (as the 768 set does) is what removes this; the set with 16 × 4 has as many certain collisions per format as the square alone.

## False-positive accounting

- **Hypotheses per variant.** `formats` and `turned` count and read nothing new on the detector side. `cross` reads with the 8-orientation search at `M`: 8,192 hypotheses per read (counted in each read's p-value and fair-coin passes). `images` with shapes: level `M` as is (1,024; the turned conditions 8,192) and `L` (64; 512). `sync` with shapes: level `H` with the stretch and the tile's frame (at most 4,096, as derived in the earlier report). The oracle read of section 4 uses the condition's true map, which no detector knows; it is a diagnosis, not a detector, and its hypotheses are not part of any policy.
- **Unmarked and other formats' marks**: section 2. Expectation 152.2 events in all, 104 observed. No wrong ID by a mark's own format in 1,200 reads (section 2) and none in the 400-trial cells of section 4.
- **Certain collisions** are not false positives of the fair-coin kind: for the listed IDs they happen on every image (section 5 shows it on images).

## Open decisions

1. **Whether to adopt 768 or 512.** The measurements here support 768 for keeping formats apart (section 1) and find no statistical excess (section 2), but 2 × 32 read 11–39 points less than 8 × 8 on real photographs at `M` and lost 18–89 points under 7 of 10 distortions at `H` on the new images (all losses of the estimate in the stretched plane; a native rectangular estimate, or one that does not stretch the plane, is not implemented). 512 (8 × 8 and 4 × 16) is the larger set for which both separation and robustness are supported, the latter only by the earlier report's 20 real images (4 × 16 within 0–2 of 40 at `L` and `M`, close at `H` in the tile's frame), not by new measurements. A third option is to use 2 × 32 only for formats of level `L`, where it read like 8 × 8 on both image sets except horizontal strips.
2. **Which formats a detector searches.** Searching every format multiplies the fair-coin bound by the number of formats (section 3), already for the 256 seeds of the current shape; a policy that searches only the formats it is asked for does not.
3. **Whether to avoid the certain collisions at issue time** (section 1): about 7.0 · 10⁻⁶ of each format's IDs as embedded, 3.5 · 10⁻⁵ over all turns for the 768 set; not tested.
4. **Patents were not re-checked**; the earlier report requires a re-check before a new tile shape is adopted.

## What was not measured

- Real photographs beyond the 22 of the dataset (all used before); the planned images are generated (synthetic and periodic) and, at `M`, do not reproduce 2 × 32's losses on photographs.
- Why 2 × 32 reads less on photographs at `M`.
- 4 × 16 on new images (its robustness here rests on the earlier report).
- Statistical misreads at `L` (expectation too small to count) and `H`, with the search as embedded only (the 8-orientation search was used to have counts), and under conditions other than none and JPEG 75; the rate of single members.
- The certain collisions at half-chip phases for all 256 members (the earlier report: members 0–7 only); the misreads of the mark's own format on turned images were counted, not measured on images.
- A detector that actually searches all formats (its time, and its decision rule across formats); the time per extra format was only derived (`2026-12-04-tile-shapes.md`: one decoding of all phases costs 0.04 ms at `L` and 0.63 ms at `M`, so about 0.5 s per image for 768 formats at `M`).
- A fix of the `H` estimate for 2 × 32 (a native rectangular lattice estimate in the library, or a smaller anisotropy of the stretch); why it gets the x scale wrong under a stretch in x.

## Default level `L` unchanged

The library crates were not changed. `rakkan-tiles` gained the subcommands `formats`, `cross` and `turned`, and an optional shape list for `images` and `sync` (own reader only, a paired comparison, and at `H` the diagnosis by the condition's map); without the shape list both run as before. New tests: `fast_counts_are_the_slow_counts`, `swap_turns_follow_the_convention_of_turn`. `rakkan-eval --synthetic 100` writes the digests recorded in `results/default-synthetic-100.sha256` (checked by `bash check.sh full`).

## Run

```
cargo build --release --locked -p rakkan-eval --bins
mkdir -p runs/fc && cd runs/fc
R=../../target/release/rakkan-tiles; E=../../target/release/rakkan-eval
for k in synthetic periodic; do $E --$k 100 --image-seed 5eed70 --write-sources --out src-$k; done
mkdir -p eval demo real
for s in synthetic periodic; do for f in src-$s/*.png; do ln -s ../$f eval/${s:0:1}-${f##*/}; done; for f in $(ls src-$s | head -10); do ln -s ../src-$s/$f demo/${s:0:1}-$f; done; done
for f in ../../datasets/wallpaper-pd-cc0/png/*.png; do ln -s ../$f real/; done
$R formats formats 4                                                         # section 1 (1 minute)
$R cross eval cross 2                                                        # section 2 (29 minutes)
$R turned demo turned formats/examples.tsv 16x4:4x16,32x2:2x32,8x8:8x8 10 4   # section 5 (1 minute)
$R images eval images 2 2 square 8x8,2x32                                    # section 4, M and L (23 minutes)
$R sync eval sync 2 2 frame 8x8,2x32                                         # section 4, H (34 minutes)
$R images real images-real 2 1 square 8x8,2x32                               # real photographs (descriptive)
$R sync real sync-real 2 1 frame 8x8,2x32
```

Rust 1.97.1, a 4-core machine shared with other work. The raw output is not committed.
