# Confirming the false-pass statement of `poc-levels-L` on new images: a preregistered plan (2026-12-13)

**This is a preregistered study plan. It reports no result.** The profile `poc-levels-L@1` of the [valid-ID-space specification](../../reference/valid-id-space.md) (section 3.1, version `vids-0.1`) rests its per-ID criterion `c_FA` and its set risk `FW` on one pooled zero-event bound computed from records that were not preregistered for it: 0 detections on 140 unmarked images (40 real, 100 synthetic) of the level runs ([levels](2026-12-01-levels.md)). Section 9 of the specification asks for confirmatory tests, independent baselines and negative controls before any of its statuses moves beyond its current kind. This plan fixes all of them before any image of the study is generated or read: a new profile with thresholds set before the data, the images, the hypotheses and predictions, the decision rules, the controls, the resource limits and the commands. Nothing in the library, the formats, the levels or the default output changes. Words for statuses follow the specification (definition, derived, counted, tested, measured, estimated, assumed, unknown).

## 1. Question

Does the detector of level `L`, with the key of `rakkan-poc` (family member 0), pass any ID on unmarked images that were generated after this plan, under the transformations of the profile? If it passes none on `n` images, `U(n) = 1 − 0.05^(1/n)` is a one-sided 95 % upper bound on the per-image false-pass rate on that population, for every ID at once (section 3 of the specification), and the bound was fixed before the data.

The structural criteria of the profile (`c_cs`, F-092; `c_sm`, F-097) are exact counts over all 2³² IDs, already confirmed by a preregistered study with a decoder oracle and negative controls ([structural counts](2026-12-12-structural-counts.md), F-157). They are not re-tested here; their counts enter as given.

## 2. A profile fixed before the data: `poc-levels-L-syn@1`

The same as `poc-levels-L@1` except for the image population and the thresholds, which are set now, before any of its images exist.

| Field | Value |
|---|---|
| Identity | `poc-levels-L-syn@1`: name `poc-levels-L-syn`, version 1, spec version `vids-0.1` |
| Format, key model, embedding, detector and search budget | as `poc-levels-L@1`: `rakkan-poc/parity/c1-blue`, family member 0, profile `L`, policy `L` (`wiener`, `t = 0`, no synchronization, at most 64 hypotheses), no scale search, `τ = 0`, no post-decode rejection, one format, **open** mode |
| Image population `D'` | 600 synthetic images of `rakkan-eval --synthetic 600 --image-seed 5eeda1`, 512 × 512, read as a random sample of the harness's synthetic generator (gradients, smooth noise, shapes, mixed; one kind per `index mod 4`). The seed `0x5eeda1` appears in no report of this folder. No real image: the 40 real images of the dataset were all seen in the level runs, so they cannot be confirmatory |
| Transformations `Q` | as `poc-levels-L@1`: the 15 standard conditions of `--level L` and the one unchanged trial per image of `--level L --flips`, unweighted; the unit of counting is the image (F-103). The unchanged flip trial reads the same pixels as the standard condition `none` (checked on two images while reviewing this plan), so it adds no independent read; it is kept to match `poc-levels-L@1` |
| Per-ID criteria | `c_cs` and `c_sm` as `poc-levels-L@1`. `c_FA`: `FA(x) ≤ ε_FA = U(600) = 1 − 0.05^(1/600) ≈ 4.98 · 10⁻³` |
| Set risks | open mode, `FW(S) ≤ ε_FW = U(600)` |
| Evidence `ℓ` | `c_cs`, `c_sm`: exact counts (F-157). `c_FA` and `FW`: the pooled zero-event bound on `D'`, by image, one statement for every ID and for `A` at once (no multiplicity correction, as in section 3 of the specification). **Confirmatory**: the thresholds, the population and the decision rules are fixed in this plan |

The threshold equals the bound that zero events on 600 images would give, so that the run decides the status; it is not a value recommended for any use (F-151). It must not be loosened after the run.

## 3. Data

