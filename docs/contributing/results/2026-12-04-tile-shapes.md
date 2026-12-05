# Tiles of other shapes than 8 × 8: orientation and keeping formats apart (2026-12-04)

**A rectangular tile with the same 64 positions (4 × 16, 2 × 32) does not by itself make detection cheaper or more robust, but it does keep formats of different shapes apart better than seeds alone. (A) Orientation.** No current level searches orientations; reading images turned by 90° or mirrored needs 8 orientation hypotheses with the square (8 × 64c² hypotheses, 1.2 · 10⁻⁷ per image at `L`). A rectangle keeps the half-turn and mirror ambiguity (4 orientations), so it halves the hypotheses and the fair-coin bound only if a key-free estimate tells its long axis; otherwise it needs the same 8. The estimate measured here (two autocorrelation lags, 1.9 ms) chose wrong in 4–16 % of marked trials and lost up to 30 of the reads that the search without orientations made, so it is not recommended at `L` or `M`. In time, an orientation that keeps the tile's shape is a permutation of sums already taken (0.04 ms at `L`, 0.6 ms at `M` against 19 ms for the pass over the pixels), so the square's 8 orientations cost +1 % (`L`) to +23 % (`M`), and the rectangle's 8 cost 2.0–2.1 times, because the turned rectangle needs a second pass. Measured on 20 real images (40 marked trials per cell): with the current square prefilter window, 4 × 16 and 16 × 4 read like 8 × 8 (`L` 38 of 40 each untransformed; `M` 34 and 33 against 35), 2 × 32 less at `M` (28); resizes that differ in x and y read the same for all shapes (the tolerance is the chip, not the tile, as derived); a strip 48 pixels wide is read at `M` only by a tile whose short side lies across it (17 of 40 for 4 × 16 against 0 for 8 × 8), and lost by the transposed one. PSNR and SSIM are the same within 0.001 dB and 0.0004. **(B) Formats told apart by shape.** Proven by a derivation and checked exhaustively over all 49 ordered pairs of the 7 shapes with 64 positions and their 8 turns and mirrors: a reader reads a mark of another shape as a permutation of the tile only when the shapes are equal or transposed and the image is turned accordingly; every other read averages 2 to 64 mark positions per bit. So two formats whose shapes differ and are not transposes have no certain misread on aligned tiles, shifted tiles or turned and mirrored images: for 8 family seeds, the IDs read alike on every image (all signs of a class equal) are exactly 0 on all 512 maps of all 36 such pairs. The seed family alone leaves 78–194 such IDs per pair on shifted tiles and 246–490 plus 444–564 on mirrored and quarter-turned images (8 × 8). Formats of transposed shapes (4 × 16 and 16 × 4) misread each other under a quarter turn like two square formats do (454–562 IDs per pair), so a safe set uses one of each transposed pair: {8 × 8, 4 × 16, 2 × 32} (and 1 × 64, measured in E below: separate, but too weak at `M` and `H`) gives 3 (or 4) × 256 = 768 (1,024) formats, at distance at least 8 on an aligned tile within a shape (the family's guarantee, which does not depend on the shape) and without certain misreads across shapes; across shapes the remaining misreads are statistical, at the fair-coin rate on average under the bit model (with some IDs up to about 10⁻³ per trial), not a distance. On the real images, 13,440 reads of marks of one shape by readers of another (or of another seed, all 8 orientations searched) gave no detection and no `unknown`, under each of two prefilter windows. Nothing in the library, the formats or the default changed; adopting a shape would be a new format, and that decision is open.**

