# A stage that decides first: synchronization, format and orientation before the ID (2026-12-05)

**Summary. A design note, not a measurement: no image was read and nothing in the code, the formats or the default changed. The question is whether a detection stage that decides the orientation, the scale, the phase or the format first, before the ID is read, would stop the fair-coin bound from growing with every candidate searched (`2026-12-05-aspect-patterns.md`). (1) The growth is not a law of detection; it follows from where the candidates are tested. The bound `B` counts only hypotheses that are decoded with the ID's key. A stage that chooses at most `C` of them from the image and from anything independent of that key leaves the ID stage with the bound `C · N_t · a · 2⁻³²` (the selection lemma, derived here from the key-average bound of `2026-12-05-error-budget.md`, 3.2). The stage may be noisy: when it chooses wrong, the mark is not read, but no ID is output by that mistake, except for IDs that are read alike under a permutation of the tile, which are counted exactly and can be excluded from issue. (2) The detector already has such a stage for one factor: level `H` estimates the lattice without the key and searches at most `1 + K + h = 4` maps. Every other factor is searched with the key: the phase (`64c²`: 64 at `L`, 1,024 at `M` and `H`), the format (`F`), and, where searched, orientations and scale factors. These are not decided first because the embedded mark carries nothing that can be seen without the key apart from its period: averaged over keys it looks the same at every whole-chip shift, under the 8 symmetries of the square tile and for every seed (derived from the embedding rule). So this is a limit of the present architecture, and of the embedding more than of the detector. (3) Detector-only changes reach little: making the lattice stage pick one map divides `H`'s hypotheses by at most 4, and nothing at `L` and `M`; a key-free estimate of the chip grid (proposed here) would divide those of `M` and `H` by up to `c² = 16`, which brings `M` at radius 1 to 9.7 · 10⁻⁷ per image, below `ε = 10⁻⁶` (not measured; how often it misses is unknown). (4) An embedding change reaches much more: a synchronization signal and a format field whose chips are public or come from a key independent of the ID's key could fix phase, orientation and format before the ID stage, so that `C` is 1 to a few. Then the bound no longer grows with the number of formats, orientations or phases, and the radius `t = 2` would fit `ε = 10⁻⁶` (4.8 · 10⁻⁷ per image at `C = 1`). The costs: part of the signal power (a 10 % share costs the ID 0.46 dB under a Gaussian model, which also predicts that such a pilot is found whenever the ID is readable: not measured), a public pattern that anyone can estimate and remove (removing it makes the mark unreadable unless the detector falls back to the full search, and a fallback gives every unmarked image the full bound again), and a wrong ID instead of `unknown` when the stage picks a transposed or turned reader of the same key. The specification's reason that a header "would not remove the search" holds for a header decoded with the ID's key, not for one with independent chips. What to try and what to adopt are open decisions; two detector-only measurements of about 30 and 25 core-minutes are proposed first (section 6).**

## Direction (a working direction, not a decision)

The project leans toward treating the format (tile shape and size, packet code, correction radius, seed family) as variables of a mathematical model, stating properties with the variables free, and giving the current formats as examples. This note follows that: the stage is a variable of the model (what it decides, how many candidates `C` it keeps, what it may look at), and today's levels are examples.

## Question

The question, asked plainly, is whether a layer that detects the pattern first is not possible, perhaps because the image is too noisy for it to be practical, and whether that is a limit of the present architecture or a problem of the architecture that a change could remove. In detail:

1. Is it a limit of the present architecture, or can a change of architecture remove it? Which parts already have a stage that decides first, and which are searched as joint hypotheses together with the ID?
2. For each kind of first stage, (a) a synchronization signal embedded apart from the ID, (b) a format and orientation field protected by its own strong code, (c) the present peak voting made into a separate deciding stage: what happens to the fair-coin bound, what new error term appears, and what is lost (capacity, quality, strength, power shared with the ID, reads lost when the stage is wrong, time)?
3. How does the stage's own error enter the budget `ε`, separately for false positives (unmarked images) and wrong IDs (marked images read with the wrong format or orientation)? Can it be one axis of the multi-axis model?
4. What can be said from the records, what must be measured, and what would a small experiment cost?

