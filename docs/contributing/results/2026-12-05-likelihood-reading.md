# Reading the most likely ID: what the detector already does, what it could gain, and what it costs in false positives (2026-12-05)

**Summary. A design note, not a measurement: no image was read and nothing in the code, the formats or the default changed. The question was whether reading the watermark as a probability distribution over IDs, and returning the most likely one, would read more marks. (1) Much of this is already done. Every bit's statistic `z_k` already pools all tiles of a hypothesis (the mean correlation over tiles divided by its standard error). Under a Gaussian noise model this is the sufficient statistic, so a vote between IDs decoded tile by tile would read less, not more. Within one hypothesis, the decoder already takes the most likely error pattern, but only among patterns of at most `t` bits (0 at `L`, 1 at `M` and `H`). What it does not do is accept other likely error patterns, combine hypotheses, or choose between two passing IDs (it returns `unknown`). (2) The room for gain is small on the recorded sets. In the level runs, the marked trials that went unread at `M` and `H` are mostly resizes without the original size, where no searched hypothesis is aligned with the mark. Changing how a hypothesis is read cannot recover them. What remains is 1 of 1,500 synthetic trials at `M`, 64 of 600 real trials at `M` and 13 of 600 real trials at `H`. For any reader that accepts error patterns of at most 3 bits, the earlier radius-3 run is an exact upper bound. On real images (`c = 4`, luma, `wiener`, 1,800 trials) it bounds the reads at 1,358, against 1,275 at radius 1 and 1,204 at radius 0. At `c = 1` (blue, `wiener`, as in `L`) the bound allows at most 1 more read than radius 0. (3) The false-positive side must be paid for by a count. Each hypothesis has an accepted set of error patterns. As long as that set is chosen from the magnitudes `|z_k|` alone, it does not depend on the key, because the magnitudes do not. The key-averaged fair-coin bound then stays `Σ_h |E_h| · 2⁻³²`, as it is today with `|E_h| = N_t` (derived here). Taking the most likely ID among all 2³² without a threshold accepts every word, so its bound is 1. With a cost threshold, the bound is the number of patterns under the threshold. A threshold on the posterior probability reduces to a cost threshold, so it has the same bound. A margin between the best and the second ID can only shrink the accepted set, so it adds no bound of its own. In a format's variables (section 3.0), the bound is `Σ_f H_f · N_f · a_f · 2^(−r_f)`, where `r` is the number of check bits, `N` the accepted error patterns per hypothesis (`V(n, t)` for a radius `t`) and `a` the share of accepted IDs. Comparing `C` candidates multiplies the count by `C`. The margin that keeps a wrong ID at the aligned hypothesis below a share of `ε` follows from the code's weight distribution `A_δ` and the weakest signal `μ_min` claimed (a model, not a proof). At an equal bound, the reader that accepts the `N` patterns cheapest in `Σ |z_k|` is the most likely to read under the Gaussian model. At `ε = 10⁻⁶` this allows `N = 4` at `M`, `N = 1` (no change) at `H` and `N = 65` at `L`. The price is the guarantee for wrong bits at fixed positions. A reader that spends its budget on weak bits no longer guarantees a read with any 1 wrong bit at `M`. It is also expected to raise the off-phase second passes that `θ` exists to avoid, by up to about 2 to 4 times at phases with weak positions (model, not measured). (4) A small experiment is planned, not run. It adds a detector option that is off by default and in no level, and compares radius 0, radius 1 and the cheapest-`N` reader at `N = 4` and 65 on new images. It needs about 45 core-minutes in total, split into runs of under 30 minutes. Whether to build it is an open decision.**

## Question

If the detector finds several candidate patterns in an image, could it look at the probability distribution of the likely IDs and return the most likely one, and would that raise the read rate? This note answers from the code and the records. It covers what the detector already does and what a reader based on likelihood or posterior probability could add. It also derives what such a reader does to the error budget `ε` of `2026-12-05-error-budget.md` and separates what the records show from what would have to be measured. Last, it plans a small experiment.

Tags as in `2026-12-05-error-budget.md`: **Recorded** (a number from an earlier record, with its source), **Proven** or **Derived** (a short argument given here; nothing is machine-checked), **Model** (a statement under a stated noise model), **Proposal** and **Not checked**.

## 1. What the detector does today (from the code)

All of this is in `crates/rakkan-detect/src/lib.rs` and `level.rs` and in `docs/poc-algorithm.md`, sections 6, 14, 15 and 16.

