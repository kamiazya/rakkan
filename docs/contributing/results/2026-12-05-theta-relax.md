# Relaxing the risk threshold from θ = 10⁻⁴ to 10⁻³, measured (2026-12-05)

**Under the decision rule fixed before the runs, both samples support relaxing the threshold to `θ = 10⁻³` at level `M` on synthetic images at 270 × 600. The band IDs are the IDs that `θ = 10⁻³` issues and `θ = 10⁻⁴` does not: risk in `[10⁻⁴, 10⁻³)`, no whole-word phase, smoothness below 88. Each sample was paired, image by image, with low-risk IDs (those `θ = 10⁻⁴` issues). Primary sample, as planned (300 band IDs, 300 new images, 15 conditions): 0 second passes in 3,889 read trials (one-sided 95 % upper bound 7.7 · 10⁻⁴). Extension (2,900 band IDs on 2,900 new images): 1 second pass in 37,631 read trials, upper bound 1.26 · 10⁻⁴. Both bounds are below the margin `U = 10⁻³` per read trial, and no wrong ID was output.** The low-risk IDs gave 0 in 3,895 and 0 in 37,625 read trials. The paired difference was not significant (sign test `P = 0.5`), and the unreadable rate was the same in both arms (13.5 %, McNemar `P = 0.18` and `0.73`). The one event came at the ID's top-risk phase, as the model predicts. The model expected 10.1 events in the band runs, and 1 was seen, so in this band at `M` and this size it overestimates about tenfold (noted after the runs). **The rule supports the relaxation only on these conditions.** Re-reading the earlier natural runs after the runs found 2 second-pass trials (one image, JPEG 75 with both subsamplings) in 1,258 read trials of band IDs. That is 1.6 · 10⁻³ per read trial, interval 2.8 · 10⁻⁴ to 5.0 · 10⁻³, inconclusive under the same rule, and it shows that band IDs do cause events that `θ = 10⁻⁴` avoids. Over all band trials seen, the rate is 3 in 42,778 (upper bound 1.8 · 10⁻⁴). Level `H`, other sizes, real and periodic images and other keys were not measured. Whether to adopt `θ = 10⁻³` is an open decision: it gives back about 4.6 · 10⁻³ of the IDs. On this evidence, the cost is below 10⁻⁶ added second passes per read trial over all issued IDs at `M`, 270 × 600 (the extension's bound 1.26 · 10⁻⁴ times the band's share 4.7 · 10⁻³).

**Question.** `2026-12-04-risky-ids.md` and `2026-12-04-smooth-packets.md` proposed that an issuer avoid IDs whose risk at level `M` (the expected number of other IDs passing per trial, from the key and the ID alone) is at least `θ`, or that have a whole-word phase. `θ = 10⁻⁴` costs 4.80 · 10⁻³ of the IDs (with `T = 88`), `θ = 10⁻³` 1.99 · 10⁻⁴. `θ = 10⁻⁴` was chosen on earlier records, and `θ = 10⁻³` was never run on images. The IDs that `θ = 10⁻³` would issue and `θ = 10⁻⁴` would not are those with risk in `[10⁻⁴, 10⁻³)` and no whole-word phase (the **band**). Can the threshold be relaxed to `10⁻³`: do band IDs, embedded and read at `M`, give second passing IDs, `unknown` results or wrong IDs at a rate that `θ = 10⁻³` should not accept?

## Plan, fixed before any image run

Written after the ID lists were drawn (a computation from the key and the IDs, no image) and before any image of this report was generated or read.

### Samples

