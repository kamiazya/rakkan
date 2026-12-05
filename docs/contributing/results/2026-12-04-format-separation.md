# Keeping formats apart by construction, without a check per seed (2026-12-04)

**Answer: of the candidates, only one guarantees a distance between formats by construction: assigning seeds from a family (a linear set) checked once in advance. A family of 256 seeds that contains the seed of `rakkan-poc` was built, and for all 255 differences it was checked that any two members are at least 8 bits apart in their valid words on an aligned tile. 8 is the distance between two IDs within one format. A new format only takes the next number of the family, and no check per seed is needed. The format bits, the default output of level L, the image quality, the ID capacity and the detection time do not change. The only change is that seeds are taken from a table instead of a hash of the name.**

**Misreadings on shifted tiles and under turns and mirrors are not reduced by the family, nor by permuting the positions. They are a property of the code and the layout: between formats whose masks have the same weight parity, about 2 of the 2³² IDs are always accepted per map. Three things reduce them. (1) For readers at correction radius 0 only, splitting the formats into two sets of different mask-weight parity leaves 0 accepted IDs under every map (but only two sets, and at radius 1 the count rises instead). (2) If a reader compares the results of several formats, a misreading on a shifted tile becomes `unknown` instead of a wrong ID (this does not help under turns and mirrors). (3) If the issuer avoids about 19,000 IDs per format (4.4 × 10⁻⁶ of the ID space), no reader of 16 formats accepts any of them under any of the 511 maps.**

Permuting the positions (a non-linear correspondence derived from the seed) removes the all-or-nothing collisions, but loses the guarantee of 0 on an aligned tile (0, 2 or 4 IDs in the 56 pairs tried; 1 or more in 38 % of 10,000 random pairs). No reason to adopt it was found.

**Decision (2026-12-04): the family is adopted.** It has 256 seeds, and number 0 is the seed of `rakkan-poc`. A new format takes the next number of the family, with no check per seed. The registry in `docs/formats.md` maps names to numbers. Nothing is done for now about misreadings on shifted tiles and under turns and mirrors; they remain. Of the open points at the end, point 2 was settled at 256 and point 4 as "nothing for now"; points 3 and 5 are open. This report changes no existing format and not the default output.

## Background and question

A rakkan mark turns a 32-bit ID into a 64-bit packet, XORs a 64-bit chip mask made from the seed onto it, and places one bit at each position of an 8 × 8 tile. Formats are told apart by the packet code and the chip size, and otherwise by the seed (`docs/formats.md`).

The previous study (`results/2026-12-03-format-seeds.md`) found that changing the seed alone does not keep formats apart:

- The seed enters only the mask, linearly over GF(2). So whether a reader of format A accepts the marks of format B on an aligned tile is decided by the seed difference alone, and is the same for every ID of B (all or nothing).
- The seed difference `0xcf3f755e` gives the same mark, pixel for pixel.
- Misreadings on shifted tiles are not reduced by changing the seed.

The rule in force was to check, by computation, the difference of a new seed from the existing formats before using it. Seeds that collide easily are awkward to use, so other ways were to be considered.

**Question.** Is there a way to keep formats from misreading each other by construction, without relying on a check of each seed?

## Terms, and what is called a guarantee