## How to read this note

Tags as in `2026-12-05-error-budget.md`: **Recorded** (a number from an earlier record, with its source), **Proven** or **Derived** (a short argument given here; nothing is machine-checked), **Model** (under a stated noise model), **Proposal**, **Not checked**. Arithmetic was done by hand; `2⁻³² = 2.33 · 10⁻¹⁰` and `65 · 2⁻³² = 1.51 · 10⁻⁸`.

## 1. Where the detector already decides first, and where it searches

**Recorded (`docs/poc-algorithm.md`, sections 6, 10, 11, 15, 16).** The hypotheses of one image at a level are `S · (1 + n + h) · 64c²` for one format and one orientation: `S` scale factors (1 in every level), `n ≤ K` estimated maps and `h ≤ 1` homography (only `H`), and `64c²` phases.

| Factor | Size | Decided before the ID stage? | How |
|---|---|---|---|
| Lattice (map: rotation, scale, shear, aspect) | `1 + n + h ≤ 4` at `H` | **Partly.** A key-free stage (autocorrelation, whitening, peak voting, harmonic order, homography from windows) proposes at most `K = 2` maps; all of them, the identity and the homography are then searched with the key | section 15 |
| Scale beyond the lattice's range | `S` | No: an option searches every factor with the key | section 11 |
| Phase within the tile | `64c²` (64 at `L`, 1,024 at `M`, `H`) | **No.** Every phase is decoded | sections 6, 10 |
| Orientation (turns, mirrors) | 1 (8 in a research tool) | No: not searched by the levels; where searched, every turn is decoded | `2026-12-04-tile-shapes.md`, A |
| Level (chip size, channel) | 1, or 2 pooled | Told by the caller, or both searched (`detect_any_level`) | section 16 |
| Format (shape, seed) | `F` | Told by the caller, or every format searched | `2026-12-05-format-count.md`, 3 |
| Radius | `N_t` | A detector policy, not a search | section 14 |

**Why the other factors are not decided first (Derived from the embedding rule, sections 4, 5, 10).** Pixel `(x, y)` carries `A · (−1)^(b_k ⊕ g_k)` with `k` its tile position. Averaged over uniform keys `g`, the 64 signs are independent fair coins whatever the packet, so the distribution of the mark is the same after any shift by whole chips, after any of the 8 symmetries of the square tile, and for every seed of a family. A statistic that does not use the key therefore gets no information about the tile phase in chips, the orientation of a square tile or the seed from the mark; it can get the period (the autocorrelation, which `H` uses), the chip grid (the edges of the `c × c` blocks, which no level uses; section 3.2) and the long axis of a rectangular tile (the two-lag estimate, which chose wrong in 4–16 % of marked trials at `L` and `M`, recorded in `2026-12-04-tile-shapes.md`, A). Everything else is visible only through the key, and so it is searched with the key.

So the answer to question 1: the detector already has a first stage where the mark offers something key-free (the lattice), and it uses it to narrow, not to decide. Where the mark offers nothing key-free, no detector-only stage can decide, and the limit is in the embedded signal. Changing the embedding changes that (section 3).

## 2. The rule that makes a first stage pay: the selection lemma

**Setting.** A first stage outputs a set `S(I, u)` of hypotheses (format, orientation, scale, map, phase) from the image `I` and some side information `u` (public patterns, or chips from another key), with `|S(I, u)| ≤ C`. The ID stage decodes only the hypotheses in `S` with the chosen format's ID key `g` and accepts a set of syndromes of `N` elements, a share `a` of the IDs.