- **Band IDs.** The IDs of the harness's stream from evaluation seed `0x20261281` (not used before) that `rakkan-phases issue M 0x20261281 N 88 1e-3` gives out (smoothness below 88, risk below 10⁻³, no whole-word phase) and whose risk is at least 10⁻⁴ (from `rakkan-phases stream 0x20261281 700000 all`), in stream order. Of the first 692,224 IDs of the stream, 3,267 are band IDs (4.7 · 10⁻³). The first 300 form the **primary sample** (mean risk 2.39 · 10⁻⁴, range 1.01 · 10⁻⁴ to 9.86 · 10⁻⁴); the next 2,900 the **extension** (mean risk 2.45 · 10⁻⁴).
- **Low-risk IDs (the comparison).** `rakkan-phases issue M 0x20261281 3200 88 1e-4`: the IDs an issuer gives out at `θ = 10⁻⁴` from the same stream. The first 300 pair with the primary sample, the next 2,900 with the extension (mean risk 5.3 · 10⁻⁶ and 5.1 · 10⁻⁶). No ID is in two lists.
- **Images and conditions.** Level `M`, synthetic images fitted to 270 × 600, the 15 standard conditions, `--p-value --drop-smooth 88`. Primary: 300 new images (image seed `0x5eed81`). Extension: 2,900 new images (`0x5eed82`). **Pairing:** each image set is run twice with `--ids`, once with the band list and once with the low-risk list, so image `i` carries band ID `i` in one run and low-risk ID `i` in the other, and every marked trial (image, condition) has a partner. The extension was added to the task's 300 × 15 because the primary sample has little power (below); it is reported and judged apart from the primary sample.
- **The earlier figure.** `2026-12-04-risky-ids.md`, table "Measured on images", row "unflagged, `M`, 270 × 600": 300 IDs of risk below 10⁻⁴ and no whole-word phase (stream `0x20261211`, no smoothness rule) on 300 images of seed `0x5eed22`, 3,897 read trials, 0 with another ID (model 0.024). It is quoted as a reference; it is not paired with, or pooled into, the new runs.

### What is measured (per arm, from `trials.jsonl`)

- **Read trials:** marked trials whose embedded ID is among the passing hypotheses (kept or ignored by `--drop-smooth`).
- **Second-pass event (the primary event):** a read trial in which another ID also passes (kept or ignored), i.e. the decision without the smoothness rule is `unknown`.
- **Wrong ID:** a marked trial whose decision is an ID other than the embedded one (without the rule, and with it).
- **Unreadable rate:** marked trials whose decision without the rule is not the embedded ID, over all 4,500 (primary) or 43,500 (extension) marked trials; also with `T = 88`.
- **Model value:** the sum of the embedded IDs' risks over their read trials.

The decision without the smoothness rule is primary, because the threshold is a separate rule and the smoothness rule only removes passes; the counts with `T = 88` are reported beside it. The unmarked trials of the two runs of a set are the same trials and are only checked for equality.

### Expected under the model

With about 13 read trials per image (the earlier rate), the band model value is about 0.9 (primary) and 9 (extension), the low-risk one 0.02 and 0.2. The model overestimated at `M` in the bin `[10⁻³, 10⁻²)` (4 events against 9.6) and underestimated at `H`.

### Decision rule (per sample)

`r_band` is the second-pass events of the band arm over its read trials. The margin is **`U = 10⁻³` per read trial**: (a) it is what `θ = 10⁻³` promises, since the risk is the expected number of other-ID passes per trial; (b) at that rate the band IDs (about 4.6 · 10⁻³ of all IDs) would add at most 4.6 · 10⁻⁶ second passes per read trial over all issued IDs, under a third of the rate measured with IDs drawn as usual (2 in 129,767 read trials at `M`, 270 × 600, `2026-12-04-smooth-packets.md`).

- **Against `θ = 10⁻³`**: any wrong ID in the band arm, or the one-sided 95 % Clopper–Pearson lower bound of `r_band` above `U`.
- **Support for `θ = 10⁻³`**: no wrong ID in the band arm and the one-sided 95 % Clopper–Pearson upper bound of `r_band` at most `U`.
- **Inconclusive**: otherwise.

The primary sample (about 3,900 read trials) can give support only with 0 events (upper bound 7.7 · 10⁻⁴; with 1 event it is 1.2 · 10⁻³). The extension (about 37,700) gives support with up to about 26 events. If both samples are decisive and disagree, "against" is reported; if one is inconclusive, the other's verdict is reported with that caveat.

**Reported, not part of the verdict.**

- **The paired difference.** On paired trials, `B` = band event and no low-risk event, `L` = the reverse. One-sided exact sign test `P(X ≥ B | B + L, ½)`, α = 0.05, and the same counted by image. The model predicts more events for band IDs, so a rejection is expected with enough events. It shows that the band differs from the low-risk IDs, not that the difference is too large. That is what `U` decides.
- **Unreadable rates.** Band against low-risk, with McNemar's exact two-sided test on the paired trials (α = 0.05). The IDs differ, so a difference not explained by second passes would be the spread between IDs.
- **The events by risk.** Each event's ID, risk, top phase and smoothness of the second ID, against the model.

