# One error budget ε, and what follows from it (2026-12-05)

**A design note, not a measurement: no image was read and nothing in the code, the formats or the default changed. If the only number a person sets is the tolerated error `ε` per trial (the probability that the detector outputs an ID that is not the truth), the other parameters follow from it as below. (1) Unmarked images: the fair-coin term is a proven bound only as an average over uniformly random keys, `B = Σ_f H_f · N_{t_f} · a_f · 2⁻³²` over the formats `f` a detector searches (`H` hypotheses, `N_t` syndromes of the radius, `a` the share of the 2³² packets the detector accepts, which may be taken below 1 only if the accepted set does not depend on the key), and it must satisfy `B ≤ ε`. At `ε = 10⁻⁶` this allows `H · N_t ≤ 4,295` for one format: level `L` (64) and levels `M` and `H` at radius `t = 0` (1,024 and 4,096) fit, while `M` and `H` as defined (`t = 1`, bounds 1.55 · 10⁻⁵ and 6.2 · 10⁻⁵) exceed it 15 and 62 times. (2) Marked images: an ID's risk bounds its expected other-ID passes per trial, so a worst-case budget gives `θ = ε_key / κ` and an average budget gives the largest `θ` with `κ · m(θ) ≤ ε_key`, where `m(θ)` is the mean risk of the IDs issued at `θ` and `κ` the factor by which the risk model under- or overestimates. `κ` is not proven: in one band at `M` one event was seen against a model value of 10.1 (point estimate 0.1, one-sided 95 % upper bound 0.47), and in one bin at `H` it is above 1; neither value carries over to IDs outside the bin it was measured in. With `κ = 1`, `ε_key = 10⁻⁶` needs `m(θ) ≤ 1.0 · 10⁻⁶`, below the 3.7 · 10⁻⁶ that `θ = 10⁻⁵` already leaves while giving up 9 % of the IDs. Even if the band's upper bound `κ̂ = 0.47` held for every ID, issuing every ID would give 3.6 · 10⁻⁶, above 10⁻⁶, so the records do not show that the average can do without `θ`. (3) The margin `U` of a relaxation follows from the share of the budget it may use: `U = ε_Δ / s`, with `s` the share of issued IDs that the relaxation adds; for the step from `θ = 10⁻⁴` to `10⁻³` (`s = 4.6 · 10⁻³`) the earlier `U = 10⁻³` corresponds to `ε_Δ = 4.6 · 10⁻⁶`, and `ε_Δ = 10⁻⁶` would give `U = 2.2 · 10⁻⁴`. (4) To show a rate below `U` with confidence `1 − δ` and no event takes `n ≥ ln(1/δ) / U` independent trials (2.996 / `U` at 95 %), and with `k` events about `χ²_{2(k+1), 1−δ} / (2U)` (4.74 / `U` for one event). Showing `ε = 10⁻⁶` itself takes 3.0 · 10⁶ trials without an event. If the conditions of one image are not independent, the image is the unit that keeps the bound valid; counted by image, the extension of `2026-12-05-theta-relax.md` (1 event image in 2,900) gives an upper bound of 1.6 · 10⁻³ per marked trial, 1.9 · 10⁻³ per read trial (divided by its read rate 0.865), above its `U = 10⁻³` per read trial, so its verdict rests on treating the 15 conditions of an image as independent. A general optimizer is proposed that takes `ε`, the capacity, quality, format count and time limits and returns `θ`, `T`, the radius and the search, and the shapes and seeds, together with a certificate that separates the proven terms (the key-average fair-coin bound, the hypothesis count, the exact exclusion counts, the code's distance) from the measured ones (structured content per key, the risk model's calibration, read rates). A Lean model is sketched with a general part (union bound, translation invariance, Markov's inequality, binomial confidence bounds, the budget sum) and a rakkan part (code, tile, hypotheses, the key family); no Lean project was made. Added the same day (section 5): the options that read more but are in no level, or only in `H`, are listed with their recorded gains and costs (for example the scale search at `M`: downscales read 0 → 99–100 % of synthetic images for about 80 times the time; the homography of `H`: keystones 1,248 → 1,594 of 1,600 synthetic for 3 to 3.6 times the time), and the optimizer takes a preference `λ` between speed (1) and accuracy (0) that weighs reads against doublings of time but never relaxes `B ≤ ε`; at `ε = 10⁻⁶` that constraint leaves no room for the wider searches even when accuracy comes first. What to adopt is not decided here.**

## Direction (2026-12-05; a working direction, not a decision)

The project leans toward making rakkan a general mechanism in which a user chooses even the format by use, with a mathematical model as its foundation. Read this note in that light: the format (tile shape and size, packet code, correction radius, seed family) is a variable of the model, not a fixed choice; the provable properties (the `ε` terms, distances, hypothesis counts) are to be stated, and in Lean proved, with the format left as a variable; the values of the current formats are examples of those statements.

## Question

The issuer threshold `θ` (do not issue an ID whose risk is at least `θ`) and the margin `U` of `2026-12-05-theta-relax.md` (at most 10⁻³ second passes per read trial for the IDs that a relaxed `θ` adds) were chosen by judgement. Can both be derived from one number set by a person, the tolerated error `ε`, together with a confidence level for the measured parts? And can a format be designed by an optimizer that takes `ε` and the constraints (capacity, quality, number of formats, detection time) and returns the parameters with a statement of what is proven and what is measured?

## How to read this note

Every statement is tagged:

- **Recorded:** a number from an earlier report, with its source.
- **Proven:** a statement with a proof, either in the specification or derived here in a few lines from definitions; none of these is machine-checked unless the source says so.
- **Derived:** a formula derived here that rests on a stated assumption.
- **Proposal:** a design that nobody has built or decided.
- **Not checked:** stated, not verified.

Arithmetic (products, Clopper–Pearson bounds) was done with a calculator; no code was added.

## 1. Terms

- **Trial.** One read of one image under one condition by one detection policy. A **marked trial** reads an image carrying a mark, an **unmarked trial** one without. A **read trial** is a marked trial in which the embedded ID passes.
- **Error.** The detector outputs an ID that is not the truth: any ID on an unmarked trial (**false positive**), or an ID other than the embedded one on a marked trial (**wrong ID**).
- **Second pass.** A marked trial in which another ID passes besides the embedded one; the decision is then `unknown` (`docs/poc-algorithm.md`, section 6). It is a refusal, not a wrong ID. Under the decision rule, a wrong ID needs some other ID to pass, so `P(wrong ID) ≤ P(another ID passes)`. The earlier records counted second passes, which is the conservative choice; this note does the same and leaves it open whether `unknown` should count against `ε` (open point 1).
- **`ε`.** The tolerated probability of an error per trial, for one detection policy on a stated kind of image. Example used throughout: `ε = 10⁻⁶`.

## 2. Recorded numbers used here

| Quantity | Value | Source |
|---|---|---|
| Hypotheses per image, at most | `L` 64, `M` 1,024, `H` 4,096 (`(2 + K) · 64c²`, `K = 2`, `c = 4`) | `docs/poc-algorithm.md`, sections 15 and 16 |
| `N_t` (parity code) | 1, 65, 2,081, 43,745 for `t = 0..3` | section 14 |
| Fair-coin bound per image | `L` 1.49 · 10⁻⁸, `M` 1.55 · 10⁻⁵, `H` 6.2 · 10⁻⁵ | section 16 |
| Minimum distance of the parity packets | 8 (enumeration in tests, not Lean) | section 14 |
| Fair-coin value of an ID's risk at `M` | `1023 · 65 · 2⁻³² = 1.55 · 10⁻⁵` per trial | `2026-12-04-risky-ids.md` |
| Share avoided and mean risk of the rest at `M`, `H` (sample of 10⁶ IDs) | `θ = 10⁻³`: 1.66 · 10⁻⁴, mean 0.407 of the fair-coin value; `10⁻⁴`: 4.77 · 10⁻³, 0.337; `10⁻⁵`: 8.97 · 10⁻², 0.240; no `θ`: 0, 0.500 | `2026-12-04-risky-ids.md` |
| IDs excluded at `L` | exactly 102 of 2³² | `2026-12-04-risky-ids.md` |
| Smooth packets, `T = 88` | exactly 177,487 IDs of smoothness ≥ 88 (4.13 · 10⁻⁵); rerun for this note (`rakkan-phases smooth`, all 2³² IDs): 177,487 | `2026-12-04-risky-ids.md`, `2026-12-04-smooth-packets.md` |
| Band `[10⁻⁴, 10⁻³)` | share 4.6–4.7 · 10⁻³; 1 second pass in 37,631 read trials (2,900 images), 0 in 3,889 (300 images); model expected 10.1, about tenfold too high | `2026-12-05-theta-relax.md` |
| IDs below `θ = 10⁻⁴`, natural runs at `M` | 2 second passes in 258,276 read trials (one image, decided by the image) | `2026-12-05-theta-relax.md` |
| Risk model at `H` | the lowest bin gave 17 events against a model value of 5.3 (underestimate); the model covers the identity map only | `2026-12-04-risky-ids.md` |
| *Note on 177,487 and 177,589* | `2026-12-04-smooth-packets.md`, section 2, gives 177,589 in its column for `L`, which is `T = 88` together with `L`'s 102 IDs (177,487 + 102; the two sets are disjoint, as that record says). Its column "`T` alone" gives the fraction only. Its section 5 uses `q0 = 177,589 / 2³²` for a test at `M`, where `T` alone (177,487) applies; both round to 4.13 · 10⁻⁵, so the test's result does not change | |
| Unmarked passes at `M`, 270 × 600 | 10 in 750,000 trials without `T`, 1 with `T = 88`, against 11.6 expected under fair coins | `2026-12-04-smooth-packets.md`, section 5 |
| Key dependence | member 11 of the family: 17 image events on 960 synthetic images against 0.24 expected; dispersion over the 256 members P ≤ 10⁻⁵ | `2026-12-05-key-false-passes.md` |
| Formats by seed | every two family members ≥ 8 bits apart on an aligned tile (exhaustive); 78–194 IDs per pair read alike on every image at shifted tiles (8 × 8) | `docs/formats.md`, `2026-12-04-tile-shapes.md` |
| Wrong IDs on marked trials | none in any run of the four records above | those records |

## 3. Derivation

### 3.1 One `ε` for marked and unmarked trials

**Proven.** Let `π` be the share of marked trials in any mixture. Then `P(error) = π · P(error | marked) + (1 − π) · P(error | unmarked) ≤ max(ε_m, ε_u)` if the two conditional rates are at most `ε_m` and `ε_u`. So a single `ε` needs no prior on how many images are marked: it is met by `ε_u ≤ ε` and `ε_m ≤ ε`, and each population may use the whole `ε`. The budget is split only within a population.

**Per trial, not per read trial.** The margin `U` of `2026-12-05-theta-relax.md` is per read trial. A wrong ID can also occur on a marked trial that did not read (the embedded ID fails and another passes). `ε_m` therefore covers all marked trials: `P(error | marked) ≤ ρ · r_read + (1 − ρ) · r_unread`, with `ρ` the read rate. The second part was 0 in every run of the earlier records (wrong IDs, last row of the table), but it was not given a bound.

### 3.2 Unmarked trials: the fair-coin term

**Proven (section 16, "The fair-coin bound is an average over keys").** If the key's 64 chips `g` are uniform and the hypotheses are built without the key or the ID, each hypothesis reads `w ⊕ g` with `w` fixed by the image, so it is uniform, and passes with probability exactly `|accepted region| · 2⁻⁶⁴ ≤ A · V_t · 2⁻⁶⁴`, where `A` is the number of packets the detector accepts and `V_t` the words within `t` of one packet (`N_t` when the regions do not overlap: `V_t = N_t` for `t ≤ 3` with the parity code, since `2t < 8`). By the union bound over hypotheses and over the formats `f` a detector searches:

```
B = Σ_f H_f · N_{t_f} · a_f · 2⁻³²,      a_f = A_f / 2³²      (key average)
```

The condition is `B ≤ ε_u`. Today `a_f = 1`: the detector accepts every packet.

**The accepted set must not depend on the key.** The step `P_g(w ⊕ g ∈ S) = |S| · 2⁻⁶⁴` needs a set `S` fixed before `g` is drawn. A set chosen from the key, such as the packets left after the smooth-packet rule (smoothness of `b ⊕ g`), after `θ` (risk from the key and the ID) or after screening (rules W, P, M), is not; then `P_g(w ⊕ g ∈ S(g))` is not `|S(g)| · 2⁻⁶⁴` in general. Since every such `S(g)` lies inside the set of all packets, the bound with `a = 1` still holds, and that is the value to use for these rules. So the smooth-packet rule does not lower `B`, and `θ` does not either (the detector does not apply it).

**Consequences at `ε = 10⁻⁶` (derived from the formula).**

| Policy | `H · N_t` | `B` per image | `B ≤ 10⁻⁶` |
|---|---|---|---|
| `L` | 64 | 1.49 · 10⁻⁸ | yes, 67 such formats could be searched together (`ε · 2³² / 64`) |
| `M` (`t = 1`) | 66,560 | 1.55 · 10⁻⁵ | no, 15 times above |
| `H` (`t = 1`) | 266,240 | 6.20 · 10⁻⁵ | no, 62 times above |
| `M` at `t = 0` | 1,024 | 2.38 · 10⁻⁷ | yes |
| `H` at `t = 0` | 4,096 | 9.54 · 10⁻⁷ | yes, leaving 4.6 · 10⁻⁸ |
| `any-level` at `t = 0` for both | 4,160 | 9.69 · 10⁻⁷ | yes |

So, read strictly, `ε = 10⁻⁶` excludes radius 1 at `M` and `H` unless `a` is lowered. Radius 1 read at least as much as radius 0 in every configuration measured (section 16), so this is a loss of reads, not measured here.

**Proposal: a registry of issued IDs.** A detector that accepts only the IDs actually issued has `a = A / 2³²` with `A` the number issued. `B ≤ ε` then allows `A ≤ ε · 2⁶⁴ / Σ H_f N_{t_f}`: at `ε = 10⁻⁶`, 6.9 · 10⁷ IDs (1.6 % of the space) for `H` at `t = 1` and 2.8 · 10⁸ for `M`. The cost is that detection needs the registry (no offline detector without it), and the capacity becomes a budget that is spent as IDs are issued. **This holds only if the issued set does not depend on the key**, for example IDs drawn by a generator independent of the key's chips. An issuer that also applies `θ`, `T` or screening chooses its IDs from the key, and then the proof gives only `a = 1` (above); a registry would then lower `B` only under an assumption that the key-dependent choice does not favour packets near the content's words, which is not proven. Whether that is acceptable is open point 3.

**What the key average does not give (proven by the counterexamples of `2026-12-05-key-false-passes.md`).** For one fixed key the rate on a kind of content is the mass of content syndromes in its own 65 points `κ ⊕ E`, which can exceed `B` many times (member 11). The family's 256 keys are an affine space of syndromes of dimension at most 8, not uniform keys, so even the average over the family is not covered by the proof: for a fixed content word `w`, the family's average is the share of 256 fixed points `w ⊕ g_m` that fall in the accepted region, which the uniform average does not bound. **This disagreed with the first version of `docs/poc-algorithm.md`, section 16 ("The fair-coin bound is an average over keys"), which said the argument "covers them as a population, not any one member"; that sentence has been corrected to this reading** (the earlier sentence remains in `2026-12-04-tile-shapes.md`, section H, a record of its date). This note takes its own reading as the correct one: the proof needs uniform keys, and that the family behaves like them on average is a heuristic. It is supported by measurement only: over all 256 members the totals stayed near the fair-coin expectation (72 and 42 image events against 60.9 per set, `2026-12-05-key-false-passes.md`).

**Derived: a statement for one random key (Markov's inequality over keys).** If a key is drawn uniformly and kept independent of the content, then for any image distribution `D` not chosen with knowledge of the key, `P_key(rate of that key on D > B / β) ≤ β`. So "with probability at least `1 − β` over the key draw, this key's rate on `D` is at most `ε`" needs `B ≤ β · ε`. At `β = 0.01`, `ε = 10⁻⁶`, this is `H · N_t ≤ 43` per format: even `L` (64) misses it. This covers a key drawn at random, not a member of the fixed family.

### 3.3 Marked trials: the key-and-ID term and `θ`

**Proven (guarantee 1).** At the hypothesis aligned with the embedding, `w ≤ d − 1 − t` wrong bits never give another ID. With `w ≥ d − t` wrong bits (7 or more at `t = 1`, 8 or more at `t = 0`), the aligned hypothesis itself can decode to another packet. Other IDs pass at other hypotheses (other phases, other maps, reads of other formats) or at the aligned one when it has that many wrong bits. Write the per-trial expected number of such passes as

```
r(x) = r_aligned + r_key(x) + r_img + r_maps + r_fmt(x)
```

- `r_aligned`: passes of another ID at the aligned hypothesis with `w ≥ d − t`. Not modelled and not bounded by a proof; it is part of what the image-level counts of second passes and wrong IDs measure. If the aligned hypothesis's bits were fair coins, it would be at most `N_t · 2⁻³²` (one hypothesis of the fair-coin term), but they are not, since most of its bits carry the mark.
- `r_key(x)`: the passes the key and the ID decide at the identity map's other phases, which the risk model of `2026-12-04-risky-ids.md` computes as `risk(x)` (an expected count per trial, if all phases are decodable);
- `r_img`: passes the image decides (the risk model does not rank them; recorded examples at risk 1.1 · 10⁻⁵ and 4.3 · 10⁻⁶);
- `r_maps`: passes at the estimated maps of `H`, outside the model;
- `r_fmt(x)`: passes of other formats searched by the same detector (3.4).

**Proven.** For a count `X ≥ 0` of other-ID passes, `P(X ≥ 1) ≤ E[X]` (Markov). So `P(second pass | x) ≤ r(x)`, and by 3.1 a wrong ID is bounded by the same.

**The model's calibration `κ` (an assumption, measured, not proven).** Let `r_key(x) ≤ κ · risk(x)`. The model treats weak bits as fair coins; the records give, in the band at `M`, 270 × 600, 1 event against 10.1: a point estimate `κ ≈ 0.1` from a single event, with a one-sided 95 % upper bound `κ̂ = 4.74 / 10.1 = 0.47` (Poisson); in the bin `[10⁻³, 10⁻²)` at `M` 4 against 9.6 (point 0.4); and `κ > 1` in the lowest bin at `H` (17 against 5.3). So `κ` depends on the level, the size, the kind of image and the risk bin, and a value measured in one bin does not carry over to IDs outside it. The model is an upper estimate only where `κ̂ ≤ 1` has been measured, and only an upper bound `κ̂`, not the point estimate, may enter the budget.

**`θ` from `ε`, two readings of the budget (derived).**

- **Worst case per issued ID.** Every issued ID must satisfy `r(x) ≤ ε_m`. With the budget `ε_key` for the key-and-ID term: `θ = ε_key / κ`. At `ε_key = 10⁻⁶` and `κ = 1`, `θ = 10⁻⁶`. The sample's table stops at `θ = 10⁻⁵`, which already avoids 9 % of the IDs; how many IDs have a risk below 10⁻⁶ was not computed, so the cost of this reading at `M` is unknown and at least 9 %.
- **Average over issued IDs** (an ID drawn at random from those issued). With `m(θ)` the mean risk of the IDs below `θ`, the condition is `κ · m(θ) ≤ ε_key`, and `θ*` is the largest `θ` that meets it (the cost in IDs falls as `θ` rises, `m(θ)` rises with `θ`; both are monotone). From the table of section 2, `m(θ) = 0.407 · 1.55 · 10⁻⁵ = 6.3 · 10⁻⁶` at `θ = 10⁻³` and 3.7 · 10⁻⁶ at `10⁻⁵`. At `ε_key = 10⁻⁶`:
  - with `κ = 1`, `m(θ) ≤ 1.0 · 10⁻⁶` is needed, 0.065 of the fair-coin value, which no `θ` in the table reaches;
  - with the band's upper bound `κ̂ = 0.47`, even if it held for every ID (which is not measured: it was measured for risks in `[10⁻⁴, 10⁻³)` only), issuing every ID gives `0.47 · 7.7 · 10⁻⁶ = 3.6 · 10⁻⁶`, and `θ = 10⁻⁵` gives `0.47 · 3.7 · 10⁻⁶ = 1.7 · 10⁻⁶`; neither meets 10⁻⁶. The point estimate 0.1 would suggest that `θ` is not needed for the average, but a single event does not support that.

  So with the records at hand no `θ` in the table is shown to meet `ε_key = 10⁻⁶` on average, and a smaller `κ̂` would need more events, or more trials without events, in every risk bin that is issued.

**Measured, not modelled.** The measured rate of the IDs below `θ = 10⁻⁴` in the natural runs, 2 in 258,276 read trials, has a one-sided 95 % upper bound of 2.4 · 10⁻⁵ by trial (both events from one image). With the data at hand, no budget of 10⁻⁶ for the whole marked term is shown at `M`, by model or by measurement; only increments (3.5) are.

**At `L`** the risk is 0 or 1 for every ID (whole-chip phases, no weak position), and the exact exclusion of the 102 IDs makes `r_key = 0` under the model, for every `θ` in `(0, 1]`. `L`'s marked budget is then `r_img + r_fmt`.

### 3.4 Other formats

**Exhaustive check, not a proof in Lean (`docs/formats.md`).** On an aligned tile, two family members with the same layout and code are at least 8 bits apart, so by the argument of guarantee 1 a mark of one is never read as an ID of the other with at most `d − 1 − t` wrong bits. **Exact (counted).** On shifted tiles, 78–194 IDs per pair of 8 × 8 seeds are read alike on every image; tiles of shapes that are neither equal nor transposed have 0 such IDs on all 512 maps (`2026-12-04-tile-shapes.md`). **Model.** The rest of the cross-format passes are at the fair-coin rate on average under the bit model, with some IDs up to about 10⁻³ per trial.

**Derived.** For a detector that searches a set `P` of formats, the cross term of an issued ID `x` of format `f` is `r_fmt(x) = Σ_{f' ∈ P, f' ≠ f} risk_{f→f'}(x)`, the same kind of quantity as `risk(x)`, computed by the model of `2026-12-04-tile-shapes.md`, section B. The same two readings as in 3.3 give a cross threshold `θ_x`; the exactly counted IDs (risk 1) are excluded at any `θ_x < 1`. On the unmarked side, each format searched adds its `H_f N_{t_f}` to `B` (3.2).

### 3.5 The budget, `U` and the number of trials

**The sum (proven).** If every term is at most its share and the shares add to at most `ε`, the total is at most `ε`. A proposal for the shares:

```
unmarked:   B                         ≤ ε_u = ε          (proven, key average)
            + key-specific excess on structured content    (measured; see 3.2, not part of B)
marked:     κ̂·θ (or κ̂·m(θ)) + U_aligned + U_img + U_maps + κ̂_x·θ_x   ≤ ε_m = ε
```

The weights within the marked sum are a choice (open point 2). One way to choose them that is not arbitrary: **minimize the trials needed to show the measured terms.** If term `i` has share `s_i` of the trials it applies to and must be shown at most `U_i` with no event, it needs `n_i = ln(1/δ_i) / U_i` trials, and the budget is `Σ s_i U_i ≤ ε`. Minimizing `Σ n_i` under that budget (Lagrange) gives `U_i ∝ 1 / √s_i` and

```
Σ n_i = ln(1/δ') · (Σ_i √s_i)² / ε,       δ' = δ / (number of terms)
```

(derived, with equal `δ_i`). A term that applies to a small share of the trials can be given a large margin.

**`U` from `ε` for a relaxation (derived).** A relaxation that issues an extra share `s` of IDs (a band) and is allowed to add `ε_Δ` to the average budget needs the band's rate to be at most `U = ε_Δ / s`. For the band `[10⁻⁴, 10⁻³)` (`s = 4.6 · 10⁻³`):

| `ε_Δ` | `U` | Trials needed, 0 events / 1 event (95 %) | Extension of `2026-12-05-theta-relax.md` (1 in 37,631, upper bound 1.26 · 10⁻⁴) |
|---|---|---|---|
| 4.6 · 10⁻⁶ (the earlier `U`) | 10⁻³ | 3,000 / 4,744 | supports |
| 10⁻⁶ | 2.2 · 10⁻⁴ | 13,800 / 21,800 | supports (by trial) |
| 10⁻⁷ | 2.2 · 10⁻⁵ | 138,000 / 218,000 | not shown |

The theta-relax record's own summary (below 10⁻⁶ added per read trial, 1.26 · 10⁻⁴ × 4.7 · 10⁻³ = 5.9 · 10⁻⁷) is this row read backwards.

**`U` and `n` from the confidence `1 − δ` (proven for independent Bernoulli trials).** With `k` events in `n` trials, the one-sided Clopper–Pearson upper bound `p_U` is the `p` at which `P(Bin(n, p) ≤ k) = δ`. For `k = 0`, `p_U = 1 − δ^{1/n} ≤ ln(1/δ) / n` (2.996 / `n` at 95 %, the "3 / n" rule; 4.605 / `n` at 99 %). Conversely, to show `p ≤ U`:

```
k = 0:  n ≥ ln(1/δ) / U          (from (1 − U)ⁿ ≤ e^{−nU} ≤ δ)
k ≥ 0:  n ≈ χ²_{2(k+1), 1−δ} / (2U)   (Poisson approximation; 4.74 / U for k = 1, 6.30 / U for k = 2)
```

Recomputed: 0 in 3,889 gives 7.70 · 10⁻⁴ and 1 in 37,631 gives 1.26 · 10⁻⁴, as recorded. Showing `ε = 10⁻⁶` itself, with no event, takes 3.0 · 10⁶ trials at 95 % and 4.6 · 10⁶ at 99 %.

**When the trials of one image are not independent (proven).** The trial-level bound assumes independent trials; the 15 conditions of one image are not (both subsamplings of one JPEG quality usually agree). The image is a safe unit: for a condition drawn from the image's list, the indicator of a trial event is at most the indicator of an event in any condition of that image, so the per-trial rate is at most the per-image event rate, which is a Bernoulli rate over independent images. The price is up to 15 times more trials. This bounds the rate per marked trial; `U` is per read trial, so the bound is divided by the read rate `ρ` (the rate per read trial is at most the rate per marked trial over `ρ`). Counted by image, the band gave 0 of 300 images (upper bound 9.9 · 10⁻³ per marked trial; `ρ = 0.864`, 1.15 · 10⁻² per read trial) and 1 of 2,900 (1.6 · 10⁻³ per marked trial; `ρ = 0.865`, **1.9 · 10⁻³ per read trial, above `U = 10⁻³`**), so by image the theta-relax extension is inconclusive under its own rule. Showing `U = 10⁻³` per read trial by image takes, with no event image, at least `2.996 / U = 2,996` images even at `ρ = 1`, and `2.996 / (ρ U) = 3,464` at `ρ = 0.865`. Its verdict ("support") rests on independence between the conditions of an image, which its own record shows does not hold. This is a reading of the recorded counts, not a new measurement.

**Several measured terms.** If term `i` is claimed at confidence `1 − δ_i`, all claims hold together with probability at least `1 − Σ δ_i` (union bound), so the certificate states `δ = Σ δ_i`.

### 3.6 `T`, the smoothness threshold

**Derived.** `T` selects the accepted packets by the key (smoothness of `b ⊕ g`), so by 3.2 the proven term is taken with `a = 1`: `T` does not help it. Its value is in the key-specific excess on smooth content (removed 9 of 10 unmarked passing trials at `M`), which is measured only. So `T` cannot be derived from `ε` by proof; it can be chosen as the largest `T` (cheapest in IDs) whose measured unmarked rate per key on stated smooth sets is below a share of `ε`, with the trials of 3.5. That is a measured constraint.

### 3.7 What the derivation assumes, and where it breaks

| Assumption | Used for | Where it breaks (recorded) |
|---|---|---|
| The key's chips are uniform and independent of the content | `B` (proven only under it) | the family is a fixed affine space of keys; single members exceed `B` many times on smooth and periodic content (member 11, member 38) |
| The hypotheses are built without the key or the ID | `B` | holds for the current detector by its design (section 15); a variant that ranks candidates by a keyed partial decode would break it |
| The set of accepted packets does not depend on the key | `B` with `a < 1` | fails for the smooth-packet rule, `θ`, screening and a registry filled by a key-dependent issuer, all computed from the key; use `a = 1` for them (3.2) |
| The aligned hypothesis has at most `d − 1 − t` wrong bits | "other IDs only off the alignment" (3.3) | not true on every trial; with `w ≥ d − t` the term `r_aligned` applies, which is measured only |
| The risk model bounds the key-and-ID passes (`κ ≤ 1`) | `θ` | at `M` in the band, 1 event against 10.1 (`κ̂ = 0.47` at 95 %, for that band only); `κ > 1` in the lowest bin at `H` (underestimate, unsafe); `H`'s other maps are outside the model |
| Trials are independent | Clopper–Pearson by trial | conditions of one image agree; use the image as the unit (3.5) |
| The images of the evaluation stand for the images of use | every measured term | measured on the harness's synthetic and periodic generators and 22 real images; recurring words are atoms of the image distribution, so a new kind of content can carry new atoms |
| The model's sample of IDs stands for all 2³² | `m(θ)`, capacity | a sample of 10⁶ IDs; only `L`'s 102 IDs and smoothness are exhaustive |
| The code's distance is 8 | guarantee 1, `N_t = V_t` | established by enumeration in tests, not in Lean |

## 4. Proposal: a general format optimizer

**Inputs** (set by a person): `ε` per trial; the confidence `1 − δ` for measured terms; the reference image sets on which measured terms are stated; and the constraints: the ID space (bits `b_min`, or the share of IDs that may be given up, `q_max`), the image quality (PSNR or another measure at least `Q_min`), the number of formats `F`, the detection time (equivalently the hypotheses `H_max` per image), and the trials that may be spent on evidence (`n_max`).

**Variables**, per format `f`: shape `σ_f` (from the safe set {8 × 8, 4 × 16, 2 × 32}) and family number `m_f`; chip size `c_f` and channel; amplitude `A_f`; radius `t_f`; search (maps `K_f`, windows `h_f`, scale factors `S_f`); `θ_f`, `θ_x`, `T_f`; and the pool `P` of formats one detector searches; optionally the registry share `a_f`, which may be below 1 only for a registry whose IDs do not depend on the key (3.2).

**Derived quantities.**

- `H_f = S_f · (1 + K_f + h_f) · 64 c_f²` (counted exactly);
- `B = Σ_{f ∈ P} H_f N_{t_f} a_f 2⁻³²` (proven, key average);
- IDs given up `q_f = c_θ(θ_f) + c_T(T_f) + c_x(θ_x) + c_L` (a sum bounds the union; exact for `T` and for `L`'s 102 IDs, sampled for `θ`);
- the read rate `R_f` on the reference conditions (measured).

**Problem.**

```
maximize    min_f R_f                    (then: minimize Σ q_f, then: minimize Σ H_f)
subject to  B ≤ ε                                                     (P1, proven)
            κ̂_f · m_f(θ_f) + Û_aligned,f + Û_img,f + Û_maps,f + κ̂_x · θ_x ≤ ε   (P2, measured terms at 1 − δ_i)
            q_f ≤ q_max   (or log₂((1 − q_f) 2³²) ≥ b_min)           (P3, exact or sampled)
            PSNR(A_f, c_f, channel) ≥ Q_min                           (P4, measured)
            Σ_{f ∈ P} H_f ≤ H_max                                     (P5, counted)
            F formats with distinct (σ_f, m_f), screened members left out,
              exactly counted certain cross misreads excluded from issue  (P6, exact)
            Σ_i ln(1/δ_i) / Û_i ≤ n_max                               (P7, the evidence plan)
```

`κ̂` and `Û` are the one-sided upper confidence bounds of the measured quantities (3.5); with the worst-case reading of 3.3, P2 holds per issued ID with `θ_f` in place of `m_f(θ_f)`.

**Solving (proposal).** The space is small and mostly discrete, and the proven constraint is closed-form:

1. Enumerate `(c, t, K, h, S)` per format (tens of combinations). `B` and `Σ H` rise with each of `t, K, h, S`, so P1 and P5 cut each chain at its largest admissible element; keep that frontier.
2. For each frontier point, find `θ` by bisection on the sampled risk distribution: `m(θ)` rises and `c_θ(θ)` falls with `θ`, so the largest `θ` meeting P2 is also the cheapest in IDs.
3. Choose `T` as the largest value whose measured per-key rate on the smooth reference sets fits its share (3.6).
4. Assign formats greedily: shapes from the safe set, family numbers in registry order, skipping members screened out (rules W, P, M of `2026-12-05-key-false-passes.md`), excluding the exactly counted cross misreads; recompute `B` for the pool.
5. Among the feasible points, pick by the objective. `R` is measured; that it rises with `t` and the search is an assumption, and the records show exceptions (options of the synchronization that lost reads), so the measured `R` of the chosen point is checked, not inferred.

**Output: a certificate.** One table per format and policy listing every term of P1 and P2 with its value, its kind (proven / exact count / model / measured with `k`, `n`, the unit and `δ_i`), and the inequality it enters. The proven and counted terms and all arithmetic can be checked mechanically; the measured terms carry their counts so that the bounds can be recomputed, but their premises (independence of the units, the reference sets standing for the images of use, `κ`) stay assumptions.

**What it would say for today's levels at `ε = 10⁻⁶`** (from 3.2 and 3.3, not an optimization run): `L` meets P1 with room for 67 formats in one pool; `M` and `H` meet P1 only at `t = 0` or with a registry; P2 is not shown at `M` for the whole marked term, by model (`κ = 1`) or by measurement (the natural runs bound it at 2.4 · 10⁻⁵).

### Proven, counted, and measured

| Quantity | Kind | Statement it supports |
|---|---|---|
| `B = Σ H_f N_{t_f} a_f 2⁻³²` | proven (union bound, translation invariance) for uniform keys, key-blind hypotheses and an accepted set that does not depend on the key (else `a = 1`) | false positives on unmarked images, averaged over keys |
| `P_key(rate > B / β) ≤ β` | proven (Markov over keys) | one random key, any key-independent content |
| `H_f`, `N_t`, `V_t` | counted exactly | the inputs of `B` |
| Guarantee 1 (no other ID at the aligned hypothesis within `d − 1 − t`) | proven given `d = 8`; `d` by enumeration in tests | marked trials: other IDs only off the alignment, or at the alignment with `w ≥ d − t` (`r_aligned`, measured only) |
| Family distance ≥ 8 on aligned tiles | exhaustive check | formats with the same layout |
| `L`'s 102 IDs, smoothness counts, cross-shape certain misreads | exhaustive counts | exclusion costs and `r_key = 0` at `L` under the model |
| `P(X ≥ 1) ≤ E[X]`, budget sum, `max` over populations | proven | combining terms |
| Clopper–Pearson coverage, `n ≥ ln(1/δ)/U` | proven for independent Bernoulli units | turning counts into `Û` |
| `m(θ)`, `c_θ(θ)` | model on a sample of 10⁶ IDs | `θ` |
| `κ` (the model's calibration) | measured, one band at `M` (one event, `κ̂ = 0.47`); contradicted at `H`; does not carry over between bins | `θ` from `ε` |
| Key-specific excess on structured content, the effect of `T` and of screening | measured on the harness's generators | per-key false positives |
| `r_aligned`, `r_img`, `r_maps` | measured only | marked trials |
| Read rates, PSNR | measured | the objective, P4 |
| That the reference images stand for the images of use | assumption | every measured term |

## 5. Proposal: a policy between speed and accuracy

Several options read more marks than what a level does by default but were left out, or were taken into `H` only, because of detection time, hypotheses, IDs given up or a loss of earlier reads. This section collects them from the records, adds a user's preference between speed and accuracy to the optimizer of section 4, and keeps the proven part of `ε` out of that preference's reach. Nothing here was measured anew; the gains and costs are those of the records named, under their images and conditions.

### 5.1 Options that read more, and what they cost (recorded)

"Reads" counts right IDs on marked trials. `B` is the fair-coin term of 3.2 per image, computed here from the counted hypotheses (derived); the records' own values agree where they state one. Times are medians per trial from different records, machine loads and thread counts (stated per row), so they compare within a row, not across rows.

| Option, and its state in the tree | Gain in reads | Cost | Hypotheses; `B` at `t = 1` / `t = 0` | Source |
|---|---|---|---|---|
| Scale search under level `M`, 70 factors (`LevelDetector::with_scales`, `--scale-search 0.01`; an option) | downscales to 75 % and 50 % without the original size: 100 and 99 of 100 synthetic, 36 and 33 of 40 real, against 0 without | 5.2 s against about 0.06 s per trial at 512 × 512 (4 in parallel; about 80 times), 56–58 s at 1080 × 2400; at that size it misses the 75 % downscale (0 of 2) | 71,680; 1.1 · 10⁻³ / 1.7 · 10⁻⁵; 1 of 300 unmarked trials detected | `2026-12-01-scale-levels.md`, summary and "Cost" |
| Two-stage scale reader at `M` (`--scale-fallback`; an option) | downscales without JPEG: 99–100 % synthetic, 33–36 of 40 real; almost none after JPEG | about 2.0 s per unread trial at 512 pixels (4 threads), against well under 0.1 s | 1,024 for an image read in the first stage; for every other image, unmarked ones included, the sum of both stages: 1.1 · 10⁻³ / 1.7 · 10⁻⁵; 3 of 1,000 unmarked trials detected | `2026-12-02-scale-default.md`, "Cost" and "Decision" |
| Two-stage scale reader at `H` (`--scale-fallback`; an option) | over `H` with its wider range: real downscales 371 against 360 of 400, synthetic 920 against 921 of 1,000 | unmarked trials 3,522 against 194 ms at 512 × 512 (one thread; 18 times), 11,488 against 2,342 ms at 1080 × 2400 | 12,288 for every unread image: 1.9 · 10⁻⁴ / 2.9 · 10⁻⁶; one marked `unknown` | `2026-12-02-scale-default.md`, tables and "Cost" |
| Search over the 8 turns and mirrors of the square tile (in the research tool `rakkan-tiles` only; no library option) | images turned by multiples of 90° or mirrored read as often as untransformed ones (20 real images, 40 trials per cell, `L` and `M`); without it, none | per read 19.2 against 19 ms at `L` (+1 %), 23.9 against 19.5 ms at `M` (+23 %), one thread, 512 × 512 | ×8: `L` 512, 1.2 · 10⁻⁷ (`t = 0`); `M` 8,192, 1.2 · 10⁻⁴ / 1.9 · 10⁻⁶; at `H` (not built) 32,768, 5.0 · 10⁻⁴ / 7.6 · 10⁻⁶ | `2026-12-04-tile-shapes.md`, section A |
| Homography from 3 × 3 windows (in `H`; `--sync-windows 3`) | keystones of 2–12 %: 1,248 → 1,594 of 1,600 synthetic, 314 → 502 of 768 periodic, 479 → 535 of 640 real; 1 to 26 more per run elsewhere; no read lost | 3 to 3.6 times the time of `H` without it (about 1.0 s against 0.28 s at 512 × 512, 4 in parallel) | 3,072 → 4,096; 4.6 · 10⁻⁵ → 6.2 · 10⁻⁵ / 7.2 · 10⁻⁷ → 9.5 · 10⁻⁷ | `2026-12-01-perspective.md` |
| Log-polar candidates for the lattice estimate (removed; measured at commit `9200db4`) | 5,717 against 5,708 of 7,140 marked trials: 8 gained (periodic textures with JPEG 75), 1 lost, the rest ties at 45° | +4 to +7 % median time | unchanged (4,096) | `2026-12-04-logpolar-candidates.md` |
| Peak voting also inside the windows (not an option today) | 44 gained and 4 lost of 15,820, against 27 gained and 0 lost for the adopted combination: 13 more net | 979 against 939 ms (+4 %, synthetic, one thread) | unchanged; in one lost trial the homography was no longer fitted | `2026-12-03-lattice-scoring.md`; not adopted for its 4 losses, not for time |
| Pooled detector that is not told the level (`detect_any_level`, `--any-level`; an option) | reads marks of every level with the same decisions as the level's own detector | 218–238 → 243–275 ms (`H` before the windows), 982–1,002 → 992–1,324 ms with them (real, 4 in parallel); an `L` image is judged against `H`'s bound | 4,160; 6.2 · 10⁻⁵ / 9.7 · 10⁻⁷ | `2026-12-01-levels.md`, "Reading without knowing the level" |
| Radius `t = 1` instead of 0 (in `M` and `H`) | real images, `c = 4`, luma, `wiener`, 45 cells: 1,275 detections against 1,211 for the plain check, which the parity code without correction reads within 1.2 % of | time not measured | `N_t` 1 → 65 | `2026-12-01-ecc-sync.md`, "Result in short" |
| Radius `t = 2` (in no level) | the same cells: 1,335 against 1,275; 1 marked `unknown` | time not measured; under the scale search 7 of 300 unmarked trials detected | `M`: 1,024 · 2,081, 5.0 · 10⁻⁴ | `2026-12-01-ecc-sync.md`; `docs/poc-algorithm.md`, section 16 |
| More estimated maps, `K = 3` (in no level) | not measured; the true map was among all refined maps in 167 of 1,056 trials against 154 kept at `K = 2`, so at most 13 trials there | not measured | 5,120; 7.7 · 10⁻⁵ / 1.2 · 10⁻⁶ | `docs/poc-algorithm.md`, section 15 |
| A stronger level at embedding (`M` for `L`, `H` for `M`) | for example: `L` never reads after JPEG or a resize, `M` reads JPEG 50 on most real images, `H` reads rotations, keystones and downscales | quality: PSNR about 53, 42 and 36 dB; time: `L` one pass 19 ms (one thread), `M` about 0.06 s (4 in parallel), `H` 0.92–1.0 s at 512 × 512 and 2.8–3.2 s at 1080 × 2400 | 64, 1,024, 4,096 | `docs/poc-algorithm.md`, section 16; `2026-12-01-capacity.md`; `2026-12-04-tile-shapes.md`; `2026-12-01-scale-levels.md`; `2026-12-03-lattice-scoring.md` |

Options that lower errors or `unknown` rather than add reads, at a cost in IDs or reads:

| Option | Gain | Cost | Effect on `B` | Source |
|---|---|---|---|---|
| Smoothness rule `T = 88`, with IDs issued under `θ = 10⁻⁴` | unmarked passing trials 19 → 4 (the `t = 2` proxy) and 1 → 0 (`M`); marked trials with a second ID 2 → 0 of 150,000 (`M`) | IDs given up 4.80 · 10⁻³ at `M` and `H`, 4.1 · 10⁻⁵ at `L`; 2 ms per ID at issue; the detector rule alone, with IDs not issued under it, lost one image's reads | none (`a = 1`, 3.2) | `2026-12-04-smooth-packets.md` |
| Screening of the key family (rules W, P, M) | removed 17–19 of 72 synthetic and 2–9 of 42 periodic evaluation image events | excludes 7 pairs, 3 pairs or 1 member of 256 | none | `2026-12-05-key-false-passes.md` |
| A floor `Z_min ≥ 0.1` on passing hypotheses (recomputed from records only) | 2 marked `unknown` and 1 false positive became right decisions or `not_detected` | 7 previously-read trials lost | none proven (it only removes passes) | `2026-12-04-second-passes.md` |
| A registry of issued IDs | not measured | detection needs the registry | lowers `a` only for an issuer independent of the key (3.2) | this note, 3.2 |

**Left out as options, because the records show no gain in reads (refuted or dominated):**

- Content-adaptive masks (variance, edge, luma; removed): at equal SSIM 4,117, 4,107 and 4,109 detections against 4,111 for the uniform embedding, and losses at `L` (`2026-12-04-adaptive-masks.md`).
- Texture masking: reads less with the levels' detector (real images at `M`, 15 conditions: 67 against 87) (`2026-12-04-adaptive-masks.md`).
- Colour-weighted embedding (removed): falsified by its own margin criterion (median `Z_min` ratio 0.25, 0.83 and 0.79) and not ahead of the levels' luma (5,613 against 5,604 at `M`, 2,918 against 2,957 at `H`) (`2026-12-04-colour-weights.md`).
- An estimate of a rectangle's long axis in place of the orientation search: chose wrong in 4–16 % of marked trials and lost up to 30 reads (`2026-12-04-tile-shapes.md`, section A).
- Codes longer than 64 bits in a larger tile: they read less in the model (45 % against 67 %), not measured on images (`2026-12-01-ecc-sync.md`).
- The `highpass` prefilter in place of `wiener`: the uniform embedding at `M` read 43 real-image trials with it against 87 with `wiener` (`2026-12-04-adaptive-masks.md`); `wiener` is in every level.

### 5.2 The preference as an input of the optimizer

**Inputs, split by who answers them.** The *risk* side is fixed by the use: `ε`, the confidence `1 − δ`, the unit of evidence, and the reference conditions on which reads are counted (the conditions the use expects). The *preference* side is one number `λ ∈ [0, 1]`, 0 for accuracy first and 1 for speed first, with optional hard limits on time `T_max` and on evidence trials `n_max`. `λ` never changes an input of the risk side.

**Objective (proposal).** With `R(x)` the read rate of configuration `x` on the reference conditions and `T(x)` its median detection time, both measured, and `R₀`, `T₀` those of a reference configuration (the level as defined):

```
maximize    J_λ(x) = (1 − λ) · (R(x) / R₀ − 1)  −  λ · log₂(T(x) / T₀)
subject to  P1–P7 of section 4, unchanged, and T(x) ≤ T_max
```

The time enters in doublings so that a 4 % slowdown and an 80-fold one are weighed on one scale. Errors are not in the objective: they are the constraints P1 and P2, and `unknown` on a marked trial already counts as not read in `R`.

**Derived: when an option is taken.** For one option alone with relative gain `g` in reads and time factor `f`, `J` rises exactly when `g / log₂ f > w`, with `w = λ / (1 − λ)` the gain the user asks for each doubling of time (`λ = 0`: any gain; `λ = 1`: none). From the table of 5.1:

| Option | `g`, on which set | `f` | `g / log₂ f` |
|---|---|---|---|
| Homography from windows | 0.28 synthetic, 0.12 real, 0.60 periodic keystones | 3–3.6 | 0.15–0.17, 0.06–0.07, 0.32–0.38 |
| Log-polar candidates | 0.0016 (geometric and rotation-and-scale sets) | 1.04–1.07 | 0.016–0.028 |
| Peak voting in the windows | 0.0009 net, with 4 losses | 1.04 | 0.015 |
| Two-stage reader at `H` | 0.031 on real downscales | about 18–20 on unread images | 0.007 |
| Orientation search, scale search at `M` | 0 where the reference conditions have no turn or unknown downscale; from 0 to the untransformed rate where they do | 1.01–1.23; about 80 | 0, or no finite limit |

So the choice depends as much on the reference conditions (the use) as on `λ`: the windows pass `w = 0.1` on the synthetic and periodic keystones and fail it on the real ones. That the gains of several options add is an assumption; the optimizer measures `R` of the combination it returns (section 4, step 5). These rates use gains and times from single records and are not stable to more than their stated ranges.

### 5.3 What the preference may change, and what it may not

| Kept for every `λ` | Why |
|---|---|
| P1, `B ≤ ε` | proven (3.2); an option that pushes `B` above `ε` is not available at that `ε`, whatever `λ` |
| Every hypothesis searched counts in `B` and the p-value; candidates are built without the key or the ID | the proof of `B` needs both |
| A fast reading and then, for images it did not read, a slower one, is the two-stage reader: such an image's bound is the sum of both stages | `2026-12-02-scale-default.md`, section 11 of the spec; so the policy is fixed before the read, or the sum is reported and must meet `ε` |
| P2 as an inequality, its confidence `1 − δ` and the unit of evidence | part of the statement of risk; a measured term without its trials is not shown, whatever `λ` |
| The exact exclusions (`L`'s 102 IDs, certain cross-shape misreads) and the decision rule (two passing IDs give `unknown`) | counted or specified, not preferences |

| May change with `λ` | Limit |
|---|---|
| The optional searches at detection (rows of 5.1) | only within P1; images embedded earlier can be read later with another detector policy (section 16 of the spec) |
| `T_max` and the weight on time | none beyond the user's own limit |
| The evidence trials `n_max` (P7) | an option adds measured terms (`r_maps`, `r_img` under its maps) that must be measured for that configuration; accuracy first may spend more trials on them, but no term is taken as shown without them |
| The shares of `ε` among the measured terms (open point 2) | their sum stays at most `ε` |

The level, and so the quality and the time of the embedded pattern, is chosen when the image is issued; a preference at detection cannot change it. `θ` and `T` follow from `ε` and the capacity (3.3, 3.6), not from `λ`.

**Derived, for choosing `ε` by use.** The expected number of errors over `n` reads is at most `ε · n`; at `ε = 10⁻⁶`, `10⁹` reads of unmarked images allow up to `10³` false positives in expectation. Speed first does not mean a large `ε`: bulk scanning reads the most images.

### 5.4 Examples by use and risk (proposal; values from the records)

| Use and risk | `ε`, `λ` | Embedding | Detector | `B` per image | Measured terms still needed | Detection time (recorded) | Reads |
|---|---|---|---|---|---|---|---|
| Bulk images kept lossless or cropped; speed first | 10⁻⁶, 1 | `L` | `L` only, told the level | 1.5 · 10⁻⁸ | `r_img`, `r_fmt` at `L` (no bound at 10⁻⁶ shown) | one pass 19 ms at 512 × 512, one thread; larger sizes not measured | 39 of 40 untransformed real images; at phone sizes none after JPEG or a resize |
| Bulk images through services that recompress; speed first | 10⁻⁶, 1 | `M` | `M` at `t = 0` (P1 excludes `t = 1`) | 2.4 · 10⁻⁷ | the marked terms at `M`, not shown at 10⁻⁶ (3.3) | about 0.06 s at 512 × 512, 4 in parallel; larger sizes not measured | `M` at `t = 0` not measured; in the 45 cells of `2026-12-01-ecc-sync.md` no correction read about 5 % less than `t = 1` |
| The same at a larger `ε` | 1.6 · 10⁻⁵, 1 | `M` | `M` as defined | 1.55 · 10⁻⁵ | as above | as above | as recorded for `M` |
| Checking edited uploads (rotations, keystones, downscales); balanced | 10⁻⁴, 0.09 (`w = 0.1`) | `H` | `H`; the windows if the synthetic or periodic keystones stand for the use, not if the real ones do (5.2); no log-polar, no two-stage reader (`B` 1.9 · 10⁻⁴ > 10⁻⁴ for unread images) | 6.2 · 10⁻⁵ (4.6 · 10⁻⁵ without the windows) | `r_maps` at `H` (not measured) | 0.92–1.0 s at 512 × 512, 2.8–3.2 s at 1080 × 2400; about 0.28 s without the windows | as recorded for `H` |
| Evidence in a dispute; accuracy first | 10⁻⁶, 0 | `H` | `H` at `t = 0`, with the windows; no orientation search (7.6 · 10⁻⁶), two-stage reader (2.9 · 10⁻⁶) or `K = 3` (1.2 · 10⁻⁶): each exceeds `ε`; the pooled detector at `t = 0` fits (9.7 · 10⁻⁷) when the level is not known; log-polar would be taken (no added hypotheses) but is not in the tree | 9.5 · 10⁻⁷ | all marked terms at 10⁻⁶: about 3.0 · 10⁶ trials with no event, or as many images when the image is the unit (3.5) | about 1.0 s at 512 × 512 (`t = 0` not measured separately) | `H` at `t = 0` not measured |
| Evidence at a larger `ε`, if one is accepted | 10⁻³, 0 | `H` | `H` with the two-stage reader (1.9 · 10⁻⁴); an orientation search at `H` would fit (5.0 · 10⁻⁴) but is not built; the scale search at `M` (1.1 · 10⁻³) does not | 1.9 · 10⁻⁴ | the two-stage terms; one marked `unknown` was seen | unread images 3.5 s at 512 × 512, 11.5 s at 1080 × 2400 (one thread) | real downscales 371 of 400 |

The accuracy-first row at `ε = 10⁻⁶` shows the main consequence: under a strict `ε` the proven term leaves no room for wider searches, so accuracy there comes from the embedding (`H`) and from the evidence trials, not from the detector's search.

## 6. A Lean model (design only)

No Lean project was made. The split below keeps general facts in a library that does not know about watermarks, for example a standard library next to Evident (`evident-std`), and rakkan's facts in a model of its own.

**General part.**

| Proposition | Statement | Notes |
|---|---|---|
| finite union bound | `P(⋃_{i ∈ s} E_i) ≤ Σ_{i ∈ s} P(E_i)` on a finite probability space | weights in `ℚ` avoid measure theory |
| translation invariance | on a finite group `G` with uniform `g`, `w + g` is uniform for every fixed `w`; hence `P_g(w + g ∈ S) = \|S\| / \|G\|` | instantiate `G = (Fin 64 → Bool, xor)` |
| key-average bound | for any family `(w_h)_{h < H}` and any `S`, `E_g[#{h : w_h + g ∈ S}] = H · \|S\| / \|G\|`, so `P_g(∃ h, w_h + g ∈ S) ≤ H · \|S\| / \|G\|`; also with `w` drawn from any distribution independent of `g` | the content of `B`; no independence between hypotheses needed |
| search stopped by a budget (added 2026-12-05, section 7.1) | for an order `h_1, h_2, …` of the hypotheses fixed without `g`, a cap `K` that does not depend on `g`, and any stopping index `τ ≤ K` (which may depend on `g`, on the reads and on time): `P_g(∃ i ≤ τ, w_{h_i} + g ∈ S) ≤ min(K, H) · \|S\| / \|G\|`; with `K` a function of side information `u` independent of `g`, the bound is `E[min(K, H)] · \|S\| / \|G\|` | the event lies inside the one for the first `K` hypotheses, then the key-average bound (conditioned on `u`); no Wald argument is needed or used |
| Markov for counts | `X : Ω → ℕ` gives `P(X ≥ 1) ≤ E[X]`; and `P(f > m · E f) ≤ 1/m` for `f ≥ 0` | used for risk and for one random key |
| budget sum and mixture | `(∀ i, x_i ≤ b_i) → Σ b_i ≤ ε → Σ x_i ≤ ε`; `π a + (1 − π) b ≤ max a b` | arithmetic |
| bounded-distance decoding | for a code of minimum distance `d` and a decoder of radius `t` with `2t < d`: within `t` the sent word is decoded, and for `t < w ≤ d − 1 − t` no codeword is decoded | guarantee 1 in general form |
| ball volume | `\|{y : dist x y ≤ t}\| = Σ_{i ≤ t} C(n, i)` | `V_t` |
| zero-event confidence | `(1 − p)ⁿ ≤ δ` when `n p ≥ ln(1/δ)`; a version without real logarithms: `(1 − p)ⁿ ≤ 2^{−⌊n p⌋}` for `0 ≤ p ≤ 1` | the rational version costs `log₂(1/δ)` instead of `ln(1/δ)` (4.32 against 3.00 at 95 %) |
| Clopper–Pearson coverage | `P_p(Bin(n, p) ≤ k)` is antitone in `p` (by a monotone coupling of Bernoulli variables), so the set `{p : P_p(Bin(n,p) ≤ k_obs) > δ}` covers the true `p` with probability `≥ 1 − δ` | the general case `k ≥ 1` |
| unit change | an event indicator per trial is at most the indicator per cluster; so a bound on clusters bounds trials | the image as the unit |

**General part: the open multi-axis model (added after the decision on point 11).** A model that knows nothing about watermarks, so that new axes need no new proofs of the old ones.

| Proposition | Statement | Notes |
|---|---|---|
| axes | an index type `A` (open: a new axis is a new index), and for each configuration `x` a value `v_a(x) ∈ ℚ` per axis, oriented so that smaller is better | error terms, time (`log₂` of the factor), lost capacity, `1 − SSIM`, … |
| hard and soft axes | a subset `A_hard ⊆ A` with bounds `b_a`; the feasible set `F = {x : ∀ a ∈ A_hard, v_a(x) ≤ b_a}` | the proven `ε` terms are always in `A_hard`, whatever the user gives |
| user input | per soft axis either a bound `b_a`, a weight `w_a ≥ 0`, or a rank `r_a` (priority order) | a named preset is one such tuple |
| weighted choice | `x* ∈ argmin_{x ∈ F} Σ_a w_a v_a(x)`; any minimizer is Pareto-optimal in `F` when all `w_a > 0` | weighted sum; the trade-off of 5.2 is the two-axis case |
| priority choice | lexicographic minimum over `F` in the order of `r_a`; it is Pareto-optimal in `F` | no weights needed |
| soundness of the output | `x* ∈ F`, so every hard bound holds for the output, for every choice of weights or ranks | the statement the certificate needs; it does not depend on the soft axes |
| monotone pruning | if `v_a` is monotone in a parameter on a chain, the feasible part of the chain is an interval, found by bisection | used for `θ` and for the search width |

**Rakkan part.**

| Proposition | Statement | Notes |
|---|---|---|
| packet and syndrome | `packet`, `s`, `s_lin`; `s(a ⊕ b) = s(a) ⊕ s_lin(b)` | linear algebra over GF(2); the CRC and parity as polynomials |
| `N_t` | the syndromes of patterns of weight `≤ t` are distinct and number 1, 65, 2,081 for `t = 0, 1, 2` | small enough to decide |
| minimum distance 8 | no nonzero pattern of weight `≤ 7` has `s_lin = 0` | about 7 · 10⁸ patterns: too large for kernel reduction; needs a certificate (for example: all weight-≤3 syndromes distinct from all weight-≤4 syndromes, 43,745 against 679,121 values) or `native_decide`, which adds trust |
| hypothesis count | `H = S · (1 + n + h) · 64c²` with `n ≤ K`, `h ≤ 1` | from a model of the search |
| key blindness | the content words `w_h` are a function of the image only | a statement about a model of the detector; that the Rust code refines the model is outside the proof |
| `B` per policy | the general key-average bound instantiated with the above; `B ≤ ε` checked for the policy's numbers | the proven term of the certificate |
| key family | chips are GF(2)-linear in the seed; the family is `seed₀ ⊕ span(d_0 … d_7)`; the 255 differences are at least 8 apart on an aligned tile | the distance needs the same kind of certificate as the code's |
| exact exclusions | `L`'s 102 IDs, the smoothness counts | enumerations over 2³²; better left to the Rust tests, or checked from a certificate |

**Left out of Lean on purpose:** `κ`, `m(θ)` (a sample), read rates, image distributions, and every measured term. The certificate carries them as hypotheses of the final inequality, so the Lean statement reads "if the measured terms are below their `Û`, the total is below `ε`".

## 7. Added after the decisions of 2026-12-05

It was decided on 2026-12-05 that a first stage which finds nothing gives `not_detected` by default, that a user may stop the search by time or by number of attempts, and that the split of signal power among the mark's components is to be modelled and optimized (`2026-12-05-prestage-detection.md`, "Decisions"). This section adds both to the model of sections 3, 4 and 6. Nothing was measured or built. Tags as in "How to read this note"; **Model** marks a statement under a stated noise model.

### 7.1 A search budget as an axis

**The budget.** A user may give one or more of: a number of hypotheses `K_hyp` (decoded (format, hypothesis) pairs), a number of attempts `K_att` (larger units with a counted size each, for example scale factors, maps or formats, attempt `j` holding `H_j` hypotheses), and a time `T_max`, also as a signal raised from outside while the search runs. The search decodes the hypotheses in an order `h_1, h_2, …` and stops at the first of: the end of the list, the budget, or the signal. `H_used` is the number of hypotheses decoded before it stopped.

**What can be proven, and in which unit (Proven, from 3.2 and the selection lemma of `2026-12-05-prestage-detection.md`, section 2).**

- **A stop never raises the bound.** Whatever the stopping rule, the hypotheses decoded are a prefix of the full order, so the event "some decoded hypothesis passes" lies inside the event for the full list, and `P ≤ B` with `B` of 3.2. This holds even when the stop depends on the key, on the reads or on time.
- **A cap lowers it.** If the order is fixed without the ID's key (from the image, or from a stage that does not depend on that key), and the stop happens at or before a cap `K` that is fixed before the read and does not depend on the key, then on an unmarked image

  ```
  P(an ID is output) ≤ min(K, H) · N_t · a · 2⁻³²        (one format)
  B_K = Σ over the first K (format, hypothesis) pairs of N_{t_f} · a_f · 2⁻³²  ≤  K · max_f (N_{t_f} a_f) · 2⁻³²     (several)
  ```

  `K = K_hyp`, or for an attempt budget the sum of the `H_j` of the first `K_att` attempts. If the cap depends on the image or on other key-independent material, the bound is the expectation of `min(K, H)` over them (conditioning, as in the lemma).
- **`H_used` itself is not the proven quantity.** When the stop depends on what was read (for example, stop at the first pass), the expected `H_used` does not bound the probability: given earlier reads the key is no longer uniform, so the later hypotheses are not fair coins given the past. The bound is in the cap `K`, not in the realized count. A detector may report `H_used` for information.
- **A time budget is not a proof in itself.** The hypotheses that fit in `T_max` depend on the machine, its load and the image size, and may depend on the key through the decoder's running time. So a time budget alone keeps the bound of the full list. To have a proven term, the detector converts the time into a cap before the read, `K = ⌊T_max / t_h⌋` with `t_h` a time per hypothesis measured on that machine, and then stops at `min(K, signal)`: the bound is `B_K`, and whether the search finishes within `T_max` is a measured property (the time is the soft axis, the cap the hard one).
- **The order matters for reads, not for the bound.** Any order fixed without the ID's key gives the same `B_K`; an order that puts the likely hypotheses first (the identity map, the lattice stage's first map, the chip-grid offset of `2026-12-05-prestage-detection.md`, 3.2) reads more within the same `K`, which is measured. An order by a partial decode with the ID's key breaks the precondition, and then only `B` of the full list holds.

**Marked trials (Derived).** A wrong ID still needs another ID to pass among the decoded hypotheses, so `P(wrong ID | marked) ≤ r(x)` restricted to the prefix, at most today's `r(x)` of 3.3. A stop can, however, turn what the full search would have called `unknown` (two IDs pass) into a wrong ID (only the other ID was reached before the stop). Under decision 1 of the decision list only wrong IDs count, and that event is inside "another ID passes", which `r(x)` bounds; the bound holds, but the share of second passes that end as wrong IDs is not bounded below by the full search's `unknown`. With the exact certain collisions excluded from issue (decision 4), that part of `r(x)` is zero.

**The decision when stopped (Proposal).** A stopped search that found no pass outputs `not_detected`, with the stop reported (the budget used, `H_used`, and whether the list was finished), so that a user can tell "not found in the full list" from "not found before the stop". A stopped search that found one ID outputs it with the same report; whether such an output should be marked as provisional is left open.

**As an axis (Proposal).** In the multi-axis model of section 6 the budget gives a hard, counted axis `K` (it enters `B_K ≤ ε`) and a soft, measured axis, the time. Under decision 2 the default is `K = C`, the first stage's candidates, with no fallback; a larger `K` chosen by the user is an explicit wider search, and its bound is `B_K`, stated with the output.

### 7.2 The split of signal power as variables

**Variables.** Let a tile carry up to three superposed components: a synchronization signal (share `ρ_s`), a format field (share `ρ_f`) and the ID (share `ρ_id`), with `ρ_s + ρ_f + ρ_id = 1`, all `≥ 0`, of a total power `P` per chip (the squared amplitude, `A²` today with `ρ_id = 1`). (`ρ` here is a power share, not the read rate written `ρ` in 3.1 and 3.5; the read rate is `R` below.) Also: `k` the candidates the first stage keeps, `t` the radius, `n_f` the coded bits of the field, `M_s` the alternatives the synchronization stage compares (phases × orientations × maps, × formats if the pattern itself names the format).

**Model (an assumption, not measured).** The components have independent signs and the detector subtracts a component once it has found it (it knows the chips: public or from the second key), so they do not bias each other; the noise per chip block is Gaussian, independent and of equal variance, and the same at every share. Let `z₀` be the statistic of one ID bit at `ρ_id = 1` for a given image and condition. Then

```
z_id = z₀ · √ρ_id                       (one ID bit; "z ∝ √(1 − ρ)" when the other shares total ρ)
z_s  = z₀ · 8 · √ρ_s                    (the pattern's correlation pools the 64 positions)
z_f  = z₀ · √(ρ_f · 64 / n_f)           (each field bit repeated 64 / n_f times as often per tile)
```

Without subtraction, a synchronization tile with the ID's period adds a fixed `±√(ρ_s P)` to every position's mean, which shifts the ID bits' margins instead of adding noise; the model does not cover that case.

**Problem (Proposal).**

```
choose      ρ_s, ρ_f, ρ_id ≥ 0 with sum 1;  P;  k;  t
subject to  B = k · N_t · a · 2⁻³² ≤ ε          (P1, proven; does not involve ρ or P)
            Q(P) ≥ Q_min                         (P4, quality; measured, e.g. PSNR)
            R(ρ, P, k, t) ≥ R_min                (read rate on the reference conditions; measured)
            the measured marked terms of P2 at this (ρ, P, k, t)
optimize    the soft axes of section 6 (reads first, or weights with time and capacity)
with        R = (1 − π_s(z_s, k, M_s)) · (1 − π_f(z_f)) · R_id(z_id, t)       (model; each factor measured)
```

**What follows under the model (Derived).**

- **The proven term does not depend on `ρ` or `P`.** It depends on `k` and `t` only (the selection lemma needs key independence and no fallback, not a strong stage). So `ε` picks the feasible `(k, t)`: `k · N_t ≤ ε · 2³² / a` (4,295 at `ε = 10⁻⁶`, `a = 1`), and the split then serves reads alone. The link between the two is that a strong first stage makes a small `k` cheap in reads, and a small `k` admits a larger `t` (at `k = 1`, `t = 2` fits; `t = 3` does not), which reads more at the same `z_id`.
- **The quality constraint is active.** Every `z` rises with `P`, so `R` rises with `P` and the optimum uses `P = P_max(Q_min)`.
- **The stage needs only enough power not to be the limit.** If a stage is found when its statistic exceeds the largest of `M_s` noise values by a margin `m` (approximately `√(2 ln M_s) + m`) and the ID is read when `z_id ≥ z_t`, the stage never limits a read that the ID would allow when `ρ_s / ρ_id ≥ r_s = ((√(2 ln M_s) + m) / (8 z_t))²`, and likewise `ρ_f / ρ_id ≥ r_f = (n_f / 64) · (z_f* / z_t)²` for a field read at `z_f ≥ z_f*`. Beyond that, more share only lowers `z_id`, so the optimum in this threshold model is `ρ_id = 1 / (1 + r_s + r_f)`. With smooth miss curves the optimum is where the marginal reads of a share are equal across components, which has to be computed from measured curves.
- **Examples (Model; `z_t = 2`, `m = 1`, as in 3.3 of the prestage note).** Synchronization over `M_s = 1,024 · 8` (phases at `c = 4` and 8 orientations): `√(2 ln M_s) = 4.24`, `r_s = 0.107`, `ρ_s = 0.097`, a loss of 0.44 dB on the ID. A pattern that also names one of 768 formats (`M_s = 1,024 · 8 · 768`): `√(2 ln M_s) = 5.60`, `r_s = 0.170`, `ρ_s = 0.145`, 0.68 dB, and no separate field (`ρ_f = 0`). A separate field of `n_f = 18` coded bits with `z_f* = z_t` would need `r_f = 0.28`; a field code that corrects a larger fraction of its bits than the packet's 1 of 64 has `z_f* < z_t`, but none was designed, so no value is given. These values rest on the approximation for the largest noise value, which treats the alternatives as independent; they are not.

**Only a measurement can tell.** `R_id` at a share `ρ_id < 1` at equal quality (whether `z ∝ √ρ` holds on images, with content, JPEG and periodic textures); `π_s` and `π_f` against their shares and `k`; whether subtraction of a found component restores the ID's margin; and `Q(P)` for superposed components (at `L`, `A = 1`, a split needs the dithered amplitudes of section 10 of the specification).

**In Lean.** Nothing of 7.2 beyond what section 6 already lists: the proven term is the key-average bound with the selection; the Gaussian model and the read rates are measured terms that the certificate carries as hypotheses.

## Hypotheses and false positives

No hypothesis was added and nothing was searched. The levels keep `L` 64, `M` 1,024 and `H` 4,096 hypotheses, `N_t` 1, 65, 65, and the bounds of section 16.

## What was not measured

- No image was read; every number on images comes from the records named in section 2.
- `κ` outside the band at `M`, 270 × 600; `r_maps` at `H`; `r_img` beyond the natural runs; `r_aligned` apart from the other terms.
- The risk distribution below `θ = 10⁻⁵`, which the worst-case reading of 3.3 at `ε = 10⁻⁶` would need.
- The read rates of `M` and `H` at `t = 0` with the rest of their search, which 3.2 points to.
- The cross-format risks `risk_{f→f'}` for the pools an optimizer would choose.
- Whether the optimizer's monotonicity assumptions hold; the optimizer was not built.
- For section 5: the reads and times of `M` and `H` at `t = 0`; the time of radius 1 against 0; `K = 3`; an orientation search at `H`; detection times of `L` and `M` above 512 × 512; whether the gains of several options add; the times of 5.1 come from different records and loads and were not measured side by side.

## Open points

1. **What counts against `ε`.** Only outputs of a wrong ID and false positives, or also `unknown` caused by another ID (as the earlier records counted)? The second is conservative; the first allows larger `θ`.
2. **The shares of `ε`** among the marked terms, and whether to choose them by the minimum-trials rule of 3.5.
3. **Radius 1 at `M` and `H` under a strict `ε`.** At `ε = 10⁻⁶` they exceed the proven term 15 and 62 times. Options: radius 0 (fewer reads, not measured), a registry of issued IDs (needs the registry at detection), or a larger `ε` for those levels (`ε ≥ 1.55 · 10⁻⁵` and `6.2 · 10⁻⁵`).
4. **Worst case per ID or average over issued IDs** for `θ` (3.3). The worst case at `ε = 10⁻⁶` gives up at least 9 % of the IDs at `M` under `κ = 1`, how many more is not computed.
5. **Which `κ` to use.** The band at `M` gives one event (point 0.1, upper bound 0.47) for one band, level and size; at `H` the model underestimates. Using `κ̂ < 1` makes `θ` rest on a measurement in each issued risk bin.
6. **The unit of evidence.** By image (valid without independence between conditions, up to 15 times more trials) or by trial (cheaper, assumes independence). By image, the extension of `2026-12-05-theta-relax.md` does not meet `U = 10⁻³`.
7. **The confidence `1 − δ`** and how it is split among the measured terms.
8. **Whether a guarantee per key is wanted.** Proven only for a key drawn at random (Markov, `B ≤ β ε`); for the fixed family it is measured only.
9. **Whether to build the optimizer or the Lean model**, and where the general part lives.
10. **A patent check** before any issuing or detection rule here becomes part of the method; this note does not touch it.
11. **Whether to offer a speed–accuracy preference at all, and in what form:** a number `λ` (or `w`, the gain asked per doubling of time) or a few named presets; and whether the reference `R₀`, `T₀` is the level as defined.
12. **Which reference conditions stand for each use.** An option's gain is zero or large depending on them (5.2), so they decide the choice as much as `λ`.
13. **Whether the rule "no previously-read trial lost", used to adopt a change into a level, also binds options chosen by a preference.** Peak voting in the windows reads 13 more net but loses 4.
14. **Whether removed options (log-polar candidates, voting in the windows) should come back as options** for the accuracy-first end; that is code work and needs new measurement.
15. **Whether a user may read fast first and slower only on what was not read.** It is the two-stage reader, and the bound of every image it does not read is the sum of both stages (5.3).
16. **Who sets `ε` per use, and its values,** given that bulk scanning, not only evidence, needs a small `ε` (5.3).

## Decision list (short form of the open points, with a recommendation)

**Decision, 2026-12-05:** points 1–10 and 12–16 as recommended. Point 11 is replaced by a numeric model (below); named presets are kept only as examples of its inputs.

One line per open point above: the choice, the recommended answer, and why. Recommendations are proposals, not decisions. `ε` is the accepted error rate per trial; `θ` the risk above which an ID is not issued; `κ` the factor between the risk model and measurement; `t` the number of bit errors corrected.

1. Count `unknown` against `ε`, or only wrong IDs and false positives? — **Only wrong IDs and false positives;** `unknown` gives no wrong answer, so report it as a read rate instead.
2. How to split `ε` among the marked terms? — **By the minimum-trials rule of 3.5;** it is computed, not chosen, and makes the evidence cheapest.
3. `t = 1` at `M` and `H` exceeds `ε = 10⁻⁶`: radius 0, a registry of issued IDs, or a larger `ε` for those levels? — **A larger `ε` per level (state each level's proven `ε`), and `t = 0` only for uses that need `10⁻⁶`;** radius 0 is not measured and a registry needs new infrastructure.
4. `θ` from the worst ID or the average over issued IDs? — **The average, with the upper bound of `κ`;** the worst case gives up at least 9 % of the IDs at `M`, and `ε` is a rate per trial anyway.
5. Which `κ`? — **The one-sided upper bound where measured, `κ = 1` elsewhere;** the point estimate rests on one event.
6. Count evidence by image or by trial? — **By image;** it needs no independence between the conditions of one image, which the records show does not hold.
7. Confidence level? — **95 %, split equally among the measured terms;** the usual level, and the split is simple to check.
8. A guarantee per key? — **No proof per key; screen the family's members by measurement before assigning them;** a proof exists only for a random key.
9. Build the optimizer or the Lean model now? — **The Lean model of the general part first, the optimizer after points 1–6 are decided;** the proofs carry over, the optimizer depends on those answers.
10. Patent check? — **Yes, before any rule here becomes part of the method;** mathematics does not answer it.
11. Offer a speed–accuracy choice, and in what form? — **Decided otherwise than recommended: no named presets as the interface. A numeric model with an open set of axes (each error term of `ε`, time, capacity, image quality, and axes added later); the user gives a bound and a weight, or a priority order, per axis; the optimizer keeps the proven `ε` terms as hard constraints and solves the rest. Named presets remain only as example inputs.** The model joins the general part of the Lean design (section 6).
12. Which reference conditions per use? — **A fixed, recorded condition set per preset;** a gain depends on the conditions as much as on `λ`.
13. Does "no previously-read trial lost" bind options chosen by a preference? — **It binds the levels; an opt-in option may lose reads if the net gain and the losses are reported;** the user then chooses knowingly.
14. Bring removed options back for the accuracy end? — **Not now; only after points 1–6,** since it needs code and new measurement.
15. Read fast first and slowly only what was not read? — **Yes, with the bound taken as the sum of both stages;** level `H` already works this way.
16. Who sets `ε` per use? — **The project sets the `ε` of each preset; a user may choose a stricter one, not a looser one;** bulk scanning needs a small `ε` too.

## Default level `L` unchanged

Only this file was added; section 5 was added later the same day from the records, without reading any image, and section 7 and the row "search stopped by a budget" of section 6 after the decisions of the same day, without reading any image or computing anything beyond the stated arithmetic. No code, test, format, level or default changed. `rakkan-phases smooth` (an existing research binary, 9 s) was rerun to settle the count of smooth packets in section 2. `bash check.sh quick` passed (118 tests, the 4 slow ones skipped); `check.sh full` and the digest comparison were not run, since no code changed.