| Step | What it does | Is it a likelihood reading? |
|---|---|---|
| Per bit, within one hypothesis (`decode_phase`) | `c_k` is the key's sign times the mean over all `n` tiles of the residual at position `k`, `σ_k` is the standard error of that mean, and `z_k = c_k / σ_k`. The read bit is the sign of `z_k`. | **Yes, for the tiles.** If each tile's residual is the signal plus independent Gaussian noise of the same variance, the mean over tiles is the sufficient statistic for the bit, and `z_k` is its normalized log-likelihood ratio up to a constant (Model). The `wiener` prefilter divides by the local variance, so noisy areas weigh less. This is an approximate noise weighting, not a fitted model. |
| Per hypothesis, check and correction (`Decoder::decode`) | The 32-bit syndrome is computed. The read word passes if some error pattern of at most `t` bits cancels the syndrome. Among those patterns, the decoder takes the one with the smallest `Σ_{k ∈ e} |z_k|`, rejects a tie, and returns the corrected packet's ID. | **Yes, but within the radius only.** With Gaussian `z_k` of equal variance, the cheapest pattern is the most likely one (section 14, step 3). With the parity code (distance 8), patterns of at most 3 bits have distinct syndromes, so at `t ≤ 3` at most one matches and the soft decision has nothing to choose. A word with more than `t` wrong bits is rejected even if they are its weakest bits. |
| Strength (`Passing::z_min`) | `Z_min` is the smallest `|z_k|` over the unflipped bits. | It is recorded but not used to choose: `τ = 0` at every level. |
| Hypotheses | `L` searches the 64 phases. `M` searches the `(8c)² = 1,024` phases and sub-chip offsets. `H` searches the same phases under the identity, under up to `K = 2` maps estimated from the tile lattice, and under one homography from windows, for at most 4,096 hypotheses. | **Union, not likelihood.** Each hypothesis is decoded independently and none of their statistics are combined. The maps are estimated without the key or the ID (section 15). |
| Peak voting (`Sync::vote`, `vote_bases`) | Local maxima of the autocorrelation vote for tile lattices. | It votes on geometry, not on IDs, and does not look at the key. It only proposes maps to search. |
| Two-stage reading (`--scale-fallback`, an option in no level) | A second search under scale factors runs only if the first stage found no pass. | A search policy. The image's bound is the sum of both stages (section 16). |
| Decision (`Detection::decide`) | `detected(id)` if at least one hypothesis passes, all passes give the same ID, and the best `Z_min ≥ τ`. `unknown` if nothing is decodable, two passes give different IDs, or the best `Z_min < τ`. `not_detected` if nothing passes and something was decodable. | **No choice between IDs.** A second passing ID makes the result `unknown`, however weak the second pass is. |
| p-value (`Detection::p_value`) | `Σ N_t · 2⁻³²` over decodable hypotheses (plus a syndrome-weight tail when nothing passes). | It does not use `z_k`. |
| `θ` (issuer) and `T` (`Detection::drop_smooth`, an option) | The issuer avoids IDs whose off-phase risk under the `t = 1` decoder is at least `θ`. `T` removes passes of packets whose sign pattern `b ⊕ g` has smoothness of at least `T`, and the issuer never issues those IDs. | Both act after decoding or before issue. Neither changes the hypotheses or the fair-coin bound (`2026-12-05-error-budget.md`, 3.2 and 3.6). |

**Why a vote between IDs decoded tile by tile would read less (Model).** One hypothesis at `M` on a 270 × 600 image has 8 × 18 = 144 whole 32-pixel tiles. In one tile alone, a bit's `|z|` is about `1/√144 = 1/12` of the pooled value. The embedded ID's best `Z_min` in the recorded second-pass events was 7 to 9.5 (`2026-12-04-second-passes.md`), so the weakest bit of one tile would have `|z|` of about 0.6 to 0.8. Under the Gaussian model that bit is wrong in about 21 % to 27 % of tiles. With several such bits, most single tiles would not decode at all. Summing over tiles before deciding, as the detector does, is the better reading under this model.

## 2. A likelihood reading (Proposal), and what it could gain

### 2.1 Candidate rules

The notation is as follows. At hypothesis `h`, `r` is the read word and `a_k = |z_k|`. For an error pattern `e`, `cost(e) = Σ_{k ∈ e} a_k`. Under the Gaussian model with equal mean `|z|` per bit, `P(e) ∝ exp(−2μ · cost(e))`, so the patterns are ranked by `cost` whatever `μ` is (Model).