**Follow-up (C–G; real, synthetic and periodic images, 20 each, 40 marked trials per cell). (C) Level `H`** reaches a rectangular tile without changing the library: the plane is stretched so that the tile's lattice is square, the library's estimate runs unchanged, and its maps are taken back; hypotheses and bound are those of 8 × 8 (at most 4,096, 6.2 · 10⁻⁵), and at 8 × 8 the result is the library's bit for bit. 4 × 16 and 16 × 4 then read about like 8 × 8 untransformed, under JPEG 75, 110 % stretches, a keystone and downscales to 75 % (within 0–8 of 40). In the stretched plane a rotation is a shear, so as estimated they lose rotations above about 7° (−10°: 0 of 40); putting each map back in the tile's own frame, a key-free step without parameters that was derived after that first run, recovers them (−10°: 26–29 of 40 real and periodic, 40 synthetic, against 30–36 for 8 × 8) and lost no read. 2 × 32 loses most rotations and the stretch along its short side; 1 × 64 cannot be synchronized on 512-pixel images (two tile periods), as derived. **(D)** On synthetic and periodic images the findings of A hold at `L` and `M`: 4 × 16, 16 × 4 and 2 × 32 read like 8 × 8, strips need a tile whose short side lies across them, anisotropic resizes treat all shapes alike. **(E) 1 × 64** adds no certain misread (exact counts) and no measured one (36,720 cross reads at `L` and `M`, 4,080 at `H`), but reads far less at `M` (20 of 40 real untransformed, against 35 for 8 × 8), loses every crop at `M` and is not synchronized at `H`: the 1,024-format set is confirmed for separation but not recommended; the 768 set stands. **(F)** Shifts by 1–3 pixels at `c = 4` are phases of the same search: exact counts give 0 IDs read alike on every image at half-chip phases for every pair of shapes, and on images they cost only the reads that fewer complete tiles cost (2–6 of 40 real, 0–2 synthetic and periodic; 1 × 64 on the real images most of its reads), with no cross-format detection in 32,400 reads. **(G)** PSNR is the same per level for every shape; SSIM is within 0.002 for the four shapes of A and higher for 1 × 64 (up to 0.049 at `H`); both are proxies, and no visual test was made. Across all follow-up runs, three detections of a wrong ID or of an unmarked image occurred, all by the 2 × 32 reader with searches of 1,024–8,192 hypotheses, fewer than the fair-coin model expects for those searches (about 7.8). **(H) That concentration is not a property of the 2 × 32 shape.** Averaged over keys, no reader shape can have more false passes on unmarked images than the fair-coin value (derived), and on 1,440 new images (960 periodic, 480 synthetic) and the 22 real ones, read by all 256 family members (11,264 to 491,520 reads per shape and set) 2 × 32 had fewer events than the fair-coin expectation on every set (`M`: 37 against 60.9, 21 against 30.4, 1 against 1.4; `H`: 4 against 5.0) and no more distinct content words per read than the square. What the runs show instead is that false passes depend on the key: the same member and ID recur on 2 to 7 images of a kind with every shape, and one of the three events was such a pass (member 1's 2 × 32 reader read the same ID from the identical content word on a new striped texture); the other two were single weak passes. The planned tests rejected only for 8 × 8, the shape of every current format: more events than the expectation on the synthetic set (45 against 30.4, P = 0.008, from two members whose IDs recurred on 7 and 3 images) and a larger share of the events than of the expectation at `M`; the p-values were conservative for every shape. The fair-coin bound holds on average over keys, not for every key on structured content. Patents were not re-checked.**

## Question

The tile is 8 × 8. Two uses of a non-square tile with the same 64-bit packet are asked about:

- **A.** A square lattice has a 90° ambiguity. With a non-square tile, how many orientation hypotheses remain, how do the fair-coin bound and the detection time change, and how do reads and robustness to resizes and crops that differ in x and y compare with 8 × 8 at the same capacity, at the levels where it applies?
- **B.** Formats that differ in tile shape, combined with the seed family (`docs/formats.md`): how do misreads across formats change on aligned tiles, shifted tiles and turned or mirrored images, which sets of shapes are safe (a quarter turn swaps width and height), and how many formats can be told apart at what distance?

## Terms

- **Shape `w × h`**, `w · h = 64`: payload bit `k` sits at tile position `(k mod w, k div w)`, so pixel `(x, y)` carries bit `(⌊x / c⌋ mod w) + w · (⌊y / c⌋ mod h)`. 8 × 8 is the layout of every current format. With sides that are powers of two there are 7 shapes: 8 × 8, 4 × 16, 16 × 4, 2 × 32, 32 × 2, 1 × 64, 64 × 1.
- **Turns.** The 8 turns and mirrors of an image: as embedded; the mirrors in x and in y and the half turn (these keep the axes); the two quarter turns, the transpose and the anti-transpose (these swap them).
- **Map.** A turn followed by one of the reader's 64 phases: 512 per pair of shapes.
- **Class.** What one reader position averages: under a map, reader position `p` of shape R covers pixels that carry `m` positions of the mark of shape K. `m = 1` for every position makes the read a permutation of the tile.

## A. Orientation

### Derived: hypotheses, bound and time

No level searches orientations today. Levels `L` and `M` read only the tile as embedded; level `H`'s lattice estimate fixes the square's 90° and mirror ambiguity by assuming a rotation below 45° and no mirror (`docs/poc-algorithm.md`, section 15, step 4). Reading images turned by any multiple of 90°, or mirrored, needs more hypotheses:

| Tile | Orientations to search | Of which need another pass over the pixels | `L` hypotheses, bound | `M` hypotheses, bound |
|---|---|---|---|---|
| any, as today | 1 | 0 | 64, 1.5 · 10⁻⁸ | 1,024, 1.5 · 10⁻⁵ |
| 8 × 8, all turns and mirrors | 8 (4 without mirrors) | 0 | 512, 1.2 · 10⁻⁷ | 8,192, 1.2 · 10⁻⁴ |
| rectangle, axis unknown | 8 (4) | 4 (2) | 512, 1.2 · 10⁻⁷ | 8,192, 1.2 · 10⁻⁴ |
| rectangle, long axis from a key-free estimate | 4 (2) | 0 | 256, 6.0 · 10⁻⁸ | 4,096, 6.2 · 10⁻⁵ |

The bound is hypotheses · `N_t` · 2⁻³², as in section 16 (`N_t` = 1 at `L`, 65 at `M`). The half turn and the two mirrors keep a rectangle's shape, so its ambiguity is 180° and mirror, not 90°: 4 orientations remain whatever the shape (2 without mirrors). The 90° ambiguity disappears only if something other than the key tells the long axis; without that, the rectangle must also try the transposed tile, and the count is the square's.

**Time.** An orientation that keeps the tile's shape reads bit `k` from position `σ(k)` of the same phase's sums, so it costs one more decoding of the phases, not one more pass over the pixels (the square: all 8; a rectangle: 4). The transposed rectangle needs its own sums, one more pass. With the times measured below (one thread, 512 × 512): a pass costs 19 ms at `L` and `M`; decoding all phases for one orientation costs 0.04 ms at `L` and 0.63 ms at `M`. Hence:

| Search | `L` | `M` |
|---|---|---|
| any tile as today: 1 pass, 1 decoding | 19 ms | 19.5 ms |
| 8 × 8, 8 orientations: 1 pass, 8 decodings | 19.2 ms (+1 %) | 23.9 ms (+23 %) |
| rectangle, 8 orientations: 2 passes, 8 decodings | 38 ms (2.0 ×) | 41.6 ms (2.1 ×) |
| rectangle, axis estimate: 1 pass, 1.9 ms, 4 decodings | 21 ms | 22.6 ms |

At level `H`, a rectangular lattice would let the estimate tell the long axis from the lengths of the reduced basis (4 : 1 for 4 × 16), so 2 orientations (4 with mirrors) instead of the square's 4 (8). This is derived only: the estimate of section 15 assumes a square lattice (its annulus is `[s_min, s_max] · 8c` in both directions, so a 16 × 64-pixel lattice at `c = 4` has one basis vector outside it), and it was not changed.

### Measured: reads on real images

**Method.** The research binary `rakkan-tiles` (`crates/rakkan-eval/src/bin/rakkan-tiles.rs`) embeds and reads a tile of any shape with 64 positions: the embedding of `rakkan_embed::embed_level`, the `wiener` prefilter and the phase search of `rakkan-detect` with the tile's sides in place of 8, and the library's decoder. Its tests check that at 8 × 8 the embedding, the prefilter and the detection equal the library's bit for bit, at `L` and `M`. Only `L` and `M` are implemented (above, for `H`). The prefilter needs a window, and for a long tile two choices are reasonable; both were run in full and are reported:

- **square**: the current `8c × 8c` window for every shape. For a long tile it holds only part of the tile, so the pattern adds a different constant at each position (the same in every tile).
- **tiles**: `max(w, 8) c × max(h, 8) c`, whole tiles, so the pattern adds one constant (the property section 12 states for 8 × 8).

Images: the 22 real images of `datasets/wallpaper-pd-cc0` (512 × 512). The first two were used to try the tool and to see that the whole-tile window read less at `M`, after which the square window was added; the reported runs use the other 20. Two IDs per image, from the xorshift32 stream of `0x20261205`, embedded with the seed of family member 1 at `L` and `M` in each of 8 × 8, 4 × 16, 16 × 4 and 2 × 32: 40 marked trials per cell. Conditions: none; central crops to 75 % × 50 % and 50 % × 75 %; central strips of the full width × 48 pixels and 48 pixels × the full height; resizes to 100 % × 99.5 % and 99.5 % × 100 % (as is, Triangle filter); resizes to 100 % × 75 % and 75 % × 100 % restored to the original size (assisted); JPEG 75 (4:2:0); mirror in x; half turn; quarter turn. Searches: `plain` (as today), `turns` (8 orientations), `axis` (rectangles only: the key-free axis choice, then 4 orientations). No parameter was tuned.

Right IDs read of 40, square window (wrong IDs: none in any cell; `unknown` only where no complete tile fits, see below):

| Condition | `L` 8×8 | `L` 4×16 | `L` 16×4 | `L` 2×32 | `M` 8×8 | `M` 4×16 | `M` 16×4 | `M` 2×32 |
|---|---|---|---|---|---|---|---|---|
| none | 38 | 38 | 38 | 38 | 35 | 34 | 33 | 28 |
| crop 75 % × 50 % | 34 | 34 | 34 | 33 | 29 | 27 | 26 | 12 |
| crop 50 % × 75 % | 34 | 34 | 34 | 33 | 25 | 27 | 26 | 11 |
| strip full × 48 px | 31 | 25 | 29 | 0 | 0 | 0 | 9 | 0 |
| strip 48 px × full | 33 | 32 | 25 | 29 | 0 | 17 | 0 | 12 |
| resize 100 % × 99.5 % | 2 | 1 | 0 | 0 | 30 | 29 | 27 | 25 |
| resize 99.5 % × 100 % | 0 | 0 | 0 | 0 | 28 | 27 | 29 | 22 |
| resize 100 % × 75 %, restored | 1 | 0 | 0 | 0 | 32 | 34 | 32 | 28 |
| resize 75 % × 100 %, restored | 0 | 0 | 0 | 0 | 33 | 34 | 31 | 27 |
| JPEG 75 | 0 | 0 | 0 | 0 | 33 | 34 | 32 | 28 |

With the whole-tile window, `L` is about the same, but `M` reads less the longer the tile: untransformed 35, 30, 32 and 11; crop 75 % × 50 % 29, 13, 21 and 3. A window as tall as a 4 × 16 tile at `c = 4` (64 pixels) leaves more of the content's slow changes in the residual. The square window is therefore the better choice for long tiles on these images; the full tables of both runs are in the summaries the commands below write.

What this shows, on these images:

- **At the same capacity, 4 × 16 and 16 × 4 read like 8 × 8** (within 2 of 40 in every condition), and 2 × 32 reads less at `M`.
- **Resizes that differ in x and y**: no shape gains. As is, `L` reads almost nothing after a 0.5 % change of one side for any shape, and `M` reads 22–30 of 40 for all shapes. This is as derived in section 11: the grid drifts by `ε · W / 2` pixels and the read is lost once that reaches about half a chip; the chip is `c × c` pixels for every shape, so the tolerance is the same in x and y. A drift by a whole tile period does not help: it averages the whole row of the tile.
- **Strips**: the number of complete tiles decides. At `M` (`c = 4`) a 48-pixel strip holds one row of 8 × 8 tiles (32 pixels), which read nothing, three rows of 16 × 4 tiles across a horizontal strip (9 of 40), and no 4 × 16 tile; along a vertical strip it is the other way round (4 × 16: 17 of 40, 16 × 4: none, `unknown` because nothing is decodable). At `L` the square reads strips at least as well as either rectangle. A detector does not know which way a strip runs, so the gain needs the transposed search as well.
- **Turns and mirrors**: with the search over 8 orientations every shape reads turned and mirrored images exactly as many as untransformed ones (no read lost against `plain` in any cell, both windows). Without it, nothing is read, except 2 × 32 under a mirror in x, which for a tile 2 positions wide is a shift.
- **The axis estimate is not reliable enough**: it chose the right axis in 498, 439 and 467 of 520 marked trials at `L` (4 × 16, 16 × 4, 2 × 32) and 444, 435 and 475 at `M`, all conditions included, and lost 12 (`L`, 16 × 4) and up to 30 (`M`, 4 × 16) of the reads that `plain` made.

Unmarked images (5,720 reads of each window, all searches): no detection. The measured hypotheses per image were those of the table above (`L`: 64, 512 and 256; at `M` 945–950, 7,562–7,601 and 3,734–3,749 decodable, fewer than 1,024 · 8 at the borders of some conditions).

## B. Formats told apart by tile shape

### Proven: which reads are permutations

A reader of shape R at phase `(dx, dy)` covers, at reader position `(u, v)`, the pixels `(dx + u + R.w i, dy + v + R.h j)`. On an image turned by `g`, these come from pixels of the image as embedded whose x coordinates run through one residue class of `gcd(R.w, K'.w)` modulo `K'.w` (and likewise in y), where `K'` is the mark's shape after the turn (K, or its transpose when the turn swaps the axes). So each reader position averages `m = (K'.w / gcd(R.w, K'.w)) · (K'.h / gcd(R.h, K'.h))` positions of the mark. `m = 1` needs `K'.w | R.w` and `K'.h | R.h`, which with `R.w · R.h = K'.w · K'.h = 64` means `K' = R`. Hence:

- **A read is a permutation of the tile exactly when the mark, after the turn, has the reader's shape**: equal shapes (any turn for the square; for a rectangle only as embedded, mirrored or half-turned) or transposed shapes (only under the 4 turns that swap the axes).
- **Every other read averages `m ≥ 2` positions** (2 to 64; for example 8 × 8 reading 4 × 16: `m = 2`; 8 × 8 reading 2 × 32: 4; 4 × 16 reading 16 × 4 as embedded: 4).

The test `class_sizes_follow_the_periods` checks the formula and the equivalence on all 49 ordered pairs and all 512 maps of each; the algebra output (below) lists, for each pair and turn group, how many maps are permutations.

The family's guarantee does not depend on the shape: on the aligned tile the reader reads the embedded word in the same order, so whether it accepts another member's mark depends only on the code and the two chip masks, which the exhaustive check of the 255 differences in `results/2026-12-04-format-separation.md` covers. Within any one shape, two members are at least 8 bits apart on the aligned tile.

### Exact counts over all 2³² IDs

For family members 0 to 7 (56 ordered pairs of different seeds, 8 of one seed), the number of a mark's 2³² IDs that a reader accepts, summed over the maps of each group (radius 0; radius 1 gave the same numbers in every cell, as the masks have equal weight parity):

| Reader ← mark | Aligned tile | 63 shifts | Mirrors and half turn (192 maps) | Quarter turns and transposes (256 maps) |
|---|---|---|---|---|
| 8×8 ← 8×8, another member | 0 | 78–194 | 246–490 | 444–564 |
| 4×16 ← 4×16, another member | 0 | 78–1,166 | 306–450 | 0 (averages, `m = 4`) |
| 16×4 ← 16×4, another member | 0 | 82–130 | 210–1,426 | 0 |
| 2×32 ← 2×32, another member | 0 | 76–120 | 260–392 | 0 |
| 4×16 ↔ 16×4, another member | — | 0 | 0 | 454–562 |
| 4×16 ↔ 16×4, the same seed | — | 0 | 0 | 486–554 |
| any two shapes neither equal nor transposed (36 ordered pairs), any members | — | 0 | 0 | 0 |

- Where the read is a permutation, the count is all accepted IDs, read alike on every image (`gf2::aliases`, as in the separation report). For the format's own reader (same shape and seed), maps that read the embedded ID itself are not counted: a mirror of a 2-wide tile in x is a shift and reads every ID right (test `unanimous_counts_agree`).
- Where it averages, the count is the IDs whose signs are equal within every class, so that every reader position reads one sign whatever the image adds: these, too, are read alike on every image. It is exact for that set (a GF(2) system per map) and 0 for all 36 pairs on all 512 maps. It does not cover words with mixed classes, whose read depends on the image; the model below and the measurements do.
- For 1 × 64 and 64 × 1 with the same seed, a quarter turn turns one into the other exactly (both are stripes), so every ID is read by the other format: these two must never share a seed.

### Model: expected passes across shapes (1,000 IDs)

Under the strong/weak model of `results/2026-12-04-risky-ids.md` (a position whose class sums to 0 reads a fair coin; `gf2::phase_passes`), for 1,000 IDs of member 1 read by member 0 or 1 through all 512 maps: across different shapes the mean expected number of passes per trial is the fair-coin value of 512 hypotheses (for example 8 × 8 reading 4 × 16: 1.18 · 10⁻⁷ at radius 0 and 7.7 · 10⁻⁶ at radius 1, against 1.19 · 10⁻⁷ and 7.7 · 10⁻⁶), but concentrated: the largest value of one ID over one turn group in the sample was 2.3 · 10⁻⁵ (8 × 8 reading 4 × 16), 2.4 · 10⁻⁴ (4 × 16 reading 2 × 32) and 9.8 · 10⁻⁴ (8 × 8 reading 2 × 32) at radius 1, and 2.1 · 10⁻³ between transposed shapes under the non-swapping turns. No sampled ID had a map whose whole model word (weak positions at the tile mean's sign) was a packet. This is a model on a sample, not a guarantee.

### Measured on images

The same runs as in A: marks of each of the 4 shapes (member 1) read by the readers of the other 3 shapes with member 1 and of all 4 shapes with member 0, with all 8 orientations searched, under none, crop 75 % × 50 %, JPEG 75, mirror, half turn and quarter turn: 13,440 reads per window, at `L` and `M`. **No detection and no `unknown`** in either window. The smallest p-value was 6.3 · 10⁻⁵ (one hypothesis 2 bits from a packet at `L`, against 0.42 expected among the 3.4 million `L` hypotheses under the fair-coin model).

### Safe sets and the number of formats

- **Unsafe: a shape together with its transpose.** Under the swapping turns they read each other as permutations, with the same counts as two square formats under quarter turns (454–562 IDs per pair, seeds different or equal). Under the other turns they average (`m = 4` for 4 × 16 and 16 × 4).
- **Safe: at most one of each transposed pair, plus the square**: {8 × 8, 4 × 16 or 16 × 4, 2 × 32 or 32 × 2, 1 × 64 or 64 × 1}. Measured on images: 8 × 8, 4 × 16, 16 × 4 and 2 × 32 here, and 1 × 64 in E below (no cross-format misread, but it reads far less at `M` and is not synchronized at `H`; its visibility is a separate question, G).
- **How many.** With the seed family, 256 formats per shape, so 768 with {8 × 8, 4 × 16, 2 × 32} and 1,024 with a fourth shape.
- **At what distance.** Within a shape: at least 8 bits on the aligned tile (proven), and the shifted and same-shape turned misreads of the family remain (table above; the rectangles have no quarter-turn ones, the square 444–564 per pair). Across shapes: no Hamming distance applies, because the reader averages; no ID is read alike on every image on any of the 512 maps (exact for unanimous classes); the rest is statistical, at the fair-coin rate on average in the model, with some IDs higher, and none measured.

What changes against the seed family alone (same shape), per pair of formats:

| | Aligned tile | Shifted tiles | Turned or mirrored images |
|---|---|---|---|
| Seeds only (8 × 8) | 0, distance ≥ 8 (proven) | 78–194 IDs read alike on every image | 246–490 (mirrors, half turn) and 444–564 (quarter turns, transposes) |
| Different shapes, not transposed | 0 read alike (exact), statistical rest | 0 read alike (exact), statistical rest | 0 read alike (exact), statistical rest |
| Transposed shapes | as different shapes | as different shapes | 454–562 under quarter turns |

## Capacity, quality, time

- **Capacity.** Unchanged at 64 positions: the same 32-bit ID and 32 check bits. Other position counts were only estimated: with `n` positions and the same pixels, each bit gets `64 / n` times the chips, so its `z` scales by `√(64 / n)` (+3.0 dB at 32, −3.0 dB at 128, −6.0 dB at 256), the phases and the fair-coin bound scale by `n / 64` per orientation, and the pass over the pixels, which visits every pixel once per phase, takes about `n / 64` times as long. At 32 positions there are no ID bits left with 32 check bits; at 128 there is room for 96, but the packet code and its distance would have to be redesigned (section 14). A shape also changes the smallest image that holds two complete tiles: at `c = 4`, 8 × 8 needs 32 × 64 pixels, 4 × 16 needs 16 × 128 (or 32 × 64 across), 2 × 32 needs 16 × 128 or 8 × 256.
- **Quality.** Every pixel changes by the same `±A` whatever the shape, so PSNR is the same up to clamping: `L` 52.92 dB and `M` 42.14 dB for all four shapes. SSIM: `L` 0.99758–0.99769, `M` 0.98037–0.98074 (mean over the 40 marked images per cell). How an elongated pattern looks to the eye was not assessed.
- **Time.** Above. Without an orientation search the pass costs the same for every shape (18–19 ms at `L` and `M`; 2 × 32 16 ms at `M`).

## Compatibility if a shape were adopted

A shape is part of the layout, so by `docs/formats.md` a new shape is a new format, and the existing formats are unchanged. Images marked in 8 × 8 are read only by a detector that searches 8 × 8. Two ways to read both:

- **A detector that searches both shapes**, as `detect_any_level` pools levels: the hypotheses and the bound add (at `L` 64 + 64, 3.0 · 10⁻⁸), and the time grows by one pass per extra shape (about 19 ms at 512 × 512). Shapes in a safe set add no certain cross-misread to the pool.
- **A version mark** would need a header, which `docs/formats.md` rules out (formats are told apart by seed, not by bits in the packet), and would cost capacity or a second layer (section 16). A key-free estimate of the shape, like the axis estimate above, adds no hypotheses but loses a read when it is wrong; at `L` and `M` it was wrong in 4–16 % of marked trials. At `H` a lattice estimate could tell shapes apart by their basis lengths; not implemented.

## Follow-up: level `H`, synthetic and periodic images, 1 × 64, shifts by less than a chip, appearance

The sections A and B above measured `L` and `M` on 20 real images with four shapes. This follow-up adds, with the same research binary (extended as listed under "Default level `L` unchanged"): level `H` with every shape (C), the harness's synthetic and periodic images at `L` and `M` (D), the shape 1 × 64 (E), shifts of the image by less than a chip (F), and PSNR and SSIM on every set (G). The new image runs include the earlier four shapes and thirteen conditions; on the real images they reproduce every cell of the table in A (square window), checked cell by cell.

**Images.** Real: the same 20 images as in A. Synthetic and periodic: the harness's generators (`rakkan-eval --synthetic 22 --write-sources` and `--periodic 22 --write-sources`, image seed `0x5eed5`, 512 × 512), written to PNG; images 0 and 1 of each were used to try the tool, the reported runs use images 2 to 21 (20 each). The periodic set has stripes, checks and plain weaves with periods 26 to 40 pixels, turned by up to 20°. Two IDs per image as in A, member 1, 40 marked trials per cell. No parameter was tuned on these runs, with one exception stated in C (the tile's frame).

## C. Level `H` with a rectangular tile

### Derived: what the estimate needs and what this reduction gives

Level `H`'s estimate (section 15) assumes the square lattice `8c · Z²`: its annulus, its scale range, its choice of basis (the Lagrange-reduced basis whose `M / √det M` is nearest the identity) and its harmonic points are all in units of one period `8c`. A rectangular tile has the lattice `diag(w c, h c) · Z²`. The minimal estimate implemented here does not change the library: the plane is resampled by `S = diag(8 / w, 8 / h)` (bilinear, `rakkan_detect::resample`; determinant 1), which takes that lattice to `8c · Z²`; the library's `estimate` and `estimate_homography` run unchanged on the resampled plane with level `H`'s parameters; and each map `M'` found there is taken back as `M = S⁻¹ M' S` (with the rounded sizes in place of `S` on the left), a homography `(A', g')` as `(S⁻¹ A' S, S g')`. The plane as it is and the planes warped under the maps are then searched with the rectangular tile, exactly as `detect_synced` does for 8 × 8. At 8 × 8 nothing is resampled, and the result equals the library's level `H` bit for bit (test `level_h_square_is_the_library_and_a_rectangle_is_synchronized`).

- **Hypotheses and bound.** The resampling and the maps do not look at the key or the ID, and at most `K = 2` maps and one homography are searched, so a rectangle at `H` has the same `(1 + n + h) · 64c²` hypotheses (at most 4,096) and the same fair-coin bound, 6.2 · 10⁻⁵ per image, as 8 × 8.
- **Rotations become shears.** In the resampled plane a rotation by `θ` is `S R(θ) S⁻¹`, a shear with an off-diagonal entry `r sin θ`, `r = max(w, h) / min(w, h)` (4 for 4 × 16 and 16 × 4, 16 for 2 × 32, 64 for 1 × 64). The lattice can still be found, but the library's reduced basis is the tile's own basis only while that entry stays below about one half; beyond it the estimate returns another basis of the same lattice, the tile is read in a sheared frame, and nothing is read. That is at `|θ|` above about 7° for 4 × 16 and 16 × 4, 1.8° for 2 × 32 and 0.45° for 1 × 64.
- **The tile's frame** (`tile_frame`, the `frame` variant of `rakkan-tiles sync`). The remedy is to choose the basis in the tile's own frame: take each map back first, then Lagrange-reduce the lattice `M · diag(w c, h c)` there and choose among `(±a, ±b)`, `(±b, ±a)` the basis nearest `diag(w c, h c)` up to scale, as step 4 does for the square; a rotated rectangle's own basis is near orthogonal, so it is the reduced one. This replaces a map by another basis of the same lattice, one for one, so the hypotheses are unchanged; for 8 × 8 it leaves every map bit for bit as it is (the same test). **It was derived after the first evaluation run had shown the rotation failures**, so its numbers below are not independent of the runs that motivated it; it has no parameter.
- **1 × 64 cannot be synchronized on these images.** At `c = 4` its tile is 4 × 256 pixels, so a 512-pixel image holds two periods along y. The estimate's lags reach about a third of its window (170 pixels at 512; in the resampled plane, 4,096 × 64, the window is 64 rows), so the 256-pixel period is never observed; an estimate of this kind would need lags of `1.25 · 256` = 320 pixels and so a window of about 1,000 pixels along that axis. 2 × 32 (128 pixels along y) fits.
- **What a native rectangular estimate would change.** Steps 3–7 of section 15 with the basis `B₀ = diag(w c, h c)` in place of `8c · I`: an annulus per axis, the choice of basis against `B₀` (what `tile_frame` does afterwards), the refinement over `M B₀ n`, the harmonics at `M⁻ᵀ B₀⁻¹ n`. Against the reduction here it would avoid the resampling of the plane (by 2 or 4 along the long side of the tile) and the shorter window along the short side in the resampled plane (the windows of the homography are 128 pixels for 4 × 16 and 64 for 2 × 32, against 256 for 8 × 8). It was not implemented, because it changes the library's estimate.

### Measured

Level `H` (`A = 4`, `c = 4`, luma, parity code, `t = 1`, the library's `Sync` of level `H`, square prefilter window) on the three sets. Conditions, after the harness's `--geometric` and `--downscales` in kind but not pixel for pixel (rotations and the keystone by the library's `warp` and `warp_homography` on each colour plane, cropped to the largest centred rectangle of the original's aspect; stretches and downscales with the Triangle filter): none, JPEG 75 (4:2:0), rotations by +3° and −10°, +3° followed by JPEG 75, stretches to 110 % in x and in y, a keystone (the scale differs by about 4 % between the top and the bottom row), downscales to 75 % and 50 % without the original size. Both variants were run in full on every set (`stretch`: the maps as estimated; `frame`: put in the tile's frame); they differ only in the rotated rows, which are listed for both, and the `frame` run lost no trial that the `stretch` run read (it gained 65, 113 and 76 on the three sets). Right IDs read of 40, real / synthetic / periodic (no wrong ID and no `unknown` in any cell):

| Condition | 8×8 | 4×16 | 16×4 | 2×32 | 1×64 |
|---|---|---|---|---|---|
| none | 40 / 40 / 36 | 37 / 40 / 34 | 40 / 40 / 37 | 35 / 40 / 36 | 27 / 38 / 31 |
| JPEG 75 (4:2:0) | 40 / 40 / 36 | 38 / 40 / 34 | 40 / 40 / 36 | 35 / 40 / 36 | 27 / 39 / 31 |
| rotate +3°, as estimated | 36 / 40 / 33 | 30 / 40 / 33 | 31 / 40 / 28 | 0 / 0 / 0 | 0 / 0 / 0 |
| rotate −10°, as estimated | 30 / 40 / 36 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| rotate +3°, JPEG 75, as estimated | 36 / 40 / 34 | 29 / 40 / 29 | 29 / 40 / 28 | 0 / 0 / 0 | 0 / 0 / 0 |
| stretch 110 % × 100 % | 37 / 40 / 35 | 35 / 40 / 31 | 34 / 40 / 30 | 4 / 1 / 1 | 27 / 38 / 31 |
| stretch 100 % × 110 % | 37 / 40 / 36 | 34 / 40 / 31 | 34 / 40 / 29 | 17 / 40 / 23 | 0 / 1 / 0 |
| keystone 4 % | 31 / 40 / 32 | 29 / 40 / 29 | 23 / 40 / 30 | 24 / 40 / 30 | 0 / 0 / 0 |
| downscale 75 % | 39 / 40 / 34 | 34 / 40 / 30 | 32 / 40 / 27 | 21 / 36 / 22 | 0 / 0 / 0 |
| downscale 50 % | 37 / 40 / 31 | 33 / 39 / 29 | 25 / 38 / 25 | 0 / 0 / 0 | 0 / 0 / 0 |
| rotate +3°, tile's frame | 36 / 40 / 33 | 30 / 40 / 33 | 31 / 40 / 28 | 6 / 14 / 6 | 0 / 0 / 0 |
| rotate −10°, tile's frame | 30 / 40 / 36 | 27 / 40 / 29 | 26 / 40 / 27 | 2 / 16 / 12 | 0 / 0 / 0 |
| rotate +3°, JPEG 75, tile's frame | 36 / 40 / 34 | 29 / 40 / 29 | 29 / 40 / 28 | 4 / 3 / 2 | 0 / 0 / 0 |

- **The square is level `H` as it is.** It reads every condition on the synthetic set and 30–40 of 40 on the real and periodic sets.
- **4 × 16 and 16 × 4** read about like 8 × 8 untransformed, under JPEG, the stretches, the keystone and the 75 % downscale (within 0–8 of 40 on the real and periodic sets, equal on the synthetic set), somewhat less at +3° (28–33 against 33–36) and the 50 % downscale (16 × 4: 25 against 31–37); at −10° they read nothing as estimated, as derived, and 26–29 of 40 on the real and periodic sets (40 synthetic) in the tile's frame, against 30–36 for 8 × 8.
- **2 × 32** reads untransformed and under JPEG close to the others (35–40 of 40), but loses the stretch along its short side (x: 1–4 of 40), the 50 % downscale (0) and the rotations (0 as estimated; 2–16 of 40 in the tile's frame); the stretch, the downscale and the remaining rotation losses were not analysed further.
- **1 × 64** reads only where the plane as it is reads (none, JPEG, a stretch in x, along which its tile is one chip wide), as derived.
- **The tile's frame** recovers the rotations of 4 × 16 and 16 × 4 that the derivation predicts lost, and changes nothing else; it helps 2 × 32 little.

Unmarked images and readers of other formats (5 shapes; unmarked: every condition; marked: the readers of the other 4 shapes with member 1 and of all 5 with member 0, under none and the +3° rotation): no wrong detection of a marked image and no `unknown`; one detection of an unmarked image, the same in both variants (under false positives).

## D. Synthetic and periodic images at `L` and `M`

All 16 conditions of `rakkan-tiles images` (the 13 of A and the 3 shifts of F), square window. Right IDs read of 40, real / synthetic / periodic, with the search `plain` (as today), except the three turned conditions, which use `turns` (the 8 orientations); no wrong ID in any cell. The real column repeats A.

Level `L`:

| Condition | 8×8 | 4×16 | 16×4 | 2×32 | 1×64 |
|---|---|---|---|---|---|
| none | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 38 | 32 / 36 / 33 |
| crop 75 % × 50 % | 34 / 40 / 38 | 34 / 40 / 37 | 34 / 40 / 37 | 33 / 40 / 37 | 26 / 36 / 27 |
| crop 50 % × 75 % | 34 / 40 / 39 | 34 / 40 / 37 | 34 / 40 / 36 | 33 / 40 / 36 | 21 / 36 / 27 |
| strip full × 48 px | 31 / 40 / 26 | 25 / 40 / 22 | 29 / 40 / 28 | 0 / 0 / 0 | 0 / 0 / 0 |
| strip 48 px × full | 33 / 40 / 26 | 32 / 40 / 30 | 25 / 40 / 17 | 29 / 40 / 26 | 13 / 36 / 14 |
| resize 100 × 99.5 % | 2 / 0 / 0 | 1 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| resize 99.5 × 100 % | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 32 / 36 / 32 |
| resize 100 × 75 %, restored | 1 / 0 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| resize 75 × 100 %, restored | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 32 / 36 / 29 |
| JPEG 75 (4:2:0) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| mirrored (x) (turns) | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 39 | 33 / 37 / 31 |
| turned 180° (turns) | 38 / 40 / 37 | 38 / 40 / 39 | 38 / 40 / 38 | 38 / 40 / 39 | 34 / 38 / 31 |
| turned 90° (turns) | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 39 | 34 / 38 / 31 |
| shift 1, 0 px | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 38 | 38 / 40 / 39 | 32 / 36 / 34 |
| shift 2, 2 px | 38 / 40 / 38 | 38 / 40 / 39 | 38 / 40 / 38 | 38 / 40 / 39 | 32 / 37 / 32 |
| shift 3, 1 px | 38 / 40 / 38 | 38 / 40 / 39 | 38 / 40 / 38 | 38 / 40 / 39 | 32 / 37 / 33 |

Level `M`:

| Condition | 8×8 | 4×16 | 16×4 | 2×32 | 1×64 |
|---|---|---|---|---|---|
| none | 35 / 40 / 33 | 34 / 40 / 32 | 33 / 40 / 31 | 28 / 40 / 32 | 20 / 39 / 27 |
| crop 75 % × 50 % | 29 / 40 / 25 | 27 / 40 / 31 | 26 / 40 / 23 | 12 / 40 / 30 | 0 / 0 / 0 |
| crop 50 % × 75 % | 25 / 40 / 29 | 27 / 40 / 30 | 26 / 40 / 24 | 11 / 39 / 30 | 0 / 0 / 0 |
| strip full × 48 px | 0 / 0 / 0 | 0 / 0 / 0 | 9 / 40 / 10 | 0 / 0 / 0 | 0 / 0 / 0 |
| strip 48 px × full | 0 / 0 / 0 | 17 / 40 / 22 | 0 / 0 / 0 | 12 / 40 / 14 | 4 / 30 / 16 |
| resize 100 × 99.5 % | 30 / 40 / 31 | 29 / 40 / 29 | 27 / 40 / 30 | 25 / 40 / 31 | 4 / 27 / 20 |
| resize 99.5 × 100 % | 28 / 40 / 30 | 27 / 40 / 30 | 29 / 40 / 25 | 22 / 40 / 31 | 20 / 39 / 26 |
| resize 100 × 75 %, restored | 32 / 40 / 31 | 34 / 40 / 32 | 32 / 40 / 29 | 28 / 40 / 32 | 18 / 39 / 26 |
| resize 75 × 100 %, restored | 33 / 40 / 31 | 34 / 40 / 32 | 31 / 40 / 29 | 27 / 40 / 32 | 20 / 39 / 26 |
| JPEG 75 (4:2:0) | 33 / 40 / 31 | 34 / 40 / 32 | 32 / 40 / 31 | 28 / 40 / 32 | 18 / 39 / 26 |
| mirrored (x) (turns) | 35 / 40 / 33 | 34 / 40 / 32 | 33 / 40 / 31 | 30 / 40 / 32 | 20 / 39 / 27 |
| turned 180° (turns) | 35 / 40 / 33 | 34 / 40 / 32 | 33 / 40 / 31 | 30 / 40 / 32 | 20 / 39 / 25 |
| turned 90° (turns) | 35 / 40 / 33 | 34 / 40 / 32 | 33 / 40 / 31 | 30 / 40 / 32 | 20 / 39 / 25 |
| shift 1, 0 px | 31 / 40 / 31 | 32 / 40 / 32 | 30 / 40 / 31 | 28 / 40 / 32 | 21 / 39 / 27 |
| shift 2, 2 px | 29 / 40 / 31 | 29 / 40 / 30 | 28 / 40 / 30 | 22 / 40 / 30 | 3 / 38 / 28 |
| shift 3, 1 px | 29 / 40 / 31 | 29 / 40 / 30 | 28 / 40 / 30 | 25 / 40 / 30 | 7 / 39 / 26 |

- **The synthetic images** read everything that A's real images read and more: 40 of 40 (once 39) for 8 × 8, 4 × 16, 16 × 4 and 2 × 32 in every condition that leaves a complete tile at the aligned phase at `M`, and at `L` in every condition except the resizes, JPEG and, for 2 × 32, the horizontal strip (no complete tile at the aligned phase); the resizes as is still lose `L` (as derived in A) and the strips still need a complete tile. The shape-dependent results of A hold: a 48-pixel strip is read at `M` only by a tile whose short side lies across it (16 × 4 across a horizontal strip, 4 × 16 and 2 × 32 along a vertical one), and anisotropic resizes read the same for the four shapes.
- **The periodic textures** read like the real images: 8 × 8, 4 × 16, 16 × 4 and 2 × 32 within a few trials of each other in every condition (`M` untransformed 33, 32, 31, 32); 2 × 32 does not lose its crops here as it did on the real images (30 against 12 of 40).
- **The axis estimate** of A is worse on the periodic textures: at `M` it chose the right axis in 309 and 384 of 640 marked trials for 4 × 16 and 2 × 32 (real: 546 and 583; synthetic: all 640), and the `axis` search read 16 of the 32 that `plain` read untransformed with 4 × 16. The conclusion of A about it stands.

## E. 1 × 64

**Guaranteed.** 1 × 64 is in the exact counts of B (all 49 ordered pairs of the 7 shapes): with 8 × 8, 4 × 16, 16 × 4, 2 × 32 and 32 × 2 it is neither equal nor transposed, so no read is a permutation and no ID is read alike on every image on any of the 512 maps, for any two members; only 64 × 1 reads it as a permutation (and with the same seed, every ID). The safe set {8 × 8, 4 × 16, 2 × 32, 1 × 64} (one of each transposed pair) therefore has no certain cross-misread on aligned tiles, shifted tiles, turned or mirrored images (as for the 768 set), and the half-chip counts of F add none.

**Measured.** Reads of its own format (tables of C and D): 1 × 64 reads less than the other shapes on the real and periodic sets at `L` (32 and 33 of 40 against 38) and at `M` (20 and 27 against 28–35), and at `M` it loses the crops (0 of 40 in every set: a central crop to 256 or 384 pixels in height leaves no complete 256-pixel tile at the aligned phase) and, on the real images, most of the 2- and 3-pixel shifts (3 and 7 of 40), which leave one of its two tile rows (at `c = 4` a 512-pixel image holds only two). Along x it is one chip wide, so it ignores changes of the width: at `L` it reads the 99.5 % and 75 % resizes in x (32 of 40) that no other shape reads, and at `H` the stretch in x. It is not synchronized at `H` (C). Across formats: in 12,240 reads at `L` and `M` per set in which 1 × 64 is the mark or the reader (36,720 over the three sets, all 8 orientations searched, including the shifts) and 1,360 per set at `H` (4,080), no detection and no `unknown`.

**So the 1,024-format set is confirmed for separation and rejected for use at `M` and `H` on images of this size.** It adds no certain misread, but as a format of its own 1 × 64 reads far less than the others at `M`, loses every crop that halves its two tile rows, and cannot be synchronized at `H`. On larger images it would hold more tile rows; that was not measured.

## F. Shifts by less than a chip

**Derived.** The phase search tries every offset in pixels, `64 c²` of them, so an image shifted by a few pixels (a crop of its first columns or rows) is read at another phase of the same search: the hypotheses, and the maps between a reader and another format's mark, are those of the unshifted image, relabeled. Only the number of complete tiles at the aligned phase changes. Between whole chips, a phase off by `δ` pixels (`0 < δ < c`) reads, at each reader chip, `(c − δ) / c` of one chip of the grid and `δ / c` of the next; its expected word is that of the nearer whole-chip phase where the two neighbours have the same sign, and weaker where they differ; at `δ = c / 2` those positions read fair coins. The exact count of B extends to that case: with the classes of a half-chip phase (the union of the two, or four, neighbouring whole-chip classes), the IDs whose signs are equal within every class, which every image would read alike, are **0 for every ordered pair of the 7 shapes and every pair of members 0–7, at radius 0 and 1, on all 512 maps**, apart from a half chip along a side that is one chip wide (1 × 64 in x, 64 × 1 in y), where the half-chip phase is the whole-chip one and repeats its counts (308–452 for another member; every ID for 1 × 64 and 64 × 1 with the same seed). So shifts by less than a chip add no certain misread.

**Measured.** Shifts by (1, 0), (2, 2) and (3, 1) pixels (at `L`, `c = 1`, these are whole chips): own reads in the tables of D. At `M` the four shapes of A lose 2–6 of 40 against the unshifted image on the real images (8 × 8: 35, then 31, 29, 29) and 0–2 on the synthetic and periodic ones, as the smaller number of complete tiles predicts; 1 × 64 on the real images loses most of its reads once a row is cut (E). Across formats, under the shifts: 5,400 reads per level and set (all 8 orientations), 32,400 in all: no detection and no `unknown`.

## G. Appearance (proxies only)

PSNR and SSIM of the marked image against the original, before any condition, mean over the 40 marked images per cell. PSNR depends only on the level up to clamping (within 0.004 dB between shapes on every set): `L` 52.90–52.92 dB, `M` 42.11–42.14 dB, `H` 36.09–36.14 dB. SSIM (the harness's, `src/quality.rs`), real / synthetic / periodic:

| Shape | `L` | `M` | `H` |
|---|---|---|---|
| 8×8 | 0.99758 / 0.99509 / 0.99838 | 0.98037 / 0.96094 / 0.98179 | 0.92958 / 0.86351 / 0.93449 |
| 4×16 | 0.99760 / 0.99511 / 0.99838 | 0.98069 / 0.96109 / 0.98171 | 0.93068 / 0.86402 / 0.93432 |
| 16×4 | 0.99762 / 0.99517 / 0.99840 | 0.98074 / 0.96153 / 0.98197 | 0.93089 / 0.86554 / 0.93524 |
| 2×32 | 0.99769 / 0.99532 / 0.99844 | 0.98057 / 0.96137 / 0.98177 | 0.93040 / 0.86522 / 0.93463 |
| 1×64 | 0.99790 / 0.99580 / 0.99859 | 0.98683 / 0.97506 / 0.98782 | 0.95259 / 0.91220 / 0.95653 |

The four shapes of A are within 0.002 of each other at every level and set. 1 × 64 scores higher (by up to 0.049 at `H` on the synthetic set): its pattern is constant along x, so within SSIM's 11 × 11 window it changes in one direction only. PSNR and SSIM are proxies; they do not say how a pattern looks. A pattern that is constant across the whole width (1 × 64: horizontal bands one chip high) or that repeats with a long period may be easier to see than SSIM suggests; no visual test was made.

## H. Why the three false detections fell on 2 × 32

The follow-up's three false detections (under "False positives" below) all came from the 2 × 32 reader, against about a fifth of the fair-coin expectation. This section asks whether that is chance or a property of the shape (for example the textures' periods against the tile's long side of 32 positions, or more effective hypotheses through the stretched lattice estimate).

### The three events, reproduced

The research binary's `explain` subcommand re-runs one read and prints every passing hypothesis (all three reproduce exactly, from the same images, IDs and conditions):

| Event | Read | Where it passed | Corrected bits | `Z_min` | Positions with `\|z\| < 1` | Content smoothness (image's mean for that reader) | Same content word elsewhere |
|---|---|---|---|---|---|---|---|
| 1 | `M`, synthetic `009-smooth-noise`, 8 × 8 mark of member 1 (ID `0x4f3815a7`), JPEG 75; 2 × 32 reader of member 1, 8 orientations | phase (92, 1), a quarter-turn orientation | 1 | 0.06 | 31 of 64 | 74 (72.0) | no |
| 2 | `M`, periodic `003-stripes-p30-a4.9`, unmarked; 2 × 32 reader of member 1, 8 orientations | phase (7, 52), mirror in x; after the quarter turn the same content word at phase (76, 7) | 1 | 0.00 | 64 of 64 | 78 (94.2) | the same word in both conditions |
| 3 | `H`, periodic `016-checks-p26-a2.9`, unmarked, +3° and JPEG 75; 2 × 32 reader of member 1 | phase (4, 119) of the plane as it is (plane 0), in both variants | 1 | 0.00 | 64 of 64 | 74 (70.2) | no |

- **Every pass is a weak hypothesis.** Event 2 and 3 read no position with `|z| ≥ 1`, event 1 half of them: the read words are what the fair-coin model describes (noise-like sums), not a strong structure of the content that happens to be a packet. Each needed one corrected bit.
- **Event 3 is on the plane as it is,** not on a map of the stretched estimate: the stretch and the lattice estimate added no hypothesis that passed. The `frame` variant searched more hypotheses (1,936 against 1,024) because its maps differ; plane 0 is the same in both, so the two variants are one event.
- **Event 1's ID is ordinary under the model.** Under the strong/weak model of B, the expected passes per trial of the 2 × 32 reader of member 1 reading this 8 × 8 mark of member 1 through all 512 maps are 6.7 · 10⁻⁶ for this ID, against a mean of 6.3 · 10⁻⁶ and a largest of 1.6 · 10⁻⁴ over the 1,000 sampled IDs (340 sampled IDs are at or above it). The ID is not one of the concentrated ones; its pass, with 31 weak positions, is a fair-coin pass.
- **Content smoothness** (agreeing neighbouring positions of the content's sign word in the reader's tile, on the torus, 128 pairs; 64 for independent fair signs) of the passing words is 74–78, not above the images' own means for that reader, and the packets' patterns (packet xor chips) score 72–78 in the reader's tile, below the `T = 88` of the smooth-packet rule of `2026-12-04-smooth-packets.md`.

### Derived: what a shape can and cannot change

For an unmarked image, a hypothesis reads the word `s ⊕ g`, where `s` is the content's sign word (key-free) and `g` the key's 64 chips. If `g` is uniform on `{0, 1}⁶⁴`, `s ⊕ g` is uniform for every fixed `s`, so each hypothesis passes with probability exactly `N_t · 2⁻³²`, whatever the image and whatever the tile's shape. Hence, **averaged over keys, no reader shape can have more expected passes on unmarked images than the fair-coin value**; this is the same union-bound argument that makes the p-value valid, and it holds however the hypotheses depend on each other. What a shape can change is how the passes are spread: (1) the dependence between hypotheses (few distinct content words make passes rarer but clustered), and (2) for a fixed key, the rate on a class of content, which may sit above or below the fair-coin value as long as the average over keys is that value. The family's keys come from a pseudo-random generator, so the argument applies to them as a population, not to any one member. For a mark read by a reader of the same seed (event 1), `g` enters twice and the argument does not apply; that case is the model of B, under which the event's ID is ordinary (above).

### Plan, fixed before the new runs

Written before any of the new images was generated or read.

- **Images (new, except the real ones).** Periodic textures of the harness with image seed `0x5eed64`: 960 images (20 of each kind and period). Synthetic images with image seed `0x5eed64`: 480 images. The 22 real images (none of them tuned anything here). 512 × 512.
- **Reads.** Unmarked, under none and JPEG 75 at `M` with the search over 8 orientations (8,192 hypotheses per read); at `H` (the plane as it is, the stretched estimate's maps, no frame correction) under none and +3° with JPEG 75, on the first 480 periodic textures. Every shape 8 × 8, 4 × 16, 16 × 4, 2 × 32, 1 × 64, read by **all 256 family members** (`rakkan-tiles fp`): the hypotheses are taken once per shape and image and read with each member's chips, which is the same read (test `hypotheses_read_with_chips_are_the_read_with_the_key`).
- **Event:** a read (member, image, condition, shape) with at least one passing hypothesis. Its fair-coin expectation is at most the read's `fair_coin_passes` (union bound).
- **Hypotheses and thresholds.** H0, chance: for every shape the events are at most the fair-coin expectation. H1, shape property: 2 × 32 (or any shape) has more events than that expectation on a set; tested per shape and set by the one-sided Poisson tail `P(X ≥ events)` at the expectation, rejected for `P < 0.01` (0.05 over 5 shapes). H2, concentration: a shape's share of a set's events exceeds its share of the expectation; binomial tail, rejected for `P < 0.01`. H3, calibration: for some shape and `α ∈ {10⁻¹, 10⁻², 10⁻³, 10⁻⁴}` more reads than `α · reads` have `p ≤ α`; binomial tail at `α`, `P < 0.01`. The derivation above predicts H1 and H2 to fail on average over keys; the runs check that and measure the spread.
- **Descriptive only (no test):** per shape the distinct content words per read (effective hypotheses as distinct words) and the content's smoothness; the events of members 0 and 1, whose expectation per member and shape is too small to test (about 0.24 on the periodic set at `M`).

### Results

All runs as planned; no image or read was dropped (960, 480, 22 and 480 images, every one with 2 conditions × 5 shapes × 256 members). Events, against the fair-coin expectation per shape (**bold**: rejected at the planned threshold):

| Set | Reads per shape | Expectation per shape | 8×8 | 4×16 | 16×4 | 2×32 | 1×64 |
|---|---|---|---|---|---|---|---|
| Periodic, `M` | 491,520 | 60.9 | 58 | 39 | 46 | 37 | 22 |
| Synthetic, `M` | 245,760 | 30.4 | **45** (P = 0.008) | 18 | 22 | 21 | 8 |
| Real, `M` | 11,264 | 1.40 | 2 | 1 | 2 | 1 | 0 |
| Periodic, `H` | 245,760 | 12.4 / 12.2 / 12.5 / 5.0 / 3.6 | 8 | 17 | 7 | 4 | 6 |

- **H1 for 2 × 32: not supported.** On every set 2 × 32 had fewer events than the fair-coin expectation (Poisson tails 1.00, 0.97, 0.75, 0.74). At `H` it searched fewer hypotheses than the other shapes (1,356 per read against about 3,300 for 8 × 8, 4 × 16 and 16 × 4), because the stretched estimate fitted fewer maps on these textures, so it did not gain effective hypotheses there either.
- **H1 rejected once, for 8 × 8 on the synthetic set** (45 against 30.4, P = 0.008), the shape of every current format. **H2 rejected for 8 × 8 at `M`** on the periodic (58 of 202 events at a share of 0.2, P = 0.002) and synthetic sets (P < 0.001); for no other shape on any set (2 × 32: 0.75, 0.70, 0.74 at `M`, 0.69 at `H`; the smallest other value 0.036, 4 × 16 at `H`). Part of the 8 × 8 share is that the other shapes lose more events to clustering (below).
- **H3: the p-values are conservative for every shape on every set**: for each α the reads with `p ≤ α` were below `α · reads` (for example at `M` on the periodic set, `α = 10⁻³`: 58, 39, 46, 37, 22 against 491.5; at `H`, `α = 10⁻⁴`: 8, 17, 7, 4, 6 against 24.6). At `M` a read with a pass has `p` = 1.24 · 10⁻⁴, so `α = 10⁻⁴` is reached only at `H`.
- **Clustering.** Passes outnumber events where the same content word is read at many phases: 8 × 8 had 130 passes in 58 events on the periodic set (up to 17 in one read), 1 × 64 46 in 22. Distinct content words per read (of 8,192 at `M`): 5,921, 5,752, 5,752, 5,353 and 2,472 on the periodic set; 7,258, 6,873, 6,873, 5,922 and 2,362 on the synthetic set; 7,974, 7,985, 7,985, 7,242 and 2,632 on the real images (8 × 8, 4 × 16, 16 × 4, 2 × 32, 1 × 64). 2 × 32 has fewer distinct words than the square, not more: its effective hypotheses are fewer.
- **Members 0 and 1** (descriptive): member 0 had no event on any set. Member 1 had two: one with 8 × 8 on the synthetic set, and one with 2 × 32 on the periodic texture `879-stripes-p26-a-13.4` under JPEG 75, **with ID `0xc8c15b67` from exactly the content word of event 2** (on another texture, period 26 and −13.4° against 30 and 4.9°).

**Passes recur for a key, not for a shape.** The ID of a pass is a fair coin under the model, so a repeat of the same (member, ID) on another image would be about 2⁻³² per pair of events; instead the runs show repeats on 2 to 7 images: member 38 with ID `0x4c819adf` on weaves and stripes with 8 × 8, 4 × 16 and 16 × 4 at `M` and `H` (up to 6 images per shape and set), member 11 with `0xb0ee12f2` on 7 synthetic images with 8 × 8 and 7 periodic textures with 16 × 4, member 176 on 3 synthetic images with 8 × 8, and single pairs with 2 × 32 (member 78, on two stripes of period 16; member 1, above), 4 × 16, 16 × 4 and 1 × 64. The packets that repeated most (members 38, 11 and 176) have smooth patterns in the reader's tile (smoothness 90–106); those of the single repeated pairs score 78–86 (1 × 64: 120, against its 96 for fair signs). This is the smooth-packet mechanism of `2026-12-04-smooth-packets.md`, found there for 8 × 8 at fixed keys, here with every shape. Counting each repeated (member, ID) once, the 8 × 8 synthetic count is 37 against 30.4 (P = 0.14; computed after the run). Member 1's 2 × 32 packet is not smooth by the torus measure (78) but is smooth along the tile's long side: its content word has 58 of 64 agreeing vertical neighbours and the two columns differ in 22 of 32 rows (a slow beat between the stripes and the tile period, read with `|z| < 1` everywhere); this description was derived after the run.

**So the concentration was not a property of the 2 × 32 shape.** Of the three events, event 2 is a pass that member 1's 2 × 32 reader repeats on striped textures (a property of that key in that layout on that content, of the kind every shape showed for some members), and events 1 and 3 are single weak passes whose IDs did not recur for member 1 in the new runs (which read no marked image, so event 1's kind was not repeated). That all three fell on 2 × 32 is then a coincidence of which two members were read (0 and 1) and of one key-specific packet, not a shape that searches more effective hypotheses or a lattice estimate that adds them. The derivation covers the average over uniformly random keys; over the family's 256 keys the runs stayed at or below the expectation for every shape and set except 8 × 8 on the synthetic set, where two members' repeated IDs carried the excess. The runs also show that for single keys on structured content it can be exceeded many times (member 11: 9 of its 960 synthetic reads with 8 × 8, on 7 images, against 0.12 expected for one member), which is what the fair-coin bound does not cover.

## Guaranteed and measured

**Proven (derivation, checked exhaustively over the finite cases)**

- A read is a permutation of the tile exactly when the turned mark has the reader's shape; otherwise each bit averages `m ≥ 2` positions (formula above; all 49 pairs × 512 maps, `class_sizes_follow_the_periods`).
- The family's aligned distance of at least 8 holds for any shape.
- The exact counts of the table (members 0–7, all 2³² IDs per map, radius 0 and 1), including 0 IDs read alike on every image between shapes that are neither equal nor transposed (1 × 64 included).
- At phases half a chip off the grid (F), 0 such IDs for every ordered pair of the 7 shapes and every pair of members 0–7, apart from a half chip along a side one chip wide, where the phase is a whole-chip one.
- Level `H` through the stretch: the same hypotheses and bound as 8 × 8 (counts); equal to the library at 8 × 8 (test); the rotation limits of C (about 7°, 1.8°, 0.45°) and the impossibility for 1 × 64 on 512-pixel images are derived from the reduction and the window, not measured limits.
- A rectangle has 4 orientations that keep its shape and 4 that transpose it; a square 8 that keep it (hypothesis counts and bounds of section A are counts, not measurements).
- On an unmarked image, with the key's chips uniformly random, every hypothesis of every reader shape passes with probability exactly `N_t · 2⁻³²` (H); this is an average over keys, not a statement about one key.

**Model (bit model on a sample)**

- Mean expected cross-shape passes at the fair-coin value; per-ID values up to about 10⁻³ per trial at radius 1.

**Measured (20 real, 20 synthetic and 20 periodic images, 512 × 512, 2 IDs each)**

- Reads, axis choice, times, PSNR and SSIM in A (real) and C, D, E, F, G (all three sets).
- Across formats: in A, 0 detections in 13,440 cross-shape and cross-seed reads per window (real); in the follow-up, 32,400 reads at `L` and `M` per set and 3,600 at `H` per set and variant, with one wrong detection (synthetic, `M`; under false positives).
- Unmarked: in A, none detected in 5,720 reads per window; in the follow-up, 8,960 reads at `L` and `M` per set and 1,000 at `H` per set and variant, with detections on two periodic textures (one at `M`, one at `H`; under false positives).
- H (1,440 new synthetic and periodic images and the 22 real ones, all 256 members): events per shape against the fair-coin expectation, p-value calibration, distinct content words, and the repeated member–ID pairs.

## False positives

Every variant's hypotheses are counted in its p-value as in the library (`Detection::p_value`): the orientation searches add their decodings to `decodable` and `fair_coin_passes`. The axis estimate and the orientation permutations do not look at the key or the ID. No unmarked image was detected in 11,440 reads; that bounds the rate per read only at about 3 / 11,440 ≈ 2.6 · 10⁻⁴ (95 %), far above the fair-coin bounds, so it shows only that there is no gross excess.

**Follow-up.** The level-`H` maps of C (the stretch, the estimate, the tile's frame) do not look at the key or the ID, and replace or add maps within the library's limit, so a rectangle at `H` has at most 4,096 hypotheses, like 8 × 8. In the new runs, three detections of a wrong ID or of an unmarked image occurred, all by the 2 × 32 reader:

- `M`, synthetic image `009-smooth-noise`: its 8 × 8 mark of member 1 after JPEG 75 was read by the 2 × 32 reader of member 1 with the 8-orientation search, in a transposed orientation, as a wrong ID (p-value 1.2 · 10⁻⁴, the fair-coin value of its 8,192 hypotheses). The same image unmarked, and every other reader of the mark, read nothing.
- `M`, periodic texture `003-stripes-p30-a4.9`, unmarked: the 2 × 32 reader with the 8-orientation search detected an ID as is (under a mirror orientation) and after the quarter turn (the same hypothesis, turned): one event, two reads.
- `H`, periodic texture `016-checks-p26-a2.9`, unmarked, rotated by +3° and JPEG 75: the 2 × 32 reader detected an ID in both variants of C (1,024 and 1,936 decodable hypotheses, p-values 1.5 · 10⁻⁵ and 2.9 · 10⁻⁵).

Under the fair-coin model the reads other than a format's own reader of its mark expected 2.25 passes per set at `M` (6.75 over the three sets; the 8-orientation search at `M` has 8,192 hypotheses, 1.2 · 10⁻⁴ per read) and 0.16–0.18 per set and variant at `H` (about 1.0 over the six runs), so three events are within the model's expectation. That all three came from one of the five reader shapes, whose share of the expectation is about a fifth, has a probability of about 4 % under the model (given the first). Section H explains it: one of the three is a pass that member 1's 2 × 32 reader repeats on striped textures (a key-specific pass of the kind every shape showed for some members), the other two are single fair-coin-like passes, and on 1,440 new images and the real ones, read by all 256 members, 2 × 32 had fewer events than the fair-coin expectation on every set. The same runs found 8 × 8 above the expectation on synthetic images (45 against 30.4) through IDs that recur for two members. No detection came from a reader of 1 × 64, from a shift, or from a reader that searched only the tile as embedded at `L` or `M`.

## Prior art and patents

Periodic tiles of a pattern, synchronization by the autocorrelation or the spectrum of the repeated pattern, and resolving the remaining symmetry (rotation by multiples of 90°, mirroring) by trying the few candidates are general techniques of published watermarking and of 2-D barcodes; rectangular and non-square blocks appear in the published literature in general. This note surveys only at that general level. Patents were not re-checked for this report or its follow-up (the stretch of the plane before a lattice estimate and the choice of the lattice basis are likewise general techniques). **A re-check is required before any change of the method (a new tile shape, an orientation search, or a key-free shape estimate) is adopted.**

## Open decisions

1. **Whether to tell new formats apart by shape as well as by seed.** It removes the certain misreads between formats of different shapes on shifted tiles (whole chips and half chips) and turned or mirrored images, at no cost in capacity or quality; it does not give a bit distance across shapes. If yes: which safe set (one of each transposed pair; 4 × 16 or 16 × 4, and whether 2 × 32 is acceptable given its lower reads at `M` on real images and its losses at `H`; its false positives are explained in H and are not a property of the shape), and the prefilter window for long tiles (the square window read better here). The follow-up supports 768 formats ({8 × 8, 4 × 16 or 16 × 4, 2 × 32}) at most; adding 1 × 64 for 1,024 keeps the separation but adds a format that reads far less at `M` and not at all under distortions at `H` on 512-pixel images.
2. **For level `H`, whether a rectangular format would be synchronized by the stretch of this note (the library unchanged; with or without the tile's frame) or by a native estimate with the basis `diag(w c, h c)` in the library** (C). Either way the hypotheses are those of 8 × 8; the stretch is measured here, the native estimate is not.
3. **Whether readers should search turns and mirrors at all** (not asked of any level today). If yes, the square costs 8 times the hypotheses for little time; a rectangle does not save hypotheses unless a key-free axis estimate is accepted, and the one measured here loses reads.
4. **Compatibility**: a detector that searches both shapes (bound and time add), since a version mark is ruled out by the current rules.
5. **Keys whose false passes recur on structured content** (H): with every shape, including 8 × 8, some family members pass the same ID on several images of a kind (member 11 on 7 of 480 synthetic images with 8 × 8, at level `M`). The fair-coin bound is an average over keys; whether to screen members or IDs for this before assigning them (as the issuing rules of `2026-12-04-smooth-packets.md` do for IDs) is an open decision.

Nothing here changes a format, the default or a level.

## Default level `L` unchanged

The embedding and detection crates were not changed. In `rakkan-eval`, PSNR and SSIM moved from `src/main.rs` to `src/quality.rs` (shared with `rakkan-tiles`), and the model functions of `rakkan-phases` (`phase_risk` and its basis) moved to `src/bin/gf2` with an added `phase_passes` and `nearest_packet`; their arithmetic is unchanged. `rakkan-eval --synthetic 100` writes the digests recorded in `results/default-synthetic-100.sha256`.

For the follow-up: `rakkan-eval` has a new flag `--write-sources`, off unless given, which only writes the source images (the generators' output, unmarked) as PNG and exits, so that `rakkan-tiles` can read the synthetic and periodic sets; a run without it is unchanged. `rakkan-tiles` gained 1 × 64 among the image shapes, three shifts among the conditions, the half-chip counts in `algebra`, and the subcommand `sync` (C) with its tests `level_h_square_is_the_library_and_a_rectangle_is_synchronized` and `tile_frame_restores_the_tiles_basis`. The library crates were not changed.

For H: `rakkan-tiles` gained the subcommands `fp` and `explain`. The read of a phase was split into its key-free part (`hyps`: signs and `|z|` per position) and the decoding with a key's chips (`read_hyps`), so that 256 members read one set of hypotheses; `read` is the two in sequence, and the tests that compare it with the library at 8 × 8 (`the_square_shape_is_the_library`, `level_h_square_is_the_library_and_a_rectangle_is_synchronized`) still pass, with a new test against the earlier per-key code for every shape (`hypotheses_read_with_chips_are_the_read_with_the_key`) and one for the smoothness in any shape (`smoothness_in_a_shape`). The library crates were not changed.

## What was not measured

- Level `H`: a native rectangular lattice estimate in the library (only the stretch of C was measured); the axis or shape estimate from the lattice; turns and mirrors at `H`; the harness's exact `--geometric`, `--perspective` and `--rotscale` sets (C used ten conditions of the same kinds); rotations other than +3° and −10°; why 2 × 32 loses the stretch in x and the 50 % downscale at `H`.
- 64 × 1 and 32 × 2 as marks on images (they are transposes of shapes that were measured, and a safe set takes one of each pair); 1 × 64 on images larger than 512 pixels, where it would hold more tile rows.
- Shifts by fractions of a pixel (resampling); offsets other than (1, 0), (2, 2), (3, 1) pixels; members 8–255 in the exact counts.
- Visibility of elongated patterns (no visual test; PSNR and SSIM are proxies); other position counts than 64 (estimated only).
- Scale search and combinations of conditions; JPEG at other qualities; images other than 512 × 512.
- Each cell has 40 trials (20 images, 2 IDs); the differences of a few trials between shapes are within what such samples vary by.
- H: level `L` (its expectation per read is about 10⁻⁷, too small to count); marked images read by other formats' readers on new images (event 1's kind; only the model of B was used, under which its ID is ordinary); conditions other than none and JPEG 75 (and +3° with JPEG at `H`); the `frame` variant at `H`; members beyond the 256 of the family; the rate of any single member, whose expectation per shape and set (0.02–0.24) is too small to test; why particular members' packets lie near content words of a kind (described for member 1's 2 × 32 packet after the run, not derived).

## Run

```
cargo build --release --locked -p rakkan-eval --bins
./target/release/rakkan-tiles algebra 1000 2 > runs/tiles/algebra.md          # B: structure, exact counts, model (about 1 minute)
mkdir -p runs/tiles/eval && for f in datasets/wallpaper-pd-cc0/png/*.png; do case ${f##*/} in 01-*|02-*) ;; *) ln -s ../../../$f runs/tiles/eval/;; esac; done
./target/release/rakkan-tiles images runs/tiles/eval runs/tiles/real-square 2 2 square
./target/release/rakkan-tiles images runs/tiles/eval runs/tiles/real-tiles 2 2 tiles
cargo test --release --locked -p rakkan-eval --bin rakkan-tiles
./target/release/rakkan-eval --synthetic 100 --out runs/default             # compare with results/default-synthetic-100.sha256
```

Each image run took about 4.5 minutes on 2 threads. Rust 1.97.1. The raw output is not committed. With the binary of the follow-up, `images` also runs 1 × 64 and the shifts, and its cells for the four earlier shapes and thirteen conditions are those of A.

Follow-up (C–G):

```
cargo build --release --locked -p rakkan-eval --bins
./target/release/rakkan-eval --synthetic 22 --write-sources --out runs/tiles2/src-synthetic
./target/release/rakkan-eval --periodic 22 --write-sources --out runs/tiles2/src-periodic
for s in synthetic periodic; do mkdir -p runs/tiles2/eval-$s; for f in runs/tiles2/src-$s/*.png; do case ${f##*/} in 000-*|001-*) ;; *) ln -s ../src-$s/${f##*/} runs/tiles2/eval-$s/;; esac; done; done
mkdir -p runs/tiles2/eval-real && for f in datasets/wallpaper-pd-cc0/png/*.png; do case ${f##*/} in 01-*|02-*) ;; *) ln -s ../../../$f runs/tiles2/eval-real/;; esac; done
./target/release/rakkan-tiles algebra 1000 2 > runs/tiles2/algebra.md       # adds the half-chip counts (about 1.5 minutes)
for s in real synthetic periodic; do
  ./target/release/rakkan-tiles images runs/tiles2/eval-$s runs/tiles2/img-$s 2 2 square   # D, E, F, G at L and M
  ./target/release/rakkan-tiles sync runs/tiles2/eval-$s runs/tiles2/sync-$s 2 2 stretch   # C, as estimated
  ./target/release/rakkan-tiles sync runs/tiles2/eval-$s runs/tiles2/frame-$s 2 2 frame    # C, in the tile's frame