**Lemma (Derived; a corollary of the key-average bound, `2026-12-05-error-budget.md`, 3.2, and its "key-average bound" in section 6).** If `g` is uniform and independent of `(I, u)`, then on an unmarked image

```
P(the ID stage outputs any ID) ≤ C · N · a · 2⁻³²
```

*Proof.* Condition on `(I, u)`. Then `S` is a fixed set of at most `C` hypotheses, each reads `w_h ⊕ g` with `w_h` fixed, and `g` is still uniform because it is independent of `(I, u)`; the key-average bound gives at most `C · N · a · 2⁻³²`. Average over `(I, u)`. ∎ If the stage outputs several formats, each with its own key, the same argument applies per format, and the bound is the number of (hypothesis, format) pairs decoded.

**What the lemma needs, and where it fails.**

- **The stage must not depend on the ID's key.** If `u` is a function of `g` (a ranking by a keyed partial decode, or a pilot whose chips come from the same seed), conditioning on `u` leaves `g` not uniform, and the only safe count is every hypothesis the stage could have chosen; that is the specification's rule that "every map whose bits are looked at counts as searched hypotheses" (section 15). With today's seeds every chip of a format is an xorshift function of one 32-bit seed, so a pilot "from the same key" is not independent; independent key material has to be drawn separately.
- **The ID stage must not fall back.** If it searches the full set whenever the first stage finds nothing, every image the first stage does not settle, unmarked ones included, pays the full bound: this is the two-stage reader of section 11, already measured and not adopted. The gain in `B` exists only if "the first stage found nothing" means `not_detected`.
- **The same idealization as `B` itself.** Uniform keys; the family's keys are an affine space of syndromes, so the lemma, like `B`, is about uniform keys and is a heuristic for the family (`2026-12-05-key-false-passes.md`).

**What the first stage's mistakes cost on unmarked images.** Nothing in the bound: on an unmarked image there is no right candidate, and any `S` of at most `C` elements gives the same bound. The stage may also reject (no pilot found), which only removes hypotheses.

## 3. The candidate first stages

Bounds are per image at `t = 1` (`N = 65`), `a = 1`, one format, no orientation search unless stated. "Same" means as today.

### 3.1 (c) The lattice stage made decisive (detector only)

- **What changes.** Level `H` searches the top-ranked map only (`C = 64c²` = 1,024 hypotheses) or the identity and the top map (2,048), instead of the identity, two maps and the homography (4,096).
- **Bound (Derived).** 1.55 · 10⁻⁵ or 3.1 · 10⁻⁵ instead of 6.2 · 10⁻⁵: a factor 2 to 4, and nothing at `L` and `M`, which have no lattice stage. It does not touch the phase or the format, the large factors.
- **New error term.** None on the unmarked side (the stage is key-free). On marked images the stage's miss rate `π_miss` becomes lost reads.
- **What is known about `π_miss` (Recorded).** The second place is not idle: keeping two nearby estimates of one basis saved 3 real keystone reads (`docs/poc-algorithm.md`, section 15, densest lattice), the place kept for the default range saved a keystone read on a woven texture, and with peak voting the true map was ranked behind a content lattice on periodic textures until the harmonic order was added (`2026-12-03-lattice-scoring.md`). The share of reads that come from the top map alone was not counted in any record.
- **Costs.** Reads (unknown share, section 5, X1); time falls by up to the same factor.

### 3.2 (d) The chip grid from the image (detector only; proposed here)