- **R0 (today).** Accept if some pattern of weight at most `t` cancels the syndrome. The accepted set is all weight-`≤ t` patterns, so `|E| = N_t` (1 or 65).
- **R1, the cheapest `N`.** Rank the patterns of weight at most 3 by `cost`, keep the `N` cheapest (always including the empty pattern), and accept if one of them cancels the syndrome. Since `d = 8`, these patterns have distinct syndromes, so at most one matches and no tie between packets occurs. `|E| = N`, and `N` is fixed before the read.
- **R2, a cost threshold over all IDs (maximum likelihood with a floor).** Return the packet with the smallest `cost(r ⊕ p)` if that cost is at most `D`. `D` can depend on `a` only, for example "the posterior of the best packet, against a no-mark model, is at least `1 − α`", which reduces to a threshold on `cost` given `Σ a_k`. Here `|E| = #{e : cost(e) ≤ D}`. At a fixed `|E|`, R2 equals R1 up to patterns of weight 4 and more.
- **R3, a margin.** Under any rule, accept only if the second-cheapest packet's cost exceeds the best one's by at least `M`. Today's tie rejection is `M > 0`.
- **R4, choosing between passing IDs.** Where today's rule says `unknown` because two IDs pass, return the ID with the largest pooled evidence (for example the largest `Z_min`, or the sum over its passing hypotheses) if it wins by a margin.
- **R5, combining hypotheses.** Sum `cost_h(p)` over a group `G` of hypotheses that read the same tile positions, and decide once per group.

### 2.2 What the records allow us to infer about reads

**Unread trials that a reading rule cannot recover (Recorded, `2026-12-01-levels.md`, 15 standard conditions).** A rule from 2.1 changes how a searched hypothesis is read. It does not add hypotheses, so a trial without an aligned hypothesis stays unread.

| Level, set | Read / marked trials | Unread | Of these, resizes without the original size (no aligned hypothesis) | Left for a reading rule |
|---|---|---|---|---|
| `L`, real | 113 / 600 | 487 | 80 | 407, of which 400 are JPEG and restored resizes, which `L` reads at no radius (below), and 7 are untransformed or cropped |
| `L`, synthetic | 300 / 1,500 | 1,200 | 200 | 1,000 JPEG and restored resizes |
| `M`, real | 456 / 600 | 144 | 80 | 64 (crop to 50 %: 15, JPEG 50: 12, the rest 1 to 7 per condition) |
| `M`, synthetic | 1,299 / 1,500 | 201 | 200 | 1 |
| `H`, real | 507 / 600 | 93 | 80 | 13 (crops) |
| `H`, synthetic | 1,300 / 1,500 | 200 | 200 | 0 |

Since 2026-12-02, `H` reads those resizes through its wider scale range (`2026-12-02-scale-default.md`). That came from adding maps, not from reading hypotheses differently.

**An exact upper bound for R1 from the radius-3 runs (Derived from Recorded counts).** For every hypothesis, R1's accepted set (patterns of weight ≤ 3) is a subset of the `t = 3` decoder's. So on the same images, conditions and IDs, R1 reads the embedded ID only in trials where the `t = 3` decoder passed it at some hypothesis. Each such trial ended as the right ID or as `unknown`, never as a wrong ID, because the embedded ID passed. So R1's reads are at most `right(t = 3) + unknown(t = 3)`, whatever `N`. This also holds for R4 on top of R1.

| Configuration (`2026-12-01-ecc-sync.md`, 45 cells: 15 conditions × `A` = 1, 2, 4) | `t = 0` | `t = 1` | `t = 2` | `t = 3` (right + `unknown`) | Bound for R1 |
|---|---|---|---|---|---|
| Real, 40 images, `c = 4`, luma, `wiener` (1,800 trials) | 1,204 | 1,275 | 1,335 | 1,329 + 29 | **≤ 1,358** (≤ +83 over `t = 1`, ≤ +154 over `t = 0`) |
| Synthetic, 100 images, `c = 4`, luma, `wiener` (4,500 trials) | 3,697 | 3,731 | 3,756 | 3,718 + 52 | **≤ 3,770** (≤ +39 over `t = 1`) |
| Real and synthetic, `c = 1`, blue, `wiener` (as `L`) | 900 untransformed or cropped (all) | | | correction adds at most 1 | **≤ +1**; JPEG and resizes stay at 0 |