**No stopping on results.** If time forces a cut, the extension is cut by whole runs, decided before reading them, and the cut is reported.

## Results, judged as planned

Every run finished; nothing was cut. Each arm has 15 marked records per image (4,500 and 43,500), and the paired arms have the same (image, condition) keys. The unmarked records of the two arms of each set are byte for byte the same. In every marked trial, the recorded decision equals the decision recomputed from the kept passes. No band or low-risk ID had a pass ignored by `--drop-smooth 88`, so every marked count is the same with and without the smoothness rule. The plan section above is unchanged since the runs started (its digest was taken before the first run).

| Sample | Arm | IDs (mean risk) | Marked trials | Read | Second-pass events | Wrong ID | Unreadable | Model | `r` (one-sided 95 % bounds) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| Primary (`0x5eed81`, 300 images) | band | 300 (2.39 · 10⁻⁴) | 4,500 | 3,889 | **0** | 0 | 611 (13.6 %) | 0.93 | 0 (≤ 7.70 · 10⁻⁴) | **support** |
| | low-risk | 300 (5.3 · 10⁻⁶) | 4,500 | 3,895 | 0 | 0 | 605 (13.4 %) | 0.021 | 0 (≤ 7.69 · 10⁻⁴) | |
| Extension (`0x5eed82`, 2,900 images) | band | 2,900 (2.45 · 10⁻⁴) | 43,500 | 37,631 | **1** | 0 | 5,870 (13.5 %) | 9.21 | 2.66 · 10⁻⁵ (1.4 · 10⁻⁶ to 1.26 · 10⁻⁴) | **support** |
| | low-risk | 2,900 (5.1 · 10⁻⁶) | 43,500 | 37,625 | 0 | 0 | 5,875 (13.5 %) | 0.193 | 0 (≤ 7.96 · 10⁻⁵) | |
| Earlier, quoted (`2026-12-04-risky-ids.md`, `0x5eed22`) | risk < 10⁻⁴ | 300 | 4,500 | 3,897 | 0 | 0 | | 0.024 | | |

"Unreadable" is a marked trial whose decision is not the embedded ID (`not_detected` or `unknown`; no wrong ID occurred). "Model" is the embedded IDs' risk summed over their read trials.

**Reported beside the verdict (fixed in the plan).**

| | Primary | Extension |
|---|---|---|
| Paired events: band only / low-risk only | 0 / 0 | 1 / 0 |
| One-sided sign test, by trial (by image) | `P = 1` (1) | `P = 0.5` (0.5) |
| Unreadable, paired: band only / low-risk only | 10 / 4 | 65 / 70 |
| McNemar's exact two-sided test | `P = 0.18` | `P = 0.73` |

- **The one event.** Extension image 2070, `crop-75`: the embedded ID 438144829 (risk 2.80 · 10⁻⁴, smoothness 60) passed at 9 hypotheses around phase (30, 21) with `Z_min` up to 5.8. ID 776822619 also passed, at phase (21, 11) with 1 corrected bit and `Z_min` 0.076 (its smoothness is 80), so the trial was `unknown`. Relative to the embedding, (21, 11) − (30, 21) is (23, 22) modulo 32. That is the embedded ID's top-risk phase in the model (2.59 · 10⁻⁴ of its 2.80 · 10⁻⁴, 16 weak positions). The other 14 conditions of the image did not give it.
- **The paired difference** was not significant in either sample. With one event, it could not have been.
- **Reads.** The unreadable rates of the two arms are within a few trials of each other and are not significantly different. The band IDs do not lose reads other than through second passes, which were too rare to change the rate.

## Observed after the runs (not planned)