done
```

Each `images` run took about 14 minutes and each `sync` run about 17 minutes on 2 threads, on a machine shared with other work.

H:

```
./target/release/rakkan-tiles explain runs/tiles2/src-synthetic/009-smooth-noise.png M 8x8 1329075623 9 2x32 1   # event 1 (condition 9: JPEG 75)
./target/release/rakkan-tiles explain runs/tiles2/src-periodic/003-stripes-p30-a4.9.png M none 0 0 2x32 1         # event 2 (12: the quarter turn)
./target/release/rakkan-tiles explain runs/tiles2/src-periodic/016-checks-p26-a2.9.png H none 0 4 2x32 1          # event 3 (add `frame` for the other variant)
./target/release/rakkan-eval --periodic 960 --image-seed 5eed64 --write-sources --out runs/fp/new-periodic
./target/release/rakkan-eval --synthetic 480 --image-seed 5eed64 --write-sources --out runs/fp/new-synthetic
mkdir -p runs/fp/new-periodic-h && for f in $(ls runs/fp/new-periodic | head -480); do ln -s ../new-periodic/$f runs/fp/new-periodic-h/; done
./target/release/rakkan-tiles fp runs/fp/new-periodic runs/fp/periodic-M M 2
./target/release/rakkan-tiles fp runs/fp/new-synthetic runs/fp/synthetic-M M 2
./target/release/rakkan-tiles fp datasets/wallpaper-pd-cc0/png runs/fp/real-M M 2
./target/release/rakkan-tiles fp runs/fp/new-periodic-h runs/fp/periodic-H H 2
```

The `fp` runs took 53, 26, 1 and 26 minutes on 2 threads, on a machine shared with other work.