- **Main set.** `rakkan-eval --synthetic 600 --image-seed 5eeda1 --level L` and the same with `--flips`, default embedding IDs (`--eval-seed` `0x20261130`). Each image gives 16 unmarked trials (15 conditions and the unchanged flip trial), of which 15 are distinct reads, and the marked trials of the same conditions.
- **Stress set (descriptive, not part of `D'`).** `rakkan-eval --periodic 600 --image-seed 5eeda2 --level L`, the same 16 unmarked trials. Periodic textures are where key-dependent false passes were found ([key false passes](2026-12-05-key-false-passes.md)), at level `M` with the tile search. The generator draws a tilted angle for most images: an angle of 0 only when `(i / 3) mod 4 = 0`, and a period of 8 only when `(i / 3) mod 16 = 9` (`crates/rakkan-eval/src/main.rs`, `periodic`), so no image of this set is an axis-aligned texture at the tile's period; about 36 have period 8, all tilted. The set is therefore not the worst case for the tile, only a structured population different from `D'`. Its result is reported next to the main set and does not change any status of the profile.
- **Seen before this plan.** Nothing of either set, except that the review of this plan generated and read images 0 and 1 of seeds `0x5eeda1` and `0x5eeda3` to check the commands (no passing hypothesis on any unmarked trial, nor on the marked trials of `0x5eeda3`; the marked trials of `0x5eeda1` read their IDs). They stay in the sets; the disclosure is repeated with the result. The generators and the 140 images of `poc-levels-L@1` were seen; the generators' code is not changed for this study.

## 4. Hypotheses and predictions

| Id | Hypothesis | Prediction | Basis |
|---|---|---|---|
| C1 | Main set: no unmarked image has a passing hypothesis in any of its 16 trials | 0 images of 600 | fair-coin bound of `L`, 1.5 · 10⁻⁸ per trial (F-030): expected at most `600 · 15 · 1.5 · 10⁻⁸ ≈ 1.4 · 10⁻⁴` events over the 15 distinct reads; 0 of 2,240 trials in the level runs |
| C2 | Stress set: the same | 0 images of 600 | the same bound, and 100 periodic images at `L` (1,500 unmarked trials) with no pass, smallest unmarked p-value 3.6 · 10⁻³ ([p-values](2026-12-01-p-value.md), table "Per trial") |
| C3 | Positive control (7.1, PC1) | at least 540 of the 600 marked trials at condition `none` of the standard main-set run (`runs/fpc/syn`, not the flip run) read their embedded ID, and none reads another ID | `L` read 39 of 40 real images untransformed, and every synthetic image with 40 % of its chips negated ([levels](2026-12-01-levels.md)) |
| C4 | Wrong-key control (7.1, NC1) | 0 detections | the fair-coin model treats a mark of another key as content; F-031 is an average over keys, so for the two fixed keys here this is a prediction, not a derivation |

"Event" in C1 and C2 is an image with any passing hypothesis in any of its unmarked trials, counted from `trials.jsonl` as a trial with `passing` at least 1 or a non-empty `passing_hypotheses` list, not from the decision field: a pass that `decide` would turn into `unknown` still counts. This is stricter than "detected".

## 5. Decision rules

- **(a) C1 holds and every control of section 7 passes.** `c_FA` passes for every ID of `A ∖ F` under `poc-levels-L-syn@1` and `FW(A) ≤ U(600)`, measured and confirmatory. Then `E = A ∖ F`, `|E| = 2³² − 177,589`, and `cap` lies in `[2³² − 177,589, 2³² − 177,589]` with the lower end measured (95 %, confirmatory) and the upper end counted; `b = 31`. Reported as an interval, as in section 3.1 of the specification.
- **(b) C1 fails (one event or more).** Report every event with its image, condition, hypothesis and ID. `c_FA` is `unknown` for every ID under this profile (the bound no longer holds at `ε_FA`), so `E = ∅` at this profile. The IDs that passed are listed; no threshold, criterion or population is changed after the run, and no image is dropped.
- **(c) A control fails.** The run stops and gives no status; the failure is reported first.
- **(d) C2.** Reported with its own zero-event bound or its events, descriptive only. If it has events, they are listed with their periods and kinds, and the specification's section 9 notes that `D'` does not cover periodic textures.
- **(e) C3, C4** are gates, not claims: their counts are reported as they are.
- **(f)** `poc-levels-L@1` is not changed by this study: its evidence stays exploratory. The new profile is added to the specification only after the run, with its result.

## 6. Independent baselines