- **The model overestimates in this band.** 1 event against 10.1 expected over both samples (Poisson `P(X ≤ 1) = 4.4 · 10⁻⁴`). The earlier report saw the same direction in the bin `[10⁻³, 10⁻²)` at `M` (4 against 9.6). The risk treats the weak positions as fair coins; at `M` and 270 × 600, the weak bits of these phases apparently lean away from the other packet more often than towards it. The model's value is therefore not the measured rate here, and `U` was compared with the measured rate, as planned.
- **Band IDs in the earlier natural runs.** The trial records of the two large runs with IDs drawn as usual were re-read: `2026-12-04-second-passes.md` (10,000 images, `0x5eed1i`, `0x2026120i`) and `2026-12-04-smooth-packets.md`, section 4, "as usual" (10,000 images, `0x5eed5i`, `0x2026125i`), both at `M`, 270 × 600, 15 conditions. The risk of every embedded ID was taken from `rakkan-phases stream … 2000 all`, and passes were counted kept and ignored together.

| IDs in the natural runs | IDs | Read trials | Second-pass events | Model | `r` (one-sided 95 % bounds) |
|---|---|---|---|---|---|
| band (risk in `[10⁻⁴, 10⁻³)`, no whole-word phase) | 97 | 1,258 | 2 (image 963 of `0x5eed14`, JPEG 75 with both subsamplings, ID 3002760895, risk 1.28 · 10⁻⁴) | 0.29 | 1.6 · 10⁻³ (2.8 · 10⁻⁴ to 5.0 · 10⁻³) |
| risk at least 10⁻³ | 2 | 26 | 0 | 0.064 | |
| risk below 10⁻⁴ | 19,901 | 258,276 | 2 (image 1694 of `0x5eed54`, JPEG 50 with both subsamplings, risk 1.1 · 10⁻⁵) | 1.36 | 7.7 · 10⁻⁶ (1.4 · 10⁻⁶ to 2.4 · 10⁻⁵) |

  These are the events that led the earlier report to choose `θ = 10⁻⁴` (`θ = 10⁻³` left 2 of its 5 key-decided second-pass trials). Judged by the same rule, these records are inconclusive (the bounds straddle `U`). They are natural runs, one event image, and the data on which `θ = 10⁻⁴` was chosen, so they are not pooled into the verdict. Pooled descriptively with the two new samples, band IDs gave 3 second-pass trials in 42,778 read trials, 7.0 · 10⁻⁵ (upper bound 1.8 · 10⁻⁴), in 2 of 3,297 images. All low-risk read trials seen gave 2 in 299,796.
