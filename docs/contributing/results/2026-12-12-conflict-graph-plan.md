# Joint codebook capacity from conflict graphs and bounds: a preregistered plan (2026-12-12)

**This is a preregistered study plan. It reports no confirmatory result.** It fixes, before any confirmatory run, the conflict relations between IDs, the reduced spaces, the bounds to compare, the hypotheses with their predictions, the decision rules, the controls and the resource limits for the public issue "Evaluate joint codebook capacity using implicit conflict graphs and constructive bounds" (kamiazya/rakkan#39, parent kamiazya/rakkan#35). The only numbers below that come from a computation are those of section 9: small exact computations run while writing this plan, **exploratory and not part of the confirmatory study**, each with its command and digests. Every other number is a definition, a count cited from an earlier report, or an estimate under a named model. Nothing in the library, the formats, the levels or the default output changes. Definitions follow the [valid-ID-space specification](../../reference/valid-id-space.md), version `vids-0.1`; statuses use its words (definition, derived, counted, tested, measured, estimated, assumed, unknown).

**What the exploratory part found, in short.** An independent Python re-implementation of the parity packet, the PoC key and the whole-chip maps reproduces the exact counts of [shifted tiles read as another ID](2026-12-05-shift-codes.md) for member 0 (102 IDs at `r ≤ 0` on the 63 shifts, 968 on the 511 maps, 382,446 at `r ≤ 2` on the shifts, 224 "own" reads), members 11 (110) and 38 (102), and the ranks of all 63 shift matrices. Built as a graph by implicit neighbour enumeration, the conflicts are almost a perfect matching: the 102 IDs are 51 disjoint pairs (the pair of the test `two_ids_whose_marks_are_shifts_of_each_other` among them), the 968 are 484 pairs, and the 382,446 are 191,190 pairs, 21 paths of three IDs and one triangle. The largest set of IDs with no conflict is therefore `2³² − 51`, `2³² − 484` and `2³² − 191,213` IDs, exactly, for those three relations, against `2³² − 102`, `2³² − 968` and `2³² − 382,446` when every conflicting ID must be removed (section 9). On an 8-bit slice of the ID field the same relation has no conflicting pair below orbit distance 12 (shifts) or 8 (511 maps): such slices are empty graphs at the radii the levels use, so they cannot calibrate bounds there (section 3).

## 1. Question

kamiazya/rakkan#39 asks: define conflicts between pairs of IDs under a stated channel and orbit model, separating directed confusion from symmetric conflict and pairwise constraints from aggregate risk; compare implicit graph methods, coding bounds and constructive subsets on reduced spaces; assess bounds for the full `2³²` space without materializing it; report achievable cardinality, upper bounds, the gap and the resource cost; compare the current code, key and tile with expanded formats under matched quality budgets; claim no global optimum without proof.

In the terms of the specification, the target is `cap(Π) = max{|S| : S ⊆ A, J(Π, S)}` (section 4 there) for profiles `Π` whose set criteria are conflicts, reported as an interval `[lower, upper]` with the evidence kind of each end.

## 2. Conflict relations

### 2.1 Notation

As in the specification and [shifted tiles read as another ID](2026-12-05-shift-codes.md): `p(x)` is the 64-bit packet of ID `x` (`packet_coded`, `crates/rakkan-format/src/lib.rs`), `g` the key's 64 chips, `m(x) = p(x) ⊕ g` the mark, `L = {p(x) ⊕ p(0)}` the linear code of packet differences, `t` the decoder radius, `d(·,·)` the Hamming distance, `N = 2³²`. A **map** `σ` is a permutation of the 64 tile positions: one of the 63 cyclic shifts of the 8 × 8 torus, or one of the 511 non-identity compositions of a turn or mirror with a shift. `M_Π` is the set of maps a profile's detector searches (or a stated envelope of it).

### 2.2 When another ID passes (derived from `decide` and `Decoder`)

At a hypothesis of the phase search, the detector reads 64 bits `w` and asks `Decoder::decode` (`crates/rakkan-detect/src/lib.rs`, `Decoder::decode`) for the packet nearest `w` within `t` flips, rejecting ties.

- **Uniqueness (derived, given a counted premise).** The parity packets are at least 8 bits apart (F-002, counted; kamiazya/rakkan#34 would make it proved). For `t ≤ 3`, two packets within `t` of `w` would be at most `2t < 8` apart, so at most one packet qualifies and no tie occurs. Hence "`y` passes at this hypothesis" is exactly `d(w, p(y)) ≤ t`, for `t ≤ 3`.
- **`τ`.** `decide` (`Detection::decide`) applies `τ` only to the best pass and returns `unknown` when any two passes carry different IDs. As in the specification's registry mode, another ID's pass is counted **without** `τ`.
- **Whole-chip reads.** At a hypothesis that reads the tile through map `σ`, the read is `σ(m(x)) ⊕ g ⊕ e`, with `e` the read errors (F-014; the reader removes its own mask). With `e = 0`, `y` passes iff `d(σ(m(x)), m(y)) ≤ t`, since `d(σ(m(x)) ⊕ g, p(y)) = d(σ(m(x)), m(y))`.
- **Undecodable hypotheses** (a zero `σ_k` or `c_k`) depend on the image and are outside the structural relations; they are assumed decodable.

### 2.3 Channel models

| Model | Read at the searched hypotheses | Status |
|---|---|---|
| `CM-0` (whole-chip, no errors) | `σ(m(x)) ⊕ g` for every `σ ∈ M_Π` | assumed as a channel; the pass condition is derived (2.2). At level `L` measured to happen: the 102 IDs of F-092 read `unknown` in all 306 trials where `L` reads |
| `CM-t` (whole-chip, bounded errors) | `σ(m(x)) ⊕ g ⊕ e`, any `e` with `wt(e) ≤ t` | worst case over errors, a definition; no probability is claimed |
| `CM-s` (sub-chip, model) | the model word `W` and the weak positions of `read_model` (`crates/rakkan-eval/src/bin/rakkan-phases.rs`), weak bits as fair coins | estimated under the model of F-090 (weak bits fair, strong bits as `W`, identity map) |
| `CM-I` (images) | `T(Emb(I, x))` for `I ∼ D`, `T ∼ Q` of the profile | measured, on named images and conditions only |

### 2.4 The relations (definitions)

- **Directed confusion under `CM-0`, `CM-t`:** `x →_r y` iff `y ≠ x` and `min_{σ ∈ M_Π} d(σ(m(x)), m(y)) ≤ r`, with `r = t` (`CM-0`) or `r = 2t` (`CM-t`: some `e` of weight `≤ t` makes `y` pass iff the distance is at most `2t`).
- **Symmetry (derived).** Each map is an isometry, so `d(σ(m(x)), m(y)) = d(m(x), σ⁻¹(m(y)))`. If `M_Π` is closed under inverses (the 63 shifts are; so are the 511 maps), `x →_r y ⟺ y →_r x`. The whole-chip relations are therefore **symmetric conflicts**, edges of an undirected graph `G_r(M_Π, g)` on `A`. A searched map set that is not closed under inverses (for example the per-image estimated maps of `H`) can make them directed; the 511 maps are used as a closed envelope, which bounds what a wrong turn or mirror reads, not what `H` reads ([shifted tiles](2026-12-05-shift-codes.md) §2).
- **Own reads are not conflicts.** `σ(m(x))` within `r` of `m(x)` itself reads the right ID (`wt(Δ_σ) ≤ r` in the earlier report); such IDs get no edge from it.
- **Directed, weighted confusion under `CM-s` and `CM-I`:** `w(x → y) = P[y passes on the read of x]`, the per-trial pass probability summed over the searched hypotheses (an expected number of passes, which bounds the probability). Under `CM-s` it is the per-phase term of F-090 attributed to `y`; under `CM-I` it is measured. It is **not** symmetric in general: a sub-chip read of `x` is a blurred word fixed by `x`, unrelated to the blurred read of `y`. The thresholded relation `x → y` iff `w(x → y) > ε_pair` is the specification's "directed confusion" (section 4).

### 2.5 Pairwise constraints and aggregate risk, and how they enter `J`

- **Registry mode** (pass-level risks of the specification, section 4). For `x ∈ S`:
  `max_{y ∈ S∖{x}} w(x → y) ≤ WI⁺_S(x) ≤ Σ_{y ∈ S∖{x}} w(x → y)`
  (the left: the event "some `y ∈ S∖{x}` passes" contains each single pass event; the right: union bound). `AMB_S(x) ≤ WI⁺_S(x)` and `MISS⁺_S(x) ≥ WI⁺_S(x)` (specification, section 4). So:
  - **necessary** for a set criterion `max_x WI⁺_S(x) ≤ ε_WI`: `S` is independent in the graph of pairs with `w > ε_WI` in either direction; hence `cap(Π) ≤ α(G_{>ε_WI})` (derived, given the weights or a lower bound on them);
  - **sufficient** for it: `Σ_{y ∈ S∖{x}} w(x → y) ≤ ε_WI` for every `x ∈ S` (derived, given upper bounds on the weights): a weighted out-degree constraint inside `S`, not an independence constraint;
  - under `CM-0` and `CM-t` the weights are 0 or 1 (a conflict happens on every read, or can be made by an allowed error pattern), so for any `ε_WI < 1` both conditions reduce to **independence in `G_r`**: `cap(Π) ≤ α(G_r restricted to V(Π))`, with equality when the conflict is the only set criterion (derived).
- **Open mode** (decision-level, the detector accepts all of `A`). `WI(x)` and `AMB(x)` are taken against all of `A` (specification, section 4). Under `CM-0` the aligned hypothesis reads `x` itself (guarantee 1 with no wrong bit) and the shifted one reads its partner, so the decision is `unknown`: `AMB(x) = 1` for **every vertex with an edge**, whatever `S`. Conflicts then act as **vertex deletion**: the per-ID criterion fails for all non-isolated IDs, and `cap ≤ N − |{non-isolated}|` (derived). `WI_S` at decision level stays 0 under `CM-0`, since the own read always passes.
- **Aggregate risks that are not pairwise.** `FW(S) = Σ_{y ∈ S} FA(y)` (open mode, exact) and `FW⁺(S) ≤ Σ_{y ∈ S} P[y passes on T(I)]` (registry) are per-ID additive budgets on unmarked images: a knapsack constraint on `S`, not a graph. They are carried as given inputs (kamiazya/rakkan#16, #37), not studied here.
- **Closure under subsets.** Independence and every bound above are preserved when members are removed, consistent with `J` being closed under subsets (specification, section 4).

**Which part is which.**

| Statement | Status |
|---|---|
| The relations `→_r`, `G_r`, `w(x → y)`, `ε_pair` | definition |
| "`y` passes" ⟺ `d ≤ t` at a whole-chip hypothesis, for `t ≤ 3` | derived from `Decoder::decode` and `decide`, given `d_min = 8` (counted, F-002) |
| Symmetry of `→_r` for inverse-closed `M_Π` | derived (isometry) |
| Registry mode: `cap ≤ α(G_{>ε})`; independence ⟺ the WI criterion under `CM-0`, `CM-t` | derived |
| Open mode: conflicts are vertex deletion | derived; at `L`, member 0, `r = 0`, measured to occur (F-092) |
| `CM-0`, `CM-t` as descriptions of real reads | assumed (`CM-t` is a worst case by definition) |
| `w` under `CM-s` | estimated (F-090 model) |
| Hypotheses decodable | assumed |

## 3. Reduced spaces

Three kinds, for different purposes. Each instance is fixed here; its graph is materialized only where the table says so.

| Id | Space | Relation | Purpose | Vertices, edges | Exact `α` by |
|---|---|---|---|---|---|
| `R0` | **all `2³²` IDs**, members 0, 11, 38 (and all 256 at `r ≤ 2`) | `G_r`, `CM-0`/`CM-t`, 63 shifts and 511 maps, `r ∈ {0, 2, 4}` | the operating radii of `L` (`r = 0`), `M`/`H` (`r ≤ 2`) and `t = 2` (`r ≤ 4`) | only the non-isolated part: ≤ 2.3 · 10³ (`r = 0`; at most 992 for members 0, 11, 38, and 2,278 for member 101 with the shifts), ≤ 2.5 · 10⁶ (`r ≤ 2`), ≤ 6.4 · 10⁸ IDs (`r ≤ 4`, counted in the earlier report: at most 631,468,507, member 11 with 511 maps) | components: exact per component (two solvers below); in the sparse regime most are pairs |
| `R1` | **slices of the real format**: the `k` low (and, separately, the `k` high) ID bits free, the other `32 − k` fixed at 0, `k ∈ {8, 10, 12}`, member 0 | `G_r` restricted (an induced subgraph), `r` from 0 up to the radius where the mean degree reaches 8 | calibration of bounds on the true relation at large radii | `2^k` vertices; at `k = 8` the radius range 12–18 (shifts) and 8–14 (511 maps) gives 1 to 737 pairs (section 9) | ILP and a clique solver on the complement |
| `R2` | **a toy format**: 4 × 4 torus, 8 ID bits, 8 check bits = CRC-8 with polynomial `0x107` (four terms, so divisible by `x + 1` like both rakkan polynomials) of the ID byte, layout row-major as in rakkan, 16 chips = the first 16 chip bits of the member's key, maps the 15 shifts and the 127 maps with turns and mirrors | `G_r`, `r ∈ {0, 2, 4}` | bound gaps where the operating radius is dense | 256 vertices | as `R1` |
| `R3` | **all `2³²` IDs, identity map only** | `x ~ y` iff `0 < d(m(x), m(y)) ≤ r`, `r ∈ {8, 10}` (relevant to a decoder with `t ≥ 4`) | a translation-invariant (Cayley) relation where spectral bounds are exact to compute | Cayley graph `Cay(F₂³², {δ : 0 < wt(ℓ(δ)) ≤ r})`; degree = number of words of `L` of weight 8..r | spectral and LP bounds only |

**Why `R1` slices are not used at the operating radii.** The induced subgraph on `2^k` IDs keeps an edge only if both ends lie in the slice. Under the uniform-even-word model below, a pair is in conflict with probability about `|M_Π| · |B_r^even| / 2⁶³`, so a slice of `2^k` IDs is expected to hold `C(2^k, 2)` times that: about `10⁻⁹` pairs at `r ≤ 2` and `1.7 · 10⁻⁵` at `r ≤ 6` for `k = 8` and the shifts. The exploratory count (section 9) found no pair below distance 12 (shifts) or 8 (511 maps). At `r ≤ 4` a slice is an empty graph and every bound is trivially tight, so `R1` calibrates bounds only at large radii, and `R2` stands in for dense operating radii.

**Solvers and expected cost.** Exact maximum independent sets on `R1`, `R2` and on each component of `R0`: (a) an integer program (edge constraints plus clique inequalities for the triangles) solved by HiGHS; (b) a maximum-clique solver on the complement graph (Östergård's algorithm, as in Cliquer). The two must agree. Expected cost: seconds per instance up to a few thousand vertices with mean degree ≤ 8; limit 10 minutes per instance and solver. Every instance is first split into connected components (exact `α` is additive over them). The naive branch and bound of section 9, run on the whole 256-vertex slice without that split, stopped at 2 · 10⁶ nodes on a graph of 72 edges; with the split it would very likely finish (not tried), so this shows only that the split matters. The two solvers are kept as independent cross-checks, not because a dedicated solver is shown to be needed; on a limit, the solver's own lower and upper values are reported as an interval.

## 4. Bounds to compare

`α(G)` is the independence number. "Rigorous" below means: a valid bound on `α` of the stated relation, given that the edge set is complete (counted) or, for an upper bound, that every edge used really is one.

| Bound | Gives | Premises | Rigorous for which relation | Source |
|---|---|---|---|---|
| Explicit independent set (greedy by minimum degree, greedy in ID order, removal of one end per edge, structured sets of 6.3) | lower | the set is re-checked for independence by enumerating its members' neighbours | every relation | — (constructive) |
| Caro–Wei `Σ_v 1/(1 + deg v)`; Turán `N / (1 + d̄)` | lower | exact degrees (or upper bounds on them) | every relation | Caro (1979); Wei (1981); Turán (1941) |
| Components `α(G) = Σ α(component)`; isolated vertices count fully | exact | all edges enumerated | every relation | — |
| `N − \|E\|` (drop one end of each edge) and `N − 2ν'` (drop both ends of a maximal matching `ν'`) | lower | edge count; a matching | every relation | Gallai (1959): `α + τ = N` |
| `N − ν` for any matching (`ν` from a greedy or maximum matching) | upper | the matching's edges are true edges | every relation; tight when components are edges | König (1931), Gallai (1959); maximum matching by Edmonds (1965) |
| Clique cover; partition bound `α(G) ≤ Σ_i α(G[P_i])` | upper | true cliques; any partition | every relation; weak unless the parts follow the edges | standard |
| Lovász `ϑ(G)` | upper (`α ≤ ϑ ≤` clique cover) | an SDP solution verified as a feasible dual certificate (exact rational or interval check of positive semidefiniteness) | every relation; on `R1`, `R2` and components only (size ≤ a few thousand) | Lovász (1979) |
| Hoffman ratio bound `N · (−λ_min) / (d − λ_min)` | upper | a regular graph | `R3` (Cayley graphs are regular); not the shifted relations, whose graphs are not regular | Hoffman (1970) |
| Delsarte LP in the Hamming scheme of length 64, with the inner distribution of the code supported on the weights that occur in `L` | upper on `\|{m(x) : x ∈ S}\|` | the relation is "plain distance ≤ r" (identity map), so `S` maps to a binary code of minimum distance `> r` | `R3`; for the shifted relations only through the orbit route below | Delsarte (1973); Schrijver (1979) shows it is `ϑ'` |
| Hamming (sphere packing) on orbits: `\|C\| ≤ 2⁶⁴ / (\|G\| · V(64, t))` | upper | inter-ID orbit distance `> 2t` **and** every orbit free with self-distance `> 2t` (map recovery) | only profiles that also require the map to be recovered; the current reader does not ([shifted tiles](2026-12-05-shift-codes.md) §3, kamiazya/rakkan#11). Vacuous against `2³²` up to `t = 5` (log₂ 32.01 at `t = 5`, `\|G\| = 512`) | Hamming (1950); kamiazya/rakkan#11 |
| Plain Hamming, Delsarte LP or `A(64, r + 1)` tables, without the self-condition | upper | `S` maps to a code of minimum distance `> r` (the identity is among the maps) | every whole-chip relation, but vacuous against `2³²` for `r ≤ 15`: `log₂(2⁶⁴ / V(64, t'))` with `t' = ⌊r/2⌋` is 34.61 at `t' = 7` and first falls below 32 at `t' = 8` (31.74) | Hamming (1950); Delsarte (1973) |
| Plotkin | upper | minimum distance `> n/2 = 32` | none at the radii studied; stated as inapplicable | Plotkin (1960) |

Notes.
- **No single bound is expected to be tight everywhere.** In the sparse regime (`R0`, `r ≤ 4`) components give `α` exactly. In a dense regime at full scale, only Caro–Wei, explicit sets and `N − ν` are computable, and `N − ν ≥ N/2 = 2³¹` always: **no matching bound can prove `b(Π) ≤ 30`**. A full-scale upper bound below `2³¹` needs structure (a spectral or LP bound, a clique cover with cliques larger than edges, or a partition with dense parts); none is known for the shifted relations, and finding one is an open part of this study.
- **Sources** are listed in section 11. None of them was re-read for this plan; bibliographic details are from the author's knowledge and must be verified, with the exact theorem or section, before the results report cites them.

## 5. The full `2³²` space without materializing the graph

### 5.1 Implicit neighbour enumeration (derived in the earlier report, reused)

[Shifted tiles](2026-12-05-shift-codes.md) §1 reduces "`x →_r y` through `σ`" to the linear system `A_σ x = κ_σ(g) ⊕ s_lin(e)` over patterns `e` with `wt(e) ≤ r` (`A_σ` a 32 × 32 matrix over GF(2) that does not depend on the key). The solutions `x` for one `(σ, e)` form an affine space of dimension `32 − rank A_σ`, and each gives its partner `y` from the read word `σ(m(x)) ⊕ g ⊕ e`. So **all edges at radius `r` are listed without visiting the `2³²` IDs**: one elimination per map and one consistency check per pattern, then one evaluation per solution. Odd-weight patterns are inconsistent (every packet and every moved read has even weight, derived there), so only even patterns are needed; enumerating the odd ones as well is a check (it must give no solution).

Symmetry used:
- **Inverse pairs.** An edge found through `σ` is found again through `σ⁻¹` from its other end (2.4). Enumerating one map of each pair `{σ, σ⁻¹}` (the 3 self-inverse shifts `(4,0)`, `(0,4)`, `(4,4)` once) lists every edge, about half the work. The full enumeration is kept as a check on `R0` at `r ≤ 2`.
- **No group action on the IDs.** A moved mark is in general not a mark, so the maps do not act on `A`; there are no ID orbits to quotient by. They do act on `F₂⁶⁴`, where orbit counts (Burnside) bound **designs** (section 4, the Hamming route), not subsets of the current code.
- **Linearity in the key.** Over the seed family the chips are linear in the member number, so `κ_σ` is affine in it ([shifted tiles](2026-12-05-shift-codes.md) §1): all 256 members share the eliminations.

### 5.2 What is computed at each regime, and the cost

Mean degree under the **uniform-even-word model** (estimated): for a map `σ` and an ID `x`, the expected number of other IDs within `r` of `σ(m(x))` is `|B_r^even| / 2³¹`, the number of even patterns of weight `≤ r` over the `2³¹` even syndromes. This model reproduced the earlier counts within 3 % at `r ≤ 4` (79.6 · 10⁶ against 81.4 · 10⁶ for the shifts, 604 · 10⁶ against 607 · 10⁶ for the 511 maps); at `r ≤ 2` it under-counts the shifts (254,142 against 382,446) because of the low-rank horizontal shifts.

| Regime | Mean degree, model (63 shifts / 511 maps) | Non-isolated IDs | What is computed | Memory, time (estimated) |
|---|---|---|---|---|
| `r = 0` | 2.9 · 10⁻⁸ / 2.4 · 10⁻⁷ | 102 / 968 (counted) | all edges, components, exact `α` | done in section 9 (Python, seconds) |
| `r ≤ 2` | 5.9 · 10⁻⁵ / 4.8 · 10⁻⁴ | 382,446 / 2,202,031 for member 0 (counted; at most 494,380 over the 256 members with the shifts) | all edges, components, exact `α`; all 256 members | ≤ 1 GiB; Python 12–19 s for 63 shifts (section 9), about 2 min estimated for 511 maps; Rust minutes for 256 members |
| `r ≤ 4` | 0.019 / 0.15 | 81.4 · 10⁶ / 607 · 10⁶ for member 0 (counted; at most 109 · 10⁶ / 631 · 10⁶ over members 0, 11, 38) | all edges written as pairs (about 4.1 · 10⁷ / 3.0 · 10⁸ pairs for member 0 if mostly pairs, at most 5.5 · 10⁷ / 3.2 · 10⁸ over the three members: up to 0.44 / 2.5 GB at 8 bytes each), external sort, components, exact `α` per component | ≤ 8 GiB; the earlier counting run took 15 min for 3 members, 2 codes and both map sets on 2 threads, so about 1 core-hour per member and map set with output |
| `r ≤ 6` (`t = 3` with errors) | 2.2 / 18.0 | 89 % / all (model) | not storable (about 4.8 · 10⁹ / 3.9 · 10¹⁰ edges). Streaming passes: (1) degree counters, `2³²` saturating bytes (4 GiB), for Caro–Wei; (2) greedy maximal matching on a `2³²`-bit bitmap (512 MiB) for `N − ν` and `N − 2ν`; (3) the construction of H4 on another bitmap: Karp–Sipser leaf removal (each round is a full pass that recounts the degrees of the remaining IDs, takes the IDs of degree 1 into the set and deletes their neighbours), then greedy by minimum degree on what remains, then a re-check pass. Each of these is a full pass over the edges, so the number of passes is limited by the job limit of 7.5 (16 core-hours, about 5–15 passes at the cost on the right); the construction stops at that budget and re-checks the set it has. If the budget ends before a re-checked set exceeds `2³¹`, H4 is reported as not done, not as refuted | 75.6 · 10⁶ even patterns × 63 (or 511) maps of consistency checks and about `2³² · 2.2` (or `· 18`) solutions per pass: about 1–3 core-hours per pass for the shifts, 10–25 for the 511 maps (Rust; extrapolated from the counting run, not measured) |
| `R3`, `r ∈ {8, 10}` | words of `L` of weight 8..`r` (to be counted: `2³²` popcounts) | all | Hoffman bound from the Walsh–Hadamard transform of the connection set (`2³²` values; 16 GiB in `f32`, or in blocks), Delsarte LP with 65 variables | the transform exceeds the 8 GiB limit of section 7.5 unless blocked; the LP is seconds |

**What survives at full scale.** Exact `α` where components are small (`r ≤ 4`, predicted); Caro–Wei, explicit sets and `N − ν` everywhere; spectral and LP bounds only for `R3`; `ϑ` only on `R1`, `R2` and components.

## 6. Comparisons (planned analyses, not claims)

### 6.1 Profiles

Each comparison is between profiles that differ only in the stated field (specification, section 6, "Comparability"). A profile here is named `cg-<format>-<member>-<maps>-<r>-<mode>@1`; `mode` is `open` or `registry`. The per-ID criteria held fixed across a comparison are: smoothness of `m(x)` below 88 (F-097, counted) where the format is the current one, and nothing else, unless stated. Fixed-key `FA`, images and transformations are left `unspecified` (so their criteria stay `unknown`): this study reports structural capacity, the upper end that any image-based profile can only lower.

### 6.2 Current code, key and tile

For member 0 (and 11, 38; all 256 at `r ≤ 2`), parity and plain codes, maps by level (`L`: 63 shifts at `r = 0`; `M`: 63 whole-chip phases at `r ≤ 1` and `r ≤ 2`, plus `CM-s` below; `H`: as `M`, and the 511 maps as an envelope at `r ≤ 2`):
- `cap` in open mode: `N − |non-isolated ∪ smooth|`;
- `cap` in registry mode: `α(G_r − smooth)`;
- the gain of registry over open mode, and `b = ⌊log₂ cap⌋` for both.

### 6.3 Key-independent sets against key-chosen sets (F-032, F-037)

- **Key-chosen:** the maximum independent set of 6.2, which depends on `g`. F-032 forbids crediting it with the registry estimate of F-037 computed from its own size.
- **Key-independent:** sets fixed before the key, for example the IDs with a fixed top bit, a fixed linear subcode of dimension 31, or the complement of the union of the conflict graphs of all 256 members.
- **Derived here (to be checked in review):** if `S ⊆ S₀` and `S₀` does not depend on the key, then for every key and every image the event "some `y ∈ S` passes" is contained in "some `y ∈ S₀` passes", so `FW⁺(S(g)) ≤ FW⁺(S₀)` for every key `g`. Averaging over keys, F-037's key-average estimate for `S₀` (computed with `|S₀|`, not `|S(g)|`) therefore also bounds the **key-averaged** `FW⁺(S(g))` of any key-dependent pruning `S(g) ⊆ S₀`. This is an estimate under the fair-coin model, averaged over keys; it says nothing about a fixed key (F-031, F-058).
- **This refines two existing statements.** F-032 says that a set chosen from the key keeps only the bound with `a = 1`, and the specification (section 4, "Bounds") says that a set chosen with the key "gets no such bound". The pruning argument above gives such a set the bound of its key-independent superset. If review accepts it, F-032 and the specification's section 4 need amending in a separate change; this plan does not change them.
- **Budget comparison.** Under `ε_FW = 10⁻⁶`, F-037 allows about 2.8 · 10⁸ key-independent registry IDs at `M` and 6.9 · 10⁷ at `H` (estimated, fair-coin model, key average): far fewer than the conflict-free counts. Which constraint binds is reported per profile.

### 6.4 Expanded and alternative formats under matched budgets

Candidates are taken from existing reports and from kamiazya/rakkan#13, not designed here: the plain code (legacy); the 4 × 16 and 2 × 32 tiles ([tile shapes](2026-12-04-tile-shapes.md), with their own shape-preserving maps); the shift-invariant `[64, 35, 8]` code and the 7 × 9 torus BCH `[63, 39, 9]` ([shift-invariant formats](2026-12-05-shift-invariant-formats.md)), each with the ID map stated there. **Matched budgets:** the same number of chips (64, or 63 for the 7 × 9 torus, reported as such), the same embedding amplitude and chip size per level, the same fair-coin bound `B = Σ H N_t 2⁻ʳ` (hypotheses times accepted syndromes times `2^(−check bits)`), and the same searched map set. Where a candidate cannot match `B` (fewer check bits), the comparison is reported at its own `B` and marked unmatched. Reported per candidate: `|A|`, the interval for `cap` in both modes at each radius, `b`, and the cost of the enumeration.

### 6.5 Sub-chip phases (`CM-s`, directed)

For `10⁵` IDs per member (0, 11, 38) drawn from an xorshift32 stream whose seed is fixed at the start of the confirmatory run as the first value of the form `0x7215_00NN` not used in any earlier report or command (checked by searching the repository), at the 960 sub-chip phases of `c = 4`: the partners `y` with `w(x → y) > 0` under the whole-word and the F-090 risk forms, the reverse weight `w(y → x)`, the fraction of reciprocated pairs, and the distribution of `Σ_y w(x → y)`. This describes how much of the sub-chip risk is pairwise (a few heavy partners) and how much is spread (many tiny weights that only a union bound can hold).

## 7. Preregistration

### 7.1 Hypotheses and predictions

Every prediction below is fixed before the confirmatory run. "Holds" is decided by the counts, which are exact unless stated.

| Id | Hypothesis | Prediction | Basis of the prediction |
|---|---|---|---|
| H1 | At `r ≤ 2`, every member's conflict graph (63 shifts) has components of at most 3 IDs | holds for all 256 members; the deficiency `N − α` lies in `[0.49, 0.51] · \|non-isolated\|` for each | exploratory: member 0 has 191,190 pairs, 21 paths and 1 triangle (section 9) |
| H2 | At `r ≤ 4` (63 shifts and 511 maps), members 0, 11, 38 | the largest component has at most 8 IDs; `N − α ∈ [0.45, 0.51] · \|non-isolated\|` (`b = 31` in both modes is not a prediction: for members 0, 11 and 38 it is derived from the counted numbers of non-isolated IDs in the earlier report, at most 631,468,507 < `2³¹` removed) | model mean degrees 0.019 and 0.15 |
| H3 | `r ≤ 2`, 511 maps, members 0, 11, 38 (not computed before this plan) | every component has at most 3 IDs, and `N − α ∈ [0.49, 0.51] · \|non-isolated\|` for each member | model mean degree 4.8 · 10⁻⁴, and H1's structure at the shifts |
| H4 | `r ≤ 6`, 63 shifts, member 0 | an explicit, re-checked independent set (Karp–Sipser leaf removal, then greedy by minimum degree on what remains) exceeds `2³¹`, so `b = 31` is decided in registry mode; open mode `cap` lies within a factor 2 of `N · e^(−2.2) ≈ 2^28.8` | estimated: a Poisson random graph of mean degree `c = 2.2 < e`, in the Karp–Sipser regime, where `α/N → (2γ + γ²)/(2c)` with `γ = c e^(−γ)`: 0.589, so `α ≈ 2^31.24`. A random-order greedy set reaches only `ln(1 + c)/c ≈ 0.527` (`2^31.08`, 0.894 of `α`): above `2³¹` but by 5 %, so leaf removal is used to keep a margin. Sources unverified (section 11) |
| H5 | `r ≤ 6`, 511 maps, member 0 | the interval does not decide `b`: lower end (Caro–Wei or a re-checked explicit set) between `2^27.5` and `2^30`, upper end `N − ν ≥ 2³¹`; open mode `cap < 10³` | estimated, mean degree 18 (above `e`, outside the Karp–Sipser formula; random-order greedy `ln(1 + c)/c` gives `2^29.39`); `N − ν ≥ 2³¹` is derived. A predicted negative result |
| H6 | The uniform-even-word model | predicts the non-isolated count within ±10 % at `r ≤ 4` for each map of rank ≥ 30, and fails (outside ±10 %) for some map of rank ≤ 16 | earlier counts (5.2) and the rank structure (F-018) |
| H7 | Calibration on `R1` and `R2` | reported per instance: `α`, greedy, Caro–Wei, `N − ν`, `ϑ`; decision rule 7.2(d) uses them | descriptive; no direction predicted |
| H8 | Sub-chip directed relation (6.5) | fewer than half of the pairs with `w(x → y) > 0` are reciprocated, and the reciprocated ones are mostly phases one pixel from a whole-chip phase | earlier observation that every whole-chip hit is also a sub-chip hit ([shifted tiles](2026-12-05-shift-codes.md) §2) |

### 7.2 Decision rules

- (a) **Exact or interval.** `cap` is reported as exact only when the lower and upper ends coincide by count; otherwise as `[lower, upper]` with the evidence kind of each end. No "optimal" claim without a matching upper bound.
- (b) **Components too large.** If a component exceeds 10⁶ IDs, or the solvers disagree or time out on it, that component contributes an interval (its best explicit set, its `N − ν` or `ϑ`), not an exact value.
- (c) **Disagreement between implementations** (7.4) on any count stops the confirmatory run; the difference is reported before anything else.
- (d) **Uncertified estimates.** An explicit independent set that has been re-checked (7.4), Caro–Wei and Turán with exact degrees, and `N − ν` with verified edges are rigorous and are used as they are, whatever their gap. The calibration gate applies only to values without a certificate (a model prediction such as the Karp–Sipser formula, or a heuristic value that was not re-checked): such a value may be reported next to an interval at full scale only if, on every `R1`/`R2` instance with mean degree within a factor 2 of the full-scale regime, the same method came within 10 % of the exact `α`; it never decides `b`.
- (e) **`b` decided** only when both ends of the interval fall in the same `[2^b, 2^(b+1))`.
- (f) A hypothesis that fails is reported as failed, with the counts; thresholds are not changed after the run.

### 7.3 Negative controls

- **NC1, a broken relation.** Use `d(σ(p(x)), p(y))` in place of `d(σ(m(x)), m(y))`, that is, ignore that the key moves with the word ([shifted tiles](2026-12-05-shift-codes.md) §1). The counts must differ from those of the correct relation at `r = 0` (member 0, 63 shifts: 102). If they agree, the enumeration is not sensitive to the key and the run stops.
- **NC2, a map set not closed under inverses** (the shifts with `dx ∈ {1, 2, 3}`, any `dy`). The directed relation must show non-reciprocated pairs; if it does not, the symmetry check of 7.4 ("Symmetry") has no power.
- **NC3, the wrong key (F-032).** (i) Take member 0's maximum independent set at `r ≤ 2` and count its conflicts under member 11; prediction: within ±20 % of member 11's own edge count. **This part has little power:** the set removes only 4.5 · 10⁻⁵ of the IDs, so it keeps almost all of member 11's edges whether or not the conflicts depend on the key. (ii) The informative statistic is the overlap of the edge sets, `\|E₀ ∩ E₁₁\| / \|E₀\|` at `r ≤ 2` (shifts): key dependence is supported if it is below 10 %, and the result is reported per map class (by rank of `A_σ`), since low-rank maps may share edges across keys.
- **NC4, odd patterns.** Odd-weight `e` must give no solution (parity argument, derived).
- **NC5, label permutation.** Relabel IDs by a random bijection before the components and solvers: `α` and the component-size histogram must be unchanged.

### 7.4 Independent baselines

- **Two implementations of the enumeration.** The Rust `rakkan-phases shifts` counts (existing) and the independent Python of section 9 (packet, key and maps written from the specification and checked against the repository's test vectors) must agree on every count they both produce (`r ≤ 2`, members 0, 11, 38). Already true for the counts in section 9; the confirmatory run repeats it at the committed revision.
- **Brute force on the smallest space.** For the `R1` slice `k = 8` and the `R2` toy, compute every orbit distance directly from `signs_coded` and explicit permutations (as the test `two_ids_whose_marks_are_shifts_of_each_other` does), with no syndrome algebra, and compare edge lists.
- **Completeness spot check at full scale.** For `10⁷` IDs from a fresh stream, compute all 63 (and 511) moved reads directly and decode each with the `Decoder` at radius `r`; every hit must be in the enumerated edge list. A spot check, not a proof of completeness.
- **Two exact solvers** (section 3) per instance.
- **Symmetry.** On `R0` at `r ≤ 2` and on every `R1` instance, edges are enumerated through every map (not one per inverse pair) and each edge must be found from both of its ends; on `R1` the distance matrix is also checked without symmetrizing, as in section 9.3.
- **Rust reproduction of section 9.2** (formerly a hypothesis; these values are already computed). The Rust edge enumeration must give, for member 0: 51 pairs at `r = 0` on the shifts, 484 pairs at `r = 0` on the 511 maps, and at `r ≤ 2` on the shifts 191,190 pairs, 21 paths of 3 and the one triangle, so `α = N − 191,213`; 55 and 51 pairs for members 11 and 38 at `r = 0`; and, with F-097's smooth set removed, registry `cap = N − 177,538` against open `N − 177,589` at `r = 0`. Any difference stops the run (7.2(c)).
- **Edge verification.** Every listed edge is re-checked by computing the moved read (the assertion already in section 9's script).

### 7.5 Resource limits and stopping rules

- One job: at most 8 GiB of memory, 4 cores, 4 hours of wall time; a regime that needs more (5.2: `r ≤ 6` with 511 maps; the `R3` transform unblocked) is split, or reported as not done with the estimate, and is not run without a separate decision.
- The machine is shared: heavy jobs take its lock, as the earlier reports did.
- Per solver instance: 10 minutes (7.2(b)).
- Stop and report if any check of 7.3 or 7.4 fails.
- **Multiplicity.** The confirmatory claims are exact counts and derivations; no error rate is spent on them. The two sampled analyses (6.5, the spot check of 7.4) report Wilson or Clopper–Pearson intervals at 95 %, Bonferroni-corrected over their 12 cells together: 6.5 (members 0, 11, 38 × whole-word and risk forms, 6 cells) and the spot check of 7.4 (members 0, 11, 38 × 63 shifts and 511 maps, 6 cells). They are descriptive.
- **Splits.** The exploratory instances of section 9 were seen before this plan: member 0 at `r = 0` (63 shifts and 511 maps) and at `r ≤ 2` (63 shifts); members 11 and 38 at `r = 0` (63 shifts); the `k = 8` low slice. Confirmatory results report them separately from the instances first computed after it: members 11 and 38 at `r ≤ 2`, the other 253 members at any radius, the 511 maps at `r ≤ 2`, `r ≤ 4`, `r ≤ 6`, `R2`, `R3`, `k ∈ {10, 12}` and the high slices.

### 7.6 Commands (planned)

The study would add a research subcommand to `rakkan-phases` (nothing in the library), for example `conflicts MAX_R MAPS MEMBERS OUT` writing the edges `(x, y, σ)` of 5.1, and `stream-bounds MAX_R MAPS MEMBER` for the passes of 5.2. Build and run with the pinned toolchain:

```sh
cargo +1.97.1 build --release --locked -p rakkan-eval --bin rakkan-phases
P=target/release/rakkan-phases
$P shifts 2 2                     # existing: counts for the 7.4 comparison
$P conflicts 2 shifts 0..255 runs/cg/r2-shifts      # planned (H1)
$P conflicts 2 all 0,11,38 runs/cg/r2-all          # planned (H3)
$P conflicts 4 shifts,all 0,11,38 runs/cg/r4        # planned (H2)
$P stream-bounds 6 shifts 0       # planned (H4)
$P stream-bounds 6 all 0          # planned (H5), only after a separate decision (7.5)
```

The solver inputs (DIMACS edge lists of `R1`, `R2` and the components) and the HiGHS and clique-solver versions are recorded with the results, with SHA-256 of every output.

## 8. Relation to other issues

- **kamiazya/rakkan#11** (two-dimensional self-synchronizing codes and orbit distances): defines the orbit distance condition `D(C) > 2t`, the self-condition and the Hamming bound with free orbits. This plan reuses those definitions and the bound as stated, and adds only the graph over IDs, the open/registry distinction and set-level bounds. No new literature review of shift-tolerant codes.
- **kamiazya/rakkan#12** (graph energy): its smoothness and energy criteria enter here as given per-ID criteria (vertex deletion, F-097); nothing here measures energy.
- **kamiazya/rakkan#13** (constrained code design): designs codes. This plan designs none; it takes #13's candidates (6.4) as inputs and returns capacity intervals under matched budgets, which #13 may use.
- **kamiazya/rakkan#16** (fixed-key false passes): supplies fixed-key `FA` statuses; here `FA` and `FW` are left unspecified (6.1).
- **kamiazya/rakkan#34** (minimum distance by proof): `d_min = 8` is the premise of uniqueness in 2.2 (counted now).
- **kamiazya/rakkan#36** and the specification: the definitions used (`J`, `cap`, the modes, `WI⁺_S`, `AMB_S`, `MISS⁺_S`).
- **kamiazya/rakkan#37** (baseline capacity of existing formats): assembles profile baselines, per-ID and joint. To avoid duplication, this study delivers the conflict-graph part (edge lists, components, `α` intervals for the structural criteria) and #37 combines it with image-based criteria; #37's final comparison uses its own profiles.
- **kamiazya/rakkan#38** (logical-to-physical mapping): `λ ≤ cap`; the independent sets here are candidate images of such maps.
- **kamiazya/rakkan#19**, **#20** (lifecycle, resolution): registry mode needs the registry at detection (F-037); none exists, so registry-mode numbers are about a detector that is not built.

## 9. Exploratory computations (not part of the confirmatory study)

Run on 2026-12-12 in the worktree at `main` `55edae0` (no change to the repository's code; `Cargo.lock` SHA-256 `cdd76c5731387b5b196b4210bde27d68d2c5a52c2f6c3f082d1899b8595a50ce`, not used: no Rust was built). Python 3.13.18, NumPy 2.5.3, Linux 6.18 x86_64, Intel Xeon @ 2.30 GHz, one core. The three scripts were written for this plan and are not committed; their full text is in the appendix.

```sh
python3 -I full.py 0 0 shifts; python3 -I full.py 0 0 all
python3 -I full.py 11 0 shifts; python3 -I full.py 38 0 shifts
python3 -I full.py 0 2 shifts        # 12–19 s
python3 -I sub.py 8 low 0            # 54–62 s
```

Digests (SHA-256) of the scripts, each checked against the text in the appendix: `fmt.py` `e3b182d8d4f2b16efe25b8231b429668ebfb94ed871289576db7129e74731f87`, `full.py` `fd40ea2148e4272609aa96637717d0caa6557d00350b37dfa057cdc076e4d402`, `sub.py` `5a853d08a844c808cfaad692cdb8dda418ae9c1ee236c35a2084296276a88c58`.

The outputs hold one timing line per run, which differs between runs. They are normalised by dropping those lines, and the digests are taken after that:

```sh
(for a in "0 0 shifts" "0 0 all" "11 0 shifts" "38 0 shifts" "0 2 shifts"; do python3 -I full.py $a; done) > out-full.txt
grep -v ' time ' out-full.txt | sha256sum     # 9f66bcdf9393f698088511351bd03474594565edbc75ec70ae590f3831496339
python3 -I sub.py 8 low 0 > out-sub.txt
grep -v ' time ' out-sub.txt | sha256sum      # 71c3440d4f49322eddeb890a3c1425eb2c824eab1273fb1b80ddf83aa9a767d5
```

Both normalised digests were obtained from two separate runs each. (An earlier draft gave `972bfbc1…` for `full.py`: that value also dropped the edge-list lines and is withdrawn.)

### 9.1 Checks of the re-implementation (tested)

- The namespace seed `0xd5976a94`, the PoC chips `g0 = 0x5b8ee2c9`, `g1 = 0x41648457`, `x32 = 0xb66351fb`, `parity(0, 1) = 0x3D65` (the vectors of `crates/rakkan-format/src/lib.rs`), the CRC-16/CCITT-FALSE check value `0x29B1` of `"123456789"`, and the affinity `p(a ⊕ b) = p(a) ⊕ p(b) ⊕ p(0)` on three pairs.
- The pair of the test `two_ids_whose_marks_are_shifts_of_each_other`: the mark of `41,814,695` shifted by `(1, 4)` equals the mark of `4,086,189,328`.
- 63 distinct non-identity shifts and 511 distinct non-identity maps; the ranks of `A_σ` over the 63 shifts are 8 (2), 16 (4), 21 to 29 (11), 30 (15), 31 (31), as in the earlier report.
- Every solution was checked by computing the moved read and its syndrome (an assertion in `full.py`).

### 9.2 Full space, implicit enumeration (counted, exploratory)

| Member | Maps | `r ≤` | Non-isolated IDs (earlier report) | Edges | Components | Exact `α` | Open mode `N − \|non-isolated\|` | Own reads |
|---|---|---|---|---|---|---|---|---|
| 0 | 63 shifts | 0 | 102 (102) | 51 | 51 pairs | `N − 51` | `N − 102` | 0 |
| 0 | 511 maps | 0 | 968 (968) | 484 | 484 pairs | `N − 484` | `N − 968` | 2,376 |
| 11 | 63 shifts | 0 | 110 (110) | 55 | 55 pairs | `N − 55` | `N − 110` | 0 |
| 38 | 63 shifts | 0 | 102 (102) | 51 | 51 pairs | `N − 51` | `N − 102` | 0 |
| 0 | 63 shifts | 2 | 382,446 (382,446) | 191,235 | 191,190 pairs, 21 paths of 3, 1 triangle | `N − 191,213` | `N − 382,446` | 224 (224) |

- At `r ≤ 2` the bounds of section 4 give `[N − 191,235, N − 191,212]` (`N − |E|` and `N − ν`); the components give the exact value inside it. The one triangle is the IDs `159,614,086`, `1,298,159,343`, `2,676,291,896`, pairwise at shift-orbit distance 2 (plain distances 32, 34, 34), checked directly.
- `b = ⌊log₂ α⌋ = 31` in every row and in both modes: as the specification notes, excluding one ID already costs a fixed-width payload one bit.
- With the smooth IDs of F-097 (177,487, member 0, disjoint from the 102) removed, the registry-mode structural capacity at `L` is `N − 177,487 − 51 = N − 177,538`, against the open-mode `N − 177,589` of the specification's baseline (derived from these counts; the pairing is exploratory and not yet reproduced in Rust).

### 9.3 An 8-bit slice of the real format (counted, exploratory)

IDs `0..255` (the 24 high ID bits 0), member 0. Minimum plain distance 10. The orbit distance matrix was computed without symmetrizing and is symmetric for both map sets, as derived in 2.4 (32,640 pairs). "Model": the expected number of pairs at distance `≤ r` if each moved read were a uniform even word, `C(256, 2) · (1 − (1 − |B_r^even| / 2⁶³)^|M|)`. Caro–Wei and `α` where the graph has at most 1,500 edges; "limit": the naive solver of `sub.py`, run on the whole graph without splitting it into components, stopped at 2 · 10⁶ nodes.

| `r ≤` | Pairs, 63 shifts (model) | `α`, Caro–Wei | Pairs, 511 maps (model) | `α`, Caro–Wei |
|---|---|---|---|---|
| 6 | 0 (1.7 · 10⁻⁵) | 256 | 0 (1.4 · 10⁻⁴) | 256 |
| 8 | 0 (0.001) | 256 | 2 (0.008) | 254, 254.0 |
| 10 | 0 (0.035) | 256 | 21 (0.28) | 239, 236.8 |
| 12 | 1 (0.77) | 255, 255.0 | 131 (6.2) | limit, 166.2 |
| 14 | 4 (11.4) | 252, 252.0 | 737 (93) | limit, 50.8 |
| 16 | 72 (120) | limit, 205.2 | 3,347 (962) | — |
| 18 | 698 (911) | limit, 63.3 | 11,689 (6,690) | — |

- The slice is an empty graph up to `r ≤ 10` (shifts) and `r ≤ 6` (511 maps): useless for the operating radii (section 3).
- With turns and mirrors the slice has 8 to 250 times more close pairs than the model at `r` from 8 to 14. Fixing 24 ID bits fixes most of the tile, and turns and mirrors relate the few rows that vary; the model of independent uniform words does not hold for structured slices, which is why H6 tests it per map and why `R1` is reported per slice (low and high) rather than pooled.

### 9.4 What the exploratory part does not show

- Anything at `r ≤ 4`, `r ≤ 6`, for other members at `r ≤ 2`, or for the 511 maps at `r ≤ 2`.
- Any `ϑ`, LP or spectral bound: no SDP or LP solver was installed; none was run.
- The 102 IDs' behaviour in registry mode on images: no registry detector exists.

## 10. Open questions

- A full-scale upper bound below `2³¹` for the shifted relations in the dense regime (`r ≥ 6`): matching bounds cannot give one; is there a regular or Cayley-like structure (for example per map, `σ ℓ(x) ⊕ ℓ(y) ∈ c_σ ⊕ B_r`) that admits a spectral or LP bound?
- Whether the derived use of F-037 for key-dependent prunings of a key-independent superset (6.3) survives review, and how F-032 and the specification's section 4 would then be amended.
- Which pair weight `ε_pair` and which `ε_WI` a profile should use under `CM-s`: a policy question for kamiazya/rakkan#18, left as a parameter here.
- Whether the `R2` toy format is close enough in structure to the real one for 7.2(d); an alternative is a 6 × 6 torus with 16 ID bits, which would need its code fixed before the run.
- The bibliographic details of section 11 (none re-read here).

## 11. References

Bibliographic details are given from memory and are **unverified**; each must be checked against the publisher's record, with the exact theorem or page, before a results report cites it.

- Y. Caro, "New results on the independence number", Technical report, Tel Aviv University (1979). V. K. Wei, "A lower bound on the stability number of a simple graph", Bell Laboratories Technical Memorandum 81-11217-9 (1981). Caro–Wei bound.
- P. Turán, "Egy gráfelméleti szélsőértékfeladatról" (On an extremal problem in graph theory), Matematikai és Fizikai Lapok 48 (1941) 436–452.
- T. Gallai, "Über extreme Punkt- und Kantenmengen", Ann. Univ. Sci. Budapest. Eötvös Sect. Math. 2 (1959) 133–138: `α + τ = n`. D. Kőnig, "Gráfok és mátrixok", Matematikai és Fizikai Lapok 38 (1931) 116–119.
- J. Edmonds, "Paths, trees, and flowers", Canadian Journal of Mathematics 17 (1965) 449–467, doi:10.4153/CJM-1965-045-4 (maximum matching).
- L. Lovász, "On the Shannon capacity of a graph", IEEE Transactions on Information Theory 25(1) (1979) 1–7, doi:10.1109/TIT.1979.1055985 (`ϑ`, `α ≤ ϑ`).
- A. Schrijver, "A comparison of the Delsarte and Lovász bounds", IEEE Transactions on Information Theory 25(4) (1979) 425–429, doi:10.1109/TIT.1979.1056072.
- P. Delsarte, "An algebraic approach to the association schemes of coding theory", Philips Research Reports Supplements 10 (1973) (the LP bound).
- A. J. Hoffman, "On eigenvalues and colorings of graphs", in B. Harris (ed.), Graph Theory and its Applications, Academic Press (1970) 79–91 (ratio bound).
- R. W. Hamming, "Error detecting and error correcting codes", Bell System Technical Journal 29(2) (1950) 147–160, doi:10.1002/j.1538-7305.1950.tb00463.x.
- M. Plotkin, "Binary codes with specified minimum distance", IRE Transactions on Information Theory 6(4) (1960) 445–450, doi:10.1109/TIT.1960.1057584.
- F. J. MacWilliams, N. J. A. Sloane, The Theory of Error-Correcting Codes, North-Holland (1977): ch. 5 (MacWilliams identities), ch. 17 (bounds).
- R. M. Karp, M. Sipser, "Maximum matchings in sparse random graphs", Proceedings of the 22nd Annual Symposium on Foundations of Computer Science (FOCS 1981) 364–375 (the independence number of sparse random graphs below mean degree `e`, and leaf removal). **Unverified**: neither the paper nor the exact form of the formula used in H4 was checked; a secondary source to consult is D. Gamarnik, D. A. Goldberg, "Randomized greedy algorithms for independent sets and matchings in regular graphs: exact results and finite girth corrections", Combinatorics, Probability and Computing 19(1) (2010) 61–85, also unverified. Used only for the estimates behind H4 and H5.
- P. R. J. Östergård, "A fast algorithm for the maximum clique problem", Discrete Applied Mathematics 120 (2002) 197–207, doi:10.1016/S0166-218X(01)00290-6.
- Q. Huangfu, J. A. J. Hall, "Parallelizing the dual revised simplex method", Mathematical Programming Computation 10 (2018) 119–142, doi:10.1007/s12532-017-0130-5 (HiGHS).
- Repository: [valid-ID-space specification](../../reference/valid-id-space.md); [shifted tiles read as another ID](2026-12-05-shift-codes.md); [shift-invariant formats](2026-12-05-shift-invariant-formats.md); [risky IDs](2026-12-04-risky-ids.md); [one error budget](2026-12-05-error-budget.md); [tile shapes](2026-12-04-tile-shapes.md); [findings](../findings.md) F-002, F-014, F-018, F-031, F-032, F-037, F-058, F-090, F-092, F-097.

## Appendix: the exploratory scripts

`fmt.py`: the format, written from the specification and checked as in 9.1.

```python
# Independent Python re-implementation of the rakkan parity packet, PoC key and whole-chip maps
# (exploratory; not part of the repository). Bit 63-k of a word is tile position k = u + 8v.
import hashlib
M32 = 0xFFFFFFFF
def xs(x):
    x ^= (x << 13) & M32; x ^= x >> 17; x ^= (x << 5) & M32; return x
def chip_word(x):
    w = 0
    for _ in range(32):
        x = xs(x); w = (w << 1) | (x >> 31)
    return w, x
def key(seed):
    g0, x32 = chip_word(seed); g1, _ = chip_word(x32); return g0, g1, x32
def seed_ns(ns):
    return int.from_bytes(hashlib.sha256(ns.encode()).digest()[:4], 'big')
def crc16(data):
    c = 0xFFFF
    for b in data:
        c ^= b << 8
        for _ in range(8):
            c = ((c << 1) ^ 0x1021) & 0xFFFF if c & 0x8000 else (c << 1) & 0xFFFF
    return c
MAGIC = 0x524B
def parity(idv, crc):
    msg = (idv << 16) | crc; r = 0
    for i in range(47, -1, -1):
        fb = (r >> 15) ^ ((msg >> i) & 1); r = (r << 1) & 0xFFFF
        if fb: r ^= 0x3D65
    return r
def packet(idv):
    crc = crc16(MAGIC.to_bytes(2, 'big') + idv.to_bytes(4, 'big'))
    return (parity(idv, crc) << 48) | (idv << 16) | crc
def syndrome(w):
    s = w ^ packet((w >> 16) & M32); return ((s >> 48) << 16) | (s & 0xFFFF)
POC = 0xd5976a94
FAMILY = [0xd02cb81c, 0xa2cc6aeb, 0xddb2b943, 0x146b19c0, 0xed3d59d5, 0x8652d53e, 0xab813350, 0x9cae6756]
def member(n):
    s = POC
    for k in range(8):
        if n >> k & 1: s ^= FAMILY[k]
    return s
def gword(seed):
    g0, g1, _ = key(seed); return (g0 << 32) | g1
# maps: new[k] = old[pi[k]]; D4 symmetry then cyclic shift (a, b) as in the test of C3
def syms():
    out = []
    for t in range(8):
        def f(u, v, t=t):
            for _ in range(t % 4): u, v = 7 - v, u
            if t >= 4: u = 7 - u
            return u, v
        out.append(f)
    return out
def perms(with_d4):
    ps = []
    for si, f in enumerate(syms() if with_d4 else syms()[:1]):
        for b in range(8):
            for a in range(8):
                pi = []
                for k in range(64):
                    u, v = k % 8, k // 8
                    uu, vv = f((u + a) % 8, (v + b) % 8)
                    pi.append(uu + 8 * vv)
                ps.append(tuple(pi))
    ident = tuple(range(64))
    ps = sorted(set(ps)); ps.remove(ident)
    return ps
def apply(pi, w):
    o = 0
    for k in range(64):
        if (w >> (63 - pi[k])) & 1: o |= 1 << (63 - k)
    return o
def table(pi):
    T = [[0]*256 for _ in range(8)]
    for j in range(8):
        for b in range(256):
            T[j][b] = apply(pi, b << (8*(7-j)))
    return T
def fapply(T, w):
    return (T[0][w>>56]|T[1][(w>>48)&255]|T[2][(w>>40)&255]|T[3][(w>>32)&255]|
            T[4][(w>>24)&255]|T[5][(w>>16)&255]|T[6][(w>>8)&255]|T[7][w&255])
```

`full.py MEMBER MAXR {shifts|all}`: for each map, the 32 columns `s_lin(σ ℓ(e_j))` are reduced to echelon form with their kernel; for every pattern `e` of weight `≤ MAXR` (odd weights included) the system `A_σ x = κ ⊕ s_lin(e)` is solved, every solution is checked by its read word, and the edges, components, exact `α` per component of at most 60 IDs and a greedy maximal matching are printed.

```python
# Full-space conflict graph at whole-chip maps by implicit neighbour enumeration (syndrome form).
# usage: python3 -I full.py MEMBER MAXR {shifts|all}
import sys, time, itertools, collections
sys.path.insert(0, '.')
from fmt import *
t0 = time.time()
mem, maxr, which = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
g = gword(member(mem))
P0 = packet(0)
def slin(w): return syndrome(w) ^ syndrome(0)
pats = [0] + [1 << (63-k) for k in range(64)]
for r in range(2, maxr+1):
    pats += [sum(1 << (63-k) for k in c) for c in itertools.combinations(range(64), r)]
spat = [(e, slin(e)) for e in pats]
maps = perms(which == 'all')
edges = set(); own = set(); hits = 0; ranks = collections.Counter()
for pi in maps:
    T = table(pi)
    cols = [slin(fapply(T, packet(1 << j) ^ P0)) for j in range(32)]
    # echelon: list of (pivotbit, img, combo)
    ech = []
    kernel = []
    for j, c in enumerate(cols):
        img, combo = c, 1 << j
        for pb, pimg, pc in ech:
            if img >> pb & 1: img ^= pimg; combo ^= pc
        if img: ech.append((img.bit_length()-1, img, combo))
        else: kernel.append(combo)
    ranks[len(ech)] += 1
    kap = slin(fapply(T, P0 ^ g) ^ P0 ^ g)
    span = [0]
    for kv in kernel: span += [s ^ kv for s in span]
    for e, se in spat:
        rhs = se ^ kap; combo = 0
        for pb, pimg, pc in ech:
            if rhs >> pb & 1: rhs ^= pimg; combo ^= pc
        if rhs: continue
        for s in span:
            x = combo ^ s
            w = fapply(T, packet(x) ^ g) ^ g ^ e
            assert syndrome(w) == 0
            y = (w >> 16) & M32
            hits += 1
            if y == x: own.add(x)
            else: edges.add((min(x, y), max(x, y)))
verts = set(v for e in edges for v in e)
# components
par = {}
def f(a):
    while par.setdefault(a, a) != a:
        par[a] = par[par[a]]; a = par[a]
    return a
for a, b in edges: par[f(a)] = f(b)
comp = collections.defaultdict(list)
for v in verts: comp[f(v)].append(v)
adj = collections.defaultdict(set)
for a, b in edges: adj[a].add(b); adj[b].add(a)
def mis(vs):
    vs = list(vs); best = [0]
    def rec(cand, size):
        if size + len(cand) <= best[0]: return
        if not cand: best[0] = size; return
        v = max(cand, key=lambda u: len(adj[u] & cand))
        if len(adj[v] & cand) == 0:
            best[0] = max(best[0], size + len(cand)); return
        rec(cand - {v} - adj[v], size + 1)
        rec(cand - {v}, size)
    rec(set(vs), 0); return best[0]
sizes = collections.Counter(len(c) for c in comp.values())
alpha_ni = 0; big = 0
for c in comp.values():
    if len(c) <= 60: alpha_ni += mis(c)
    else: big += 1
# greedy maximal matching
matched = set(); M = 0
for a, b in sorted(edges):
    if a not in matched and b not in matched: matched |= {a, b}; M += 1
N = 1 << 32
print(f'member {mem} maps {which}({len(maps)}) r<={maxr}: hits {hits}, ranks {dict(sorted(ranks.items()))}')
print(f'  non-isolated IDs {len(verts)}, edges {len(edges)}, own-read IDs {len(own)}')
print(f'  component sizes {dict(sorted(sizes.items()))}, components >60: {big}')
print(f'  alpha on non-isolated part {alpha_ni} (exact if no big component); greedy matching {M}')
print(f'  alpha(G) = 2^32 - {len(verts) - alpha_ni}; lower N-|E| = 2^32 - {len(edges)}, upper N-matching = 2^32 - {M}')
print(f'  time {time.time()-t0:.1f}s')
if len(verts) <= 120: print('  edges', sorted(edges))
for c in comp.values():
    if len(c) >= 3:
        ne = sum(1 for a, b in edges if a in c and b in c)
        print('  component', sorted(c), 'edges', ne)
```

`sub.py K {low|high} MEMBER`: the orbit distance matrix of a `2^K`-ID slice for both map sets, its symmetry, and per even `r ≤ 22` the pairs, the model value, Caro–Wei and a node-limited naive `α` (no split into components).

```python
# Induced subgraph on a reduced ID space of the real format: k free ID bits, the other 32-k fixed at 0.
# usage: python3 -I sub.py K {low|high} MEMBER
import sys, time, math
sys.path.insert(0, '.')
import numpy as np
from fmt import *
t0 = time.time()
k, where, mem = int(sys.argv[1]), sys.argv[2], int(sys.argv[3])
g = gword(member(mem))
ids = [j if where == 'low' else j << (32 - k) for j in range(1 << k)]
m = np.array([packet(x) ^ g for x in ids], dtype=np.uint64)
N = len(ids); iu = np.triu_indices(N, 1)
plain = np.bitwise_count(m[:, None] ^ m[None, :])[iu]
res = {}
for name, wd4 in (('shifts', False), ('all', True)):
    D = np.full((N, N), 64, dtype=np.uint8)
    maps = perms(wd4)
    for pi in maps:
        T = table(pi)
        o = np.array([fapply(T, int(w)) for w in m], dtype=np.uint64)
        D = np.minimum(D, np.bitwise_count(o[:, None] ^ m[None, :]).astype(np.uint8))
    res[name] = (D, len(maps))  # not symmetrized: symmetry is checked below
def beven(r): return sum(math.comb(64, w) for w in range(0, r + 1, 2))
def mis(adj, n):
    best = [0]
    def rec(cand, size):
        LIMIT[0] += 1
        if LIMIT[0] > 2_000_000: raise TimeoutError
        if size + len(cand) <= best[0]: return
        if not cand: best[0] = size; return
        v = max(cand, key=lambda u: len(adj[u] & cand))
        if not adj[v] & cand: best[0] = max(best[0], size + len(cand)); return
        rec(cand - {v} - adj[v], size + 1); rec(cand - {v}, size)
    rec(set(range(n)), 0); return best[0]
LIMIT = [0]
print(f'k={k} {where} member {mem}: N={N}, min plain distance {plain.min()}')
for name, (D, nm) in res.items():
    d = D[iu]
    print(f' {name} ({nm} maps): min orbit distance {d.min()}, symmetric {bool((D == D.T).all())}')
    for r in range(0, 23, 2):
        cnt = int((d <= r).sum())
        q = beven(r) / 2**63; pred = len(d) * (1 - (1 - q) ** nm)
        line = f'   r<={r:2d}: pairs {cnt:6d}  model {pred:10.3g}'
        if 0 < cnt <= 1500:
            adj = [set() for _ in range(N)]
            for a, b in zip(*np.nonzero(np.triu(D <= r, 1))): adj[a].add(b); adj[b].add(a)
            LIMIT[0] = 0
            try: a = mis(adj, N)
            except TimeoutError: a = 'node-limit'
            dmax = max(len(s) for s in adj)
            cw = sum(1 / (1 + len(s)) for s in adj)
            line += f'  alpha {a}  CaroWei {cw:.1f}  maxdeg {dmax}'
        print(line)
print(f' time {time.time()-t0:.1f}s')
```