The gains from `t = 1` to `t = 2` (+60 real, +25 synthetic) are near the bound. So most trials that a larger radius recovers are recovered already at 2 bits. Whether those 2 bits are the two weakest, which is the case R1 is designed for, is not recorded: the records keep neither `z_k` nor the flipped positions per trial (**Not checked**). The bound is the most R1 can read. The least is what `t = 0` reads if `N` is small. Where in this range R1 lands has to be measured.

**R4 (choosing between passing IDs) (Recorded).** At `M`, 2 of 150,000 marked trials were `unknown` in the large run, and 6 in the capacity runs. In all of them, the embedded ID's best `Z_min` was 7 to 9.5 and the other ID's was 0.035 to 0.070 (`2026-12-04-second-passes.md`). The event at 512 × 512 had a second ID with `Z_min` 3.7, 1.9 and 0.38 (`2026-12-04-risky-ids.md`). So a rule that picks the larger `Z_min` would have output the right ID in the recorded `M` events. That gains about 1 read in 10⁵ trials. Its risk is a wrong ID where today there is a refusal (section 3.3). The `Z_min` floor of `2026-12-04-second-passes.md` is a different rule: it removes every weak pass, including the only pass of a read, and it lost 7 reads.

**R5 (combining hypotheses) (Derived, qualitative).** Hypotheses that pass for the embedded ID (6 to 9 per trial in the recorded events) are neighbouring sub-chip offsets and maps. They read mostly the same pixels, so their statistics are strongly correlated and summing them adds little independent evidence. Off-phase hypotheses read a different word, the model word `W` of `2026-12-04-risky-ids.md`, not the packet, so adding them under the same packet would be wrong. No record measures the gain, and it is expected to be small.

## 3. The false-positive side

The derivations here are stated in the variables of a format. The values of today's formats are given only as examples. The variables are:

| Variable | Meaning | Today (example) |
|---|---|---|
| `n` | bits of a packet (code length, positions per tile) | 64 |
| `k` | ID bits (code dimension); `2^k` packets | 32 |
| `r = n − k` | check bits (syndrome length) | 32 |
| `d` | minimum distance of the packets | 8 (parity code) |
| `A_δ` | packets at distance `δ` from a given one (weight distribution; equal for all packets of an affine code) | not enumerated here |
| `H` | hypotheses searched per image | 64 (`L`), 1,024 (`M`), 4,096 (`H`) |
| `t` | correction radius; `V(n, t) = Σ_{j ≤ t} C(n, j)` patterns within it | 0 or 1; `V(64, 1) = 65` |
| `E_h`, `N = |E_h|` | accepted error patterns at hypothesis `h` (`N = V(n, t)` for a radius) | 1 or 65 |
| `a` | share of the `2^k` packets the detector accepts (1 unless a registry independent of the key is used) | 1 |
| `C` | candidate IDs compared in a final choice (R4), or the passing hypotheses | at most `H · N` |

### 3.0 In the variables of a format (Derived)

**Unmarked images, key average.** For any rule that chooses `E_h` from `|z|` and other key-free data, with keys whose `n` chips are uniform:

```
P(pass at h) ≤ a · |E_h| · 2^(−r)                     (equal if the syndromes of E_h are distinct)
B = Σ_f Σ_{h ∈ f} a_f · |E_{f,h}| · 2^(−r_f)           (union over hypotheses and formats)
B ≤ ε  ⇔  Σ_f H_f · N_f · a_f ≤ ε · 2^(r)            (one r for all formats)
```

- **Radius `t`.** `N = V(n, t)`. These patterns have distinct syndromes if `2t < d`, and `V(n, t) ≤ 2^r` always (Hamming bound). The bound per image is `H · V(n, t) · a · 2^(−r)`.
- **The cheapest `N` (R1).** `N` is any number fixed before the read. The patterns have distinct syndromes if all have weight below `d / 2`. The largest admissible `N` is `⌊ε · 2^r / (H · a)⌋`.
- **A cost threshold over all IDs (R2), or "the most likely of `C` candidates".** Comparing `C` candidate packets and keeping the best within cost `D` passes with probability at most `C · #{e : cost(e) ≤ D} · 2^(−n)`. For `C = a · 2^k` (all accepted IDs) this is `a · #{e : cost(e) ≤ D} · 2^(−r)`. So the multiple-comparison factor is `C`, and the count of patterns under the threshold takes the role of `N`. Without a threshold, `#{e} = 2^n`, and the bound is `min(1, C · 1) = 1`.
- **Hypotheses.** The bound is linear in `H`. Choosing the best hypothesis adds no factor beyond the union over `H` already counted.
- **Several formats searched together.** The terms add, and formats with fewer check bits `r_f` cost `2^(r − r_f)` times more per pattern.