- **Clustering.** Second passes come in images: both subsamplings of one JPEG quality usually agree (the natural events), or one condition alone (the extension's). The trial was the unit fixed in the plan. Counted by image, band IDs gave 0 of 300, 1 of 2,900, and 1 of 97 in the natural runs.

## Hypotheses and false positives

- **No hypothesis added.** Nothing in the detector changed: `M` searches 1,024 hypotheses with `N_t = 65`, bound 1.55 · 10⁻⁵ per image. `θ` is an issuing policy outside the detector.
- **Unmarked trials.** The primary set had 0 passing trials in 4,500 (fair-coin expectation 0.070). The extension had 2 in 43,500 (expectation 0.67). Both were of the smooth kind, and `--drop-smooth 88` ignored both:
  - image 1685, `resize-50`: ID 3990249066, smoothness 98. This is the ID of the earlier false positive of `2026-12-04-risky-ids.md`. Its `p` with the rule is 2.3 · 10⁻⁵, so it is not detected.
  - image 1688, `crop-50`: ID 1646899611, smoothness 96. This ID recurred in the earlier `t = 2` proxy runs.

  Without the smoothness rule, both would have been false positives. Neither concerns `θ`.
- **Wrong IDs.** None in any marked trial of the four runs, with or without the smoothness rule.

## Open decisions

1. **Whether to relax `θ` from 10⁻⁴ to 10⁻³.** On the evidence here, the change returns about 4.6 · 10⁻³ of the IDs, at a measured cost of under 10⁻⁶ added second passes per read trial at `M`, 270 × 600. The earlier natural runs did show one band image with two `unknown` trials. `unknown` is a refusal, not a wrong ID. The decision depends on how much a rare `unknown` weighs against the IDs given up.
2. **Whether the margin `U = 10⁻³` per read trial is the right one.** It was chosen before the runs (reasons in the plan). A stricter margin, for example the fair-coin rate 1.55 · 10⁻⁵, would need far more trials than were run here: about 200,000 read trials with no event.
3. **Patents** were not re-checked; as in the earlier reports, a re-check is needed before the issuer rule becomes part of the method.

## What was not measured

- **Level `H`.** Not run. The earlier report found the model's lowest bin underestimated at `H` (weak bits leaning towards the other packet), so the verdict does not carry over to `H`.
- **Other sizes, real images, periodic images, other keys.** Only synthetic images fitted to 270 × 600 and the key of `rakkan-poc` were measured. Larger images gave fewer events in the earlier report; this was not checked for the band.
- **The band's share of all IDs.** 4.7 · 10⁻³ in the first 692,224 IDs of the stream of `0x20261281` (smoothness below 88 excluded), close to the earlier sample estimate (4.80 · 10⁻³ − 1.99 · 10⁻⁴ = 4.6 · 10⁻³). It was not computed over all 2³² IDs.
- **Events the image decides.** Neither threshold removes them; they were seen with low-risk IDs in the natural runs (risk 1.1 · 10⁻⁵).
- **Unmarked rates.** The two unmarked passes are reported, not tested.

## Default level `L` unchanged

No file other than this report changed. `rakkan-eval --synthetic 100` wrote the three files of `default-synthetic-100.sha256` (`sha256sum -c`: all three OK). `bash check.sh quick` and `cargo test --release --locked` (122 tests) passed.

## Run

```
cargo build --release --locked
P=target/release/rakkan-phases; E=target/release/rakkan-eval; R=runs/theta
$P stream 0x20261281 700000 all 0 4 > $R/stream-all-700k.txt          # risk of every ID, in stream order
$P issue M 0x20261281 690000 88 1e-3 4 > $R/issued-1e-3-690k.txt       # what theta = 1e-3 issues
$P issue M 0x20261281 3300 88 1e-4 4 > $R/issued-1e-4-3300.txt         # what theta = 1e-4 issues
# Band IDs: the issued-1e-3 IDs, in order, whose risk in stream-all is at least 1e-4.
awk 'NR==FNR{if(!/^#/)r[$1]=$2;next} !/^#/{if(r[$1]+0>=0.0001)print $1}' $R/stream-all-700k.txt $R/issued-1e-3-690k.txt > $R/band-all.txt
sed -n 1,300p $R/band-all.txt > $R/ids-band.txt;     sed -n 301,3200p $R/band-all.txt > $R/ids-band-ext.txt
grep -v '^#' $R/issued-1e-4-3300.txt | sed -n 1,300p > $R/ids-low.txt
grep -v '^#' $R/issued-1e-4-3300.txt | sed -n 301,3200p > $R/ids-low-ext.txt
for a in band low; do
  $E --synthetic 300 --fit 270x600 --level M --image-seed 0x5eed81 --ids $R/ids-$a.txt --p-value --drop-smooth 88 --threads 2 --out $R/P-$a
  $E --synthetic 2900 --fit 270x600 --level M --image-seed 0x5eed82 --ids $R/ids-$a-ext.txt --p-value --drop-smooth 88 --threads 2 --out $R/X-$a
done
# Natural runs, re-read: risk of their IDs
for i in 1 2 3 4 5; do $P stream 0x2026120$i 2000 all; $P stream 0x2026125$i 2000 all; done
$E --synthetic 100 --out $R/def100   # the default
```

- **Lists.** SHA-256 of the four ID lists: `ids-band.txt` e13b68f7…, `ids-low.txt` 60d0a51c…, `ids-band-ext.txt` 1aa7a903…, `ids-low-ext.txt` c406e1a8…. The band list equals the first band IDs of `stream … all` filtered directly (risk in `[10⁻⁴, 10⁻³)`, no whole-word phase); none of the first 300 was removed for smoothness.
- **Counts** were taken from `trials.jsonl` trial by trial (`passing_hypotheses`, `smooth_dropped`, `embedded_id`, `result_tau0`, `decoded_id`, `decodable`). Clopper–Pearson bounds are one-sided at 95 %.
- **Time.** 4-core machine, two runs at a time with 2 threads each: 75 s for the two primary runs, 12 minutes for the two extension runs, about 10 minutes for the risk of the 700,000 IDs. Rust 1.97.1, `Cargo.lock` unchanged.
