# Joint codebook capacity from conflict graphs: results for H1 to H4 (2026-12-13)

This report runs hypotheses H1 to H4 of the [preregistered plan](2026-12-12-conflict-graph-plan.md) for the issue "Evaluate joint codebook capacity using implicit conflict graphs and constructive bounds" (kamiazya/rakkan#39), with the controls and baselines of its sections 7.3 and 7.4 that bear on them. H5 to H8 were not run in this study. The plan is unchanged; every way the run differs from it is listed under "Deviations from the plan".

**The answer, in short.**

- **H1 holds.** At `r ≤ 2` with the 63 shifts, every one of the 256 family members has conflict components of at most 3 IDs: 32,101,133 pairs, 1,712 paths and 49 triangles in all. `N − α` is 0.49994 to 0.50000 of the non-isolated IDs.
- **H3 fails** on its size clause. At `r ≤ 2` with all 511 maps, member 11 has one component of 4 IDs, a star. Members 0 and 38 have at most 3, and the deficiency clause holds for all three members.
- **H2 fails** on its size clause. At `r ≤ 4` the 63 shifts give components of at most 6, 7 and 6 IDs (members 0, 11, 38). With the 511 maps the largest components have 17, 15 and 18 IDs, and between 5,101 and 7,538 components per member exceed 8. The deficiency clause holds (0.470 to 0.496).
- **Exact capacities.** Every component was solved exactly by three methods that agree. In every instance of H1 to H3, `cap` in registry mode (`α`) and in open mode are exact counts, and `b = 31` in both modes. The lowest is member 11 with the 511 maps at `r ≤ 4`: `α = 2^31.8967` and open mode `2^31.7706`.
- **H4 holds.** At `r ≤ 6` with the 63 shifts (member 0, mean degree 2.25), leaf removal over the implicit graph built an independent set of 2,518,118,705 IDs (`2^31.2297`), checked against every edge. A matching from the same passes bounds `α ≤ 2^31.2329`, so `b = 31` is decided in registry mode. Open mode keeps only `2^28.772` IDs, within the predicted factor 2 of `2^28.8`.
- **Controls and baselines.** The Rust enumeration reproduces every value of the plan's section 9.2. It agrees with the independent Python on six instances. The negative controls behave as required, and the spot check found no missing edge. Its `3 · 10⁷` sampled IDs (10⁷ per member) had 16,784 decoded partners at `r ≤ 2` and 5,253,916 at `r ≤ 4`. No disagreement arose, so rule 7.2(c) never stopped the run.

## 1. What was run

Definitions, relations and decision rules are those of the plan (sections 2, 3 and 7). In short: `m(x) = p(x) ⊕ g` is the mark of ID `x` under the key `g` of a family member; `x` and `y ≠ x` **conflict** at radius `r` through a whole-chip map `σ` when `d(σ(m(x)), m(y)) ≤ r`; `G_r` is the undirected graph of these conflicts on all `N = 2³²` IDs (the maps are closed under inverses, so the relation is symmetric, plan 2.4); `α` is its independence number. In registry mode the structural capacity is `α`; in open mode it is `N − |non-isolated|` (plan 2.5). `b = ⌊log₂ cap⌋`.

### 1.1 The commands added

Three research subcommands were added to `rakkan-phases` (`crates/rakkan-eval/src/bin/rakkan-phases.rs`). Nothing in the library, the formats, the levels or the default output changed.

- **`conflicts MAX_R MAPS MEMBERS OUT`** lists every edge of `G_r` by the implicit enumeration of plan 5.1. For each map `σ` and error pattern `e` of weight at most `r`, it solves `A_σ x = c_σ ⊕ s_lin(e)` (the system of the existing `moved_reads`) and computes the partner `y` from the solution by a linear map of `x`. **Every solution is then checked**: its moved read `σ(m(x)) ⊕ g ⊕ e` is computed directly, and it must be a packet whose ID is `y` (the assertion of `moved_reads` and of the plan's section 9 script).
  - At `MAX_R ≤ 2` it enumerates through **every** map. It checks that each arc `x → y` has its reverse at the same least weight (symmetry, plan 7.4). It then enumerates again through one map of each inverse pair and checks that this gives the same edge set. That second enumeration is the one used at `r ≤ 4`. Under it, an edge found through `σ` from `x` is found through `σ⁻¹` from `y`, and a self-inverse map keeps only the arcs with `x < y`.
  - The graph is split into components. Single edges are recognised by their degrees, without union-find. Each other component (at most 64 IDs, which held throughout) is solved exactly by branch and bound. Components of at most 8 IDs are grouped by a canonical form; larger ones are kept one by one. The groups are written to `OUT` for the external solvers below.
  - It reports `N − α`, the open-mode count, the bounds `N − |E|` (lower) and `N − ν` (upper; `ν` is a greedy maximal matching in edge order), and the controls NC4 and NC5. With `--spot N` it adds the completeness spot check of plan 7.4. With `--smooth` it adds registry and open capacity without the IDs of smoothness at least 88 (F-097).
- **`stream-bounds MAX_R MAPS MEMBER`** works at a radius whose edges are not stored (plan 5.2). Its passes are described with H4 (section 2.4).
- **`conflict-controls`** runs the negative controls NC1 and NC2 for member 0.

Three unit tests were added:
- the enumeration against `moved_reads` (same solutions and partners, members 0 and 11, maps of several ranks with and without turns and mirrors, `r ≤ 2`);
- the branch and bound against all subsets, on 300 random graphs of up to 12 vertices, with the canonical form checked under random relabelling;
- the analysis of a graph built by hand.

### 1.2 Exact `α`: two independent solvers per component class

The plan asks for two exact solvers per instance. Here an instance is a component class: all components of at most 8 IDs that are isomorphic share one class, and every larger component is its own class. `α` is a property of the isomorphism class, so this solves every component. Each class is solved by:

- (a) an integer program in HiGHS 1.16.1 (`highspy` 1.16.1): binary variables, one constraint per edge, and one clique inequality per triangle;
- (b) Östergård's maximum-clique algorithm on the complement graph, written by hand in Python from the published description.

Both must equal the Rust branch-and-bound value. If they do, the script sums count × `α` and the Rust totals must match. The script is `solve.py` in the appendix. It was checked on graphs of known `α`: the 5-cycle (2), `K₄` (1), a star of 9 (8) and the Petersen graph (4). **Which method decided the small components.** None was decided by one method alone. A single edge has `α = 1`, and its class went through all three methods like any other. The 3-ID components are paths and triangles. The one 4-ID component at `r ≤ 2` is a star. At `r ≤ 4` the classes run up to 18 IDs. Every class of every size was solved by all three methods.

### 1.3 Machine, limits and versions

- **Machine.** 4-core Intel Xeon (2.7 GHz reported), 15 GiB of memory, Ubuntu 24.04.5, Linux 6.18.
- **Limits.** Every job ran under an 8 GiB address-space limit (equivalent to `ulimit -v 8388608`) with `MALLOC_ARENA_MAX=2`. The Rust jobs used 4 threads. Wall time and peak resident memory were recorded by a small wrapper around each job.
- **No shared lock.** This machine has no shared lock script for heavy runs. The same was true of the machine of the [structural counts](2026-12-12-structural-counts.md), Departures item 4. No other heavy job ran during the timed Rust jobs. Only short Python checks of a few seconds ran next to some of them.
- **Versions.** rustc 1.97.1. Python 3.13.18 with NumPy 2.5.3.
- **Source.** `main` at `9ea356f` plus the uncommitted change of this report, which is the code of commit `6c09dc4`; the later `main` merged into this branch changes only documents. `Cargo.lock` SHA-256 `67846c4a218c0fc49cd50fa64c245a5d3330f56aed408caaa13aff010c3bbce6`.

## 2. Results by hypothesis

| Id | Prediction (plan 7.1) | Result | Verdict |
|---|---|---|---|
| H1 | `r ≤ 2`, 63 shifts, all 256 members: components ≤ 3 IDs; `(N − α) / \|non-isolated\| ∈ [0.49, 0.51]` | largest component 3 in every member; ratio 0.49994 to 0.50000 | **holds** |
| H2 | `r ≤ 4`, shifts and 511 maps, members 0, 11, 38: largest component ≤ 8; ratio ∈ [0.45, 0.51] | shifts: largest 6, 7, 6; 511 maps: largest 17, 15, 18; ratio 0.47007 to 0.49558 | **fails** (size, 511 maps) |
| H3 | `r ≤ 2`, 511 maps, members 0, 11, 38: components ≤ 3 IDs; ratio ∈ [0.49, 0.51] | member 11 has one component of 4 IDs (a star); ratio 0.49988 to 0.49989 | **fails** |
| H4 | `r ≤ 6`, 63 shifts, member 0: a checked independent set above `2³¹`; open-mode `cap` within a factor 2 of `2^28.8` | checked set of 2,518,118,705 = `2^31.2297`; `α ≤ 2^31.2329`; open mode `2^28.772` | **holds** |
| H5 to H8 | — | not run in this study | — |

### 2.1 H1: `r ≤ 2`, 63 shifts, all 256 members — holds

Command: `rakkan-phases conflicts 2 shifts 0..255 OUT` (counted, all `2³²` IDs per member).

- **Largest component.** 3 IDs in every member. Over the 256 members there are 32,101,133 components of 2 IDs and 1,761 of 3 IDs. The 3-ID components are 1,712 paths and 49 triangles.
- **Deficiency ratio.** `(N − α) / |non-isolated|` lies between 0.49994 and 0.50000 in every member. That is inside `[0.49, 0.51]`.
- **Non-isolated IDs per member.** Minimum 206,553, median 231,738, maximum 494,380. The minimum, median and maximum equal those of the existing `rakkan-phases shifts 2 2` over the 256 members.
- **`b`.** 31 in both modes for every member (derived from the counts: at most 494,380 IDs removed).
- **Smaller radii.** The table also holds `r ≤ 0` and `r ≤ 1` for every member. The two are the same graph, since radius 1 adds nothing (F-006). Every component there is a pair: 14,592 pairs over the 256 members, 31 to 1,139 per member.
- **Exploratory and confirmatory.** Member 0 at `r ≤ 2`, and members 11 and 38 at `r = 0`, were seen before the plan (7.5, Splits). The other 255 members at `r ≤ 2`, and the other 253 members at every radius, are confirmatory. H1 holds on the confirmatory instances alone.
- **Agreement.** For members 0, 11 and 38 the counts equal those of the independent Python (section 3.2). Every one of the 768 class files (256 members × 3 radii) gave the same `α` under HiGHS, Östergård and the Rust branch and bound, and the same totals.

### 2.2 H3: `r ≤ 2`, 511 maps, members 0, 11, 38 — fails

Command: `rakkan-phases conflicts 2 shifts,all 0,11,38 OUT --spot 10000000 --smooth`. All three members here are confirmatory (the 511 maps at `r ≤ 2` had not been computed before the plan).

| Member | Non-isolated | Edges | Components (size: count) | `N − α` | Ratio | `N − \|E\|`, `N − ν` | Own-read IDs |
|---|---|---|---|---|---|---|---|
| 0 | 2,202,031 | 1,101,299 | 2: 1,100,198; 3: 545 | 1,100,754 | 0.49988 | `N − 1,101,299`, `N − 1,100,743` | 65,913 |
| 11 | 2,046,354 | 1,023,441 | 2: 1,022,422; 3: 502; **4: 1** | 1,022,937 | 0.49988 | `N − 1,023,441`, `N − 1,022,925` | 65,787 |
| 38 | 2,059,674 | 1,030,096 | 2: 1,029,102; 3: 490 | 1,029,606 | 0.49989 | `N − 1,030,096`, `N − 1,029,592` | 66,010 |

- **The size part of the prediction fails for member 11.** Member 11 has one component of 4 IDs. It is a star: ID 2,702,951,058 conflicts with 51,327,703, 1,821,218,540 and 3,939,576,465, and these three do not conflict with one another, so `α = 3`. The orbit distances were recomputed directly from the plan's Python `fmt.py`, with explicit permutations and no syndrome algebra. The three edges are at distance 2. The three other pairs are at 4. The pair (2,702,951,058, 3,939,576,465) is at distance 2 already under a shift; the other two edges need a turn or mirror (shift distance 20 and 22). Per rule 7.2(f), H3 is reported as failed.
- **The deficiency part holds** for all three members.
- **`b`.** 31 in both modes for every member.
- **The 3-ID components.** For members 0, 11 and 38 these are 534, 490 and 476 paths, and 11, 12 and 14 triangles.

### 2.3 H2: `r ≤ 4`, 63 shifts and 511 maps, members 0, 11, 38 — fails

Command: `rakkan-phases conflicts 4 shifts,all 0,11,38 OUT --spot 10000000` (counted, all `2³²` IDs; one map per inverse pair). Every instance is confirmatory.

| Member | Maps | Non-isolated | Edges | Components (size: count) | Largest | Components > 8 | `N − α` | Ratio | `N − \|E\|`, `N − ν` |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 63 shifts | 81,350,234 | 41,076,627 | 2: 39,505,658; 3: 752,791; 4: 19,370; 5: 595; 6: 15 | 6 | 0 | 40,298,273 | 0.49537 | `N − 41,076,627`, `N − 40,289,905` |
| 11 | 63 shifts | 109,388,734 | 55,383,013 | 2: 52,700,155; 3: 1,271,929; 4: 40,925; 5: 1,677; 6: 85; 7: 6 | 7 | 0 | 54,056,331 | 0.49417 | `N − 55,383,013`, `N − 54,040,251` |
| 38 | 63 shifts | 77,332,003 | 39,028,435 | 2: 37,608,116; 3: 682,231; 4: 16,643; 5: 482; 6: 16 | 6 | 0 | 38,324,138 | 0.49558 | `N − 39,028,435`, `N − 38,317,230` |
| 0 | 511 maps | 606,881,068 | 327,271,530 | 2: 241,598,379; 3: 31,428,595; 4: 5,448,245; 5: 1,104,379; 6: 248,174; 7: 60,094; 8: 15,179; 9 to 17: 5,608 | **17** | 5,608 | 285,843,325 | 0.47100 | `N − 327,271,530`, `N − 284,424,311` |
| 11 | 511 maps | 631,468,507 | 341,641,037 | 2: 248,912,702; 3: 33,550,108; 4: 6,032,300; 5: 1,268,714; 6: 296,524; 7: 73,549; 8: 19,391; 9 to 15: 7,538 | **15** | 7,538 | 296,833,341 | 0.47007 | `N − 341,641,037`, `N − 295,273,439` |
| 38 | 511 maps | 603,459,024 | 325,256,070 | 2: 240,605,646; 3: 31,125,699; 4: 5,362,458; 5: 1,080,242; 6: 241,334; 7: 58,161; 8: 14,575; 9 to 18: 5,101 | **18** | 5,101 | 284,317,849 | 0.47115 | `N − 325,256,070`, `N − 282,927,613` |

- **The size part fails for the 511 maps.** The largest component has 17, 15 and 18 IDs for members 0, 11 and 38, against a predicted 8 at most. Between 5,101 and 7,538 components per member exceed 8 IDs. The output lists the IDs of the three largest in each instance. **With the 63 shifts it holds:** at most 6, 7 and 6 IDs. Per rule 7.2(f), H2 is reported as failed, since its prediction covers both map sets.
- **The deficiency part holds** in all six instances: 0.47007 to 0.49558, inside `[0.45, 0.51]`.
- **Every component was solved exactly** (at most 18 IDs, well below the 10⁶ of rule 7.2(b)). HiGHS, Östergård and the Rust branch and bound agree on every class: 19, 25 and 20 classes for the shifts, and 5,810, 7,763 and 5,313 for the 511 maps. So `cap` in registry mode is exact (rule 7.2(a)):
  - `α = N − 285,843,325 = 2^31.9006` for member 0 with the 511 maps;
  - `2^31.8967` for member 11 and `2^31.9012` for member 38;
  - `2^31.9817` to `2^31.9871` with the shifts.
- **Open mode** (`N − |non-isolated|`): `2^31.7706` to `2^31.7816` with the 511 maps, and `2^31.9628` to `2^31.9738` with the shifts.
- **`b`.** 31 in both modes in every instance, as the plan derived from the earlier counts.
- **Agreement with the earlier report.** The non-isolated counts equal those of [shifted tiles](2026-12-05-shift-codes.md), section 2, for all six instances. That report counted them with `rakkan-phases shifts`, through a different collection: a set of IDs rather than a list of edges.
- **NC4 and NC5.** No odd pattern had a solution, and relabelling left every histogram and `α` unchanged.

### 2.4 H4: `r ≤ 6`, 63 shifts, member 0 — holds

Command: `rakkan-phases stream-bounds 6 shifts 0 4 --budget 12600`. Confirmatory. Edges are enumerated through one map of each inverse pair (33 of the 63) in every pass, and are not stored.

**The passes.**
- **Pass 1** counts the degrees, with multiplicity, in a byte per ID.
- **Each round of leaf removal** is two passes:
  - the degrees among the IDs still in play (the IDs of degree 0 join the set);
  - a pass that takes every leaf into the set and removes its one neighbour. Of an edge whose two ends both have degree 1, the smaller ID is taken.
- **Each removed ID and the leaf that removed it form a matching** (a leaf has one neighbour), so `N − ν` bounds `α` from above.
- **Rounds stop** when no leaf is left, when no ID is left, or before the time budget would run out.
- **Clean-up.** The IDs still in play join the set, except the larger end of each edge among them.
- **The check pass** goes through all 63 maps. It computes every read word directly and counts the arcs with both ends in the set.

**Results** (counted, all `2³²` IDs).

| Quantity | Value |
|---|---|
| Edges found in pass 1, with multiplicity | 4,833,093,114 (mean degree 2.2506; model 2.2; largest degree 17) |
| Non-isolated IDs | 3,836,473,858 |
| Open mode `cap = N − \|non-isolated\|` | 458,493,438 = `2^28.772` |
| Caro–Wei, Turán (degrees with multiplicity) | `2^30.6724`, `2^30.2993` |
| Rounds of leaf removal | 66, stopped by the time budget; the set held 2,515,360,653 IDs, with 8,353,388 still in play |
| Clean-up | 2,758,052 of the 8,353,388 joined the set |
| Check pass | 9,666,186,228 arcs through the 63 maps (twice pass 1's count, as symmetry requires); arcs with both ends in the set: **0** |
| **Independent set, checked** | **2,518,118,705 = `2^31.2297` (0.5863 N)** |
| Matching from the leaf removal | ν = 1,771,253,255, so `α ≤ N − ν = 2,523,714,041 = 2^31.2329` (0.5876 N) |

Rounds, the set's growth: 1,423,145,484 after round 1, 1,882,147,610 after round 2, 2,116,775,571 after round 3 (below `2³¹ = 2,147,483,648`), and 2,253,785,498 after round 4. From round 40 on, each round took fewer than 7,000 leaves; the last took 39.

- **The independent set exceeds `2³¹`.** It has 2,518,118,705 IDs and was checked to have no inner edge. In registry mode, `α ∈ [2^31.2297, 2^31.2329]`; both ends lie in `[2³¹, 2³²)`, so **`b = 31` is decided** (rule 7.2(e)). Both ends are rigorous in the sense of rule 7.2(d): an explicit, checked set below, and a matching of true edges above. Its width is 5,595,336 IDs (0.22 % of `α`).
- **Open mode.** `cap = 2^28.772` lies within a factor 2 of `N · e^(−2.2) = 2^28.826` (ratio 0.963), as predicted.
- **H4 holds.**
- **Against the estimates of the plan** (none of which decides anything here):
  - The Karp–Sipser value `α ≈ 0.589 N` is slightly above the upper end found (0.5876 N).
  - The random-order greedy value 0.527 N is below the set found.
  - Caro–Wei and Turán do not reach `2³¹`.
  - The graph is not the Poisson graph of the model (the degree mean with multiplicity is 2.25, and shifts of low rank add structure). The leaf removal also leaves a core of about 8.35 million IDs, where the model predicts none below mean degree `e`.
- **The method where `α` is known.** The same command at `r ≤ 4` (shifts, member 0; `sb4.md`) gives 81,350,234 non-isolated IDs and 41,076,627 edges, equal to the exact `conflicts` run (H2). Its set has `N − 40,298,278` IDs and its matching gives `N − 40,289,165`. That interval contains the exact `α = N − 40,298,273`: the set is 5 IDs below the maximum. Two runs of it gave the same output byte for byte.
- **Cost.** 12,954 s of wall time (3.6 h) on 4 threads, 49,786 s of CPU, peak 6.26 GiB.
  - Pass 1 took 122 s, each round 157 to 330 s, and the check pass 963 s.
  - The plan estimated 1 to 3 core-hours per pass. A pass took about 2 minutes on 4 threads, roughly 8 core-minutes.
  - The time went into the long tail of rounds. The set was already above `2³¹` after round 4, at about 20 minutes (1,223 s).

### 2.5 H5 to H8 — not run in this study

- **H5** (`r ≤ 6`, 511 maps, member 0) was not run. Plan 7.5 runs it only after a separate decision.
- **H6** (the uniform-even-word model per map) was not run.
- **H7** (calibration on `R1` and `R2`) was not run.
- **H8** (the sub-chip directed relation of plan 6.5) was not run. Its seed, the first unused value of the form `0x7215_00NN`, is therefore not fixed here. This report's code uses `0x7215_0008` (the spot check), `0x7215_0009` (a constant of the NC5 relabelling) and `0x7215_0013` (a unit test), so 6.5 would take the first value not used by then.

## 3. Controls and baselines

### 3.1 Rust reproduction of the plan's section 9.2 (plan 7.4) — reproduced

From `conflicts 2 shifts,all 0,11,38` (above), member 0:
- `r = 0`, 63 shifts: 51 pairs;
- `r = 0`, 511 maps: 484 pairs;
- `r ≤ 2`, shifts: 191,190 pairs, 21 paths of 3 and 1 triangle, so `α = N − 191,213`, with `N − |E| = N − 191,235` and `N − ν = N − 191,212`; 224 own-read IDs.

Members 11 and 38 at `r = 0`: 55 and 51 pairs. With the 177,487 smooth IDs of F-097 removed, member 0 at `r = 0`: registry `cap = N − 177,538`, open `cap = N − 177,589`. All equal the plan's values, so rule 7.2(c) did not stop the run.

### 3.2 Two implementations (plan 7.4) — agree

The plan's Python `full.py` (appendix of the plan, SHA-256 `fd40ea21…`; `fmt.py` `e3b182d8…`; both checked against the plan's text) was run on members 0, 11 and 38 with both map sets at `r ≤ 2`. On every one of the six rows it gives the same values as the Rust `conflicts`:
- the number of solutions;
- the non-isolated, edge and own-read counts;
- the component sizes;
- `N − α`, `N − |E|` and `N − ν` (the greedy matching in the same edge order).

Its rank histograms of `A_σ` also equal the existing `rakkan-phases shifts`. The script `compare.py` (appendix) did the comparison. Python run: 811 s wall on one core, peak 1.14 GiB.

### 3.3 Negative controls (plan 7.3)

| Control | Requirement | Result | Verdict |
|---|---|---|---|
| NC1, the key ignored (`d(σ(p(x)), p(y))`), member 0, shifts, `r = 0` | the count differs from 102 | 94 non-isolated IDs (102 with the key) | has power |
| NC2, the 24 shifts with `dx ∈ {1, 2, 3}` (not closed under inverses), member 0 | non-reciprocated pairs appear | `r = 0`: 36 pairs, none reciprocated; `r ≤ 2`: 164,416 pairs, none reciprocated | has power |
| NC3 (i), member 0's maximum independent set at `r ≤ 2` (shifts) under member 11's key | within ±20 % of member 11's own edge count (little power, as the plan says) | it holds 111,112 of member 11's 111,119 edges (0.99994) | within ±20 % |
| NC3 (ii), `\|E₀ ∩ E₁₁\| / \|E₀\|` at `r ≤ 2`, shifts | key dependence supported if below 10 % | 0 of 191,235 (0 %); 0 in every rank class of `A_σ` (16, 21, 22, 24, 26, 27, 29, 30, 31; no edge of member 0 comes from the rank-8 shifts at this radius) | supported |
| NC4, odd patterns | no solution | 0 solutions in every run (`conflicts` at `r ≤ 2` and `r ≤ 4`, and `stream-bounds` at `r ≤ 6`) | as derived |
| NC5, a bijection of the IDs before the components | component sizes and `α` unchanged | unchanged in every instance of every `conflicts` run | as required |

### 3.4 Further checks (plan 7.4)

- **Symmetry.** At `r ≤ 2`, through every map, every arc has its reverse at the same least weight. This held for all 256 members (shifts) and for members 0, 11 and 38 (511 maps). NC2 shows that the check has power.
- **Edge verification.** Every solution of every `conflicts` run, and of the check pass of `stream-bounds`, was checked by its read word.
- **One map per inverse pair.** At `r ≤ 2` the enumeration through one map of each inverse pair gave the same edge set as the enumeration through every map, in every instance.
- **Completeness spot check** (tested on samples). For `10⁷` IDs from the xorshift32 stream of `0x7215_0008`, every map's moved read was decoded with `rakkan_detect::Decoder` at the radius of the run (unit weights). Every other ID decoded had to be an edge. The seed is the first value of the form `0x7215_00NN` not used before in the repository (searched).

  | Radius | Member | 63 shifts: decoded other IDs, missing | 511 maps: decoded other IDs, missing |
  |---|---|---|---|
  | `r ≤ 2` | 0 / 11 / 38 | 911, 0 / 515, 0 / 563, 0 | 5,163, 0 / 4,762, 0 / 4,870, 0 |
  | `r ≤ 4` | 0 / 11 / 38 | 191,220, 0 / 257,048, 0 / 181,923, 0 | 1,523,212, 0 / 1,588,187, 0 / 1,512,326, 0 |

  With no miss among `n` decoded partners, the one-sided Clopper–Pearson upper bound on the miss rate at confidence `1 − 0.05/12` is `1 − (0.05/12)^(1/n)`. The divisor 12 is the plan's Bonferroni correction. The plan's 12 cells were the six of 6.5 and these six at one radius. 6.5 was not run, and the 12 intervals reported here are the six cells at `r ≤ 2` and the six at `r ≤ 4`, so the correction still covers every interval reported. That bound is 0.0060 to 0.011 for the shifts at `r ≤ 2` (515 to 911 partners), 0.0011 to 0.0012 for the 511 maps at `r ≤ 2`, 2.1 · 10⁻⁵ to 3.0 · 10⁻⁵ for the shifts at `r ≤ 4`, and 3.5 · 10⁻⁶ to 3.6 · 10⁻⁶ for the 511 maps at `r ≤ 4`. These describe the sample. They do not prove the enumeration complete; its completeness is derived from the algebra (plan 5.1). At `r ≤ 4` the decoder rejects ties, so a read with two packets at distance 4 is not decoded. Such a read is not a miss.
- **Not run: brute force on the smallest space** (the `R1` slice `k = 8` and the `R2` toy). These spaces belong to H7, which was not run. At the radii of H1 to H4 the `k = 8` slice is an empty graph (plan 9.3).

## 4. Deviations from the plan

The plan is unchanged. The run differs from it in these ways.

1. **A third subcommand and options.** Plan 7.6 names `conflicts` and `stream-bounds` "for example". A third, `conflict-controls`, runs NC1 and NC2. `conflicts` takes `--spot N` (the spot check), `--smooth` (F-097 removed) and `--threads N`. It accepts a list of map sets (`shifts,all`) and a member range (`0..255`).
2. **Edges are not written as `(x, y, σ)`.** Writing every edge at `r ≤ 4` with 511 maps would need several GB per member, against about 12 GB of free disk. `conflicts` keeps the edges in memory and writes to `OUT` one line per component class (size, count, `α`, edges). Its digests are given in section 6. NC3 needs the maps an edge is found through; at `r ≤ 2` those are kept in memory and reported by rank class.
3. **The solvers ran on component classes, not on each component** (section 1.2). Components of at most 8 IDs were grouped by isomorphism; larger ones were solved one by one. `α` is invariant under isomorphism, so the result is the same. There are hundreds of millions of components, so solving each one in HiGHS was not practical.
4. **The H3 run added the shifts, the spot check and `--smooth`.** Plan 7.6 lists `conflicts 2 all 0,11,38`. The run used `conflicts 2 shifts,all 0,11,38 --spot 10000000 --smooth`. That one run also gives the Rust reproduction of section 9.2 (7.4), which needs the shifts and the smooth set, and the spot check for the shifts.
5. **The spot check was run at `r ≤ 4` as well as `r ≤ 2`.** The plan's six cells (members × map sets) are reported at both radii, 12 intervals in all, under the plan's Bonferroni divisor 12 (section 3.4).
6. **Brute force on `R1` (`k = 8`) and `R2` was not run.** These belong to H7 (section 3.4).
7. **The `stream-bounds` construction differs from the plan's wording in three details.**
   - **Leaf removal runs in parallel rounds.** Each round takes every current leaf at once, and of an isolated edge only the smaller ID. A sequential leaf removal takes one leaf at a time.
   - **The remainder is handled differently.** The plan says "then greedy by minimum degree on what remains". Rounds of leaf removal ran until the time budget (66 rounds). Leaves were still being taken then, 39 in the last round. The 8,353,388 IDs still in play were handled by one clean-up pass: all of them except the larger end of each edge among them. That is the "removal of one end per edge" construction of plan section 4, not greedy by minimum degree. It cannot lower the checked set; a minimum-degree greedy would likely have added more of these 8.35 million IDs.
   - **The number of rounds depends on the machine.** The rounds stop on a time budget, so their number depends on the speed of the machine. The output's digest therefore reproduces only where the same number of rounds completes. Each completed round is deterministic, which `sb4.md` shows byte for byte.
   - **The matching for `N − ν` comes from the leaf removal.** Each removed ID is paired with the leaf that removed it. The plan's pass (2) used a greedy maximal matching on a bitmap. A parallel greedy matching gave different sizes on two runs (a race), so the output was not reproducible. The leaf-removal matching is deterministic. The plan's lower bound `N − 2ν'` needs a maximal matching and was not computed. Caro–Wei is reported instead.
8. **Degrees with multiplicity.** At `r ≤ 6` an edge found through two maps is counted twice, since edges are not stored. Each degree is therefore an upper bound. Caro–Wei and Turán stay valid lower bounds with upper bounds on the degrees (plan section 4). A leaf found by its counted degree 1 is a true leaf.
9. **The machine has no shared lock script** (section 1.3), as in the [structural counts](2026-12-12-structural-counts.md), Departures item 4. Where such a script exists, a heavy run should go through it. These runs were not.
10. **Defects found and fixed during the run.**
    - In the first H3 run, the NC3 (i) line was wrong: the run over the 511 maps overwrote member 0's shift set with an empty one. The defect was fixed and the run repeated. The digests in section 6 are of the repeated run. The H1 run, with shifts only, was not affected. It was repeated with the final binary and gave the same digest (section 6).
    - The first starts of H4 were stopped within their first minutes and restarted after two changes. Run times were moved out of the standard output. The racy matching was replaced (item 7). No result of those starts is used.

## 5. What is counted, tested, derived, estimated and not covered

- **Counted.** These are exact over all `2³²` IDs, through the algebra of plan 5.1, with every solution checked by its read word:
  - the edges, components, `α`, open-mode counts and bounds of H1, H2 and H3;
  - the degrees, the matching and the open-mode count of H4;
  - the size of H4's independent set, and the check that it has no inner edge;
  - the controls NC1 to NC5.
- **Derived.**
  - Completeness of the enumeration (plan 5.1).
  - Symmetry for inverse-closed map sets (plan 2.4); the run also shows it at `r ≤ 2`.
  - `α` is additive over components.
  - Caro–Wei and Turán stay valid with upper bounds on the degrees.
  - `N − ν ≥ α` for any matching of true edges.
  - The meaning of the capacities in registry and open mode (plan 2.5).
- **Tested** (finite inputs):
  - the spot check (`10⁷` IDs per cell);
  - the unit tests (section 1.1);
  - the solvers on graphs of known `α`;
  - the agreement of the independent Python with the Rust on six instances.
- **Estimated.** The predictions of plan 7.1 (Poisson model, Karp–Sipser) are estimates. This report compares counts with them and does not test the models.
- **Assumed.** `CM-0` and `CM-t` as descriptions of real reads, and decodable hypotheses (plan 2.3). These are structural capacities: image-based criteria can only lower them.
- **Not covered.**
  - H5 to H8.
  - Sub-chip phases (`CM-s`).
  - The `R1`, `R2` and `R3` spaces.
  - The plain code.
  - Members other than 0, 11 and 38 at `r ≤ 4`, and other than 0 at `r ≤ 6`.
  - The formats of plan 6.4.
  - A full-scale upper bound below `2³¹` in a dense regime (still open, plan 10).
  - The literature of plan 11, which was not re-read: this report uses only the definitions of the bounds, not their sources' theorems.

## 6. Reproduce

Build with the pinned toolchain, then run each job under the limits of section 1.3 (for example `ulimit -v 8388608; export MALLOC_ARENA_MAX=2`). Run time goes to standard error, outside the digests.

```sh
cargo +1.97.1 build --release --locked -p rakkan-eval --bin rakkan-phases
P=target/release/rakkan-phases
$P conflicts 2 shifts 0..255 runs/cg/r2-shifts > r2-shifts.md                          # H1
$P conflicts 2 shifts,all 0,11,38 runs/cg/r2-m3 --spot 10000000 --smooth > r2-m3.md   # H3, 9.2 reproduced, spot check
$P conflicts 4 shifts,all 0,11,38 runs/cg/r4 --spot 10000000 > r4.md                   # H2
$P stream-bounds 6 shifts 0 4 --budget 12600 > sb6.md                                   # H4
$P stream-bounds 4 shifts 0 4 > sb4.md                                                  # H4's method where α is known
$P conflict-controls 4 > controls.md                                                    # NC1, NC2
$P shifts 2 2 > shifts-2-2.md                                                           # existing; 7.4 comparison
(cd runs/cg/r2-shifts && LC_ALL=C python3 -I /path/to/solve.py classes-*.txt) > r2-shifts-solve.txt   # likewise for r2-m3 and r4
python3 -I judge.py r2-shifts.md 2 3 0.49 0.51               # H1; H3: the 511-map rows of r2-m3.md; H2: r4.md 4 8 0.45 0.51
(for a in "0 2 shifts" "11 2 shifts" "38 2 shifts" "0 2 all" "11 2 all" "38 2 all"; do python3 -I full.py $a; done) > full-r2.txt
python3 -I compare.py full-r2.txt r2-m3.md
```

| Output | SHA-256 | Wall time | Peak memory |
|---|---|---|---|
| `r2-shifts.md` (H1) | `30a807ffc832a43e2ef34d6f8fc5b3b6867072fdecb819127b41e2a0ee59e8c7` | 803 s | 0.84 GiB |
| `r2-m3.md` (H3, 7.4) | `1f08461c1d465f3d92042f525479f3cda1f0ae237f054ac350a89b2d7ba93ed1` | 847 s | 0.92 GiB |
| `r4.md` (H2) | `151f4a5ddfe9bfdf16e7abb1af46a4430d1a2d1cde56f55a2a9d277241378a7e` | 3,088 s | 5.43 GiB |
| `sb6.md` (H4; see Deviations, item 7, on its rounds) | `1d95a8960e57338e166ce49f3ddd7c3278a59cbf9377822293c51d7d6ad762d5` | 12,954 s | 6.26 GiB |
| `sb4.md` | `ba784de68245237b513d1317dd93fe1295cfd0b897a8f9ff9c06f5d1e2a2fb36` | 66 s | 6.26 GiB |
| `controls.md` | `e0c93778d1c263a0de9cc91f7a75b944c0df4ff1302f2ad55c889bdc8bb6ba09` | 7 s | 0.26 GiB |
| `shifts-2-2.md` (existing command) | — (its output holds its run times) | 262 s | 0.76 GiB |
| class files, concatenated in name order (`cat $(LC_ALL=C ls -1 DIR/classes-*.txt) \| sha256sum`) | `r2-shifts` `665ab24f12e0ceed026cd276eaa2e7e8a9d20e0df0b15c7509e9ebee9fa94f66`; `r2-m3` `20619c28fe7db9d228c79486b4e238b2a261b0dee25bdf9795ac7d1d4dccb336`; `r4` `477d3fe1207a168f8491671fd54ce9977f269d34303780d34d62220493366514` | — | — |
| `full-r2.txt`, without its `time` lines (`grep -v ' time '`) | `51f890beab09723ce7673a2dfba842447adbff9f0b64515a61e6e570344f81f6` | 811 s | 1.14 GiB |
| `r2-shifts-solve.txt` | `4d7218ab8701e161e1971637f35e0cee948713052b5ff1b1e7ad90b3d048c34e` | — | — |
| `r2-m3-solve.txt` (H3; all 18 class files agree) | `d369e71235126483b7451a8a8900f45fdb39b758840e3a731439c00da6e3bdfc` | — | — |
| `r4-solve.txt` (H2; run from `runs/cg` as `solve.py r4/classes-*.txt`, so its file names carry the `r4/` prefix; all 6 class files agree) | `c3fb2abebd1e11a9ffbea42ba52a4483f1a8c32c5e5a15d89ac430ec99408cff` | 5 s | 0.04 GiB |

**Repeated runs.**
- After the last functional change to the code, `r2-shifts`, `r2-m3`, `r4` and `controls` were run again. Their outputs and class files were byte-identical to the digests above.
- `sb4.md` was the same on three runs.
- The final source differs from the binary of those re-runs only in how two string literals are written. With it, `controls.md` and `sb4.md` were again identical.
- The H4 run (3.6 h) was not repeated.
- The wall times above are those of the first runs. During the repeated `r2-shifts` run, the tests and the default output check ran on the same machine.

**Other checks of the change.**
- `cargo +1.97.1 test --locked -p rakkan-eval` passes: 82 tests, 10 of them in `rakkan-phases`.
- `rakkan-eval --synthetic 100` still gives the three digests of `crates/rakkan-eval/default-output.sha256`.
- `cargo clippy` reports no warning in the added code. It was run with the default toolchain 1.97.0 and `--ignore-rust-version`, since 1.97.1 has no clippy here.

## Appendix: the scripts of this report

The four scripts below were written for this report and are not committed. Their full text is here. Digests (SHA-256):
- `solve.py` `6886580f96eb72a49a239f5686606d5892e91b04f9506c74270d67a74b0d7e29`
- `compare.py` `ae8bbc98b5afe1f3900720eb64461e6b5a311305e99362c86a5cdd7e87f4403a`
- `judge.py` `1e74845483d0a9455651d95b676855d1f20e204f504b89cb011624e9287690ce`
- `runjob.py` `3d24f217d39c5ed90ad587448e9c3072d564d5d4baba85136c4487058927c068`

`fmt.py` and `full.py` are those of the plan's appendix, checked against its digests.

`solve.py`: the two exact solvers of section 1.2.

```python
# Exact alpha of every component class written by `rakkan-phases conflicts` (files classes-*.txt),
# by two independent solvers: (a) an integer program solved by HiGHS (edge constraints plus one
# clique inequality per triangle); (b) Ostergard's maximum-clique algorithm on the complement.
# Both must equal the alpha written by the Rust tool (a third, branch-and-bound value).
# usage: python3 -I solve.py classes-*.txt
import sys, itertools, highspy

def ilp(k, edges):
    h = highspy.Highs(); h.setOptionValue('output_flag', False)
    inf = highspy.kHighsInf
    for v in range(k):
        h.addVar(0.0, 1.0); h.changeColCost(v, -1.0); h.changeColIntegrality(v, highspy.HighsVarType.kInteger)
    adj = [set() for _ in range(k)]
    for u, v in edges:
        adj[u].add(v); adj[v].add(u)
        h.addRow(-inf, 1.0, 2, [u, v], [1.0, 1.0])
    for a, b, c in itertools.combinations(range(k), 3):
        if b in adj[a] and c in adj[a] and c in adj[b]:
            h.addRow(-inf, 1.0, 3, [a, b, c], [1.0, 1.0, 1.0])
    h.run()
    assert h.getModelStatus() == highspy.HighsModelStatus.kOptimal, h.modelStatusToString(h.getModelStatus())
    return round(-h.getInfo().objective_function_value)

def ostergard(k, edges):
    # maximum clique of the complement of the graph (k vertices, given edges)
    e = set(map(frozenset, edges))
    adj = [set(j for j in range(k) if j != i and frozenset((i, j)) not in e) for i in range(k)]
    c = [0] * k; best = [0]; found = [False]
    def expand(U, size):
        if not U:
            if size > best[0]:
                best[0] = size; found[0] = True
            return
        U = sorted(U)
        while U:
            if size + len(U) <= best[0]: return
            i = U[0]
            if size + c[i] <= best[0]: return
            U = U[1:]
            expand([j for j in U if j in adj[i]], size + 1)
            if found[0]: return
    for i in range(k - 1, -1, -1):
        found[0] = False
        expand([j for j in range(i + 1, k) if j in adj[i]], 1)
        c[i] = best[0]
    return best[0]

print(f'HiGHS {highspy.Highs().version()}')
for path in sys.argv[1:]:
    classes = comps = verts = deficiency = 0; maxk = 0
    for line in open(path):
        f = line.split()
        k, count, alpha = int(f[1]), int(f[3]), int(f[5])
        edges = [tuple(map(int, t.split('-'))) for t in f[7:]]
        a, b = ilp(k, edges), ostergard(k, edges)
        assert a == b == alpha, (path, line, a, b)
        classes += 1; comps += count; verts += count * k; deficiency += count * (k - alpha); maxk = max(maxk, k)
    print(f'{path}: {classes} classes, {comps} components, largest {maxk}, non-isolated {verts}, N - alpha = {deficiency}: HiGHS, Ostergard and Rust agree')
```

`compare.py`: the comparison of section 3.2.

```python
# Compare the counts of the independent Python full.py (plan appendix) with the Rust
# `rakkan-phases conflicts` table, row by row (member, maps, r).
# usage: python3 -I compare.py PY_OUTPUT RUST_MARKDOWN
import sys, re, ast
py = {}
cur = None
for line in open(sys.argv[1]):
    m = re.match(r'member (\d+) maps (\w+)\((\d+)\) r<=(\d+): hits (\d+)', line)
    if m:
        cur = (int(m[1]), m[2], int(m[4])); py[cur] = {'hits': int(m[5])}; continue
    if cur is None: continue
    d = py[cur]
    if m := re.search(r'non-isolated IDs (\d+), edges (\d+), own-read IDs (\d+)', line):
        d.update(nonisolated=int(m[1]), edges=int(m[2]), own=int(m[3]))
    if m := re.search(r'component sizes (\{.*?\}), components >60: (\d+)', line):
        d.update(sizes=ast.literal_eval(m[1]), big=int(m[2]))
    if m := re.search(r'alpha\(G\) = 2\^32 - (\d+); lower N-\|E\| = 2\^32 - (\d+), upper N-matching = 2\^32 - (\d+)', line):
        d.update(deficiency=int(m[1]), lowerE=int(m[2]), match=int(m[3]))
rust = {}
for line in open(sys.argv[2]):
    f = [c.strip() for c in line.split('|')[1:-1]]
    if len(f) < 12 or not f[0].isdigit(): continue
    key = (int(f[0]), f[1].split()[0], int(f[2]))
    sizes = {int(a): int(b) for a, b in (p.split(': ') for p in f[7].split(', '))} if f[7] else {}
    e, m = re.findall(r'N − (\d+)', f[10])
    rust[key] = dict(hits=int(f[3]), nonisolated=int(f[4]), edges=int(f[5]), own=int(f[6]), sizes=sizes, big=0,
                     deficiency=int(f[8]), lowerE=int(e), match=int(m))
bad = 0
for key, d in sorted(py.items()):
    r = rust.get(key)
    if r is None:
        print(key, 'not in the Rust output'); bad += 1; continue
    diff = {k: (d[k], r[k]) for k in d if d[k] != r[k]}
    print(key, 'agree on', ', '.join(sorted(d)) if not diff else f'DIFFER {diff}')
    bad += bool(diff)
print('rows compared:', len(py), 'differences:', bad)
sys.exit(1 if bad else 0)
```

`judge.py`: decision rules 7.2 applied to a `conflicts` table (maximum component size and the range of the deficiency ratio).

```python
# Apply the decision rules of plan 7.1/7.2 to a `rakkan-phases conflicts` table.
# usage: python3 -I judge.py RUST_MARKDOWN R MAXCOMP LO HI
import sys
path, R, maxcomp, lo, hi = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4]), float(sys.argv[5])
rows = []
for line in open(path):
    f = [c.strip() for c in line.split('|')[1:-1]]
    if len(f) < 12 or not f[0].isdigit() or int(f[2]) != R: continue
    sizes = {int(a): int(b) for a, b in (p.split(': ') for p in f[7].split(', '))} if f[7] else {}
    rows.append((int(f[0]), f[1].split()[0], int(f[4]), int(f[5]), sizes, int(f[8])))
ok_all = True
agg = {}
for n, maps, ni, e, sizes, d in rows:
    big = max(sizes) if sizes else 0
    ratio = d / ni if ni else float('nan')
    ok = big <= maxcomp and lo <= ratio <= hi
    ok_all &= ok
    for k, c in sizes.items(): agg[k] = agg.get(k, 0) + c
    if not ok or len(rows) <= 12:
        print(f'member {n} {maps}: non-isolated {ni}, edges {e}, largest component {big}, (N-alpha)/non-isolated {ratio:.5f} -> {"holds" if ok else "FAILS"}')
nis = sorted(r[2] for r in rows); rat = sorted(r[5] / r[2] for r in rows); big = sorted(max(r[4]) for r in rows)
print(f'{len(rows)} rows at r<={R}: non-isolated min/median/max {nis[0]}/{nis[len(nis)//2]}/{nis[-1]}; ratio min/max {rat[0]:.5f}/{rat[-1]:.5f}; largest component over rows {big[-1]}')
print('components over all rows (size: count):', dict(sorted(agg.items())))
print('verdict:', 'holds' if ok_all else 'fails', f'(largest component <= {maxcomp}, ratio in [{lo}, {hi}] for every row)')
```

`runjob.py`: the limits of section 1.3, with wall time and peak resident memory.

```python
# usage: python3 -I runjob.py OUT ERR -- cmd args...  (8 GiB address-space limit, MALLOC_ARENA_MAX=2)
import os, resource, subprocess, sys, time
out, err = sys.argv[1], sys.argv[2]; cmd = sys.argv[4:]
def lim():
    resource.setrlimit(resource.RLIMIT_AS, (8388608 * 1024, 8388608 * 1024))
env = dict(os.environ, MALLOC_ARENA_MAX='2')
t0 = time.time()
with open(out, 'wb') as o, open(err, 'wb') as e:
    p = subprocess.run(cmd, stdout=o, stderr=e, preexec_fn=lim, env=env)
wall = time.time() - t0
ru = resource.getrusage(resource.RUSAGE_CHILDREN)
line = f'exit {p.returncode} wall {wall:.1f} s user {ru.ru_utime:.1f} s sys {ru.ru_stime:.1f} s maxrss {ru.ru_maxrss/1048576:.2f} GiB cmd {" ".join(cmd)}\n'
with open(err, 'a') as e: e.write(line)
print(line, end='')
```