- **The fair-coin expectation** (F-030, derived) per set, written next to the observed count, with the number of decodable hypotheses per trial (`--p-value`) so that the expectation uses the hypotheses actually searched.
- **A second counter.** The events of C1–C4 are counted twice: by the summary that `rakkan-eval` writes, and by a short script written for this study that reads `trials.jsonl` alone (unmarked trials are those with `"amplitude": null`; an event is `passing` at least 1 or a non-empty `passing_hypotheses`). The two counts must agree (7.2).
- **The image digests.** `images.jsonl` records the SHA-256 of every source image, so that a second machine can check that it generated the same images before comparing counts.

## 7. Controls

### 7.1 Positive and negative controls

- **PC1, the detector reads marks in this run.** The marked `none` trials of `runs/fpc/syn` are counted by the second counter. C3 must hold; if fewer than 540 read their ID, the detector as run does not read, and C1 is not evidence. PC1 goes through the decision, not through the event count of C1; that path is checked by NC2.
- **NC1, wrong key (a sanity check, without power for C1).** `rakkan-eval --synthetic 100 --image-seed 5eeda3 --level L --embed-seed 2b`: marks embedded with the key of xorshift32 seed `0x2b` and read with the profile's key (that of `rakkan-poc`, the default when `--detect-seed` is absent). A detected ID counts as a wrong ID. Prediction C4. It would catch a run that reads with the embedding key instead of the profile's key; it says nothing about the rate on unmarked content.
- **NC2, swapped labels (the event count sees passes).** The second counter is run on a copy of `runs/fpc/syn/trials.jsonl` in which every marked trial's `amplitude` is set to null and every unmarked trial's to 1, so that the marked trials are counted as unmarked. It must count at least 540 images with an event (C3 gives at least 540 marked `none` reads, each with a passing hypothesis). If it counts fewer, the event count cannot see passes and C1 is not evidence.

### 7.2 Agreement

The two counters of section 6 must agree on every count of C1–C4; a difference stops the run (5(c)) and is reported before anything else.

## 8. Multiplicity, resources and stopping

- **Multiplicity.** One confirmatory statement (C1), at 95 %, one-sided. C2–C4 are descriptive or gates; no error rate is spent on them.
- **Resources.** Each job at most 8 GiB of memory, 4 cores and 4 hours of wall time, under the machine's lock for heavy jobs. A job that would exceed this is stopped and reported as not done, with no change to `n`.
- **Stopping.** No interim look: the counts are read only after all five runs of section 9 have finished. If a run fails for a reason outside the study (a crash, the machine), it is rerun once with the same seeds; the failed partial output is kept and reported. A run that exceeds the resources, fails twice, or does not finish gives no status: the profile `poc-levels-L-syn@1` is not added, and the report says which run and why.

## 9. Commands (planned)

```sh
cargo +1.97.1 build --release --locked -p rakkan-eval
E=target/release/rakkan-eval
$E --synthetic 600 --image-seed 5eeda1 --level L --p-value --out runs/fpc/syn
$E --synthetic 600 --image-seed 5eeda1 --level L --flips --p-value --out runs/fpc/syn-flips
$E --periodic 600 --image-seed 5eeda2 --level L --p-value --out runs/fpc/per
$E --periodic 600 --image-seed 5eeda2 --level L --flips --p-value --out runs/fpc/per-flips
$E --synthetic 100 --image-seed 5eeda3 --level L --embed-seed 2b --out runs/fpc/nc1   # NC1
```

The binary's SHA-256, `Cargo.lock`'s SHA-256, the commit, and the SHA-256 of every `trials.jsonl`, `images.jsonl` and `summary.md` are recorded with the result. The seeds `0x5eeda1`, `0x5eeda2`, `0x5eeda3` and `0x2b` are fixed here and not changed.

## 10. Relation to other work

- **kamiazya/rakkan#36** (the specification): this is the confirmatory test that section 9 asks for. The other two items of section 9 (primary sources; a profile for a use) are not addressed here.
- **kamiazya/rakkan#37** (baseline capacity of existing formats): a profile for a use, with `MISS` and read criteria, belongs there. This plan keeps the descriptive profile's criteria and only fixes its evidence.
- **kamiazya/rakkan#16** (fixed-key false passes): measured key-dependent excess at level `M` with the tile search. Level `L` searches 64 hypotheses at `t = 0`; the stress set looks for such an excess at `L` on periodic textures, but has no axis-aligned texture at the tile's period (section 3).
