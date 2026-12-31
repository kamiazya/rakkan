# Valid ID spaces and joint codebook quality (research specification)

**Specification version `vids-0.1` (2026-12-12). A research definition, not a guarantee.** It defines which IDs of a format can be issued under a stated quality profile, how much evidence supports that, and how large a set of IDs can be issued together. Nothing here changes a format, a level, a policy, the issuer or the default output. The research questions are in the public issues "Research valid ID spaces and effective watermark capacity" (kamiazya/rakkan#35) and "Define a versioned valid-ID-space and joint codebook quality contract" (kamiazya/rakkan#36).

"Capacity" here means **how many IDs can be issued together under a profile**. That is not the payload width that [capacity by image size](../contributing/results/2026-12-01-capacity.md) studies: that report keeps the 32-bit ID and asks which image sizes still read it.

Each statement carries a status, listed in section 8: **definition**; **derived** (proved by hand here or in a cited source; `proved` in the [findings](../contributing/findings.md)); **counted** (exhaustive enumeration); **tested** (a test with stated inputs; a finite test is not a guarantee); **measured** (images or samples, cited); **estimated** (under a named model); **assumed**; **unknown**.

## 1. Notation

| Symbol | Meaning |
|---|---|
| `f` | A format of [formats](formats.md), for example `rakkan-poc/parity/c1-blue`. |
| `k` | ID bits of `f`. All current formats: `k = 32`. |
| `p_f(x)` | The 64-bit packet of ID `x` (`packet_coded`, `crates/rakkan-format/src/internals.rs`). |
| `g`, `m(x) = p_f(x) ⊕ g` | The key's 64 chips; the mark's pattern. |
| `Π` | A quality profile (section 3). |
| `c ∈ C(Π)` | A per-ID criterion of `Π`. `C_S(Π)` holds the set criteria (section 4). |
| `v_c(x)` | Whether `x` truly meets `c`: true or false. Often not observable. |
| `σ_c(x)` | The evidence status of `c` for `x`: `pass`, `fail` or `unknown`. |
| `ℓ` | Evidence requirement: for each criterion, the weakest evidence kind accepted, and a confidence `1 − δ_c` where the kind is statistical. |
| `N`, `A`, `V`, `E`, `F`, `U`, `NF` | The sets of section 2. |
| `S` | An issued set, `S ⊆ A`. |
| `cap(Π)`, `cap_E(Π, ℓ)` | Capacity in truth, and capacity supported by evidence (section 4). |
| `λ` | The number of logical IDs an application needs. |

## 2. The sets

### 2.1 Nominal IDs `N`

`N_f = {0, 1}^k`, every value of the ID field, `|N_f| = 2^k = 2³²`. The ID bits are copied into packet bits 16–47 verbatim, so `p_f` is injective (`packet_coded`, `crates/rakkan-format/src/internals.rs`; [specification](specification.md), section 3).

### 2.2 Structurally admissible IDs `A`

`A_f ⊆ N_f` is the set of IDs that the format's embedder accepts and whose packet its detector can return. It is fixed by the format version, does not depend on images, and changing it makes a new format.

**For all three current formats, `A = N`.**

- The embedding takes any `u32`, with no check: `embed` and `embed_level` (`crates/rakkan-embed/src/lib.rs`), and `embed_coded` (`crates/rakkan-embed/src/internals.rs`), which both call.
- The decoder accepts any packet within the radius (`Decoder::new`, `Decoder::decode`, `crates/rakkan-detect/src/internals.rs`), and so does the search of every level (`LevelDetector`, `crates/rakkan-detect/src/level.rs`). The decision can return `Detected(id)` for any `id` (`Decision` and `Detection::decide`, `crates/rakkan-detect/src/lib.rs`).
- [Formats](formats.md), "Seed family and registry", says that certain-collision IDs are "not to be issued", and that no issuer applies this rule yet.
- Two experiments narrow the IDs. Neither is part of `A`:
  - the research issuer `rakkan-phases issue` (`issue` in `crates/rakkan-eval/src/bin/rakkan-phases.rs`; its documentation says "Nothing here is used by the embedding or the detector");
  - the opt-in rejection `Detection::drop_smooth` (`crates/rakkan-detect/src/lib.rs`), which is outside the public API and is there for the harness.
  Here they are criteria of a profile.
- **Sampling, not admissibility.** The harness draws IDs from a nonzero xorshift32 state (`Prng`, `crates/rakkan-eval/src/main.rs`), and xorshift32 maps nonzero states to nonzero states. So no stream-drawn trial embeds ID 0; it can be listed only with `--ids`. Measurements on stream IDs are samples of `N ∖ {0}`.

The current filters depend on the key, for example the smoothness of `p(x) ⊕ g` and the certain collisions of one family member. So they are **key-specific criteria** of a profile (section 3), not part of `A`. A future format may have `A ⊊ N`: reserved values, or a constrained code (kamiazya/rakkan#13).

### 2.3 Criteria and three-valued status

A profile names its criteria `C(Π)`. Each `c` is a predicate on one ID with a threshold, for example "`FA_Π(x) ≤ ε_FA`" or "no whole-chip map reads `m(x)` as another packet". Evidence assigns a status:

- `σ_c(x) = pass`: evidence of kind at least `ℓ(c)` shows that `c` holds. For a rate: the one-sided `1 − δ_c` upper bound is at most the threshold, or a proof or exact count shows it.
- `σ_c(x) = fail`: evidence shows that `c` does not hold. For a rate: the lower bound exceeds the threshold, or an exact count shows it.
- `σ_c(x) = unknown`: otherwise. This includes "not evaluated", an interval that contains the threshold, and evidence weaker than `ℓ(c)`.

**Unknown is not fail.** The status of `x` under `Π` combines its criteria in the strong Kleene conjunction:
- `fail` if any criterion is `fail`;
- otherwise `unknown` if any is `unknown`;
- otherwise `pass`.

The same rule combines the members and the set criteria of an issued set (section 4). An upper bound that sums terms, such as a union bound, is `unknown` if any term has no upper bound. A trivially valid term (a probability of at most 1) may be used instead; it is then reported as such.

### 2.4 The sets and their inclusions

| Set | Definition |
|---|---|
| `V(Π)` (valid) | `{x ∈ A : v_c(x) for every c ∈ C(Π)}`: in truth |
| `E(Π, ℓ)` (evidence-supported) | `{x ∈ A : σ_c(x) = pass for every c, each at evidence ≥ ℓ(c)}` |
| `F(Π)` (known invalid) | `{x ∈ A : σ_c(x) = fail for some c}` |
| `NF(Π)` (no known failure) | `A ∖ F(Π)` |
| `U(Π, ℓ)` (undecided) | `NF(Π) ∖ E(Π, ℓ)` |

The following hold always, by definition:
- `N ⊇ A ⊇ NF(Π) ⊇ E(Π, ℓ)`;
- `A` is the disjoint union of `E`, `U` and `F`;
- a stronger `ℓ' ≥ ℓ` gives `E(Π, ℓ') ⊆ E(Π, ℓ)`;
- a profile `Π'` that adds criteria or tightens thresholds, with every other field equal, gives `V(Π') ⊆ V(Π)`.

Profiles that differ in images, transformations, key model or detector are not ordered.

Two further inclusions hold if the evidence is sound:

`E(Π, ℓ) ⊆ V(Π) ⊆ NF(Π)`

- **Proved or counted criteria.** Exactly, given that the code implements the definitions.
- **Measured criteria.** Each `pass` or `fail` is wrong with probability at most `δ_c`. The inclusions hold together with probability at least `1 − Σ δ` over all statuses claimed ([F-105](../contributing/findings.md#f-105-splitting-the-budget-to-minimize-the-trials); section 5, C4).
- **Estimated criteria.** Only if the named model holds.

So `|E|` is a conservative count and `|NF|` an optimistic one. Neither is `|V|`. **"No known failure" is not "all criteria pass".**

Example (an illustration): IDs `w, x, y, z`, criteria `c₁` (counted) and `c₂` (measured).

| ID | `σ_{c₁}` | `σ_{c₂}` | Status | In |
|---|---|---|---|---|
| `w` | pass | pass | pass | `E` |
| `x` | pass | unknown | unknown | `U` |
| `y` | fail | unknown | fail | `F` |
| `z` | unknown | fail | fail | `F` |

Here `|E| = 1` and `|NF| = 2`. `|V|` is 1 or 2, depending on `x`.

## 3. The quality profile `Π`

A profile is a versioned record. Every field below must be given; "unspecified" is a value that keeps every dependent criterion `unknown`.

| Field | Content | Today in the repository |
|---|---|---|
| Identity | name, version `n`, spec version (`vids-0.1`) | none defined |
| Format | `f` and its family number | [formats](formats.md) table; family number 0 |
| Key model | a **fixed key** (seed or family member), or **key-averaged** (uniform keys) | key-average statements do not carry over to a fixed key ([specification](specification.md) §16, "The fair-coin bound is an average over keys"; F-031, F-058) |
| Embedding | embedding profile (level, amplitude `A`, masking) | [formats](formats.md), "Embedding profiles" |
| Detector and search budget | detection policy, hypotheses `H`, accepted syndromes `N_t`, maps, scale factors, formats pooled, `τ`, post-decode rejection (`T`), **acceptance mode**: open (every packet of `A`) or registry (only `S`; F-037) | [formats](formats.md), "Detection policies"; open mode only |
| Image population `D` | named data sets with digests, generators with seeds, sizes | [specification](specification.md) §8: convenience samples, not a target distribution |
| Transformations `Q` | named condition sets with parameters and weights; the unit of counting (image or trial, F-103) | condition sets of §8 and of `--geometric`, `--downscales`; no weights |
| Per-ID risks and thresholds | `ε_FA`, `ε_WI`, `ε_AMB`, `ε_MISS` (below) | `ε` per use decided as a policy, values not set (F-151); `10⁻⁶` used as an example (F-036) |
| Set risks | `ε_FW`, and the set versions of WI and AMB (section 4) | not defined |
| Visibility | a floor, such as a PSNR or SSIM floor per image | PSNR at least 52.9, 42.1 and 36.0 dB at `L`, `M` and `H` ([formats](formats.md)); no floor required |
| Runtime | an embedding and detection time budget | measured ([CPU time](../contributing/results/2026-12-12-embedding-cpu-time.md): detection 440–500 ms at `L`, `M` and 8–10 s at `H` on 2048 × 2048); no budget set |
| Evidence `ℓ` | the kind and confidence required per criterion; the multiplicity rule; tuning and evaluation splits; preregistration | 95 % one-sided and counting by image (F-102, F-103); splits used in [key-specific false passes](../contributing/results/2026-12-05-key-false-passes.md) |

**Per-ID risks.** Let `x ∈ A`, `I ∼ D` and `T ∼ Q`. `Det` is the detector and decision of the profile ([specification](specification.md) §6). The marked read is `T(Emb(I, x))`, the unmarked read `T(I)`.

| Risk | Definition |
|---|---|
| false attribution | `FA(x) = P[Det(T(I)) = detected(x)]` |
| wrong ID | `WI(x) = P[Det(T(Emb(I, x))) = detected(y), y ≠ x]` |
| ambiguity | `AMB(x) = P[two different IDs pass on T(Emb(I, x))]` (the decision is then `unknown`) |
| missed read | `MISS(x) = P[Det(T(Emb(I, x))) ∈ {not_detected, unknown}]` |

The read rate is `1 − WI − MISS`. An **issuance collision**, the same ID given twice, is a property of the issuer (kamiazya/rakkan#19), not of an ID.

**What is measured today, and what is not.**

| Quantity | Status in the repository |
|---|---|
| Read, wrong-ID, false-positive and unknown rates | measured, per condition, **aggregated over stream IDs, not per ID** ([specification](specification.md) §8 "Metrics"; for example [levels](../contributing/results/2026-12-01-levels.md)) |
| `FA(x)`, key-averaged | estimated: under the fair-coin model the per-image term `B` (F-030) spreads evenly over the `2^k` IDs. That gives `B / 2^k` per ID, `3.5 · 10⁻¹⁸` at `L`. |
| `FW(A)` and every `FA(x)` at once, PoC key, level `L` | measured as a pooled bound: 0 of 2,240 unmarked trials detected (real and synthetic, [levels](../contributing/results/2026-12-01-levels.md):27): the standard runs' 600 real and 1,500 synthetic trials (`:116–117`) and 140 trials of the flip runs, one unmarked (unchanged) trial per image (`:103`). The decision returns at most one ID (`Detection::decide`, `crates/rakkan-detect/src/lib.rs`), so an upper bound `U` on `P[any detection]` bounds `FW(A)` and each `FA(x)` in one statement, with no multiplicity correction. One-sided 95 %, zero events, `U = 1 − 0.05^(1/n)`: by trial, `U = 1.3 · 10⁻³` (`n = 2,240`), which assumes independent trials; by image (F-103, valid when an image's conditions are dependent, as the records show), `U = 2.1 · 10⁻²` (`n = 140`: the runs' 40 real and 100 synthetic images). Holds only for that image population, read as a random sample of it, and those transformations; the 40 real images were chosen by hand. `M` has the same count (0 of 2,240). Other records also count `L` on unmarked images, on other populations or conditions, and are not pooled here (their images and conditions differ, and some images overlap): 0 of 300 synthetic and 0 of 120 real under the scale search ([scale search under the levels](../contributing/results/2026-12-01-scale-levels.md):48), and 1,500 trials on 100 periodic images with no pass (the smallest unmarked p-value, `3.6 · 10⁻³`, is above the pass value `1.5 · 10⁻⁸`; [p-value](../contributing/results/2026-12-01-p-value.md):27). Each gives its own bound for its own population. |
| `FA(x)`, fixed key, per ID | measured only for selected (member, ID) pairs that recur on synthetic and periodic images (F-059). Exact counts of a structural proxy: smoothness `≥ 88`, 177,487 IDs (F-097). Not established for the key in use ([what a mark shows](../explanation/what-a-mark-shows.md)). |
| `WI(x)`, `AMB(x)` under whole-chip maps | counted per ID for members 0, 11, 38 and both codes: for example 102 IDs at `L`, member 0 (F-019, F-092) |
| `WI(x)`, `AMB(x)` at sub-chip phases | estimated by the risk model (F-090); the model's values computed for a sample of `10⁶` IDs (F-091), which is not a measurement of `WI` on images; flagged and unflagged IDs compared on images (F-093) |
| `MISS(x)` | not measured per ID |
| `D`, `Q` as target distributions, thresholds, the family-wise budget | unspecified |

### 3.1 A named profile: `poc-levels-L@1`

The first concrete profile. It **describes the evidence that exists today** for level `L`; it is not a policy for any use. Its thresholds are set equal to the bounds that the existing records give, so that the records decide the statuses. They were chosen after the data, from the same records, and are not recommended values; no check depends on them, and they must not be loosened to make a check pass. A profile for a use sets its own before its evidence (F-151).

| Field | Value |
|---|---|
| Identity | `poc-levels-L@1`: name `poc-levels-L`, version 1, spec version `vids-0.1` |
| Format | `rakkan-poc/parity/c1-blue`, family number 0 ([formats](formats.md)) |
| Key model | fixed key: family member 0, the seed of the namespace `rakkan-poc` |
| Embedding | profile `L`: amplitude 1, no masking |
| Detector and search budget | policy `L` (`wiener`, `t = 0`, no synchronization, at most 64 hypotheses), no scale search, `τ = 0`, no post-decode rejection, one format, **open** mode |
| Image population `D` | the 40 real images of `datasets/wallpaper-pd-cc0/manifest.tsv` (each with its `png_sha256`) and the 100 synthetic images of `rakkan-eval --synthetic 100`, as used by the level runs ([levels](../contributing/results/2026-12-01-levels.md)), at 512 × 512 (the real images as prepared by `rakkan-prepare`, `datasets/wallpaper-pd-cc0/README.md`), read as a random sample of themselves. The real images were chosen by hand; `D` is not a target distribution |
| Transformations `Q` | the 15 standard conditions of `rakkan-eval --level L` (none, two crops, two resizes as is and two restored, JPEG 95, 85, 75 and 50 in 4:2:0 and 4:4:4; JPEG encoded by `jpeg-encoder` 0.7.1 and decoded by `image` 0.25.10 (zune-jpeg 0.5.15), resizes by `image` 0.25.10 with `FilterType::Triangle`, as named in `crates/rakkan-eval/src/main.rs` and pinned in `Cargo.lock`) and the one unchanged trial per image of `--level L --flips`, unweighted; the unit of counting is the image (F-103) |
| Per-ID criteria | `c_cs`: no whole-chip shift reads `m(x)` as another packet (counted, F-092). `c_sm`: smoothness of `p(x) ⊕ g` below 88 (counted, F-097). `c_FA`: `FA(x) ≤ ε_FA = U = 1 − 0.05^(1/140) ≈ 0.02117` (measured). `WI`, `AMB` at sub-chip phases and `MISS` are **not** criteria of this profile |
| Set risks | open mode, `FW(S) ≤ ε_FW = U` (the same value). No set `WI` criterion |
| Visibility | unspecified (the PSNR is at least 52.9 dB; no floor is required) |
| Runtime | unspecified |
| Evidence `ℓ` | `c_cs`, `c_sm`: exact count over all 2³² IDs. `c_FA` and `FW`: the pooled one-sided 95 % zero-event bound of section 3, counted by image (`n = 140`), one statement for every ID and for `A` at once, so no multiplicity correction. No tuning and evaluation split: the thresholds come from the same records. All of it is **exploratory**: none of these records was preregistered for this profile |

**What it gives.**
- `F` = the 177,589 IDs that fail `c_cs` or `c_sm` (counted; the two sets are disjoint, and the union is counted directly in F-157).
- `c_FA` passes for every other ID by the single pooled statement, and `FW(S) ≤ FW(A) ≤ U` for every `S`. So `E = A ∖ F`, `|E| = 2³² − 177,589`, and `S = E` is jointly valid at `ℓ`: `cap_E = |E|`.
- `cap` lies in `[2³² − 177,589, 2³² − 177,589]`: the lower end is measured (95 %, exploratory), the upper end counted (`cap ≤ |NF|`). The ends coincide, but the lower end is not a count, so this is reported as an interval, not as an exact capacity. `b = 31`.

**What it does not say.** Nothing about reading: without a `MISS` or sub-chip `WI` criterion, an ID in `E` may read badly or be misread at a sub-chip phase. Nothing for any image population, transformation, key or level other than the ones above. A stricter `ε_FA` makes `c_FA` `unknown` for every ID (`E = ∅`; section 4, "Baseline").

### 3.2 A confirmatory profile: `poc-levels-L-syn@1`

Fixed in a preregistered plan before its data existed ([plan](../contributing/results/2026-12-13-false-pass-confirmation-plan.md), section 2) and decided by its run ([results](../contributing/results/2026-12-13-false-pass-confirmation.md)). It is `poc-levels-L@1` with three changes:

- **Image population `D'`.** 600 synthetic images of `rakkan-eval --synthetic 600 --image-seed 5eeda1`, 512 × 512, read as a random sample of the harness's synthetic generator. No real image.
- **Thresholds.** `ε_FA = ε_FW = U(600) = 1 − 0.05^(1/600) ≈ 4.98 · 10⁻³`, set before the data.
- **Evidence `ℓ`.** `c_cs`, `c_sm`: exact counts (F-157). `c_FA` and `FW`: the pooled zero-event bound on `D'` (`n = 600`, by image), one statement for every ID and for `A` at once, preregistered, so **confirmatory**.

**What it gives.** 0 of the 600 images had a passing hypothesis in any of their 9,600 unmarked trials, and every control passed. So `c_FA` passes for every ID of `A ∖ F` and `FW(A) ≤ U(600)`, measured at 95 % and confirmatory; `E = A ∖ F`, `|E| = 2³² − 177,589`, `cap` in `[2³² − 177,589, 2³² − 177,589]` (lower end measured, upper end counted), `b = 31`.

**What it does not say.** The same limits as `poc-levels-L@1` (no read criterion), and nothing for real images, which are not in `D'`.

## 4. Joint validity and capacity

**Set risks.** For an issued set `S ⊆ A`, in two acceptance modes.

**Open mode** (the detector accepts every packet of `A`, as today). The decision does not depend on `S`, so the set risks are taken on the decision:

| Risk | Definition | Note |
|---|---|---|
| family-wise false attribution | `FW(S) = P[Det(T(I)) = detected(y), y ∈ S]` | `= Σ_{y ∈ S} FA(y)` exactly: the decision returns at most one ID, so the events are disjoint (derived) |
| wrong ID within `S` | `WI_S(x) = P[Det(T(Emb(I, x))) = detected(y), y ∈ S ∖ {x}]` | attribution to another issued party |
| directed confusion | for `y ≠ x`: `x → y` if `P[y passes on T(Emb(I, x))] > ε_pair`, or a counted map reads `m(x)` as `p(y)` | pairwise conflicts. The **conflict graph** `G` on `A` is undirected, with an edge `{x, y}` when `x → y` or `y → x` (kamiazya/rakkan#39) |

`WI(x)`, `AMB(x)` and `MISS(x)` are taken against all of `A` and do not depend on `S`. Only `FW` and the attribution-relevant `WI_S` do: a misread to an unissued ID can be caught by the application's lookup, a misread to an issued one cannot (assumed role of the lookup; kamiazya/rakkan#20).

**Registry mode** (the detector accepts only `S`; F-037; none is built). Here the decision itself depends on `S`, and decision-level risks are **not** monotone: `decide` returns `unknown` when two different IDs pass. If `y` and `z` always pass together on unmarked images, then `FW({y, z}) = 0` but `FW({y}) = 1`; `WI_S` and `MISS` can rise in the same way when a member is removed. Registry-mode set risks are therefore defined on **passes**, not decisions. `Detection::decide` (`crates/rakkan-detect/src/lib.rs`) returns `unknown` when any two passes carry different IDs, whatever their `Z_min`, and applies `τ` only to the best pass. So two kinds of pass are used:
- "`y` passes": some hypothesis decodes to `y` (its check bits match after correction), **without `τ`**. This is how other IDs are counted.
- "`x` passes at `τ`": some hypothesis decodes to `x` with `Z_min ≥ τ`. This is used only for the embedded ID's own read.

| Risk | Definition | Bounds |
|---|---|---|
| `FW⁺(S)` | `P[some y ∈ S passes on T(I)]` | `≥` the decision-level `FW` (`detected(y)` needs `y` to pass); `≤ Σ_{y ∈ S} P[y passes]` (union bound) |
| `WI⁺_S(x)` | `P[some y ∈ S ∖ {x} passes on T(Emb(I, x))]` | `≥` the decision-level `WI_S(x)` (`detected(y)` needs `y` to pass) and `AMB_S(x)` (two IDs of `S` pass, so one of them is not `x`) |
| `MISS⁺_S(x)` | `P[x does not pass at τ on T(Emb(I, x))] + WI⁺_S(x)` | `≥` the decision-level `MISS`: the decision is `detected(x)` whenever `x` passes at `τ` and no other ID passes (then every pass is `x`, and the best one has `Z_min ≥ τ`), so a miss needs one of the two events, and the union bound gives the sum |

Removing a member of `S` shrinks every event "some other member passes", and "`x` does not pass at `τ`" does not depend on `S`, so all three risks are non-increasing as members are removed (derived). A registry profile states its per-ID criteria with `S = {x}` and its set criteria with these risks. Each is an upper bound of the decision-level risk it replaces, so a criterion met with them is met by the decision.

**Joint validity.** `J(Π, S)` holds if:
1. every `x ∈ S` is in `V(Π)`;
2. every set criterion of `C_S(Π)` holds, for example `FW(S) ≤ ε_FW` and `max_{x ∈ S} WI_S(x) ≤ ε_WI` in open mode, or the same with `FW⁺`, `WI⁺_S`, `MISS⁺_S` in registry mode;
3. for the evidence version, the statuses hold together at the confidence of `ℓ` (C4).

With the risks as defined above (decision-level in open mode, pass-level in registry mode), no set criterion increases when a member is removed: in open mode the decision does not depend on `S`, and in registry mode each event "some other member passes" (counted without `τ`) shrinks with `S`, and the own-read term does not depend on `S`. So `J` is **closed under subsets** (derived): removing or revoking IDs keeps a valid set valid, and adding one needs a new check. The empty set is jointly valid (`FW(∅) = FW⁺(∅) = 0`). With decision-level risks in registry mode the closure does not hold (the example above).

**Capacity.**
- `cap(Π) = max{|S| : S ⊆ A, J(Π, S)}`. It always exists, because `∅` qualifies.
- `cap_E(Π, ℓ)` is the same maximum over sets whose members and set criteria all have status `pass` at `ℓ`.
- `cap(Π) = 0` iff no single ID is jointly valid. It is then reported as "0 IDs", with no `log₂`.
- For `cap ≥ 1`, report `cap` and `log₂ cap`. The **fixed-width payload capacity** is `b(Π) = ⌊log₂ cap⌋`: `b = 0` means one usable ID and zero bits.
- `λ` logical IDs fit only if `λ ≤ |S|`. Logical IDs beyond `|S|` cannot be issued, and no bijection of `N` changes that (kamiazya/rakkan#38).

**Bounds.** Report an interval `[lower, upper]` with the evidence kind of each end. Give an exact count only when both ends coincide by count or proof.
- **Lower bounds.**
  - Constructive: an explicit `S` with `J` supported at `ℓ` gives `cap_E ≥ |S|`. It bounds `cap` only as far as the evidence is sound.
  - In registry mode under the key-average fair-coin model, every key-independent `S` with `|S| ≤ ε · 2^(k + r) / Σ_f H_f N_{t_f}` keeps the union bound `B` of F-037 at most `ε`, and `B` over-estimates `FW⁺`; so such sets meet `FW⁺(S) ≤ ε` (estimated). The premise that `S` does not depend on the key is essential (F-032): a set chosen with the key, such as one filtered by smoothness, gets no such bound.
- **Upper bounds.**
  - `cap ≤ |V| ≤ |NF|`, given sound `fail` statuses.
  - `cap ≤ ⌊ε_FW / min_{x ∈ V} FA(x)⌋`, from the additivity of `FW`. This needs a **lower** bound on `FA`; none exists today.
  - Coding bounds on the conflict graph: its independence number `α(G)`, when the profile has the pair criterion "`x → y` for no two distinct members `x, y` of `S`"; and Hamming-type bounds for orbit separation, not yet derived (kamiazya/rakkan#11). Sources and derivations are in section 10.

**Baseline of a purely structural profile (counted).** Take member 0, level `L` and the two criteria
- "no whole-chip shift reads `m(x)` as another packet", which fails for 102 IDs (F-092), and
- "smoothness of `p(x) ⊕ g` below 88", which fails for 177,487 IDs (F-097).

The two sets are disjoint (F-097, note), so `|E| = 2³² − 177,589`, and `log₂ |E| = 31.99994`. Even so, `⌊log₂⌋ = 31`: **excluding a single ID costs a fixed-width payload one bit.** Adding a fixed-key `FA` criterion depends on its threshold:
- `ε_FA ≥ U`, with `U` the pooled bound of section 3 (`2.1 · 10⁻²` by image, `1.3 · 10⁻³` if trials are taken as independent), on the population and transformations of that measurement: the criterion passes for every ID at once (measured, 95 %), `E` stays `2³² − 177,589`, and the same statement gives `FW(A) ≤ U`.
- `ε_FA` below the pooled bound that the records of the profile's population give (for this population `U`; for the scale-search or periodic populations of section 3, their own bounds), or a population with no record: the criterion is `unknown` for every ID, so `E = ∅` and `cap_E = 0`. That says what is established, not what is true.

## 5. Counterexamples: individual validity does not imply joint validity

C1, C2 and C4 are illustrations with toy parameters, not measurements. C3 uses the current format.

**C1. Close under the orbit (toy, exact).** The toy format:
- a tile of `n = 4` positions on a cycle;
- the maps are the 4 cyclic shifts;
- a decoder of radius `t = 1`, in registry mode;
- the reader tries every shift of the read word `r`, and `y ∈ S` passes at a shift if that shifted word is within distance 1 of `w(y)`;
- the decision rule of [specification](specification.md) §6, with `τ = 0`, so a pass and a pass at `τ` coincide;
- the channel shifts the word and flips at most one bit.

The words are `w(a) = 0001` and `w(b) = 0111`.

- **`S = {a}`.** The right shift is within distance 1 of `0001`, and no other ID exists, so every read is `detected(a)`. `WI = AMB = MISS = 0`, and so are `WI⁺_S` and `MISS⁺_S`. The same holds for `S = {b}`. Each ID is valid alone.
- **`S = {a, b}`.** A read of `a` with one 0 flipped to 1, for example `r = 0011`, is at distance 1 from both `0001` and `0111`. So both pass, and the decision is `unknown`. This happens for 3 of the 4 single flips of `a`'s read, and likewise for `b`. `AMB_S = 1`, and so `WI⁺_S = 1`, in the worst case: `{a, b}` is not jointly valid.
- **Why.** `min over shifts σ of d(σ w(a), w(b)) = 2 ≤ 2t`, the orbit condition of kamiazya/rakkan#11 for `S`.
- **In open mode,** with `A = {a, b}`, `a` would already fail individually. The gap appears where the reference set is `S`.

**C2. A family-wise budget (toy numbers).** Assume (an illustration) that `FA(x) = 10⁻⁸` for every ID. Take `ε_FA = 10⁻⁸` and `ε_FW = 10⁻⁶`.
- Every ID is valid alone.
- The assumption is consistent only if `|A| ≤ 10⁸`, since in open mode `Σ_{x ∈ A} FA(x) = FW(A) ≤ 1`; take such a toy `A`.
- `FW(S) = |S| · 10⁻⁸` exactly (section 4, open mode), so a set of 101 IDs gives `1.01 · 10⁻⁶ > ε_FW`.
- `cap = 100`, although `|V| = |A|`.

In rakkan, the key-average fair-coin estimate gives `FW(S) ≈ |S| · B / 2^k`. That is not a fixed-key statement, and for a fixed key `FA` concentrates on a few IDs (F-059).

**C3. Two IDs with the same mark up to a phase (current format, tested).** Under the PoC key with the parity code, the marks of IDs `41,814,695` and `4,086,189,328` are cyclic shifts of each other by `(1, 4)` chips, and back by `(7, 4)`. The test `two_ids_whose_marks_are_shifts_of_each_other` (`crates/rakkan-format/src/lib.rs`) checks this. At `L` a chip is one pixel, so up to a crop by `(1, 4)` pixels the two marked patterns are the same, and a reader that searches phases cannot tell them apart.
- **In open mode** both pass on a marked image of either. That is why the 102 IDs of F-092 read `unknown` (measured there: all 306 trials under the conditions where `L` reads).
- **In registry mode** with `S` holding only one of the two, the other's packet is not accepted, and the shifted pass is dropped (derived from §6; no registry detector exists).
- **`S` holding both** is not jointly valid under any profile whose `ε_AMB` is below the rate at which both pass. In the open-mode measurement of F-092 that rate was 306 of 306 trials under the conditions where `L` reads; a registry detector would see the same two passes.

Derived: if `σ(m(x)) ⊕ g = p(y)`, then `m(y) = σ(m(x))`, so `y` is among the 102 as well, through `σ⁻¹`. The 102 are closed under this partner relation. Counted: they split into 51 pairs, and no ID has two partners ([structural counts](../contributing/results/2026-12-12-structural-counts.md); `rakkan-phases exact` lists the pairs).

**C4. Evidence for many IDs at once (toy numbers).**
- Suppose each of 100 IDs is shown to have `FA ≤ U` at 95 % one-sided confidence. The statement "all 100 hold" is then supported only at `1 − 100 · 0.05`, which is vacuous.
- A joint `95 %` needs `δ = 0.05 / 100` for each ID (F-105; Bonferroni, valid under any dependence between IDs tested on the same images).
- With zero events this needs `n ≥ ln(2000) / U ≈ 7.6 / U` trials per ID, against `3.0 / U` for one ID (F-102). At `U = 10⁻⁶` that is `7.6 · 10⁶` trials per ID.

## 6. Versioning

- **This specification** has a version (`vids-0.1`). A change to a definition or a status rule raises it. Every result names the spec version it uses.
- **A profile** is named `name@n` and never changes in place. A withdrawn profile is kept and marked, like a withdrawn finding.
- **What requires a new profile version.** A change to any field of section 3 that can change a risk's value:
  - the format or the family member;
  - the key model;
  - the embedding profile;
  - anything in the detection policy (radius, maps, scale search, pooled formats, `τ`, post-decode rejection, acceptance mode);
  - the image sets (digests, generator versions and seeds, sizes);
  - the transformations (conditions, parameters, encoder and version, weights);
  - a threshold or `ε`;
  - the evidence requirement, the confidence, or the unit of counting.
- **New evidence under an unchanged profile is not a new version.** It is a new result that moves statuses from `unknown` to `pass` or `fail`.
- **A result record** gives:
  - the profile `name@n` and the spec version;
  - the repository commit, the pinned revision of the generated code (`PROVENANCE.md`) and the toolchain;
  - the commands and the output digests, as [results](../contributing/results/README.md) requires;
  - the tuning and evaluation splits, and the preregistration date;
  - the status per criterion, per ID or per counted ID class.
- **Comparability.** Two results are comparable if:
  - their profile versions are identical; or
  - they differ only in an ordered field (an added criterion, a tighter threshold), and the result says so.

  A code change that alters the output of a profile's runs makes its earlier results records of that commit. The default output's digests (`crates/rakkan-eval/default-output.sha256`) show such a change for `L`. Such a change needs a re-run, or a new profile version.

## 7. How the open issues inform these sets

| Issue | Informs |
|---|---|
| kamiazya/rakkan#11 two-dimensional self-synchronizing codes | Structural `WI`/`AMB` criteria under permutation maps, directed conflicts, Hamming-type upper bounds on `cap` |
| kamiazya/rakkan#12 graph energy | A structural proxy criterion for fixed-key `FA`, generalizing smoothness (F-097) |
| kamiazya/rakkan#13 constrained code design | Formats with `A ⊊ N`; constructive lower bounds on `cap` |
| kamiazya/rakkan#16 fixed-key false passes and safe issuance | Fixed-key `FA` statuses, and the evidence for them |
| kamiazya/rakkan#18 application profiles | Thresholds, `D`, `Q` and the logical ID count `λ` per use |
| kamiazya/rakkan#19 identifier lifecycle | Issuance collisions; how `S` grows and shrinks (closure under subsets) |
| kamiazya/rakkan#20 resolution protocols | The acceptance mode and the lookup that makes `WI_S` and `FW` relevant |
| kamiazya/rakkan#21 semantic versioning | Format, profile and application-schema versions kept apart |
| kamiazya/rakkan#34 minimum distance by proof | The evidence kind of the distance-8 criterion: counted, and proven in Lean for a model of the packet ([`formal/`](../../formal/README.md)) |
| kamiazya/rakkan#37 baseline capacity | `cap` and `cap_E` intervals for the current formats under named profiles |
| kamiazya/rakkan#38 logical-to-physical mapping | `λ ≤ \|S\|`; injective maps into `S` |
| kamiazya/rakkan#39 joint codebook capacity | Set criteria, conflict graphs, bounds on `cap` |
| kamiazya/rakkan#40 evidence integration | Evidence kinds per criterion, `E(Π, ℓ)` and assurance records |

## 8. Status of claims

| Statement | Status |
|---|---|
| The sets `N`, `A`, `V`, `E`, `F`, `NF`, `U`; the risks; `J`; `cap`, `b` | definition |
| `p_f` is injective; `\|N\| = 2³²` | derived (`packet_coded`, `crates/rakkan-format/src/internals.rs`) |
| `A = N` for the three current formats | derived from the code cited in 2.2 (no check on the ID at embedding or decision) |
| The harness never embeds ID 0 from its stream | derived (xorshift32 keeps a nonzero state nonzero) |
| The inclusions of 2.4 that hold by definition | derived |
| `E ⊆ V ⊆ NF` | derived for counted and proved criteria; holds with probability `≥ 1 − Σδ` for measured ones; only under its model for estimated ones |
| `FW(S) = Σ FA(y)` in open mode | derived (the decision returns at most one ID) |
| Decision-level set risks are not monotone in registry mode; the pass-level risks (other IDs counted without `τ`, the own read at `τ`) are, and bound them | derived (the `{y, z}` example; `Detection::decide`, `crates/rakkan-detect/src/lib.rs`) |
| `J` is closed under subsets; `∅` is valid | derived (open mode with decision-level risks, registry mode with pass-level risks) |
| The baseline `\|E\| = 2³² − 177,589`, `⌊log₂⌋ = 31` | counted (F-092, F-097; the union counted directly in F-157) |
| Pooled bound `U`: every `FA(x)` and `FW(A)` at most `2.1 · 10⁻²` (by image) or `1.3 · 10⁻³` (independent trials), PoC key, `L` | measured (0 of 2,240 unmarked trials, [levels](../contributing/results/2026-12-01-levels.md):27), on that population and those transformations only |
| `E = 2³² − 177,589` with a fixed-key `FA` criterion at `ε_FA ≥ U` on that population | measured (95 %) for `FA`, counted for the structural criteria |
| `E = ∅` for a fixed-key `FA` threshold below the pooled bound of the population's records, or on a population with no record | derived from the absence of such evidence ([what a mark shows](../explanation/what-a-mark-shows.md)) |
| No unmarked `L` detection in the scale-search and periodic records | measured ([scale search under the levels](../contributing/results/2026-12-01-scale-levels.md):48; derived from the smallest p-value in [p-value](../contributing/results/2026-12-01-p-value.md):27) |
| Registry-mode lower bound from F-037 for key-independent `S` | estimated (fair-coin model, key average) |
| `FA` per ID `B / 2^k` | estimated (fair-coin model, key average) |
| Per-ID `MISS`; `D` and `Q` as target distributions; thresholds | unknown or unspecified |
| C1, C2, C4 | toy illustrations: derived for their stated parameters, which are assumed |
| C3: the two marks are shifts of each other | tested (`two_ids_whose_marks_are_shifts_of_each_other`) |
| C3: the 102 IDs read `unknown` | measured (F-092) |
| C3: the registry-mode reads; closure of the 102 under partners | derived |
| C3: the 102 split into 51 pairs | counted (F-157) |
| The role of the application's lookup in open mode | assumed |
| `poc-levels-L@1`: `\|E\| = 2³² − 177,589`, `cap` in `[2³² − 177,589, 2³² − 177,589]`, `b = 31` | counted (`F`) and measured (`c_FA`, `FW`; 95 %, exploratory), on that profile's `D` and `Q` only |
| `poc-levels-L-syn@1`: `\|E\| = 2³² − 177,589`, `cap` in `[2³² − 177,589, 2³² − 177,589]`, `b = 31` | counted (`F`) and measured (`c_FA`, `FW`; 95 %, **confirmatory**), on that profile's `D'` and `Q` only |

## 9. Not yet covered

The acceptance criteria of kamiazya/rakkan#36 are covered by sections 2–8: the sets and their unknowns, the per-ID and set risks, the profile fields, joint validity and capacity bounds including the empty set and fixed widths, versioning, the counterexamples of section 5, and a preregistered confirmatory test with an independent baseline and negative controls (section 3.2). The items below are what is still open around this document; none changes a definition here, and each names where it continues:

- **Primary sources.** Every mathematical fact used has a one-line derivation in section 10 or an opened primary source at its exact place (Hamming 1950). The three citations marked "not seen" there (Kleene 1952, Clopper and Pearson 1934, Shannon 1956) are attributions only; no statement rests on them, and opening them would not change any result. The orbit version of the Hamming-type bound has no source or derivation yet; no conclusion of this document relies on it. It is needed before the joint capacity bounds of kamiazya/rakkan#39 can use it, and its natural home is kamiazya/rakkan#11 (two-dimensional self-synchronizing codes and orbit distances).
- **Confirmatory evidence beyond section 3.2.** Two tests of this document were preregistered and run: the structural counts (F-157) and the false-pass statement on new synthetic images (section 3.2). Still not confirmatory: `poc-levels-L@1` itself (exploratory records), any statement about real images, other keys, levels or transformations, and every read criterion. A profile for a use (next item) needs its own preregistered test.
- **A profile for a use.** `poc-levels-L@1` and `poc-levels-L-syn@1` (sections 3.1 and 3.2) describe evidence and have no `MISS` or sub-chip `WI` criterion. The thresholds, `D` and `Q` for a use are kamiazya/rakkan#18 (section 7); a measurement of reads with such criteria, and its own preregistered test, are part of kamiazya/rakkan#37.

## 10. Sources of the mathematical facts used

Each general mathematical fact that the definitions rely on is either derived here in one line, or taken from a source with its exact place. Facts about the detector and the records are derived in the finding that the text cites (for example F-037, F-102, F-103, F-105). "Seen" means the text was read at that place for this document; "not seen" means the citation is given from the literature but was not opened, so nothing here rests on it.

| Fact | Used in | Derivation here | Source |
|---|---|---|---|
| The strong Kleene conjunction: `fail` if any conjunct is `fail`, otherwise `unknown` if any is `unknown`, otherwise `pass` | 2.3, 4 | It is the minimum under the order `fail < unknown < pass`; the rule of 2.3 is that minimum, so nothing further is assumed | Kleene, *Introduction to Metamathematics* (1952), §64 "The 3-valued logic" (not seen). Seen: *Stanford Encyclopedia of Philosophy*, "Many-Valued Logic" (revision of 2026-09-29), §2.2, which gives the conjunction of the strong Kleene algebra as the minimum on `{0, 1/2, 1}` and attributes it to Kleene (1938, 1952) |
| The union bound: `P[∪ Aᵢ] ≤ Σ P[Aᵢ]` | 2.4 (`1 − Σ δ`), 4 (registry bounds, F-037) | `P[A ∪ B] = P[A] + P[B] − P[A ∩ B] ≤ P[A] + P[B]`, and induction on the number of events | The derivation is the support. Background only: the bound is named after Boole; Boole, *An Investigation of the Laws of Thought* (1854), chapter XVII, §15 (seen) gives a "minor limit" and a "superior limit" of a probability when the data do not determine it, but not the inequality in this form |
| Splitting the error budget over claims (each wrong with probability at most `δ_c`; all hold together with probability at least `1 − Σ δ_c`) | 2.4, 5 (C4), F-105 | The union bound applied to the events "claim `c` is wrong" | as above |
| The one-sided zero-event bound `U = 1 − α^(1/n)` | 2.3, 3, 3.1, 4 (Baseline), 5 (C4) | With `n` independent units and event probability `p`, `P[no event] = (1 − p)^n`, which decreases in `p`; the largest `p` with `(1 − p)^n ≥ α` is `1 − α^(1/n)`. For every `p > U` the observed outcome (no event) has probability below `α`, so `U` is a one-sided `1 − α` upper bound (with one or more events, another bound, such as 1, is used) | This is the one-sided Clopper–Pearson limit at zero events: Clopper and Pearson, "The use of confidence or fiducial limits illustrated in the case of the binomial", *Biometrika* 26(4), 1934, pp. 404–413 (not seen). Seen: the two-sided form `(0, 1 − (α/2)^(1/n))` in the Wikipedia article "Binomial proportion confidence interval", section "Clopper–Pearson interval" |
| xorshift32 maps a nonzero state to a nonzero state | 2.2, 8 | Each shift-and-XOR step `s ↦ s ⊕ (s ≪ a)` (or `≫`) is an invertible linear map over GF(2)³², so the composition is invertible and fixes 0; hence no nonzero state maps to 0 | — |
| The Hamming (sphere-packing) bound | 4 ("Hamming-type bounds") | — | Seen: Hamming, "Error detecting and error correcting codes", *Bell System Technical Journal* 29(2), 1950, pp. 147–160: §7 (pp. 157–158) for single-error-correcting codes, `2^n / (n + 1)`, and §9 (p. 159) for the general form |
| A jointly valid set is an independent set of the conflict graph, so `cap ≤ α(G)` | 4 ("Coding bounds") | Holds when the profile has the pair criterion "`x → y` for no two distinct members of `S`" (section 4): then `S` has no edge of the undirected `G` inside, so it is an independent set | The framing of codes as independent sets of a confusability graph goes back to Shannon, "The zero error capacity of a noisy channel", *IRE Transactions on Information Theory* 2(3), 1956, pp. 8–19 (not seen). Not needed for the bound itself |
| Hamming-type bounds when IDs are separated only up to shifts (orbits) | 4, kamiazya/rakkan#11 | Not derived yet | No source found. To be derived in kamiazya/rakkan#11 before it is used |

Not used here, and so not cited as support: the Lovász `ϑ` bound and the Caro–Wei lower bound on the independence number. They are candidates for kamiazya/rakkan#39 and must be sourced there.