Today's example: `ε · 2^r = 10⁻⁶ · 2³² = 4,295`, so `H · N ≤ 4,295` for one format with `a = 1` (3.2).

**Marked images: a margin threshold from `ε_m` (Model).** Under the Gaussian model, `z_k = μ s_k + noise` with independent unit-variance noise, `s_k = ±1` the embedded packet's bits and `μ > 0` the mean signal per bit. Take a wrong packet `p'` at distance `δ` from the embedded `p`. Its cost minus `p`'s cost at the aligned hypothesis is `Σ_{k ∈ p ⊕ p'} z_k s_k`, which is distributed as `N(μδ, δ)`. The probability that `p'` comes within a margin `M` of `p`, or beats it, is `Φ(−(μδ − M) / √δ)`. By the union bound over the wrong packets:

```
P(some other packet within margin M at the aligned hypothesis) ≤ Σ_{δ ≥ d} A_δ · Φ(−(μδ − M) / √δ)
```

So a margin `M` that keeps this term below a share `ε_al` of `ε_m` for every `μ ≥ μ_min` is the smallest `M` with `Σ_{δ ≥ d} A_δ Φ(−(μ_min δ − M) / √δ) ≤ ε_al`. Here `μ_min` is the weakest signal at which the format claims to read. The term falls with `d` and with `μ`, and grows with the number of packets near distance `d` (`A_d`). This holds only under the model, and it covers only the aligned hypothesis (`r_aligned` of `2026-12-05-error-budget.md`). Other IDs at other hypotheses (`r_key`, `r_img`, `r_maps`) are not governed by `A_δ`: there the competing word is the off-phase model word `W`, not a noisy copy of `p`. They need the risk model per ID, or a measurement, as before, with the union over the `C` candidates that pass. At most one pattern of weight below `d / 2` matches per hypothesis, so a margin matters only between hypotheses or for patterns of weight `d / 2` and more. `A_δ` of the parity code was not enumerated, so no numeric `M` is given here (**Not checked**).

**The proven part stays a count.** A margin or a posterior threshold can only shrink an accepted set. The proven bound on unmarked images is therefore always the count of the set before them: `Σ H · N · a · 2^(−r)`.

### 3.1 The bound for any rule that decides from `|z|` (Derived)

At hypothesis `h` on an image without this key's mark, the read word is `r = w ⊕ g`. Here `w` is the content's sign word (key-free) and `g` the key's chips (`docs/poc-algorithm.md`, section 16). The magnitudes `|z_k| = |mean_k| / σ_k` do not depend on the key: the key changes only the sign of `c_k`. Consider a rule that chooses its accepted set of error patterns `E_h` from `a = |z|` (and other key-free data), never from the signs. Then for uniform `g`:

```
P_g(pass at h) = P_g(syndrome(w ⊕ g) ∈ syndromes(E_h)) ≤ |E_h| · 2⁻³²      (equal if the syndromes are distinct)
B = Σ_h |E_h| · 2⁻³²                                                       (union bound over hypotheses)
```

This is the existing bound (`|E_h| = N_t`) with the count of the rule in place of `N_t`. The argument is the key-average argument of section 16 applied for each fixed `a`. It has the same limits: it averages over uniform keys, not over the fixed family, and not over one key on structured content (`2026-12-05-key-false-passes.md`).

**What this means for the "multiple comparison" worry.**

- **Choosing the best of all 2³² IDs is the extreme case of multiple comparisons.** R2 without a floor accepts every word, so `|E| = 2³²` and `B = 1` per hypothesis. A floor is mandatory. With a floor `D`, the 2³² comparisons are already inside the count. A fixed packet is within cost `D` of `r` with probability `#{e : cost(e) ≤ D} · 2⁻⁶⁴`, and the union over the 2³² packets gives `#{e : cost(e) ≤ D} · 2⁻³²`.
- **The number of hypotheses enters linearly, as today.** `B` grows with every hypothesis searched, as before. Comparing more hypotheses and keeping the best one is not a separate cost, because the union already counts each of them.
- **A posterior threshold is a cost threshold.** Under the Gaussian model, the log-likelihood ratio of packet `p` against no mark is `μ(Σ_k a_k − 2 cost(r ⊕ p))` up to constants. So "posterior ≥ 1 − α" is "cost ≤ D(a)", and its guarantee is the count `#{e : cost(e) ≤ D(a)}`, not `α`. `α` is a model quantity. It would equal a false-positive rate only if the `z_k` were Gaussian with the assumed mean, which section 6 does not assume and the records do not show.
- **A margin (R3) can only remove passes.** It cannot raise `B` and cannot be credited with lowering it either: the bound stays the count of the set before the margin. Its use is on marked images (3.3).
- **R4 does not change `B`.** It outputs an ID only where some hypothesis passed. So the probability that an unmarked image gives an ID is still at most the probability that something passes, which is at most `B`. It does turn the event "two IDs pass on an unmarked image", which today is `unknown` (not an error), into an output (an error). That event is already inside `B`.
- **R5 has an exact bound of its own.** For a group `G` that is fixed without the key, and a fixed packet `p`, let `u = p ⊕ g` (uniform). The group's cost is `Σ_k c_k(u_k)` with `c_k(v) = Σ_{h ∈ G} a_{h,k} [w_{h,k} ≠ v]`, a sum of independent two-valued terms, and it does not depend on `p`. So the group passes with probability at most `#{u ∈ {0,1}⁶⁴ : Σ_k c_k(u_k) ≤ D} · 2⁻³²`, which a dynamic program over `k` computes from `w` and `a` without the key. A group then counts once instead of `|G|` times. This is the only rule here that could lower `B`, and it is useful only if the group reads the same bits, which 2.2 doubts.

### 3.2 Example: today's formats at `ε = 10⁻⁶` (Derived from 3.0; arithmetic by hand)

With `r = 32` and `a = 1`, `B ≤ ε` with `H` hypotheses and `|E| = N` everywhere needs `H · N ≤ ε · 2³² = 4,295`.

| Policy | `H` | Largest `N` | `B` per image | Compared with today |
|---|---|---|---|---|
| `L`, R1 | 64 | 67, so `N = 65` (`B` 9.7 · 10⁻⁷) | 9.7 · 10⁻⁷ | `L` today: `N = 1`, 1.5 · 10⁻⁸. Its JPEG and resizes stay unread even at `t = 3` (2.2), so the extra budget buys at most about 1 read in the recorded runs |
| `M`, R1 | 1,024 | 4 | 9.5 · 10⁻⁷ | `M` as defined (`t = 1`, 1.55 · 10⁻⁵) exceeds `ε`; at `ε = 10⁻⁶` the alternative is `t = 0` (`2026-12-05-error-budget.md`, 3.2). R1 with `N = 4` adds the 3 cheapest patterns at the same order of bound |
| `H`, R1 | 4,096 | 1 | 9.5 · 10⁻⁷ | no room: R1 with `N = 1` is `t = 0` |
| `M` at the bound of `M` as defined | 1,024 | 65 | 1.55 · 10⁻⁵ | R1 with `N = 65` instead of `t = 1`: the same bound, a different set |

At a fixed `N`, R1 is the rule that is most likely to read under the Gaussian model, by Neyman–Pearson: the accepted set is the `N` most probable error patterns. So no other reading of one hypothesis reads more at the same bound under that model. The model's premises (Gaussian `z_k`, equal means, independent bits) are not checked.

### 3.3 Marked images: wrong IDs, `θ` and `T`

- **The bit guarantee changes (Derived, by the argument of guarantee 1 in section 16).** Today, `M` and `H` read any 1 wrong bit and never give another ID with 2 to 6 wrong bits. R1 with patterns of weight up to 3 gives another ID only from 5 wrong bits on (`d − 1 − 3 = 4`). It reads `w` wrong bits only if those bits are among its `N` cheapest patterns. A strongly wrong bit with a large `|z|`, such as the measured condition that negates every chip of one position, lies outside them. `M` reads that condition on 35 of 40 real and 100 of 100 synthetic images at `t = 1` (`2026-12-01-levels.md`). R1 at `N = 65` is expected to lose many of those trials (**Not checked**). A hybrid that keeps all 64 single flips and adds `K` cheap pairs and triples keeps guarantee 1 at a bound of `(65 + K) / 65` times today's.
- **Second passes at off phases are expected to rise (Model).** Phases half a chip away have `m` weak positions whose `|z|` is near zero (`2026-12-04-second-passes.md`). R1 spends its budget on exactly those bits. With the strong word fixed, `t = 1` accepts about `1 + m` assignments of the weak bits around a nearby packet, while R1 accepts up to `N`. At `N = 65` that is about 65 / 17 ≈ 3.8 times at `m = 16`, 65 / 25 ≈ 2.6 at `m = 24`, and 65 / 33 ≈ 2.0 at `m = 32`, if the weak bits were coins. The quarter-chip phases without weak positions but with small strong margins (the "risk 1" phases) would be affected too. The risk model of `2026-12-04-risky-ids.md` assumes the `t = 1` decoder. Under R1 it has to be recomputed, and so do the share of IDs `θ` gives up and the evidence for relaxing `θ` (`2026-12-05-theta-relax.md`).
- **R3 and R4 act on this term.** By the error budget's accounting, `P(wrong ID) ≤ P(another ID passes)`. R4 keeps that inequality, because a wrong output still needs another ID to pass, so `θ`'s role and `ε_m` are unchanged on paper. If it is decided that `unknown` does not count against `ε` (open point 1 of that note), R4 turns refusals into possible wrong IDs, and a margin (R3) is then needed for each output. The records give the scale of the margin: 0.035 to 0.070 against 7 or more, and 0.38 to 3.7 in the 512 × 512 event, where the embedded ID's `Z_min` is not recorded.
- **`T` is independent of the reading rule.** `drop_smooth` removes passes after decoding. Its proven effect on `B` is none, as before, and its measured effect on smooth unmarked content would have to be measured again, because R1 changes which words pass there.
- **One key on structured content (Not checked).** The recorded excess at single keys on smooth and periodic content (`2026-12-05-key-false-passes.md`) comes from content words that recur across images. R1 changes the accepted set per hypothesis using `|z|`, and smooth content has its own `|z|` pattern. Whether that raises or lowers a key's excess is unknown.

## 4. What the records show, and what must be measured

| Statement | Kind |
|---|---|
| The detector already pools all tiles of a hypothesis into `z_k`, the sufficient statistic under a Gaussian model | Code; Model |
| It already takes the most likely error pattern, among those within `t` bits | Code; Model (section 14) |
| It does not combine hypotheses or choose between two passing IDs | Code |
| At `M` and `H`, most unread trials in the level runs have no aligned hypothesis, so no reading rule can recover them | Recorded counts |
| R1 can read at most `right + unknown` of the `t = 3` run: ≤ 1,358 against 1,275 (real, `c = 4`), ≤ 3,770 against 3,731 (synthetic), ≤ +1 at `c = 1` | Derived from Recorded counts, exact by inclusion |
| Any rule that chooses its accepted set from `|z|` keeps `B = Σ_h |E_h| · 2⁻³²` as a key average | Derived |
| Without a floor, "the most likely ID" has bound 1; a posterior threshold is a cost threshold; a margin adds no bound | Derived |
| R1 is the most likely to read at a given `N` | Model (Gaussian, equal means, independent bits; not checked) |
| R4 would have resolved the recorded `M` `unknown` trials to the right ID | Recorded (`Z_min` values); about 1 read in 10⁵ trials |
| How many reads R1 gains at `N = 4` and `N = 65` within the bound above | **Not measured** |
| How many reads R1 loses where a strongly wrong bit sits at a fixed position | **Not measured** |
| How much R1 raises second passes for flagged and unflagged IDs, and how `θ` and its cost change | **Not measured**; model gives about 2 to 4 times at weak-position phases |
| Unmarked passes under R1, per key, on smooth and periodic content | **Not measured** |
| Gain from combining hypotheses (R5) | **Not measured**; expected small |

## 5. A small experiment (Proposal; not run)

**Option.** A detector option that is off by default and in no level, named here `soft_budget(N)` with a harness flag such as `--soft-budget N`. Neither exists. In `Decoder::decode`, given `z`, it ranks the patterns of weight at most 3 on the 16 bits with the smallest `|z_k|` (697 patterns), keeps the `N` cheapest with the empty pattern first, and accepts if one of them has the read word's syndrome. Every pattern of weight at most 3 outside those 16 bits costs more than one inside them, so for `N ≤ 17` the cheapest `N` of all weight-≤3 patterns lie inside. For larger `N` the restriction makes the rule a little narrower than R1, which can only lower the bound. `syndromes()` returns `N`, so the p-value and `fair_coin_passes` stay exact. The hypotheses are unchanged. The output for runs without the flag stays byte for byte the same (`check.sh full`). Tests: the accepted syndromes are exactly `N` and distinct, `N = 1` equals `t = 0`, and the cheapest pattern is chosen. The set must be chosen from `|z|` only, and a test should show that negating all `z` leaves it unchanged.

**Hypothesis counts.** `M`: 1,024 hypotheses. `N = 4` gives 9.5 · 10⁻⁷ per image and `N = 65` gives 1.55 · 10⁻⁵, equal to `M` as defined. The proxy `N = 2,081`, used only to count unmarked passes at 32 times the rate as in `2026-12-04-second-passes.md`, gives 5.0 · 10⁻⁴.

**Arms, fixed before any image run.** `M` flags with `t = 0`, `t = 1`, `N = 4` and `N = 65`, on the same images and IDs (paired). The rule `N` has nothing to tune, since the budget fixes it. Image seeds, evaluation seeds and the ID stream must be ones not used in any earlier record.

| Run | Images, size | Why | Trials per arm (marked + unmarked) | Estimated time per arm, 1 thread |
|---|---|---|---|---|
| E1 | 1,000 synthetic, 135 × 300 | `M` reads a crop to 50 % on only 68 of 100 here (`2026-12-01-capacity.md`), so there is room for near misses | 15,000 + 15,000 | about 4 minutes |
| E2 | the 22 real images on hand, 512 × 512 | the real set is where `t = 2` gained most | 330 + 330 | about 2 minutes |
| E3 | 300 flagged and 300 unflagged IDs (`rakkan-phases`, risk ≥ 10⁻³ against < 10⁻⁴), 300 synthetic images, 270 × 600, arms `t = 1` and `N = 65` | the change in second passes (3.3) | 4,500 marked per ID list | about 10 minutes |
| E4 | E1's images, `N = 2,081` against `t = 2` | unmarked passes against the fair-coin count at a measurable rate | 15,000 unmarked | about 4 minutes |

The time estimates scale the recorded 246 to 252 s per 2,000 images at 270 × 600 with 4 threads and 30 trials per image (`2026-12-04-second-passes.md`), about 66 core-ms per trial, by the pixel count. Smaller images may not scale down linearly (**Not checked**). In total, about 45 core-minutes plus a release build. With one thread and a 30-minute limit per run, E1 to E4 fit as separate runs.

**Measured per arm.** The right ID, `unknown`, wrong ID and `not_detected` among marked trials, by condition, with a paired comparison against `t = 1` and `t = 0` (McNemar, as in `2026-12-05-theta-relax.md`). Losses of trials that `t = 1` read are listed one by one. For E3, second passes per read trial against the model values under each rule. For E1, E2 and E4, unmarked passes against `Σ |E| · 2⁻³²` and the syndrome-weight check of section 6.

**Decision rule (proposal, to be fixed before the runs).** Call R1 at `N = 4` worth pursuing for the `ε = 10⁻⁶` setting if it reads significantly more than `t = 0` (paired, 95 %), outputs no wrong ID, and loses no `t = 1`-read trial outside the fixed-position flip conditions. Call R1 at `N = 65` worth pursuing for `M`'s present bound if it reads at least as much as `t = 1` and E3 shows second passes within `U = 10⁻³` per read trial for unflagged IDs. Either way, the loss of guarantee 1 at fixed positions is an open decision.

**What the experiment cannot show.** `ε = 10⁻⁶` itself, which needs about 3 · 10⁶ trials without an event (`2026-12-05-error-budget.md`, 3.5); one-key excesses on other content; levels other than `M`.

## What was not done

- No image was read and no code was written; the experiment above is a plan.
- The per-trial `z_k` and flipped positions of earlier runs were not kept, so the share of near misses whose wrong bits are the weakest is not known.
- `L` and `H` were considered only through their recorded counts and the bound of 3.2.
- Real images were not fetched; the note uses only recorded numbers.

## Sources

`docs/poc-algorithm.md` (sections 6, 14, 15, 16), `crates/rakkan-detect/src/lib.rs` (`decode_phase`, `Decoder::decode`, `Detection::decide`, `Detection::p_value`, `Detection::drop_smooth`), `crates/rakkan-detect/src/level.rs`, `crates/rakkan-detect/src/sync.rs` (`vote_bases`), and the records `2026-12-01-ecc-sync.md`, `2026-12-01-levels.md`, `2026-12-01-capacity.md`, `2026-12-04-second-passes.md`, `2026-12-04-risky-ids.md`, `2026-12-05-theta-relax.md`, `2026-12-05-key-false-passes.md` and `2026-12-05-error-budget.md`. All arithmetic was done by hand; there are no commands to reproduce.