- **What changes.** At `c > 1` the mark is constant on each `c × c` chip block and changes sign at half of the block edges, whatever the key. A key-free statistic (for example the mean squared difference of the prefiltered plane between neighbouring columns, as a function of `x mod c`, and likewise for rows) peaks at the chip edges, so it estimates the sub-chip offset `(dx mod c, dy mod c)`, one of the `c²` factors of the phase search (section 10). Keeping `k` offsets per axis leaves `C = 64 · k² · (1 + n + h)`.
- **Bound (Derived).** `M`: 1,024 → 64 hypotheses at `k = 1` (9.7 · 10⁻⁷, below 10⁻⁶) or 256 at `k = 2` (3.9 · 10⁻⁶). `H`: 4,096 → 256 at `k = 1` (3.9 · 10⁻⁶), and 64 (9.7 · 10⁻⁷) together with 3.1. `L` (`c = 1`) gains nothing.
- **New error term.** As in 3.1: lost reads only.
- **Risks (Not checked).** The JPEG block grid has period 8, a multiple of `c = 4`, and puts edge energy at `x ≡ 0 (mod 4)` relative to the file's grid, so after JPEG it pulls the estimate toward one offset; resampling under `H`'s maps blurs the edges; content edges add noise. A half-chip offset reads partly at either neighbour, so `k = 2` may be needed. None of this was measured.
- **Costs.** No embedding change and no signal; one pass over the plane (time not measured).

### 3.3 (a) A synchronization signal apart from the ID (embedding change)

- **What changes.** A pilot tile `q` (±1 chips) is added to the ID pattern. Its chips are either public (one pattern for all issuers) or drawn from a pilot key `k_p` independent of every ID key. A pilot without the square's symmetries, correlated over phases and the 8 orientations (and over maps, as the lattice stage does now), fixes the phase, the orientation and the map before the ID stage; with a public pilot, also the scale by the same correlation over scales.
- **Bound (Derived, by the lemma).** `C` = the hypotheses kept, down to 1: 1.5 · 10⁻⁸ at `t = 1`, 4.8 · 10⁻⁷ at `t = 2` (`N = 2,081`), 1.0 · 10⁻⁵ at `t = 3`. With the orientation search included, the factor 8 of `2026-12-04-tile-shapes.md` disappears from `B`. The pilot's own search adds nothing to `B`, however wide.
- **Strength (Model).** Under a fixed embedding power `A²` split as `A²(1 − ρ)` for the ID and `A² ρ` for the pilot, with independent Gaussian noise of equal variance per chip block, a bit's statistic scales by `√(1 − ρ)` (−0.46 dB at `ρ = 0.1`, −1.25 dB at `ρ = 0.25`), and the pilot's correlation, which pools all 64 positions, has `z_p ≈ 8 √ρ / √(1 − ρ)` times a bit's `z`: 2.7 times at `ρ = 0.1`. The largest of 1,024 noise correlations is about `√(2 ln 1024) = 3.7`, so a pilot at `ρ = 0.1` is found, in this model, whenever the bits are strong enough to read (`z ≥ 2` gives `z_p ≈ 5.3`). Content, JPEG and periodic textures are not in the model. At `L` (`A = 1` level) a split needs the dithered amplitudes of `embed_channels` (section 10), which `L` does not use.
- **New error terms.** `π_miss` (the pilot picks a wrong phase, turn or map), and the wrong-ID term of section 4 when the wrong turn is a permutation of the right reader.
- **Costs.** Signal (above) or visibility (a pilot on top of an unchanged ID adds `ρ / (1 − ρ)` of the power). **A public pilot can be estimated from marked images and removed by anyone**, as the specification already says of a separate template (section 15, "Candidates considered"); removing it makes the mark unreadable to a detector without fallback, and a fallback brings back the full bound for unread and unmarked images. It can also be copied onto other images to steer a detector to a wrong phase (a denial of reading; an ID still needs the key). A pilot from an independent secret key resists both as the ID does, but needs a second key per detector (or per issuer) and its distribution. **Periodic content** can mimic a pilot's lattice as it mimics the tile's now, but not its signs unless the pilot is public and copied.

### 3.4 (b) A format and orientation field under its own strong code (embedding change)

