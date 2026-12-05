# Patterns chosen by the image's aspect ratio, and crop detection (2026-12-05)

**A design note, not a measurement: no image was read and nothing in the code, the formats or the default changed. The idea examined is a hypothesis, not a decision: the embedder chooses the tile's shape, size or lattice from the image's aspect ratio, and the same information might help to detect crops. Written for `K` aspect bins, `H` hypotheses per format, `N_t` syndromes and accepted share `a` (`docs/poc-algorithm.md`, sections 14–16; `2026-12-05-error-budget.md`). (1) It can be made to work, but the reader does not know the original aspect after a crop, a resize or a stretch, so it must search formats, and every format searched adds its hypotheses: searching all `K` gives the fair-coin bound `B = K · H · N_t · a · 2⁻³²`; narrowing by the current aspect to `K_w = min(K, 2w + 1)` bins keeps the bound only for images whose aspect moved by at most `w` bins, and the crops it is meant to detect move it most (crop 75 % × 50 % moves it by `0.23 K` bins on a range of aspects 1 : 2.4 to 2.4 : 1); a fallback to all bins makes every unread image, unmarked ones included, pay `K_w + K`; a key-free estimate of the shape from the lattice pays only for the `k_c` shapes it keeps, but loses reads when it is wrong (4–16 % of marked trials for the axis estimate at `L` and `M`) and cannot tell an aspect-dependent lattice from the same lattice stretched. At `ε = 10⁻⁶` the budget `B ≤ ε` allows `K ≤ 67` at `L`, `K ≤ 4` at `M` with radius 0, `K ≤ 1` at `H` with radius 0, and none at `M` and `H` as defined (radius 1). (2) It collides with earlier results: with 64 positions only three shapes are safe ({8 × 8, 4 × 16, 2 × 32}), so a shape can carry at most three aspect bins, cannot follow portrait and landscape without a transposed pair (whose members read 404–628 of each other's IDs for certain under a quarter turn), and uses up the shape that was to separate formats (`|S| · n` formats become `n`); 2 × 32 is the shape `H` reads worst. (3) For crop detection the aspect does not need to be in the pattern. Three things are available or cheap: the tile phase, which every level already estimates, gives the crop offset from the original's top-left corner modulo the tile period `8c` (8 pixels at `L`, 32 at `M` and `H`) with no added bit and no added hypothesis (derived from the embedding rule, not measured); an aspect field of `b = log₂ K` bits inside the checked packet (4 bits for `K = 16`) flags every crop whose aspect change exceeds one bin and none that keeps the aspect; the original's size (13 bits per side up to 8,191 pixels) flags every crop at `L`, which reads almost nothing after any resize, and at `H` only crops larger than the error of its scale estimate (not measured). The bits cost ID space (`2³²` → `2^(32 − b)`), the fair-coin bound (`× 2^b` if taken from the check bits) or signal (`z × √(64 / (64 + b))`, −0.26 dB for 4 bits, −1.48 dB for 26, with a new code to design, if the tile grows). None of them locates a crop beyond the phase: `⌊(W₀ − W) / 8c⌋ + 1` left offsets remain consistent, and an aspect-preserving crop followed by a resize back to the original size is detectable only where the scale is estimated (`H`). The open decisions are listed at the end.**

## Direction (a working direction, not a decision)

The idea, given as a hypothesis with little confidence: choose the pattern by the original image's aspect ratio, which might also help to detect cropping. The project also leans toward treating the format (tile shape and size, packet code, correction radius, seed family) as variables of a mathematical model, stating properties with the variables free, and giving the current formats as examples. This note follows that: the aspect rule is a function from the image's dimensions to a format, and every count below is written for its variables first.

## Question

1. **Does it work?** If the embedder chooses the tile's shape, size or lattice from the aspect ratio, how does a reader that does not know the original aspect (after crops, uniform resizes and independent resizes of x and y) find the format: by trying every candidate, by narrowing from the current aspect, or by estimating the lattice? How does each change the number of hypotheses and the fair-coin term `Σ H · N_t · a · 2⁻³²` of `ε`, with the number of aspect bins `K` as a variable?
2. **What does it collide with** in the earlier results: formats separated by shape, the transposed pairs, the estimate of rectangular lattices (2 × 32 weak at `H`), and the use of non-square tiles to reduce the orientation ambiguity?
3. **Crop detection.** If the aspect or the original size is put into the packet, apart from the ID, and compared with the image as read, what is detected and what is not (crops that happen to keep the aspect, uniform resizes, independent resizes, turns, added margins)? Does the tile phase tell where the crop was? What does it cost in capacity, `ε` and reads? How does the aspect in the tile's shape compare with the aspect in the packet's bits?
4. What do the records already say, what must be measured, and what would a small experiment cost?

## How to read this note

Tags as in `2026-12-05-error-budget.md`: **Recorded** (a number from an earlier record, with its source), **Proven** or **Derived** (a short argument given here; nothing is machine-checked), **Proposal**, **Not checked**. Arithmetic was done by hand.

## 1. The model

**Variables.**

| Variable | Meaning | Example values |
|---|---|---|
| `r₀ = W₀ / H₀` | aspect of the image as embedded | 4 : 3, 16 : 9, 9 : 16 |
| `R` | the largest aspect the rule distinguishes; bins cover `[1/R, R]` in `ln r` | `R = 2.4` (about 21 : 9) |
| `K` | number of aspect bins; bin width `Δ = 2 ln R / K` in `ln r` | 3, 16 |
| `φ` | the aspect rule: bin → format (shape `σ`, chip `c` or chip sides `(c_x, c_y)`, period, or family member) | the three safe shapes; or rectangular chips |
| `F_A` | the distinct formats in the image of `φ`; `K_eff = |F_A| ≤ K` | |
| `H_f` | hypotheses of format `f` per image (`docs/poc-algorithm.md`, section 16) | `L` 64, `M` 1,024, `H` ≤ 4,096 |
| `N_t`, `a` | syndromes accepted at radius `t`; share of the `2³²` packets accepted | 1 or 65; `a = 1` today |
| `(s_x, s_y)`, `(α_x, α_y)` | resize factors and kept fractions of a crop, per axis | |

**The fair-coin term (Proven, `2026-12-05-error-budget.md`, 3.2).** If the hypotheses are chosen without the key or the ID, `B = Σ_{f searched} H_f · N_{t_f} · a_f · 2⁻³²` per image, an average over uniform keys. The choice of which formats to search may depend on anything key-free, here the image's dimensions and the lattice estimate; the union bound counts only what is searched on that image.

**What the reader sees (Derived).** After a crop the current aspect is `r = r₀ · α_x / α_y`, after a resize `r = r₀ · s_x / s_y`, after both the product, up to the rounding of the sides to whole pixels (`|Δ ln r| ≤ 0.5 / W + 0.5 / H`, 0.004 at 256 × 256). A crop can therefore move `ln r` anywhere; only a uniform resize and a mirror keep it, and a quarter turn negates it.

## 2. Does it work: three ways for the reader to find the format

### 2.1 Search every candidate

The reader runs the search of every format in `F_A`.

- **Hypotheses and bound (Derived).** `Σ_{f ∈ F_A} H_f`, and `B_all = Σ_{f ∈ F_A} H_f N_{t_f} a_f 2⁻³² = K_eff · H · N_t · a · 2⁻³²` when the formats share `H`, `t` and `a`. A detector that also searches `F` issuers' rules pays `F · K_eff` times the single format's bound (`2026-12-05-format-count.md`, section 3, with `K_eff` in place of `|S|`).
- **Reads.** None lost by the choice; time grows with the distinct shapes and chip sizes searched (one pass over the pixels each; `2026-12-04-tile-shapes.md`, A).
- **At `ε = 10⁻⁶` (Derived from `B ≤ ε`, `H · N_t` from the error-budget table).** `K_eff ≤ ε · 2³² / (H · N_t · a)`: 67 at `L`; 4 at `M` with `t = 0`; 1 at `H` with `t = 0`; none at `M` and `H` with `t = 1`, which already exceed `ε` 15 and 62 times with one format. So at a strict `ε` only `L` has room for an aspect rule that the reader resolves by search.

| `K_eff` | `L` | `M` (`t = 1`) | `H` (`t = 1`) |
|---|---|---|---|
| 1 (today) | 1.5 · 10⁻⁸ | 1.55 · 10⁻⁵ | 6.2 · 10⁻⁵ |
| 3 | 4.5 · 10⁻⁸ | 4.6 · 10⁻⁵ | 1.9 · 10⁻⁴ |
| 16 | 2.4 · 10⁻⁷ | 2.5 · 10⁻⁴ | 9.9 · 10⁻⁴ |

(`B` per image, `a = 1`, no orientation search.)

### 2.2 Narrow the candidates from the current aspect

The reader searches the bins within `w` of the bin of the current aspect.

- **Hypotheses and bound (Derived).** `K_w = min(K, 2w + 1)` bins (fewer at the ends of the range), `B_w = K_w · H · N_t · a · 2⁻³²`. The choice is key-free, so the bound holds; with a search over quarter turns the mirrored bins are added too (up to `2 K_w`).
- **Reads lost (Derived).** A marked image is lost when its aspect moved by more than `w` bins, that is when `|ln(α_x s_x / (α_y s_y))| > (w + ½) Δ` roughly (exactly, depending on where `r₀` lies in its bin). Uniform resizes lose nothing apart from rounding at a bin edge, which `w ≥ 1` covers. Crops are the case the idea is about, and they move the aspect most: the harness's crop 75 % × 50 % changes `ln r` by `ln 1.5 = 0.405`, which is `0.405 / Δ = 0.23 K` bins at `R = 2.4` (3.7 bins at `K = 16`, so `w ≥ 4`, 9 of 16 bins searched). The stretch of 110 % in one axis that `H` reads moves it by `ln 1.1 / Δ = 0.054 K` bins.
- **A fallback to all bins** if nothing passes is the two-stage reader of section 11 of the specification: a first-stage pass is reported with `B_w`, but every image not read in the first stage, every unmarked image included, pays `B_w + B_all ≥ B_all`. It does not lower the bound for unmarked images below 2.1.

So narrowing trades reads under crops for a smaller bound, and it cannot both keep the reads of crops and keep `B` below `B_all`.

### 2.3 Estimate the format from the lattice

A key-free estimate (the autocorrelation, as in section 15) returns `k_c` candidate formats, and only those are searched.

- **Hypotheses and bound (Derived).** `B_c = k_c · H · N_t · a · 2⁻³²`. The estimate adds no hypothesis of its own (it does not look at the key).
- **Reads lost.** Whenever the true format is not among the `k_c`. **Recorded:** the two-lag axis estimate for rectangles at `L` and `M` chose wrong in 4–16 % of marked trials and lost up to 30 of 40 reads per cell (`2026-12-04-tile-shapes.md`, A); at `H` the long axis could be read from the reduced basis, but the library's estimate assumes a square lattice and was not changed (same record, C).
- **Stretch ambiguity (Derived).** An independent resize `(s_x, s_y)` multiplies the lattice's aspect by `s_x / s_y`, exactly as it multiplies the image's. A lattice of aspect `ρ_k` stretched by `s_x / s_y` looks like a lattice of aspect `ρ_k'` whenever `ρ_k' / ρ_k = s_x / s_y`. If the reader is to read stretches up to a ratio `Q` (for `H`: its basis lengths range over `[0.45, 1.25]`, so `Q` up to `1.25 / 0.45 = 2.8`), the estimate can separate two formats only if their lattice aspects differ by more than `Q`; otherwise both must be searched, and `k_c ≥ 1 + 2 ⌊ln Q / ln ρ_step⌋` for lattice aspects spaced by `ρ_step`. The powers-of-two shapes are 4 times apart (1, 4, 16), above 2.8; a continuous family of lattices (rectangular chips `c_x × c_y`, any tile aspect) has `ρ_step` near 1 and turns 2.3 into 2.1 within the range `Q`.
- **At `L` and `M`** there is no lattice estimate in any level; an aspect rule on the chip sides would need a search over chip sides, which is the scale search of section 11 in two axes (`|S_x| · |S_y|` factors).

### 2.4 Summary for question 1

| Reader | Formats searched per image | Fair-coin term | Reads lost |
|---|---|---|---|
| all candidates | `K_eff` | `K_eff · H N_t a 2⁻³²` | none by the choice |
| current aspect ± `w` bins | `min(K, 2w + 1)` (`×2` with quarter turns) | that times `H N_t a 2⁻³²` | crops and stretches that move the aspect more than `w` bins |
| ± `w`, then all | `K_w`, or `K_w + K_eff` if the first stage passes nothing | `(K_w + K_eff) · H N_t a 2⁻³²` for every unread and every unmarked image | as all candidates |
| lattice estimate | `k_c` (at least the formats within the stretch range) | `k_c · H N_t a 2⁻³²` | estimate errors (4–16 % at `L`, `M` for the recorded axis estimate) |

An aspect rule whose formats differ only in the seed (bin → family member) has the same counts, since the seed does not change the lattice: the estimate cannot help, and only 2.1 and 2.2 remain.

## 3. Collisions with earlier results

- **Shapes as namespaces (Recorded, `2026-12-05-format-count.md`).** With 64 positions there are 7 shapes, and a safe set holds at most one of each transposed pair: {8 × 8, 4 × 16, 2 × 32} (1 × 64 separates but reads too little). If the shape follows the aspect, an issuer's format is the family member alone and the shape is no longer free to tell issuers apart: `|S| · n = 768` formats become `n = 256`. Both uses of the shape at once would need `|S_ns| · |S_asp|` distinct shapes, which 64 positions do not have.
- **Resolution (Derived).** With the safe shapes `K_eff ≤ 3`, and their aspects are 1, 4 and 16, far from the aspects of images (1 to about 2.4). The rule would be an arbitrary assignment of three image-aspect bins to three tile shapes, not a tile that "matches" the image.
- **Portrait and landscape need a transposed pair (Recorded, same record, section 5; `2026-12-04-tile-shapes.md`, B).** A rule that turns the tile with the image (16 × 4 for landscape, 4 × 16 for portrait) uses both members of a pair. Under the quarter turns, the two read each other's marks as permutations: 404–628 IDs per pair of different members, 486–554 for the same member, are read as a specific other ID on every turned image (175 of 200 and 199 of 200 turned trials on images). A photo turned by 90° is exactly the case where a reader that takes the shape from the current aspect would pick the transposed reader. This is a certain misread, not a fair-coin one.
- **Rectangular lattices at `H` (Recorded, same record, section 4).** 2 × 32 lost 18–89 points against 8 × 8 under 7 of 10 distortions at `H`; every loss was a loss of the lattice estimate in the stretched plane (rotations: the stretch back multiplies one map entry's error by 16; 50 % downscale: the stretched plane is 64 rows high and the estimate needs 65). An aspect rule that assigns 2 × 32 to some bin inherits these losses for those images.
- **Orientation (Recorded, `2026-12-04-tile-shapes.md`, A).** A rectangle reduces the orientation search from 8 to 4 only if a key-free estimate tells its long axis; otherwise it needs the same 8 and two passes over the pixels. An aspect rule adds a second unknown (which shape) to the first (which axis), and the two are confounded for transposed pairs: "4 × 16 turned by 90°" and "16 × 4 as embedded" are the same lattice.

## 4. Crop detection

### 4.1 What every level already gives: the tile phase (Derived, not measured)

The embedding aligns the tile with the original's top-left corner: pixel `(x, y)` carries the bit of position `(⌊x / c⌋ mod 8, ⌊y / c⌋ mod 8)` (sections 4, 5 and 10). After a crop that removes `ℓ` columns on the left and `u` rows at the top, and no resize, the passing hypothesis has the phase `(dx, dy)` with `ℓ ≡ −dx` and `u ≡ −dy (mod 8c)`; `Passing` already records `dx` and `dy`. So the crop's offset from the original corner is known modulo the tile period `P = 8c` (8 pixels at `L`, 32 at `M` and `H`), with no bit and no hypothesis added. Under level `H`'s maps, `dx`, `dy` are offsets in the resampled plane and must be taken back through the map (not checked). Added margins appear the same way, as a phase `dx ≡ p (mod P)` for a left margin of `p` pixels.

What it does not give: the offset beyond `P`. Every tile is identical, so the tiles carry no position; with the original width `W₀` known (4.3), `⌊(W₀ − W) / P⌋ + 1` left offsets remain consistent, from all of the crop on the left to all on the right (rounded to the phase). A full position would need information that varies across tiles, which the present design (one packet repeated in every tile) does not have.

### 4.2 An aspect field in the packet (Proposal)

The embedder writes the bin `k₀` of `r₀` (`b = ⌈log₂ K⌉` bits) into the packet, under the CRC, and the reader compares it with the bin of the current aspect, corrected by `H`'s map where there is one.

- **No hypothesis is added**: the bits are part of the packet read at the hypotheses already searched. A wrong aspect value needs a wrong packet, which is the wrong-ID event already in `ε`. Bits outside the checked part would be read wrong on weak marks without any check and are not proposed.
- **Detected (Derived).** A crop with `|ln(α_x / α_y)| ≥ Δ` always crosses a bin edge. A smaller change `δ` is detected with probability `|δ| / Δ` if `ln r₀` is uniform within its bin; placing the common aspects (4 : 3, 3 : 2, 16 : 9 and their inverses) at bin centres detects every change of at least `Δ / 2` for them. At `R = 2.4`, `K = 16` (4 bits): `Δ = 0.109`, so changes of 11.5 % in aspect are always detected and the harness's crops (50 % in aspect) always.
- **Not detected.** Crops that keep the aspect within the bin, by chance or on purpose (a centred crop to the same proportions), and every uniform resize (which is not a crop).
- **Confounded at `L` and `M`.** An independent resize of x and y changes the aspect like a crop; without a map they cannot be told apart. At `H` the map `M` gives `s_x / s_y` (from its entries), and the corrected aspect `r · s_y / s_x` is compared instead (Derived; the precision of the map's anisotropy was not measured for this use; for 8 × 8 the nearest map was within 0.01 of the true one in 384–400 of 400 trials, `2026-12-05-format-count.md`, section 4).
- **Quarter turns** invert the aspect; a reader that searches orientations knows the turn and compares `1 / r`. No level searches orientations, and without it a turned image is not read, so there is nothing to compare. **Mirrors** keep it.
- **Rotations by small angles** that are cropped to the largest rectangle of the original's aspect (the harness's conditions) keep the aspect, so the field does not flag them; the size does (4.3).
- **Added margins** change the aspect unless added in proportion; the field flags them like a crop (the size tells which: the image grew).

### 4.3 The original size in the packet (Proposal)

`W₀` and `H₀` exactly take 13 bits per side up to 8,191 pixels (26 bits). The phase already gives the crop offsets modulo `P`, but `W₀ mod P` is still needed for the right and bottom edges, so the bits cannot be reduced by `log₂ P` without losing crops smaller than `P` on those sides.

- **At `L`.** Recorded: `L` reads almost nothing after a 0.5 % resize of one side (0–2 of 40 real images, `2026-12-04-tile-shapes.md`, A), so a read at `L` is, on those images, of an image that was not resized, and `W < W₀` or `H < H₀` is a crop. That this holds for all resizes (for example exact integer factors) was not measured.
- **At `M`.** Small resizes are read (22–30 of 40 after 0.5 %), and there is no scale estimate, so a smaller size means a crop or a downscale.
- **At `H`.** The map gives the scale; `W / (ŝ_x W₀) < 1 − η` is a crop, with the threshold `η` set by the scale error of the estimate. Not measured; experiment X2 below measures it. This is also the only case in which an aspect-preserving crop resized back to the original size is detected.
- **The general form (Derived).** What survives any axis-aligned resize is the number of tile periods across the image, `N_x = W / P'_x` (and `N_y`), because the image and the lattice are resized by the same factor. A reader that measures the period (`H`) and knows `W₀ / P` (from the size bits, or from a format whose period is set from the size) detects a crop as `N_x < W₀ / P − η'`, independently of the resize. A pattern whose period is chosen from the image's size would carry `W₀ / P` without bits, but at the cost of 2.3 (a lattice that is not known in advance) and a range of periods far wider than the estimate's 0.45–1.25.

### 4.4 Capacity cost of `b` bits (Derived)

| Where the bits come from | Effect | `b = 4` (aspect, `K = 16`) | `b = 26` (exact size) |
|---|---|---|---|
| the ID | IDs `2³² → 2^(32 − b)` | 2²⁸ (2.7 · 10⁸) | 2⁶ = 64: not usable |
| the check bits | `B × 2^b`, distance of the code falls (not computed) | `L` 2.4 · 10⁻⁷, `M` 2.5 · 10⁻⁴, `H` 9.9 · 10⁻⁴ | not usable |
| a larger tile, `64 + b` positions | `z × √(64 / (64 + b))`, phases and `B × (64 + b) / 64`; a new code with its distance must be designed (section 14) | −0.26 dB, `B × 1.06` | −1.48 dB, `B × 1.41` |

A coarse size (for example `⌊log₂ W₀⌋` and a few mantissa bits) lies between these and detects only crops larger than its step. The size of the image is also information about the original that anyone who reads the mark learns; whether that matters is not assessed.

### 4.5 Aspect in the shape against aspect in the bits

| | Aspect in the tile's shape or lattice | Aspect (or size) in the packet |
|---|---|---|
| What the reader must do | search the `K_eff` formats, or estimate (section 2) | nothing more: one format |
| Fair-coin term | `× K_eff` (all), `× K_w` (narrowed, losing crops), `× k_c` (estimate) | unchanged if taken from the ID; `× 2^b` from the check bits; `× (64 + b) / 64` with a larger tile |
| Reads | estimate errors; 2 × 32's losses at `H` | unchanged, or `z × √(64 / (64 + b))` |
| Resolution | at most 3 bins with safe 64-position shapes; continuous only with chip sides, which the estimate confounds with stretches | `2^b` bins, any spacing |
| Format separation | uses up the shape (768 → 256 formats); portrait and landscape need a transposed pair with certain misreads under quarter turns | untouched |
| Anything only it gives | with a period set from the size, the image's size is carried without bits (4.3), at `H` only | — |

On the records, the bits in the packet dominate the shape for crop detection; the one advantage of the pattern is the size carried for free, which needs a lattice the reader does not know in advance.

## 5. What the records say and what must be measured

**From the records and the derivations above (no new measurement):**

- The hypothesis counts and fair-coin terms of every reader in section 2 (derived from the proven bound).
- That an aspect rule on the safe shapes gives at most 3 bins and costs the shape's use as a namespace; that portrait and landscape by transposed shapes bring back certain misreads under quarter turns (exact counts recorded).
- That a crop's offset modulo `8c` is in the phase (derived from the embedding rule).
- The capacity arithmetic of 4.4.

**Only a measurement can tell:**

- That `ℓ ≡ −dx (mod 8c)` holds in the detector as built (off-by-one and the half-chip phases at `c = 4`), and how it is taken back under `H`'s maps.
- The scale and anisotropy error of `H`'s map on crops and resizes, and so the smallest crop that a size field detects at `H` without false alarms on uniform resizes.
- How often a key-free estimate at `H` picks the wrong shape among {8 × 8, 4 × 16, 2 × 32} under stretches (only the two-lag axis estimate at `L` and `M` was measured).
- The read rate of a 64 + `b`-position tile with a new code (no such code exists).
- Which crops occur in use (how often they keep the aspect); no data.

## 6. Small experiments (Proposal; not run)

Both reuse the research binaries and add at most a subcommand that records the phase and the map against the condition's known crop; they change no library code. Tune on one image seed, report on another, as in the earlier records.

- **X1. Crop offsets from the phase (`L` and `M`).** 100 new synthetic, 100 new periodic and the 22 real images; 2 IDs each; crops removing `ℓ, u` drawn uniformly from 0 to 63 pixels on the left and top and 0 to 63 on the right and bottom (8 draws per image). Prediction, fixed before the run: in every read trial `ℓ ≡ −dx` and `u ≡ −dy (mod 8c)`; any mismatch is reported. About 3,550 marked trials per level at about 20 ms per read (`2026-12-04-tile-shapes.md`, A): about 2–3 core-minutes per level plus a build.
- **X2. Crop or resize at `H`.** The same images; conditions: uniform downscales to 90 % and 75 %, stretch 110 % × 100 %, each with and without a centred crop of 1 %, 2 % and 5 % per side (16 conditions), and 200 images of the tuning seed for choosing `η`. Recorded: `W / (ŝ_x W₀) − 1` and `H / (ŝ_y H₀) − 1` from the passing hypothesis's map, the separation of cropped and uncropped trials, and the crops missed at the `η` chosen on the tuning images. About 422 images × 2 IDs × 16 conditions ≈ 13,500 trials at about 1 s each (`2026-12-05-error-budget.md`, 5.1): about 3.8 core-hours, too long beside other work; a reduced run (the 22 real and 50 synthetic images, 6 conditions) is about 860 trials, 15 core-minutes, split into runs below 30 minutes.

An experiment on aspect-dependent shapes is not proposed: section 3 shows its cost without a measurement, and its only advantage (4.3) needs a lattice estimate that does not exist.

## Hypotheses and false positives

No reader was built. Every variant's count is in section 2 (`K_eff`, `K_w`, `K_w + K_eff`, `k_c` times the format's `H`). The aspect and size fields of section 4 add no hypothesis; their values are wrong only together with a wrong ID. X1 and X2 would use the levels' searches as defined (`L` 64, `M` 1,024, `H` at most 4,096 hypotheses); the condition's true crop is used only to score the result, never by the detector.

## Open decisions

1. **Whether crop detection is a goal**, and what counts as one: services crop and resize routinely, so "the aspect changed" is a fact about the image, not evidence of misuse.
2. **Where the bits come from**: 4 ID bits (`2²⁸` IDs) for an aspect field, a larger tile with a new code, or none (the phase alone, which costs nothing).
3. **Whether the shape stays reserved for separating formats.** An aspect rule on the shape spends it, and a portrait/landscape rule brings back the transposed pairs' certain misreads.
4. **Whether X1 (minutes) and X2 (reduced, about 15 core-minutes) should be run.**

## What was not done

- No image was read, no code was written, and no count was recomputed; every number not derived here is from the record named next to it.
- The precision of `H`'s map for this use, the half-chip phases at `c = 4`, and the phase under `H`'s maps.
- Aspect rules on chip sizes or periods beyond the derivation of 2.3, and their visibility.
- Crop location beyond the tile period (it needs a position-varying signal, outside the present design).
- Older published techniques for crop and tamper localization were not surveyed for this note.

## Default level `L` unchanged

Nothing in the crates, the formats or the default changed; `rakkan-eval --synthetic 100` still writes the digests of `results/default-synthetic-100.sha256`.