- **Aligned tile**: the hypothesis at which the reader reads the tile from the position it was embedded at. **Shifted tile**: the 63 hypotheses that read it shifted within the 8 × 8 (the reader searches all 64). **Turns and mirrors**: the readings of an image turned by multiples of 90° or flipped; with the shifts, 448 of them. These 511 are called the **maps**.
- **Correction radius `t`**: how many of the 64 bits read may be corrected before acceptance. 0 at level L, 1 at M and H.
- **Coset distance**: the minimum distance between the set of valid words of format A and that of format B. At distance `D`, a reader of A accepts a mark of B only if the noise flips at least `D − t` bits in a particular pattern.
- **What this report calls a guarantee**: a statement about the decision on the 64-bit word read (whether the detector's `Decoder` accepts it), checked exhaustively or exactly by the algebra of the code. It does not cover the image content, the prefilter, JPEG or half-chip shifts; those appear only under "measured".

## Results by candidate

The number of accepted IDs is how many of the 2³² IDs of format B a reader of format A accepts.

| Candidate | Aligned tile | Shifted tiles (63) | Turns and mirrors (448) | Guaranteed or measured | Quality, capacity, time |
|---|---|---|---|---|---|
| The rule in force: hashed seeds, each pair checked (baseline, 5 seeds) | 0 (checked pairs only; distance 8) | 82–166 per pair | 806–990 | guaranteed for the checked pairs only | unchanged |
| **Seeds assigned from a family** (counted for 16 formats; distance checked for 256) | **0; any two at distance ≥ 8** | 78–446 | 722–1,458 | **guaranteed for the whole family** (all 255 differences) | unchanged |
| Two sets of different parity (readers at radius 0) | 0 (distance ≥ 9) | **0** | **0** | guaranteed (parity is invariant under permutation) | unchanged; two sets at most |
| The same two sets read at radius 1 | 0 | 6,112–72,240 | 54,172–60,836 | guaranteed (in the bad direction) | — |
| Positions permuted by the seed (8 formats, 56 pairs) | **0, 2 or 4** (no guarantee of 0) | 94–144 | 838–964 | exact for these 56 pairs; otherwise a sample | quality not measured; not usable for existing formats |
| The layout inside the tile shifted by the seed | unchanged | unchanged | unchanged | guaranteed (the shift is among the 64 the reader searches) | — |
| A format number inside the packet | the reader tells by the number | as when a format reads its own marks (78–118; misread together with the number) | the same (3,242–3,346) | derived | ID capacity reduced by the number's bits |
| Another tile layout (chip 1 and 4) | the algebra does not apply | the same | the same | measured only (0 wrong IDs; below) | one more detection per layout |
| The reader compares the results per format | unchanged | `unknown` instead of a wrong ID | no effect | guaranteed under the bit model; checked on the detector for two shifts | detection time grows with the number of formats |
| The issuer avoids IDs (16 formats) | unchanged | 0 | 0 | guaranteed (the IDs to avoid are enumerated exhaustively) | 18,400–19,360 IDs unused per format |

Rows that do not separate radius 0 and 1 give the same numbers for both (with the same mask parity, radius 1 accepts no more).

## 1. Seeds assigned from a family (the code's cosets, separated by the seed)

### Construction

Assigning disjoint cosets to formats can be done through the choice of seeds alone, without changing the packet code. The map from a seed difference to a mask difference is linear, so if the set `D` of seed differences is a linear space (closed under XOR), the difference of any two members of the family `rakkan-poc ⊕ D` lies in `D`. Checking every nonzero element of `D` therefore checks every pair of the family: one check for the family replaces a check per pair.

`D` is spanned by 8 generators (seed differences):

```
0xd02cb81c, 0xa2cc6aeb, 0xddb2b943, 0x146b19c0, 0xed3d59d5, 0x8652d53e, 0xab813350, 0x9cae6756
```

The seed of number `j` (0 to 255) is `0xd5976a94` (`rakkan-poc`) XORed with the generators of the bits set in `j`. Number 0 is `rakkan-poc` itself, so the existing formats are the family's first member. The generators were taken in the order of the xorshift32 sequence started at `0x20261204`, each the first that meets these conditions (the search is deterministic, and a test pins its result):

- every nonzero combination with the earlier generators has coset distance at least 8;
- the mask's weight parity does not change (`popcount(d & 0x250f64d2)` is even);
- no seed becomes 0.

The first 16 seeds (4 generators):

| Number | Seed | Mask weight | | Number | Seed | Mask weight |
|---|---|---|---|---|---|---|
| 0 | `0xd5976a94` (`rakkan-poc`) | 29 | | 8 | `0xc1fc7354` | 33 |
| 1 | `0x05bbd288` | 31 | | 9 | `0x11d0cb48` | 31 |
| 2 | `0x775b007f` | 37 | | 10 | `0x633019bf` | 33 |
| 3 | `0xa777b863` | 33 | | 11 | `0xb31ca1a3` | 33 |
| 4 | `0x0825d3d7` | 29 | | 12 | `0x1c4eca17` | 29 |
| 5 | `0xd8096bcb` | 27 | | 13 | `0xcc62720b` | 31 |
| 6 | `0xaae9b93c` | 31 | | 14 | `0xbe82a0fc` | 31 |
| 7 | `0x7ac50120` | 31 | | 15 | `0x6eae18e0` | 27 |

### What is guaranteed

1. **On an aligned tile, any two formats of the family are at distance at least 8.** Of the 255 differences, 222 are at distance 8 and 33 at 10 or more. For a reader of format A to accept a mark of format B, the noise must flip at least 8 bits (radius 0) or 7 bits (radius 1) in a particular pattern: the same number as for confusing two IDs within one format (`results/2026-12-01-levels.md`). The kernel difference `0xcf3f755e` (same mark) and differences at distance 1 are not in the family.
2. **Two ways of checking agree.** (a) The syndromes of all error patterns of weight 7 or less were enumerated and none equals that of any of the 255 differences (test `the_family_is_pinned_and_its_members_are_far_apart`). (b) For the first 16 members, all 2³² IDs were counted per difference, giving the number of words of each weight (table below).
3. **Radius 1 accepts no more.** The family's masks have the same parity, so under every map radius 1 accepts the same IDs as radius 0 (the numbers in the table above agree).
4. **One read tells the format.** The family's formats have distinct syndromes, at distance 8 or more, so their radius-1 balls do not overlap either. Among formats of the same layout, a reader can tell which format a mark belongs to by looking up the syndrome of the word read once in the family's table, without reading again per format (not implemented; in effect the format number is carried in the syndrome at no cost in ID capacity).

On an aligned tile, the probability that independent bit errors at rate `p` turn a mark of format B into a word accepted by format A follows from the numbers `N_w` of words of each weight: `Σ N_w p^w (1 − p)^(64 − w)`.

| Difference | Least weight | Words of weight 8 | Words of weight 10 | `p = 0.01` | `p = 0.05` | `p = 0.1` |
|---|---|---|---|---|---|---|
| Another ID of the same format (baseline) | 8 | 10 | 94 | 5.7 × 10⁻¹⁶ | 2.3 × 10⁻¹¹ | 3.1 × 10⁻¹⁰ |
| Family numbers 1–15 (range over 15) | 8 (10 for number 10 only) | 0–4 | 56–91 | 4.4 × 10⁻¹⁹ – 2.3 × 10⁻¹⁶ | 4.9 × 10⁻¹³ – 9.3 × 10⁻¹² | 3.3 × 10⁻¹¹ – 1.4 × 10⁻¹⁰ |
| A partner of the other parity (section 2) | 9 | 0 (6 of weight 9) | 0 | 3.5 × 10⁻¹⁸ | 8.2 × 10⁻¹³ | 3.5 × 10⁻¹¹ |

So under this model a misreading as another format of the family is less likely than confusing two IDs within one format.

### What is not guaranteed

- **Shifted tiles, turns and mirrors.** The family does not reduce them (78–446 and 722–1,458; hashed seeds 82–166 and 806–990). The reason is in "Why misreadings on shifted tiles do not reach 0" below. Some pairs of the family accept 256 IDs under one map (with hashed seeds, a format reading its own marks turned has pairs with the same 256).
- **More than 256 formats.** A greedy search found 256 (8 generators). A ninth was not found in 15 minutes of search ("Failures and what was tried and dropped"). The limit was not studied.
- **Formats of another layout or code.** The family is a guarantee between formats of the same layout (tile, chip size, channel) and the same code. Between the chip-1 and chip-4 formats there is no coset relation, and this algebra does not apply.
- **Noisy images.** The probabilities above are under a model of independent bit errors; the detector's prefilter and the image content are not in it. Measurements are below.

## 2. Two sets of different parity

Every valid packet has even weight (the code's generator polynomial has the factor `x + 1`). Between two formats whose masks differ in weight parity, a mark of B read with A's key always gives a word of odd weight. Weight parity does not change under any permutation of the tile's positions. So **a reader at radius 0 accepts no mark of a format of the other parity, on an aligned tile, on a shifted tile, or under turns and mirrors.** The same holds when the positions are permuted by the seed (the table of section 3).

Counted with the first 16 members of the family, each XORed with the difference `0xf3dc0cec` (of the other parity, at distance 9 or more from all 16 originals):

| Reader's radius | Aligned tile | 63 shifts | 448 turns and mirrors | Largest under one map |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 6,112–72,240 | 54,172–60,836 | 65,536 |

Three limits:

- Parity has two values, so it separates at most two sets.
- A reader at radius 1 (today's `M` and `H`) accepts about 64 times more instead: the accepted syndromes go from 1 to 65, and 64 of them fall on odd words. One pair accepted 65,536 IDs under one map.
- A detection policy may change without a change of format (`docs/formats.md`). A policy added later that reads at radius 1 removes this guarantee.

It is usable only for layouts read at radius 0 only (today's `c1-blue`), to separate formats into two (sets).

## 3. A permutation of the positions derived from the seed

A model was studied in which the seed gives a permutation of the 64 positions (Fisher–Yates on the xorshift32 sequence) and bit `k` of the format goes to position `σ(k)`. It is not implemented in the embedding or the detector; only the decision on the word read is modelled.

The permutation is not linear in the seed, but **whether a reader of format A accepts is still decided by a linear equation in the ID of B**. Under each map, 0 or `2^(32 − rank)` IDs are accepted. The difference is that the rank is no longer 0 on an aligned tile.

| Pairs | Radius | Aligned tile | 63 shifts | 448 turns and mirrors | Largest under one map |
|---|---|---|---|---|---|
| Permuted, two formats (56 pairs) | 0 and 1 | 0, 2 or 4 | 94–144 | 838–964 | 16 |
| Permuted, a format with itself (8) | 0 and 1 | all (the right ID) | 104–154 | 3,138–3,564 | 512 |
| Permuted, partners of the other parity (128 pairs) | 0 | 0 | 0 | 0 | 0 |
| The same | 1 | 96–184 | 7,896–8,196 | 56,760–57,872 | 240 |
| For comparison: not permuted, two formats of the family (240 pairs) | 0 and 1 | 0 | 78–446 | 722–1,458 | 256 |

On 10,000 random pairs of seeds, the rank on an aligned tile was 28 for 4 pairs, 29 for 380, 30 for 3,815 and 31 for 5,801. At least one ID was accepted for 3,843 pairs at radius 0 and 8,884 at radius 1.

What this shows:

- **The all-or-nothing collisions go away.** On the 10,000 pairs the rank was at least 28, and a pair accepted at most 16 IDs. This is a sample, not a guarantee. A permutation that maps the code onto itself accepts every ID, so a check is still needed.
- **The guarantee of 0 on an aligned tile is lost.** Without the permutation no ID is accepted at distance 8; with it, 0, 2 or 4 IDs are read as correct marks of another format even without noise.
- **Shifted tiles, turns and mirrors stay at the same scale.**

Shifting **the layout inside the tile** by the seed changes nothing: the reader searches all 64 shifts, so a mark placed shifted is read as it is under another shift hypothesis (the shifts are closed under composition). Changing **the orientation** by the seed (placing transposed or mirrored) only brings one of the 448 maps to the aligned tile, and the number of that map (2 in most cases) becomes the aligned tile's.

## 4. The format told by another short mark or another tile layout

- **A format number inside the packet.** With `m` of the ID's 32 bits used as a number, marks of different numbers are other words of the same code (distance 8 or more), and the reader tells the format by the number. The ID capacity falls by `m` bits. This runs against the rule that formats are told apart by the seed with no version bits in the packet (decided on 2026-12-02). The family of section 1 gives the same distance without spending capacity.
- **A separate mark next to the ID.** Not built and not measured. A second pattern lowers the quality at equal amplitude, and detection needs another search. The syndrome of the family in section 1 does the same job at no cost, so this was not pursued.
- **Another tile layout.** Between formats of other chip sizes or channels there is no coset relation, and nothing could be derived. In what was measured there were 0 wrong IDs: 4,200 trials of the previous study (chip-1 blue and chip-4 luma read with another seed under `--any-level`, synthetic and real images), and 1,500 here with the family's seeds (table below). There is no guarantee.

## 5. The reader compares the detections per format

Consider a rule under which a reader tries every format it knows and answers `unknown` when two or more different formats or IDs pass (the same rule as treating competing IDs or formats as `unknown` when the detection budget of several formats is combined).

- **A misreading on a shifted tile becomes `unknown` instead of a wrong ID.** If the image carries a mark of format B, B's reader reads the right ID at B's aligned position. If A's reader reads another ID at a shifted position, there are two results and no answer is given. Under the bit model this always holds. It was also checked on the detector: with the ID the algebra predicts embedded at level L, the detector with A's key read the predicted wrong ID at the predicted shift, and the detector with B's key read the right ID (test `predicted_aliases_of_shifted_and_turned_tiles_are_read_by_the_detector`, two shifts).
- **No effect under turns and mirrors.** Today's reader does not read the tile again in 8 orientations. On an image turned by 90° or flipped, B's reader cannot read its own mark and only A's reader reads a wrong ID (the same test, at two positions in each of the 7 orientations). There is nothing to compare with, so the wrong ID is output. For the rule to act there, the reader must try 8 orientations, at 8 times the detection time.
- **No effect when the reader does not know format B.** An older reader cannot compare against a newer format's mark.
- **Cost.** Detection time is proportional to the number of formats tried. For a family of one layout, one read suffices (point 4 of section 1). The bound on detecting an unmarked image (the fair-coin model) grows in proportion to the number of formats tried and has to be added to the detection budget.

## 6. The issuer avoids IDs

The IDs accepted on shifted tiles and under turns and mirrors can all be enumerated per pair and per map, as the solutions of a linear system. For the first 16 formats of the family, the IDs that any of the 16 readers (its own format included) accepts under any of the 511 maps number 18,400–19,360 per format (4.4 × 10⁻⁶ of 2³²). If the issuer does not use them, then under the bit model no reader of the 16 formats misreads a mark of another format, or of its own, on shifted tiles or under turns and mirrors (at radius 0 and 1 alike).

Not implemented. The table of IDs to avoid has to be rebuilt each time a format joins the family, and does not reach IDs already issued. A half-chip shift (chip-4 formats) is not a permutation, so the table does not prevent it.

## Why misreadings on shifted tiles do not reach 0

When a reader of format A reads a mark of format B through a map `π`, the syndrome is `M_π · id ⊕ v_π(A, B)`, linear in B's ID. `M_π` depends only on the code and the layout; the seed enters only `v_π`. The accepted IDs number 0 or `2^(32 − rank M_π)`.

- Valid words have even weight, so the syndromes of even words lie in a 31-dimensional space, and the rank is at most 31.
- Of the 511 maps, 246 have rank 31, 181 rank 30, 32 rank 29 and 52 rank 28 or less (2 of rank 8, 4 of rank 16).
- Under a map of rank 31, between two formats whose masks have the same parity the system always has a solution, and exactly 2 IDs are accepted (the tool checks all 256 pairs of the family's 16 formats). However the seeds are chosen, these 246 × 2 = 492 do not reach 0.
- 0 is reached only by changing the parity, which makes the system unsolvable (section 2).

So removing misreadings on shifted tiles on the code's side needs a new code and layout that a shift of the tile does not map onto another word. That is a change of method and is outside this study.

## Measured (the detector reading the family's seeds)

With `rakkan-eval`'s existing options `--embed-seed` and `--detect-seed`, marks were embedded with the seed of format B and read with the seed of format A. 100 synthetic images, the 15 standard conditions (1,500 marked and 1,500 unmarked trials). `--flips` is the set of 15 conditions that negate chips. In the cross pairs every detection is an error. Real images were not available in this environment and were not measured.

Seeds: S0 = `0xd5976a94` (number 0, `rakkan-poc`), F1 = `0x05bbd288` (number 1, distance 8), F2 = `0x775b007f` (number 2), F10 = `0x633019bf` (number 10, distance 10), P = `0x264b6678` (the other-parity partner of S0, distance 9).

| Level | Embedding → reader | Conditions | Marked | Wrong ID | unknown | Unmarked detected |
|---|---|---|---|---|---|---|
| L | F1 → S0, S0 → F1, F2 → F1, F10 → S0, P → S0, S0 → P | standard | 9,000 | 0 | 0 | 0 |
| M | F1 → S0, S0 → F1, F2 → F1, P → S0 | standard | 6,000 | 0 | 0 | 0 |
| L | F1 → S0, P → S0 | `--flips` | 3,000 | 0 | 0 | 0 |
| M | F1 → S0, P → S0 | `--flips` | 3,000 | 0 | 0 | 0 |
| H | F1 → S0 | standard | 1,500 | 0 | 0 | 0 |
| embedded at M, read with `--any-level` | F1 → S0 | standard | 1,500 | 0 | 0 | 0 |

Read with their own key, the family's seeds read and looked almost the same (one trial apart at M).

| Level | Seed | Read (of 1,500) | Mean PSNR |
|---|---|---|---|
| L | S0 (`rakkan-poc`) | 300 | 52.90 dB |
| L | F1 | 300 | 52.90 dB |
| M | S0 (`rakkan-poc`) | 1,299 | 42.11 dB |
| M | F1 | 1,298 | 42.11 dB |

In what was measured there was no misreading at all. That is expected from the predicted numbers (a few hundred of the 2³² IDs per pair) and is no substitute for a guarantee; the guarantee is the algebra above.

## Guaranteed, and only measured

**Guaranteed (the decision on the word read, checked exhaustively or by exact algebra)**

- Any two of the family's 256 seeds are at coset distance 8 or more on an aligned tile, with masks of the same parity.
- The number of words of each weight for the differences of the family's first 16 members (all 2³² IDs).
- For the family's first 16 members, 5 hashed seeds and 16 of the other parity: the number of IDs accepted under each of the 511 maps, and the number of IDs to avoid.
- Formats of different parity accept nothing at radius 0, under any permutation.
- Under the 246 maps of rank 31, formats of the same parity always accept 2 IDs.
- The counts of the permutation model for its 56 pairs and 8 self-pairs.

**Checked on the detector (tests)**

- The misreadings on shifted tiles and under turns and mirrors that the algebra predicts happen on the level-L detector, with the predicted IDs and positions (128 × 128 images, two positions with a misreading in each of the 8 orientations).

**Only measured**

- The misreadings between the family's seeds on 100 synthetic images (none), and the read rate and quality with each seed's own key.
- The distribution of ranks of the permutation model over 10,000 random pairs.
- Misreadings between the other tile layouts (chip 1 and 4).

**Not shown**

- Measurements on real images; pairs at level H other than the one in the table.
- How the detector behaves when the noise moves a word close to the coset distance (only the probabilities under the model of independent bit errors).
- Half-chip shifts (the hypotheses of chip-4 formats that are not permutations). The previous study's finding, close to the fair-coin value, stands.
- The quality and read rate of an embedding with permuted positions.
- The largest family beyond 256, and whether this construction is optimal.
- A formalization in Lean. The family's check is a concrete matrix and an exhaustive enumeration, so it is a candidate for the verified checker named in the previous study.

## Quality, capacity and detection time

| Method | Quality | ID capacity | Detection time |
|---|---|---|---|
| Seeds from a family | unchanged (L 52.90 dB, M 42.11 dB; measured) | unchanged (32 bits) | unchanged; one read for all formats of the family |
| Two parity sets | unchanged | unchanged | unchanged |
| Permuted positions | not measured | unchanged | one read per format |
| Number in the packet | unchanged | reduced by the number's bits | unchanged |
| A separate mark | lower (not measured) | unchanged | higher (not measured) |
| The reader compares | unchanged | unchanged | times the number of formats; 8 times more to compare under turns and mirrors |
| Avoiding IDs | unchanged | about 19,000 IDs per format (with 16 formats) | unchanged |

The family's computation takes `rakkan-separation` about 80 seconds on 4 cores.

## The default output and the existing formats

Unchanged. The embedding and detector crates (`rakkan-format`, `rakkan-embed`, `rakkan-detect`) and the body of `rakkan-eval` were not touched.

- The output of `rakkan-eval --synthetic 100` was `summary.md` `e0908deb…fcab`, `trials.jsonl` `f278a6b3…8619` and `images.jsonl` `664c039f…9446`, as recorded (`results/2026-12-03-format-seeds.md`).
- The previous study's tool `rakkan-seeds` only had its algebra moved to a shared module (`crates/rakkan-eval/src/bin/gf2/mod.rs`). The output of `rakkan-seeds 100` was byte-identical before and after the move.
- `cargo test --release --locked` passed all 102 tests (Rust 1.97.1), 2 of them added here.

## Failures, and what was tried and dropped

- **Permuting the positions did not work as hoped.** A non-linear correspondence was expected to remove the all-or-nothing collisions and separate better, but acceptance stayed linear in the ID, and only the guarantee of 0 on an aligned tile was lost.
- **A family at distance 10 or more was not practical beyond 8 formats.** About a tenth of the even differences are at distance 10 or more, so the share of successes falls quadratically with each added generator. Not tried. The distance-8 family contains 33 pairs at distance 10 or more.
- **A ninth generator and beyond.** The same greedy search was run for 9 generators (512 formats), but found no ninth in 15 minutes (one core) and was stopped. It is not shown that 256 is the limit. Other search orders and structured constructions were not tried.
- **For the other tile layouts, something derivable was looked for**, but a read through the prefilter (Wiener) could not be expressed in the algebra, and this was dropped.

## Open points

1. **Adopt the family?** (Adopted on 2026-12-04; `docs/formats.md` was rewritten.) If adopted, the rule of `docs/formats.md` that a new seed is checked for its kernel and coset distance against the existing formats becomes: a new format takes the next number of the family, and the earlier check is made only for a seed outside the family. Hashing a name into a seed (a candidate of the previous study) is incompatible with the family. A registry maps names to numbers.
2. **The family's size and conditions.** (Settled on 2026-12-04: 256.) Are 256 (distance 8 or more, the same parity) enough? If 16 formats of one layout suffice, the table of IDs to avoid is smaller too.
3. **How numbers are assigned.** Should formats of another layout or code (the three current formats share one seed) also get distinct numbers of the family? Then any two formats have different seeds, and those of the same layout are at a guaranteed distance. It would change the seeds of the three existing formats, so it would start with new formats.
4. **Shifted tiles, turns and mirrors.** (Settled on 2026-12-04: nothing for now.) Should the reader's comparison (answering `unknown`) be part of the detection budget? Should it try 8 orientations to compare under turns and mirrors too (8 times the time)? Should the issuer avoid IDs?
5. **Use the two parity sets?** Usable only for layouts read at radius 0; a radius-1 policy could no longer be added later.

None of these changes the format bits, so within this report no patent re-check is needed. A change of method, such as permuted positions, a separate mark or a new code, would follow the project's rule: a survey of public prior art and a patent re-check before going ahead.

## Commands that reproduce it

```
cargo build --release --locked
./target/release/rakkan-separation 8      # family, weight counts, counts per map, permutation model (about 80 s on 4 cores)
cargo test --release --locked             # includes the family's pin and the checks on the detector

E=./target/release/rakkan-eval
S0=d5976a94; F1=05bbd288; F2=775b007f; F10=633019bf; P=264b6678
run() { name=$1; shift; $E --synthetic 100 --p-value "$@" --out runs/$name; }
run L-F1-S0  --level L --embed-seed $F1  --detect-seed $S0
run L-S0-F1  --level L --embed-seed $S0  --detect-seed $F1
run L-F2-F1  --level L --embed-seed $F2  --detect-seed $F1
run L-F10-S0 --level L --embed-seed $F10 --detect-seed $S0
run L-P-S0   --level L --embed-seed $P   --detect-seed $S0
run L-S0-P   --level L --embed-seed $S0  --detect-seed $P
run M-F1-S0  --level M --embed-seed $F1  --detect-seed $S0
run M-S0-F1  --level M --embed-seed $S0  --detect-seed $F1
run M-F2-F1  --level M --embed-seed $F2  --detect-seed $F1
run M-P-S0   --level M --embed-seed $P   --detect-seed $S0
for l in L M; do for b in $F1 $P; do run ${l}flip-$b-S0 --level $l --flips --embed-seed $b --detect-seed $S0; done; done
run H-F1-S0    --level H --embed-seed $F1 --detect-seed $S0
run anyM-F1-S0 --level M --any-level --embed-seed $F1 --detect-seed $S0
run L-F1-F1  --level L --embed-seed $F1 --detect-seed $F1
run M-F1-F1  --level M --embed-seed $F1 --detect-seed $F1
$E --synthetic 100 --out runs/default     # the digests of the default output
```

Rust 1.97.1. Raw output is not committed; the commands regenerate it.