- **Two kinds.** (b1) The field is decoded with the ID's key, or sits in the ID's packet. Then every hypothesis at which it is read counts, and it decides nothing earlier than the packet itself does: no gain, which is the case the specification's decision "no header" (section 16, "Reading without knowing the level") argues against. (b2) The field's chips are public or come from the pilot key `k_p`. Then its search is key-free with respect to the ID keys, and by the lemma a detector that reads the field and then searches only the named format keeps one format's bound however many formats exist: `F · h · N_t · 2⁻³²` becomes `h · N_t · 2⁻³²` (at `M`, 768 formats: 1.2 · 10⁻² → 1.55 · 10⁻⁵; combined with 3.3: 1.5 · 10⁻⁸).
- **A correction to one reason in the specification (Derived).** Section 16 rejects a header partly because "a header is found by the same phase search and synchronization, so its own hypotheses add exposure". That holds for (b1). For (b2) its hypotheses do not add to the ID's fair-coin bound; they add to the field's own miss and misread rates, which enter as lost reads and through section 4. Its other reasons (it costs chips or visibility; it must be the most robust part; the levels share one layout) still hold. This note does not change the specification.
- **Code (Recorded, `2026-12-05-rect-symbols.md`).** rMQR protects 6 bits (level and version) with an 18-bit BCH code, placed twice under fixed masks, decoded to the nearest of 64 codewords. For rakkan, `⌈log₂ F⌉` bits (8 for 256 formats, 10 for 768) plus the level would need a code of the same kind; none was designed, and its distance is not computed here.
- **Costs (Derived).** Positions: `n_h` field bits in a larger tile give the ID `z × √(64 / (64 + n_h))` (−1.08 dB for `n_h = 18`, as for 4.4 of `2026-12-05-aspect-patterns.md`) and change the tile period and the code; or a superposed layer at power share `ρ` (3.3). It must survive whatever the strongest level survives, so on an `L` image it adds the visible cost `L` avoids (specification, section 16). A public field tells anyone the format (issuer namespace) of a marked image. Time: one field read per image instead of `F` decodings per hypothesis (not measured).

### 3.5 Comparison

| First stage | Decides | `C` per image (one format) | `B` at `t = 1`: `M` / `H` | Embedding change | New terms | Main costs |
|---|---|---|---|---|---|---|
| Today | `H`: narrows maps to ≤ 4 | `M` 1,024; `H` ≤ 4,096 | 1.55 · 10⁻⁵ / 6.2 · 10⁻⁵ | — | — | `× F`, `× 8` if formats or turns are searched |
| (c) lattice decisive | one map (`H`) | `H` 1,024–2,048 | same / 1.55–3.1 · 10⁻⁵ | no | `π_miss` (reads) | reads (not counted) |
| (d) chip grid | sub-chip offset (`c > 1`) | `M` 64–256; `H` 256–1,024 | 9.7 · 10⁻⁷–3.9 · 10⁻⁶ / 3.9 · 10⁻⁶–1.55 · 10⁻⁵ | no | `π_miss` (reads) | reads; JPEG grid bias (not measured) |
| (a) public pilot | phase, turn, map, scale | 1 to a few | 1.5 · 10⁻⁸ × `C` | yes | `π_miss`; certain wrong IDs on turned readers (section 4) | `ρ` of the power; removable and copyable; no fallback allowed |
| (a) pilot, independent key | the same | the same | the same | yes, and a second key | the same | `ρ`; key management |
| (b1) field under the ID key | nothing earlier | as today | as today | yes | — | positions or power, for no gain in `B` |
| (b2) field, public or pilot key | format, level, turn | `h` instead of `F · h` (1 to a few with (a)) | `F`-fold → 1-fold | yes | field misread: wrong format | positions or power; must be the most robust part; reveals the format if public |

## 4. The stage's error in the budget `ε`

Notation: on a marked image the truth is the candidate `s*` (format, turn, map, phase) and the ID `x`; the first stage outputs `S`, `|S| ≤ C`; `π_miss = P(s* ∉ S)`.

**Unmarked images (false positives; Derived, the lemma).**

