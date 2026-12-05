# Ignoring smooth packets and issuing only safe IDs, measured (2026-12-04)

**The two rules proposed in `2026-12-04-risky-ids.md` were implemented as options (off by default) and measured on images. Neither raises the fair-coin bound, and with issued IDs drawn under both rules no read of an issued ID was lost in any trial. The detector rule (ignore a passing hypothesis whose packet's sign pattern has smoothness at least `T`) removed most unmarked passes where they are frequent enough to count: in the `t = 2` proxy (30,000 new unmarked trials), 19 passing trials (14 images) became 4 (3 images) at `T = 88`, against 14.9 expected under fair coins. At level `M` (270 × 600, 150,000 new unmarked trials) the one unmarked pass (smoothness 96) was removed, 1 → 0 against 2.3 expected: consistent with the proxy, but one event shows no rate. With IDs drawn as usual, the detector rule alone lost the reads of one image whose ID has smoothness 88 (13 trials at `M`, 3 at `L`); with IDs issued under both rules (`T = 88`, `θ = 10⁻⁴`) none was lost and no second ID passed in 150,000 marked trials at `M`, while the usual IDs on the same images gave 2 such trials (one image, from an ID of risk 1.1 · 10⁻⁵, which `θ = 10⁻⁴` does not exclude). The cost is the IDs given up: at `L` exactly 177,589 of 2³² (4.1 · 10⁻⁵) for `T = 88` and the 102 IDs; at `M` and `H` 4.80 · 10⁻³ (95 % interval 4.67–4.94 · 10⁻³) for `T = 88` with `θ = 10⁻⁴`, or 1.99 · 10⁻⁴ with `θ = 10⁻³`. On `H`, periodic and real images the rules changed nothing that could be counted: the only events there were one unmarked false positive and one second pass at `H` on periodic images (one image each, under a wrongly estimated map, smoothness 54 and 70), which the rule does not touch, against 0.23 and 0.16 expected under fair coins.** `T = 88` and `θ = 10⁻⁴` were chosen on separate tuning runs before the evaluation. Nothing in the default, the levels or the formats changed; patents were not re-checked, and a re-check is needed before either rule becomes part of the method.

**Question.** `2026-12-04-risky-ids.md` recomputed two rules from trial records: **rule T**, the detector ignores passes whose packet `b` has a smooth sign pattern `b ⊕ g` (smoothness at least `T`, counted as agreeing neighbouring tile positions on the torus, 128 pairs), and the issuer never issues those IDs; and **rule θ**, the issuer avoids IDs with risk at least `θ` or a whole-word phase (at `L`: the 102 IDs whose shifted tile is another packet). Implemented and measured, at `L`, `M` and `H`, on synthetic, periodic and real images at 270 × 600, 512 × 512 and 1080 × 2400: (1) does the fair-coin bound stay, and are the p-values calibrated; (2) how many IDs are lost for `T ∈ {84, 88, 92}` alone and with `θ ∈ {10⁻³, 10⁻⁴}`; (3) unmarked false positives and passes with and without the rule; (4) marked reads, `unknown` and second passes with IDs issued under the rules against IDs drawn as usual, with no read of an issued ID lost.

## What was built

- **Detector, `rakkan-detect`.** `Detection::drop_smooth(key, code, T)` removes the passing hypotheses whose packet under `code`, xor the key's chips, has smoothness at least `T`, and returns them; `smoothness` moved there from `rakkan-phases`. Nothing calls it unless asked; `LevelDetector` and `detect` are unchanged.
- **Harness, `rakkan-eval --drop-smooth T`.** Applies it to every trial (to each stage before the decision to run the next, with `--scale-fallback`), writes the smoothness of every passing hypothesis and the ignored ones (`smooth_dropped`) in `trials.jsonl`, and adds a short section to `summary.md`. The decision, the tables and the p-value are those after the rule; the decision without it is that of the kept and ignored passes together, so one run gives both.
- **Issuer, `rakkan-phases issue LEVEL EVAL_SEED COUNT T THETA`.** The IDs of the harness's stream from `EVAL_SEED` that an issuer gives out under both rules (smoothness below `T`; at `M` and `H` risk below `θ` and no whole-word phase; at `L` no shifted tile read as another packet), for `rakkan-eval --ids`. `sample` also prints the IDs avoided under both rules, and `exact` the smoothness of the 102 IDs of `L`.

**Checks of the implementation.** A unit test drops the false positive of the earlier report (smoothness 98) at `T = 98` and keeps it at 99, with the counts and the bound unchanged. On 20 synthetic images at `M` embedding five smooth IDs, a run with `--drop-smooth 88` and one without gave the same records trial by trial (600 trials), except that 1,239 passes in 156 trials were moved to `smooth_dropped`; on 60 images at `L` and `M` with ordinary IDs (3,600 trials), nothing was dropped and the records were identical. In every marked trial below, the recorded decision equals the decision recomputed from the kept passes.

## 1. The fair-coin bound and the p-value

**Derived.** The rule searches the same hypotheses with the same decoder, so `N_t` and the hypothesis counts are unchanged: `L` 64 hypotheses with `N_t = 1`, `M` 1,024 and `H` 4,096 with `N_t = 65` (bounds 1.49 · 10⁻⁸, 1.55 · 10⁻⁵ and 6.2 · 10⁻⁵ per image). It only removes passes, after decoding: an unmarked image is detected under the rule only if some hypothesis passes, so under the fair-coin model the probability stays below the same union bound. The rule is a property of the decoded packet and the key, checked after the packet passed, like the CRC; it is not a candidate construction and adds no hypothesis. The p-value (`Detection::p_value`) of a trial whose passes were all dropped is computed as for a trial without a pass, `fair_coin_passes + decodable · P(B(32, ½) ≤ w_min)`, which is at least the value without the rule (`fair_coin_passes`); in all other trials it is unchanged. So the p-value with the rule is never smaller than without it, and `P(p ≤ α) ≤ α` keeps holding under the fair-coin model.

**Measured.** Unmarked trials with `p ≤ α` against `α · n`, over the evaluation runs at the levels (rule on):

| Level (runs) | Unmarked trials | `p ≤ 10⁻²` | `p ≤ 10⁻³` | `p ≤ 10⁻⁴` | `p ≤ 10⁻⁵` |
|---|---|---|---|---|---|
| `L` (synthetic 512 × 512, periodic, real) | 34,830 | 109 / 348 | 22 / 34.8 | 1 / 3.5 | 0 / 0.35 |
| `M` (main, synthetic 512 × 512 and 1080 × 2400, periodic, real) | 171,060 | 1,512 / 1,711 | 18 / 171 | 1 / 17 | 0 / 1.7 |
| `H` (synthetic 270 × 600 and 1080 × 2400, periodic, real) | 10,110 | 29 / 101 | 3 / 10 | 1 / 1.0 | 0 / 0.10 |

Each cell is the count against `α · n`; the issued-ID runs repeat the same unmarked trials and are not counted twice.

The smallest unmarked p-value was 2.3 · 10⁻⁵ (`M`) and 6.2 · 10⁻⁵ (`H`, the periodic false positive). The counts lie below `α · n` as before the rule (`2026-12-04-second-passes.md`: 12 against 150 at `10⁻³`); the p-value is conservative on these images, not calibrated to equality. One unmarked trial changed its p-value: the main run's false positive, from 1.55 · 10⁻⁵ (detected) to 2.34 · 10⁻⁵ (not detected).

## 2. IDs lost

**Smoothness alone** is exact over all 2³² IDs (`rakkan-phases smooth`, from `2026-12-04-risky-ids.md`). **At `L`** the risk rule is the 102 IDs, all of smoothness 78 or less (`rakkan-phases exact`), so the two sets are disjoint and the union is exact. **At `M` and `H`** the risk was computed for 10⁶ IDs (`rakkan-phases sample 1000000 0x72150001 2`, the sample of the earlier report, 2.05 ms of one thread per ID); fractions with Wilson 95 % intervals. The sample reproduced the earlier report's risk table exactly.

| `T` | `L` (exact; with the 102 IDs) | `M`, `H`: `T` alone (exact) | `M`, `H`: with `θ = 10⁻³` (sample) | `M`, `H`: with `θ = 10⁻⁴` (sample) |
|---|---|---|---|---|
| none | 102 (2.4 · 10⁻⁸) | 0 | 1.66 · 10⁻⁴ (1.43–1.93) | 4.77 · 10⁻³ (4.64–4.91) |
| 92 | 11,281 (2.6 · 10⁻⁶) | 2.60 · 10⁻⁶ | 1.68 · 10⁻⁴ (1.44–1.95) | 4.77 · 10⁻³ (4.64–4.91) |
| 88 | 177,589 (4.13 · 10⁻⁵) | 4.13 · 10⁻⁵ | 1.99 · 10⁻⁴ (1.73–2.29) | 4.80 · 10⁻³ (4.67–4.94) |
| 84 | 2,113,223 (4.92 · 10⁻⁴) | 4.92 · 10⁻⁴ | 6.29 · 10⁻⁴ (5.82–6.80) | 5.23 · 10⁻³ (5.09–5.38) |

- The smooth IDs and the risky IDs hardly overlap: in the sample, 0 of the 166 IDs avoided at `θ = 10⁻³` and 1 to 3 of the 4,772 at `10⁻⁴` have smoothness 84 or more. The cost is close to the sum.
- An issuer that serves all levels with one ID space needs the union over levels; the `M` and `H` column contains `L`'s set up to the 102 IDs.
- Drawn by `issue` for the runs below: of 36,864 IDs of nine evaluation streams, 2 had smoothness 88 or more and 171 a risk of at least 10⁻⁴ or a whole-word phase (0.46 %, as the sample predicts).

## Tuning: the choice of `T` and `θ`

Two runs on images and IDs used nowhere else, both with `--drop-smooth 84` so that every pass's smoothness is recorded (`T = 88` and `92` keep the passes below them; these columns are counted from that record, which is exact because the rule is a filter):

| Tuning run (2,000 synthetic images, 270 × 600) | Unmarked trials | Fair-coin expectation | Passing unmarked trials: none / `T = 92` / 88 / 84 | Reads lost by the detector half alone at `T = 92` / 88 / 84 |
|---|---|---|---|---|
| `t = 2` proxy (`0x5eed41`, IDs `0x20261241`) | 30,000 | 14.9 | 16 (11 images) / 10 / 6 / 6 | 0 / 0 / 26 |
| `M` (`0x5eed42`, IDs `0x20261242`) | 30,000 | 0.46 | 0 / 0 / 0 / 0 | 0 / 0 / 26 |

- **`T = 88`.** It removed as many proxy passes as 84 (10 of 16) at a twelfth of its cost in IDs (4.1 · 10⁻⁵ against 4.9 · 10⁻⁴); 92 removed 6. At `T = 84`, two IDs of the tuning stream with smoothness exactly 84 lost all their reads (13 trials each) under the detector half alone, which shows that the issuer half is required.
- **`θ = 10⁻⁴`.** Neither tuning run had a second passing ID, so `θ` could not be tuned on new images. It was chosen on the earlier records, which are separate from the evaluation: `θ = 10⁻³` left 2 of the 5 key-decided second-pass trials of `2026-12-04-risky-ids.md`, `10⁻⁴` none, at 4.8 · 10⁻³ of the IDs. `θ = 10⁻³` is reported in the capacity table but was not run on images.

## 3. Unmarked false positives and passes, with and without the rule

All runs below used `--drop-smooth 88 --p-value` on new images and seeds (`0x5eed5x`, IDs `0x2026125x`), the 15 standard conditions. "Without the rule" counts the kept and the ignored passes together.

| Run | Unmarked trials | Fair-coin expectation | Passing trials without the rule | With `T = 88` | Smoothness of the passes |
|---|---|---|---|---|---|
| **`M`, synthetic 270 × 600, 10,000 images (main)** | 150,000 | 2.32 | 1 | **0** | 96 |
| `t = 2` proxy, 270 × 600, 2,000 images (`0x5eed5c`) | 30,000 | 14.9 | 19 (14 images) | **4** (3 images) | 80–100; kept: 80, 82, 82, 86 |
| `L`, synthetic 512 × 512, 2,000 | 30,000 | 4.5 · 10⁻⁴ | 0 | 0 | |
| `M`, synthetic 512 × 512, 1,000 | 15,000 | 0.23 | 0 | 0 | |
| `M`, synthetic 1080 × 2400, 60 | 900 | 0.014 | 0 | 0 | |
| `H`, synthetic 270 × 600, 300 | 4,500 | 0.18 | 0 | 0 | |
| `H`, synthetic 1080 × 2400, 30 | 450 | 0.014 | 0 | 0 | |
| periodic 512 × 512, 300, `L` / `M` / `H` | 4,500 each | 6.7 · 10⁻⁵ / 0.070 / 0.23 | 0 / 0 / 1 | 0 / 0 / 1 | 54 (`H`) |
| 22 real, 512 × 512, `L` / `M` / `H` | 330 each | 4.9 · 10⁻⁶ / 0.0051 / 0.0088 | 0 | 0 | |
| 22 real at their own resolution fitted to 1080 × 2400, `M` / `H` | 330 each | 0.0051 / 0.0062 | 0 | 0 | |

- **The main run.** The one unmarked pass was image 422 of `0x5eed54` after JPEG 75 with 4:4:4 (ID 2458485156 at phase (6, 31), 1 corrected bit, `Z_min` 0.022, smoothness 96). The same image after JPEG 75 with 4:2:0 did not pass. Under the rule the trial is `not_detected`.
- **The proxy.** At `T = 88` it kept 4 of 19 passing trials, against 6 of 16 in tuning; together 10 of 35 passes are below 88, so most proxy passes are on smooth packets, as the earlier records showed. The kept ones have small `Z_min` (5 · 10⁻⁵ to 0.04). The proxy is not a level: it searches with `t = 2` (`N_t = 2,081`) to see 32 times the rate of `M`.
- **Periodic images at `H`.** Image 29 (a weave of period 8) cropped to 50 % was detected with ID 1321358826 under an estimated map (a shear, not the identity), 1 corrected bit, `Z_min` 0.007, `p` = 6.2 · 10⁻⁵. Its packet has smoothness 54, below average: this pass is not of the smooth kind, and the rule keeps it. One event against 0.23 expected is within the fair-coin rate (probability 0.2 of at least one).
- **What is shown.** On the proxy the rule removes about three quarters of the unmarked passes; this is the measurement with power. At the levels, unmarked passes are too rare to show a rate: 1 against 0 at `M` in 150,000 trials agrees with the proxy and with the earlier records but does not establish a reduction by itself.

## 4. Marked reads with issued IDs against IDs as usual

Each marked set was run twice on the same images: once with the IDs of the stream as usual, once with the IDs `issue` gives under both rules (`--ids`). The issued list equals the usual one up to the first skipped ID (between image 62 and 407 of a set) and is shifted after it, so the two runs embed mostly different IDs. The unmarked trials of the two runs are identical record by record (150,000 at `M`, 4,500 at `H` apart from the recorded time), as they should be. "Lost" counts trials, one by one, that read the embedded ID without the rule and not with it.

| Run | IDs | Marked trials | Read without the rule | Read with `T = 88` | Lost | Trials with a second passing ID (with rule) | `unknown` | Wrong ID |
|---|---|---|---|---|---|---|---|---|
| **`M`, 270 × 600, 10,000 images** | as usual | 150,000 | 129,767 | 129,754 | **13** | 2 (2) | 2 | 0 |
| | **issued** | 150,000 | 129,782 | 129,782 | **0** | **0** | 0 | 0 |
| `L`, 512 × 512, 2,000 | as usual | 30,000 | 6,000 | 5,997 | 3 | 0 | 0 | 0 |
| | issued | 30,000 | 6,000 | 6,000 | 0 | 0 | 0 | 0 |
| `M`, 512 × 512, 1,000 | as usual | 15,000 | 12,983 | 12,983 | 0 | 0 | 0 | 0 |
| | issued | 15,000 | 12,978 | 12,978 | 0 | 0 | 0 | 0 |
| `H`, 270 × 600, 300 | as usual | 4,500 | 4,499 | 4,499 | 0 | 0 | 0 | 0 |
| | issued (differs from image 124) | 4,500 | 4,499 | 4,499 | 0 | 0 | 0 | 0 |
| `M`, 1080 × 2400, 60 | both (lists equal) | 900 | 775 | 775 | 0 | 0 | 0 | 0 |
| `H`, 1080 × 2400, 30 | as usual (equal to issued) | 450 | 447 | 447 | 0 | 0 | 0 | 0 |
| periodic, 300, `L` / `M` / `H` | both (lists equal) | 4,500 each | 852 / 2,808 / 3,628 | same | 0 | 0 / 0 / 1 | 0 / 0 / 1 | 0 |
| real 512 × 512, `L` / `M` / `H` | both (lists equal) | 330 each | 59 / 241 / 322 | same | 0 | 0 | 0 | 0 |
| real 1080 × 2400, `M` / `H` | both (lists equal) | 330 each | 283 / 330 | same | 0 | 0 | 0 | 0 |

- **Lost reads come from the detector half alone.** All 13 lost trials at `M` are image 1074 of `0x5eed53` (ID 3737729294, smoothness exactly 88): every condition that read it before. At `L` the 3 lost trials are image 376 of `0x5eed56` (ID 1699382933, smoothness 88), all its reading conditions. Issued under the rule, such IDs are never given out; with issued IDs no trial was lost in any run, and no issued ID had a pass ignored.
- **Second passes.** With the usual IDs, image 1694 of `0x5eed54` read a second ID (2970841360 at phase (15, 8), smoothness 68, `Z_min` 4.5, 1 corrected bit) besides the embedded one after JPEG 50 with both subsamplings, so both trials were `unknown`. The embedded ID 3610342601 has risk 1.1 · 10⁻⁵ and its top phase is (22, 27), not (15, 8): an event the image decides, which neither rule removes (it would need `θ ≈ 10⁻⁵`, 9 % of the IDs). In the issued run the image carries another ID and nothing passed besides it. 2 trials in 150,000 against 2.3 expected under fair coins is the rate of the earlier runs; 0 in 150,000 with the issued IDs is not a significant difference from it.
- **Periodic images at `H`.** Image 9 (stripes of period 28), resized to 75 % without restoring the size, read its own ID and also ID 4242843966 (smoothness 70, 1 corrected bit, `Z_min` 0.035) under an estimated map, so the trial was `unknown`. Like the unmarked pass above, it comes from a wrongly estimated map on periodic content, which neither the risk model (identity map only) nor the smoothness rule covers.
- **Reads.** The read counts of the two ID sets differ by a few trials per run in either direction (+15 and −5); the IDs differ, so this is the spread between IDs, not an effect of the rule.

## Hypotheses and false positives

- **No hypothesis added.** `L` 64 (`N_t = 1`), `M` 1,024 and `H` up to 4,096 (`N_t = 65`) per image, as before; bounds 1.49 · 10⁻⁸, 1.55 · 10⁻⁵, 6.2 · 10⁻⁵. The rule removes passes only; the issuer rule is a policy outside the detector.
- **Every unmarked pass** of the evaluation runs is in the table of section 3 (the main run's one; the proxy's 19). No marked trial of any run output a wrong ID.
- **The fair-coin expectations** of each run are the sums of `N_t · 2⁻³²` over its decodable hypotheses, from `decodable` in `trials.jsonl`.

## Open decisions

1. **Whether to adopt the pair** (detector ignores smooth packets, issuer never issues them), with `T = 88`. It changes the detection policy, not its bound; it would need a new policy version (`docs/formats.md`), and IDs already issued with smoothness 88 or more (4.1 · 10⁻⁵ of all IDs) would stop being read. The evidence is the proxy (19 → 4 unmarked passes) and one false positive at `M`; at the levels' rates no reduction is shown.
2. **Whether issuers avoid risky IDs, and `θ`**: `10⁻⁴` costs 4.8 · 10⁻³ of the IDs and needs 2 ms of computation per ID; `10⁻³` costs 2 · 10⁻⁴. Events the image decides remain at either.
3. **A patent check** before either becomes part of the method.

## Prior art and patents

Both rules are general techniques: rejecting decoded words that look like what unmarked content produces, and an issuer skipping identifiers that a known decoder misreads. Public prior art was not surveyed beyond that level, and **patents were not re-checked for this report**; a re-check is needed before any change to the method.

## Default level `L` unchanged

The embedding, `LevelDetector`, `detect` and the specification are unchanged. `rakkan-detect` gained `Detection::drop_smooth` and `smoothness` (moved from `rakkan-phases`), called only by the harness option `--drop-smooth`, which is off unless given; `rakkan-phases` gained the mode `issue` and two tables. `rakkan-eval --synthetic 100` wrote the three files of `default-synthetic-100.sha256` (`sha256sum -c`: all three OK); `bash check.sh quick` and `cargo test --release --locked` (118 tests) pass. All of it is meant to be removed with the next cleanup of experiment options unless the rule is adopted.

## What was not measured

- **A significant reduction at the levels.** Unmarked passes at `M` are about one per 150,000 trials; showing a reduction there would need millions of trials. Only the proxy has the rate to show it. (Section 5, added later, measured 750,000 more unmarked trials at `M`.)
- **`θ` on images.** No second pass appeared in the tuning runs, so `θ` was chosen on the earlier records; `θ = 10⁻³` was not run.
- **`H` at scale.** The `H` runs were cut to 300 images at 270 × 600 and 30 at 1080 × 2400 to fit the time on a shared machine (an `H` run of 1,000 images at 270 × 600 was stopped after 244 images and discarded).
- **The real images at 1080 × 2400** are the central squares at their own resolution (about 1280 pixels a side) scaled up to cover 1080 × 2400; the 22 images and their IDs are few.
- **Other keys, the estimated maps of `H` in the risk model, other smoothness measures**: as in `2026-12-04-risky-ids.md`.
- **The capacity at `M` and `H`** is a sample of 10⁶ IDs, not all 2³².

## Run

```
cargo build --release --locked
P=target/release/rakkan-phases; E=target/release/rakkan-eval; R=runs/smooth
$P sample 1000000 0x72150001 2      # IDs avoided, both rules (M, H; L by sample)
$P exact                            # L: the 102 IDs and their smoothness
# Tuning
$E --synthetic 2000 --fit 270x600 --amplitudes 2 --chip 4 --channel luma --prefilter wiener --code parity --correct 2 \
   --image-seed 0x5eed41 --eval-seed 0x20261241 --p-value --drop-smooth 84 --out $R/tune-t2
$E --synthetic 2000 --fit 270x600 --level M --image-seed 0x5eed42 --eval-seed 0x20261242 --p-value --drop-smooth 84 --out $R/tune-M
# Issued IDs (i = 1 to 9; a, b for the periodic and real sets; L for the L runs)
$P issue M 0x2026125$i 2000 88 1e-4 > $R/ids-M-5$i.txt
$P issue L 0x20261256 2000 88 1e-4 > $R/ids-L-56.txt
# Evaluation (each set also with --ids $R/ids-…txt in place of --eval-seed where the lists differ)
for i in 1 2 3 4 5; do $E --synthetic 2000 --fit 270x600 --level M --image-seed 0x5eed5$i --eval-seed 0x2026125$i \
   --p-value --drop-smooth 88 --out $R/main-usual-$i; done
$E --synthetic 2000 --fit 270x600 --amplitudes 2 --chip 4 --channel luma --prefilter wiener --code parity --correct 2 \
   --image-seed 0x5eed5c --eval-seed 0x2026125c --p-value --drop-smooth 88 --out $R/t2-eval
$E --synthetic 2000 --level L --image-seed 0x5eed56 --eval-seed 0x20261256 --p-value --drop-smooth 88 --out $R/L-512-usual
$E --synthetic 1000 --level M --image-seed 0x5eed58 --eval-seed 0x20261258 --p-value --drop-smooth 88 --out $R/M-512-usual
$E --synthetic 300 --fit 270x600 --level H --image-seed 0x5eed57 --eval-seed 0x20261257 --p-value --drop-smooth 88 --out $R/H-270-usual
$E --synthetic 60 --fit 1080x2400 --level M --image-seed 0x5eed59 --eval-seed 0x20261259 --p-value --drop-smooth 88 --out $R/M-1080
$E --synthetic 30 --fit 1080x2400 --level H --image-seed 0x5eed59 --eval-seed 0x20261259 --p-value --drop-smooth 88 --out $R/H-1080
for l in L M H; do $E --periodic 300 --level $l --image-seed 0x5eed5a --eval-seed 0x2026125a --p-value --drop-smooth 88 --out $R/periodic-$l; done
for l in L M H; do $E --images datasets/wallpaper-pd-cc0/png --level $l --eval-seed 0x2026125b --p-value --drop-smooth 88 --out $R/real-$l-512; done
for l in M H; do $E --images $R/real-native --fit 1080x2400 --level $l --eval-seed 0x2026125b --p-value --drop-smooth 88 --out $R/real-$l-1080; done
$E --synthetic 100 --out $R/def100   # the default
```

- **Counts.** All counts were taken from `trials.jsonl` (`passing_hypotheses` with `smoothness`, `smooth_dropped`, `embedded_id`, `decodable`, `result_tau0`, `p_value`), trial by trial. The decision without the rule is that of section 6 applied to the kept and ignored passes together.
- **Images.** `$R/real-native` holds the 22 real images as in `2026-12-04-risky-ids.md` (`rakkan-prepare IN OUT min(W, H)` of each download, whose digest matches `manifest.tsv`); they were not fetched again.
- **Time.** Shared 4-core machine, 2 threads per run: 740–1,020 s per 2,000 images at `M` (270 × 600), about 600 s per 1,000 at `M` (512 × 512), 180–190 s per 300 periodic images at `L` and `M`; at `H` 1,100–4,100 s per 300 images (270 × 600 and periodic) and about 1,000 s per 22 to 30 images at 1080 × 2400. These wall times include waits for the machine's shared run slots; the runs together took about 7 hours of wall time, up to three at once. Rust 1.97.1, `Cargo.lock` unchanged.

## 5. Follow-up: does the rule reduce unmarked passes at `M`? (added)

### Plan, written before any of the new trials was read

**Unit and pairing.** One unmarked trial (image × condition) is read once with `--drop-smooth 88`; the record holds the kept passes and the ignored ones, so the same trial is read with and without the rule. A trial *passes without the rule* if it has at least one passing hypothesis, kept or ignored; it *passes with the rule* if it has at least one kept. `D` counts the trials that pass without the rule and not with it, `K` those that pass with it, `N = D + K`. A trial that passes with the rule and not without it cannot occur; any such trial would be reported as an implementation error. `T = 88` is fixed.

**Two parts, kept apart.**
- *By construction.* The rule only removes passes, so the rate with the rule is never above the rate without it. The paired sign test (McNemar's, exact, one-sided: `p = 2^-D`) is reported, but it says only that `D ≥ 1`-type events occurred; it is not evidence about how large the effect is.
- *Test A (smooth packets over-represented), α = 0.01.* Under the fair-coin model the passing ID is uniform, and the chance that its packet has smoothness at least 88 is `q0 = 177,589 / 2³² = 4.13 · 10⁻⁵` (exact, section 2); a trial with several passes is ignored only if all are smooth, so `q0` bounds the per-trial chance. H0: `D ~ B(N, q0)` given `N`; one-sided exact binomial `P(X ≥ D)`. This tests whether the rule removes more than a filter of the same cost would remove from fair-coin passes.
- *Test B (the rule removes most passes), α = 0.05.* H0: the share `f = D / N` of passing trials that the rule removes is at most 1/2; one-sided exact binomial `P(X ≥ D | N, 1/2)`, with a Clopper–Pearson 95 % interval for `f`. This is the claim of practical interest; at `M` it needs about 20 passing trials to have power if `f ≈ 3/4` (the proxy's share).
- *Rates.* `(D + K) / n` and `K / n` with exact Poisson 95 % intervals, against the fair-coin expectation `Σ N_t 2⁻³²` over the decodable hypotheses, and the fair-coin expectation of `D`, which is `q0` times that.

**Sample, fixed in advance.** Level `M`, synthetic 270 × 600, 60,000 new images in six runs of 10,000 (image seeds `0x5eed71`–`0x5eed76`, evaluation seeds `0x20261271`–`0x20261276`), 900,000 unmarked trials, read with `--amplitudes none` (the unmarked trials only; checked on 40 images of a seed used nowhere else to give the same unmarked records as a run with the level's amplitude). Expected from the earlier rate (one to three passes per 150,000 trials): 6 to 18 passing trials. The `t = 2` proxy: 6,000 new images (three runs of 2,000, seeds `0x5eed7a`–`0x5eed7c`, `0x2026127a`–`0x2026127c`), 90,000 trials. No stopping on the results: if time forces a cut, whole runs are dropped in order from the last, decided before reading them, and the cut is reported. The earlier trials (sections 3 and Tuning) are reported beside the new ones and pooled only descriptively.

**Level `H` (descriptive, no test).** Synthetic 270 × 600, 1,000 new images (`0x5eed77`, `0x20261277`), marked and unmarked, with `--drop-smooth 88`, IDs as usual; and synthetic 1080 × 2400, 100 images (`0x5eed78`, `0x20261278`). At `H` the fair-coin expectation is about 6 · 10⁻⁴ per image, so no rate can be shown; the runs report every pass, the reads lost under the rule, and the time.

### Results (runs finished by the cut-off)

**Cut.** The work had a fixed end time. Five of the six planned `M` runs finished (`0x5eed71`–`0x5eed75`, 50,000 images, **750,000 unmarked trials**); `0x5eed76` was not started. All three proxy runs and the `H` run at 270 × 600 finished. The `H` run at 1080 × 2400 was stopped at 37 of 100 images, and the harness writes nothing before the end, so it gave no trials. The cut was decided by the clock, not by the results; the tests below are judged on the trials that finished. No new trial was lost or read twice: each run has exactly 15 unmarked records per image.

**Paired counts, unmarked, `T = 88`.** No trial passed with the rule and not without it.

| Run | Unmarked trials | Fair-coin expectation (passes / of `D`) | Passing without the rule `N` | Removed `D` | Kept `K` | Images: removed / kept |
|---|---|---|---|---|---|---|
| **`M`, 270 × 600, 50,000 images (new)** | 750,000 | 11.6 / 4.8 · 10⁻⁴ | 10 | **9** | **1** | 8 / 1 |
| `M`, earlier main run (section 3) | 150,000 | 2.32 / 9.6 · 10⁻⁵ | 1 | 1 | 0 | 1 / 0 |
| **`t = 2` proxy, 6,000 images (new)** | 90,000 | 44.6 / 1.8 · 10⁻³ | 50 | **28** | **22** | 17 / 16 |
| `t = 2` proxy, earlier (section 3) | 30,000 | 14.9 / 6.2 · 10⁻⁴ | 19 | 15 | 4 | |

**Tests fixed in advance, on the new trials only.**

| | `M` (750,000 trials) | `t = 2` proxy (90,000 trials) |
|---|---|---|
| By construction: sign test `2^-D` | 0.0020 | 3.7 · 10⁻⁹ |
| **Test A** (`D ~ B(N, q0)`, α = 0.01) | `P = 3.5 · 10⁻³⁹`: **rejected** | `P = 1.6 · 10⁻¹⁰⁹`: **rejected** |
| **Test B** (`f ≤ 1/2`, α = 0.05) | `P = 0.011`: **rejected** | `P = 0.24`: not rejected |
| Share removed `f = D / N` (Clopper–Pearson 95 %) | 0.90 (0.55–0.997) | 0.56 (0.41–0.70) |
| Rate without the rule (exact Poisson 95 %) | 1.33 · 10⁻⁵ (0.64–2.45 · 10⁻⁵) | 5.6 · 10⁻⁴ (4.1–7.3 · 10⁻⁴) |
| Rate with the rule | 1.3 · 10⁻⁶ (0.03–7.4 · 10⁻⁶) | 2.4 · 10⁻⁴ (1.5–3.7 · 10⁻⁴) |

- **What is trivial and what is not.** That the rate with the rule is not above the rate without it holds by construction; the sign test only restates `D ≥ 1`. The content is in tests A and B. Test A: fair-coin passes would be removed at the rate `q0 = 4.13 · 10⁻⁵`, so 4.8 · 10⁻⁴ removed trials were expected at `M` and 9 were observed; unmarked passes are concentrated on smooth packets, far beyond what a filter of the same cost removes from fair-coin passes. Test B: at `M`, the rule removed 9 of the 10 passing trials, so the rule removes more than half of the unmarked passes at `M` (α = 0.05, trial as the unit).
- **Clustering.** Trials of one image are not independent (both subsamplings of one JPEG quality usually agree). Counted by image, `M` gives 8 removed and 1 kept, `P(X ≥ 8 | 9, 1/2) = 0.020`, the same conclusion; the trial-level test was the one fixed in advance.
- **`M` against the proxy.** The share removed was larger at `M` (0.90) than in the new proxy trials (0.56; the earlier proxy runs gave 0.79 and 0.63). The proxy searches `t = 2`, whose fair-coin passes (`N_t = 2,081`) are a larger part of its passes; its rate without the rule, 50 against 44.6 expected, is close to the fair-coin rate, and with the rule 22 is below it. At `M`, the passes without the rule (10 against 11.6 expected) were also near the fair-coin count, but 9 of them were smooth.
- **The kept `M` pass.** Image 3904 of `0x5eed75`, `crop-50`, smoothness 82, `p` = 1.55 · 10⁻⁵ (detected, a false positive with the rule). The removed ones had smoothness 90 to 96 (one trial with two passes of 90).
- **Rates.** With the rule, the `M` rate is 1 in 750,000 against the fair-coin expectation of 11.6 in the same trials (the bound is not changed; the measured rate lies far below it).

**Level `H`, synthetic 270 × 600, 1,000 images (`0x5eed77`, IDs as usual, `--drop-smooth 88`).**

| | Trials | Without the rule | With `T = 88` |
|---|---|---|---|
| Unmarked, passing (fair-coin expectation 0.59) | 15,000 | 2 (image 607, JPEG 75, both subsamplings, smoothness 84) | 2 (same) |
| Unmarked `unknown` (every hypothesis undecodable, JPEG 50) | 15,000 | 6 (3 images) | 6 |
| Marked, read the embedded ID | 15,000 | 14,989 | 14,989 |
| Marked: lost / second passing ID / wrong ID / pass ignored | 15,000 | | 0 / 0 / 0 / 0 |

At `H` the rule changed nothing; the one unmarked pass (one image, two trials, 2 against 0.59 expected) had smoothness 84, below `T`. No rate at `H` can be shown at this size.

**What was not done, and how to resume.**
- `M`, the sixth planned run (10,000 images, 150,000 trials), not started:
  `$E --synthetic 10000 --fit 270x600 --level M --amplitudes none --image-seed 0x5eed76 --eval-seed 0x20261276 --p-value --drop-smooth 88 --threads 2 --out $R/M-un-6`
  (about 30 minutes with 2 threads on the shared machine). Its trials would be added to the 750,000 and the two tests recomputed on all 900,000, as fixed in the plan.
- `H`, synthetic 1080 × 2400, 100 images: stopped at 37, no output; rerun from the start:
  `$E --synthetic 100 --fit 1080x2400 --level H --image-seed 0x5eed78 --eval-seed 0x20261278 --p-value --drop-smooth 88 --threads 2 --out $R/H-1080`
  (about 2 hours at the machine's load). `H` with issued IDs, periodic and real images at `H`, were not run.

**Harness change.** `rakkan-eval --amplitudes none` runs the unmarked trials only (also with `--level`, which otherwise forbids `--amplitudes`); a run without it is unchanged. On 40 images of a seed used nowhere else (`0x5eed61`) the 600 unmarked records were identical to those of a run with the level's amplitude, apart from the recorded time. `rakkan-eval --synthetic 100` still gives the three digests of `default-synthetic-100.sha256`; `cargo test --release --locked` (120 tests) and `bash check.sh quick` passed after the change.

**Run.** As in the plan above, with `E=target/release/rakkan-eval`, `R=runs/smooth2`:
```
for i in 1 2 3 4 5; do $E --synthetic 10000 --fit 270x600 --level M --amplitudes none --image-seed 0x5eed7$i \
   --eval-seed 0x2026127$i --p-value --drop-smooth 88 --threads 2 --out $R/M-un-$i; done
for c in a b c; do $E --synthetic 2000 --fit 270x600 --amplitudes none --chip 4 --channel luma --prefilter wiener --code parity \
   --correct 2 --image-seed 0x5eed7$c --eval-seed 0x2026127$c --p-value --drop-smooth 88 --threads 2 --out $R/t2-un-$c; done
$E --synthetic 1000 --fit 270x600 --level H --image-seed 0x5eed77 --eval-seed 0x20261277 --p-value --drop-smooth 88 --threads 2 --out $R/H-270
```
Time on the shared 4-core machine (load about 6): 1,830–2,000 s per `M` run of 10,000 images, 300–400 s per proxy run, 5,570 s for the `H` run.