```
ε_u ≥ C · N · a · 2⁻³²        (+ the key-specific excess on structured content, measured, as today)
```

The stage's mistakes do not appear. If the stage depends on the ID key, `C` must be replaced by every hypothesis it could have chosen.

**Marked images (wrong IDs; Derived).** A wrong ID needs a pass with an ID other than `x`:

```
P(wrong ID | marked, x) ≤ π_miss · [ 1(x ∈ X_cert(S, s*)) + C · N · a · 2⁻³² ]  +  r_C(x)
```

- `C · N · a · 2⁻³²`: wrong candidates decoded with a key independent of the mark's key (another format whose key is drawn independently): their read words are fair coins by the same argument as the lemma, since the image, mark included, is independent of that key.
- `X_cert(S, s*)`: IDs that a wrong candidate of the **same key** reads as a specific other ID with certainty, because the candidate is a permutation of the tile (a quarter turn of a square, a transposed shape, a shifted phase of another member of the family). These are counted exactly: 404–628 IDs per pair of members under a quarter turn, 486–554 for the same member, 78–194 per pair of 8 × 8 seeds at shifted phases (`2026-12-05-format-count.md`, `2026-12-04-tile-shapes.md`). Today, when the right reader is also searched, such an event gives two passing IDs and the decision `unknown`; with a first stage that keeps only the wrong reader, it becomes a wrong ID. Excluding `X_cert` from issue (as `L`'s 102 IDs are excluded) removes the term at a counted cost in IDs.
- `r_C(x)`: today's marked terms (`r_aligned + r_key + r_img + r_maps + r_fmt`, `2026-12-05-error-budget.md`, 3.3) restricted to the hypotheses in `S`. When `S` is a subset of today's search, each term is at most today's, since it sums over fewer hypotheses.

So, with `X_cert` excluded, `P(wrong ID | marked) ≤ C · N · a · 2⁻³² + r_C(x)` **for any `π_miss`**: the stage's error rate does not have to be measured to keep `ε`; it has to be measured for the reads. Without the exclusion, `π_miss` restricted to turned and transposed readers enters `ε` and is measured only.

**Reads (measured).** `R_new ≈ R_full − P(s* ∉ S and the full search would read) − (loss from the signal share ρ) + (gain from a larger radius that the smaller C allows)`. The last term is recorded for one set: radius 2 read 1,335 of 1,800 real-image cells against 1,275 at radius 1 (`2026-12-01-ecc-sync.md`), under a search that today makes radius 2 exceed `ε`.

**As axes of the multi-axis model (Proposal).** The model of `2026-12-05-error-budget.md`, section 6, takes an open set of axes; the stage adds:

| Axis or condition | Kind | Enters |
|---|---|---|
| `C` (hypotheses kept for the ID stage) | counted | the proven term `B = C · N · a · 2⁻³²` (hard axis) |
| key independence of the stage, and no fallback | structural precondition of the lemma, true or false per design | whether `C` or the full count enters `B` |
| `X_cert` excluded from issue | exact count | the IDs given up (capacity axis); otherwise `π_miss` on turned readers enters P2 |
| `π_miss` | measured | reads (soft axis) |
| `ρ`, `n_h` | chosen | the strength of the ID (`√(1 − ρ)`, `√(64 / (64 + n_h))`) and quality |
| removability (public pilot or field) | not a number | a property to accept or not |

The preconditions are hypotheses of the lemma, not axis values: the certificate would state "the stage is a function of the image and of material independent of the ID keys" as a checked property of the detector's model, like "the hypotheses are built without the key" today.

**Lean (Proposal).** The lemma is the general key-average bound with a selection: for `S : Image × U → Finset Hyp` with `|S| ≤ C` and `g` uniform and independent of `(I, u)`, `P(∃ h ∈ S(I, u), w_h + g ∈ E) ≤ C · |E| / |G|`. It belongs to the general part next to the key-average bound and needs only conditioning on a finite space.

## 5. What the records say, and what must be measured

**From the records and the derivations (no new measurement):**

- The present mark offers nothing key-free about the phase in chips, the orientation of a square tile or the seed (derived from the embedding rule), so a stage that decides these needs a change of the embedding.
- The selection lemma, the bounds of every row of 3.5, and the decomposition of section 4.
- That a stage keeping only the wrong turned or transposed reader turns recorded certain collisions (counted) into wrong IDs, unless those IDs are not issued.
- That a fallback to the full search removes the gain for unmarked images (recorded for the two-stage scale reader, section 11).

**Only a measurement can tell:**

- `π_miss` of every stage: the share of `H`'s reads that come from its top map (3.1); how often the chip-grid estimate finds the sub-chip offset of the passing hypothesis, with and without JPEG (3.2); how often a pilot is found on real, periodic and JPEG-compressed images (3.3).
- The ID's read rate at a power share `ρ`, at equal quality, against today's; whether the Gaussian model of 3.3 holds on images.
- How easily a public pilot is estimated and removed, and how much a removal costs in visible quality.
- Time of each stage.

## 6. Small experiments (Proposal; not run)

Tune on one image seed, report on another, as in the earlier records. X1 and X2 change no library code (at most a research subcommand), and need no change of the embedding.

- **X1. Reads from `H`'s top map (3.1).** Run `H` on the geometric, rotation-and-scale and periodic sets with the existing trial records, which already give the estimated maps, their scores and the map of the best passing hypothesis; count per trial whether the passing map is the top-ranked map, the identity, the second map or the homography. Prediction fixed before the run: none; the result is the share of reads `C = 1,024` and `C = 2,048` would keep. About 1 s per trial (`2026-12-03-lattice-scoring.md`): 600 trials per set, 3 sets, about 30 core-minutes, split into runs of under 30 minutes.
- **X2. Chip grid from the image (3.2).** At `M` and `H` (`c = 4`), on 100 new synthetic, 100 new periodic and the 22 real images, standard conditions: compute the column- and row-edge statistic per `x mod 4`, `y mod 4`, and compare its best one and two offsets with the passing hypothesis's `(dx mod 4, dy mod 4)` on read trials. Recorded: the share of read trials whose offset is first or second, by condition (JPEG separately). About 6,700 marked trials (222 images, 2 IDs, 15 conditions) at well under 0.1 s each at `M`: about 10 core-minutes plus a build; at `H` about 1 s each, so the 22 real images only (about 15 core-minutes).
- **X3. A pilot (3.3), only if X1 and X2 leave the question open and an embedding change is accepted.** A research binary that adds a public pilot at `ρ = 0.1` and `0.25` at level `M`, reads the pilot first (phase only, `C = 1` and `C = 4`), then the ID; compared at equal PSNR with `M` as it is. About 2,000 marked and 600 unmarked trials per `ρ` at about 0.1 s: about 10 core-minutes, plus the code (a day of work, not minutes). A removal test (estimate the pilot from 100 marked images and subtract it) would add a few minutes.

## Hypotheses and false positives

No reader was built and nothing was searched. Every variant's count is in 3.5 (`C` hypotheses per format; the field of (b2) and the pilot of (a) add none to the ID's bound by the lemma, under its preconditions). X1 and X2 would use the levels' searches as defined (`M` 1,024, `H` at most 4,096) and only score them afterwards; the stages they evaluate would not change any decision in those runs.

## Open decisions

1. **Whether a mark component that does not depend on the ID's key is acceptable**: a public pilot or field (cheap, removable and copyable by anyone, reveals the format), one from a second secret key (needs key distribution), or none.
2. **Whether "the first stage found nothing" may mean `not_detected`.** Without that, no stage lowers the bound of unmarked images.
3. **The share of power or positions** the ID may give up for a stage (`ρ`, `n_h`).
4. **Whether to exclude the counted certain-collision IDs** of the turned and transposed readers from issue, so that the stage's errors cannot become wrong IDs.
5. **Whether to run X1 and X2** (detector only, about 30 and 25 core-minutes), and X3 only after them.
6. **Whether the specification's "no header" decision should be revisited** in the light of 3.4 (b2); this note leaves it as it is.

## What was not done

- No image was read, no code was written, no count was recomputed; every number not derived here is from the record named next to it.
- No field code was designed; the distance of rMQR's field code was not checked.
- Older published techniques for synchronization templates and pilots were not surveyed for this note; no technique is named.
- The security of a public pilot against estimation and removal was argued, not measured.

## Default level `L` unchanged

Only this file was added. Nothing in the crates, the formats or the default changed; `rakkan-eval --synthetic 100` still writes the digests of `results/default-synthetic-100.sha256`.

## Decisions (2026-12-05)

The six points of "Open decisions" were decided on 2026-12-05. They are recorded here in short form, with the reasoning where one was given. Nothing in the code, the formats or the default changed with these decisions.

1. **A component that does not depend on the ID's key may be put into the mark** (2026-12-05): a public pattern or one from a second key, for a synchronization signal (3.3) or a format field (3.4, (b2)).

   *Note, not a reversal of the decision: what an attacker gains (Derived from 3.3 and 3.4; nothing was measured).*
   - **Estimation and removal.** A public pattern is the same in every marked image of every issuer, so averaging many marked images, or the tiles of one, estimates it, and subtracting it costs the attacker only the component's share `ρ` of the power. Under decision 2 a detector that does not find the component outputs `not_detected`, so removing a small component removes the whole mark for that detector unless the user's budget (decision 2) allows a wider search. The present tile is already periodic within one image and can be estimated from that image's own tiles; how well that removes the mark today was not measured, so the added exposure is estimation across images and a smaller share to remove, not estimation as such.
   - **Forgery.** A public pattern can be copied onto images that carry no mark. By the selection lemma this outputs no ID (the ID still needs its key), but it can steer a detector to a wrong phase, orientation or format of a marked image, or make it spend its search budget on a forged candidate: a denial of reading, not a false ID.
   - **Disclosure.** Anyone can tell that an image carries a mark, and a public format field tells anyone which format (issuer namespace) it carries.
   - **A second key.** Chips from an independent secret key keep the format private and stop estimation, forgery and presence detection by anyone without that key and without marked samples. A fixed pattern from a second key is still the same in every image marked under that key, so an attacker who holds many such marked images can estimate it by averaging as for a public one (derived, not measured); the second key also has to be distributed to every detector that reads it.

2. **The default is "not found by the first stage, so not detected"** (2026-12-05), because images that have nothing to do with the mark may be submitted. In addition, a user may be allowed to decide when to stop the search, by time or by number of attempts, in the manner of an abort signal of a web API. The bound of such a budgeted search is in `2026-12-05-error-budget.md`, section 7.1: the proven term is stated in the number of hypotheses decoded, a stop never raises it, and the correspondence between time and hypotheses is measured per machine.

3. **The share of signal power among the components is not chosen by judgement; it is to be modelled and optimized** (2026-12-05). The model is in `2026-12-05-error-budget.md`, section 7.2.

4. **IDs that are certainly misread are not issued** (2026-12-05): the exactly counted certain collisions (level `L`'s 102 IDs of `2026-12-04-risky-ids.md`, and the certain collisions between formats and under turns of `2026-12-05-format-count.md` and `2026-12-04-tile-shapes.md`). Recorded in `docs/formats.md`; not implemented.

5. **Two small experiments, X1 and X2 of section 6, are run** (2026-12-05), separately from this note; their results will have their own records.

6. **The specification's "no header" decision is to be reviewed if a review may improve it** (2026-12-05). The review is `2026-12-05-header-review.md`; the specification is unchanged until it is decided.
