# Sub-chip phases over the whole seed family (2026-12-13)

**Status of this file.** The section "Preregistration" was written and committed before any run below. Sections after it are added once the runs are done. The preregistration is not edited afterwards. Where a result departs from it, the departure is stated in the results.

Terms follow [valid IDs](../../reference/valid-id-space.md) (`vids-0.1`). This is the third stage of kamiazya/rakkan#37, after the [structural counts](2026-12-12-structural-counts.md) and [the structural counts over the whole seed family](2026-12-13-structural-all-members.md).

## Preregistration

### Question

At `M` and `H` (`c = 4`) a detector also reads the tile at the 960 sub-chip phases, where a position reads a weighted sum of up to four chips. The structural counts cover only the 63 whole-chip phases. For the sub-chip phases, [shifted tiles](2026-12-05-shift-codes.md) ("Sub-chip phases at `c = 4`: a sample") gives a sample of 10⁵ IDs for members 0, 11 and 38 under the model of `rakkan-phases`: the fraction of IDs with some sub-chip phase whose whole model word is within `r` bits of another ID's packet. At `r ≤ 2` that fraction is 2.8 · 10⁻⁴, 3.3 · 10⁻⁴ and 3.1 · 10⁻⁴.

kamiazya/rakkan#37 asks to separate the fixed-key value from the key-average. This stage asks, for the same model and quantity:

1. What is the fraction over the whole seed family (the 256 fixed keys of [formats](../../reference/formats.md), "Seed family and registry"), pooled over the members?
2. Do the members differ more than sampling explains?

It does not measure reading on images. The model word is the model of `rakkan-phases`, unchanged.

### How it is run

The only code change: `rakkan-phases shift-sample` takes an optional fourth argument, a comma-separated list of members, with the old default `0,11,38`. Nothing else in the subcommand changes.

Two runs, at most 3 threads, under `ulimit -v 8388608` and `MALLOC_ARENA_MAX=2`, one at a time:

```sh
target/release/rakkan-phases shift-sample 100000 0x72150005 3 0,11,38      # R: reproduction
target/release/rakkan-phases shift-sample 10000 0x72150037 3 "$(seq -s, 0 255)"  # F: the family
```

A small timing run (2,000 IDs, member 5, seed `0x72150005`, 6 s) gave 9.5 ms of one thread per ID, so `R` takes about 16 minutes and `F` about 2.3 hours. `F` uses 10⁴ IDs per member, not 10⁵, because 10⁵ would take about 22 hours. Its seed `0x72150037` is used in no earlier report or command. It is not the next unused value of the `0x7215_00NN` series, because another preregistered plan in progress takes that value at its run.

The same IDs are used for every member within a run (the subcommand draws one stream). The quantities are computed from the table with a short `awk` command, given in the reproduce section with its output digest.

### Primary quantity

`k_m`: the number of the 10⁴ IDs of member `m` with a sub-chip phase whose **whole** model word is within `r ≤ 2` bits of another ID's packet (the row "960 sub-chip, whole", column `r ≤ 2`). Pooled: `K = Σ k_m` over the 256 members, of `N = 2,560,000` member-ID pairs, with a Wilson 95 % interval for `K / N`. The rows for `r ≤ 0`, `r ≤ 1`, the whole-chip phases and the strong positions are reported descriptively.

### Expected values

Reproduced, run `R`. They must match:

| Quantity | Expected | Source |
|---|---|---|
| every row of members 0, 11 and 38 | the same as in the published table, cell for cell | [shifted tiles](2026-12-05-shift-codes.md), sub-chip sample |

Hypotheses for run `F` (new):

- **H1.** The pooled fraction `K / N` at `r ≤ 2` lies in `[1.9 · 10⁻⁴, 4.6 · 10⁻⁴]`, the union of the 95 % intervals of members 0, 11 and 38. That is, the three keys studied so far are typical of the family.
- **H2.** The pooled fraction is below the fair-coin fraction for the 960 sub-chip phases, `960 · 2,081 · 2⁻³² = 4.65 · 10⁻⁴`: the upper end of its Wilson 95 % interval is below that value.
- **H3.** The members do not differ more than sampling explains. Test: the dispersion statistic `D = Σ (k_m − n p̂)² / (n p̂ (1 − p̂))`, `n = 10⁴`, `p̂ = K / N`, against the chi-square distribution with 255 degrees of freedom, at the 5 % level (one-sided, upper). H3 fails if `D` exceeds the 95th percentile, 293.2.

At `p̂ ≈ 3 · 10⁻⁴` each member has about 3 hits, so H3 has power only against large differences between keys. A member with a high count is reported, not removed. No hypothesis is made for `r ≤ 0` and `r ≤ 1`, where the counts are expected to be near 0.

### If a value does not match

- If run `R` differs from the published table, stop and report it. Do not run `F` until the cause is named.
- If H1, H2 or H3 fails, report it as found. A failed hypothesis is a result, not an error.

### Controls

- **Reproduction** (run `R`): the code change keeps the published rows.
- **Members as a list:** in run `F`, members 0, 11 and 38 appear among the 256. Their `k_m` there is a sample of 10⁴ fresh IDs, so it need not equal `R`'s count divided by 10.
- **Fair-coin reference:** the subcommand prints the fair-coin fraction per ID for all 1,023 phases; H2 uses the value for the 960 sub-chip phases alone, computed above.

### What this does not cover

- reading on images, and the weak positions taken free (the "strong" rows, which [shifted tiles](2026-12-05-shift-codes.md) found vacuous);
- an exact count over all 2³² IDs at the sub-chip phases;
- the average over uniform keys, which the family does not sample;
- any change of format, default or issuing rule.

## Results

Each fraction below is under the model of `rakkan-phases`, on a sample (measured), not a count over all 2³² IDs. Run `R` is `shift-sample 100000 0x72150005 3 0,11,38`. Run `F` is `shift-sample 10000 0x72150037 3` over the 256 members, made in three parts (see Departures). The per-member table of `F` is in the appendix.

### Checks against the preregistration

| Preregistered | Found |
|---|---|
| run `R`: every row of members 0, 11 and 38 equals the published table | equal, cell for cell, in all nine published rows. `R` also prints the whole-chip "strong" rows, which the published table leaves out; they equal the whole-chip "whole" rows. |
| H1: `K / N` in `[1.9 · 10⁻⁴, 4.6 · 10⁻⁴]` | **holds**: `K = 775` of `N = 2,560,000`, `K / N = 3.03 · 10⁻⁴` |
| H2: the upper end of the Wilson 95 % interval below `4.65 · 10⁻⁴` | holds if the member-ID pairs are independent (the interval is `[2.82 · 10⁻⁴, 3.25 · 10⁻⁴]`); **not established** with the ID as the unit (see the correction below) |
| H3: `D ≤ 293.2` | **holds**: `D = 243.5` |

Run `R` matched, so the mismatch rule was not used.

### What the family sample shows

- **Members 0, 11 and 38 are typical of the family for this quantity.** The pooled fraction, 3.03 · 10⁻⁴, lies inside the interval of each of the three keys. It is below the fair-coin value for the 960 sub-chip phases (4.65 · 10⁻⁴) as a point estimate; whether the difference is beyond sampling depends on how the hits cluster on the shared IDs (see the correction below).
- **No key stands out beyond what sampling explains**, at the power of this test. The counts `k_m` per member, as count: members: 0: 12, 1: 35, 2: 52, 3: 70, 4: 42, 5: 27, 6: 9, 7: 6, 8: 1, 9: 1, 10: 1. The largest is member 216, with 10 of 10⁴. At about 3 hits per member, H3 can only detect large differences between keys. A key with, say, twice the family's fraction would not be found by it.
- **The lower radii.** At `r ≤ 1` (the radius of `M` and `H` without read errors), 25 of the 2,560,000 member-ID pairs have a sub-chip phase whose whole model word is within 1 bit of another packet (23 members, at most 2 each). At `r ≤ 0`, 1 pair: one ID of member 31 has a sub-chip phase whose model word equals another ID's packet. Neither is a hypothesis; both are reported as found.
- **Whole-chip phases, as a check.** The whole-chip row at `r ≤ 2` gives 165 of 2,560,000 (6.4 · 10⁻⁵), in line with the 6.0 to 9.0 · 10⁻⁵ of members 0, 11 and 38.
- **The strong positions alone** (the weak positions free) pass for nearly every ID at every radius, as for members 0, 11 and 38: that form of the condition stays vacuous.

### Departures from the preregistration

The preregistration above is unchanged. These are the ways the runs differ from it:

1. **Run `F` was made in three parts.** The first invocation over all 256 members was stopped by the session's 30-minute limit on background commands after members 0 to 55 had finished; their 336 rows were complete and are kept. Members 56 to 155 and 156 to 255 were then run as two further invocations with the same arguments. Every member reads the same ID stream and its rows depend on nothing else, so the parts give the rows one invocation would. As a check, members 55, 56, 155 and 156 were run again in one separate invocation, and their rows equal those of the parts. The output is therefore three files, not one, and its digest is given per part.
2. **The time.** `F` took 8,044 s of computation in its three parts (2.2 hours), close to the 2.3 hours expected. The cost per ID varied between members, from about 7 to 12 ms of one thread.
3. **H3 treats the members' counts as independent.** They are counted on the same 10⁴ IDs. A hit depends on the ID and the key together, so the counts of different keys on the same ID need not be correlated, but this was not checked. The test is stated as preregistered, with this caveat.

### Correction after merging: the shared IDs also affect H2

Every member is counted on the same 10⁴ IDs, so the 2,560,000 member-ID pairs are not independent. Departures, item 3, says this for H3. It applies equally to H2: the Wilson interval `[2.82 · 10⁻⁴, 3.25 · 10⁻⁴]` treats every pair as an independent trial.

With the ID as the unit, each ID contributes the fraction of the 256 keys at which it hits, a value in `[0, 1]` with mean `3.03 · 10⁻⁴`. Without knowing how the hits cluster on IDs, its variance is at most `μ (1 − μ)`, the case where each hitting ID hits for every key. The normal interval at that variance and `n = 10⁴` is `[0, 6.4 · 10⁻⁴]` (its lower end, below 0, is cut at 0). It contains the fair-coin value `4.65 · 10⁻⁴`. So:

- **H2 is not established** by this run. It holds if the pairs are independent, and is undecided under the worst case of clustering. The output keeps only the count per member, not the hits per ID, so the true interval, which lies between the two, cannot be computed from it.
- **H1** compares the point estimate with a range and is unaffected; its margin would shrink under clustering in the same way.
- **H3** finds no difference between keys at its power; it does not show that the keys are alike.
- **The fair-coin value** `960 · 2,081 · 2⁻³²` is the expected count per ID if each phase's word were uniform, summed over the phases. It is a reference for comparison, not a bound derived for this model.

Settling H2 needs the hits per ID across the 256 keys, so that the interval can be computed with the ID as the unit. That is left to a later run.

That run is [sub-chip phases over the seed family, with the ID as the unit](2026-12-13-subchip-per-id.md): the hits spread over 747 distinct IDs, none at more than 3 members, and the interval with the ID as the unit is `[2.81 · 10⁻⁴, 3.24 · 10⁻⁴]`, so H2 holds.

### What is measured, derived and not covered

- **Measured** (samples, under the model): every fraction above, with Wilson 95 % intervals.
- **Derived:** the fair-coin value for the 960 sub-chip phases, `960 · 2,081 · 2⁻³²`, and the chi-square cutoff (the Wilson–Hilferty approximation, 293.2).
- **Not covered:** reading on images; an exact count at the sub-chip phases; the average over uniform keys; a key-by-key bound sharp enough to find a key with a moderately higher fraction.

## Reproduce

```sh
cargo +1.97.1 build --release --locked -p rakkan-eval --bin rakkan-phases
ulimit -v 8388608; export MALLOC_ARENA_MAX=2
P=target/release/rakkan-phases
$P shift-sample 100000 0x72150005 3 0,11,38 > R.md              # 1,109 s on 3 threads
$P shift-sample 10000 0x72150037 3 "$(seq -s, 0 255)" > F.md      # about 2.2 hours on 3 threads
grep -E '^\| [0-9]+ \| ' F.md | awk -f h.awk                      # the quantities of the preregistration
```

The run used here was split (Departures, item 1). Its parts, by `sha256sum`:

- members 0 to 55 (the stopped first invocation, 336 complete rows): `53736f97017550aebb783a30d7a858f4bed9b49598d2bdd1db31072ef4bf30fb`
- members 56 to 155: `6da4aaf8cabc498604f17a37a4fe5211af7ecd99a7936c13498d8b72607efaa7`
- members 156 to 255: `3c506b7871a199f281a9616cc38fe73142a12c9c17f6a48e07e176323333f965`
- the 1,536 member rows of the three parts, in member order: `d0e07498ff46191e922b1baf9e505fff27ba07f915cfcfd28b4df0accc78f69a`
- run `R`: `0ebc32252333ca1816c74500e7ad1dcc1c6deb885bc79a0eacd8b4d86c5b7b91`

`h.awk` (sha256 `f0c5bda1ebb2f9e2e5ace4df005eb80e1fd9e3a682b86eef0476f7d07d7c5f69`):

```awk
# Input: the member rows of `rakkan-phases shift-sample 10000 0x72150037 3 <all members>`.
# k_m = the count in the row "sub-chip | whole", column r <= 2; also r <= 0, r <= 1 and the whole-chip row.
BEGIN { FS = " *\\| *"; n = 10000; z = 1.959964 }
$3 == "sub-chip" && $4 == "whole" { split($7, a, " "); k[$2] = a[1] + 0; split($5, b, " "); k0 += b[1]; split($6, e, " "); k1 += e[1]; m++ }
$3 == "whole-chip" && $4 == "whole" { split($7, a, " "); w2 += a[1] }
END {
  for (x in k) K += k[x]; N = n * m; p = K / N
  d = 1 + z * z / N; c = (p + z * z / (2 * N)) / d; h = z * sqrt(p * (1 - p) / N + z * z / (4 * N * N)) / d
  for (x in k) { D += (k[x] - n * p) ^ 2 / (n * p * (1 - p)); hist[k[x]]++; if (k[x] > mx) { mx = k[x]; mm = x } }
  printf "members %d N %d\nsub-chip whole r<=2: K %d p %.4e wilson95 [%.4e, %.4e]\n", m, N, K, p, c - h, c + h
  printf "H1 in [1.9e-4, 4.6e-4]: %s\nH2 upper < 4.6514e-4: %s\n", (p >= 1.9e-4 && p <= 4.6e-4) ? "holds" : "fails", (c + h < 4.6514e-4) ? "holds" : "fails"
  printf "H3 D %.1f (cutoff 293.2): %s\n", D, D <= 293.2 ? "holds" : "fails"
  printf "max k_m %d (member %s)\nsub-chip whole r<=0 K %d, r<=1 K %d; whole-chip whole r<=2 K %d\nk_m histogram:", mx, mm, k0, k1, w2
  for (v = 0; v <= mx; v++) if (hist[v]) printf " %d:%d", v, hist[v]
  printf "\n"
}
```

Its output (sha256 `62cfd54d02a4dfc8ca53da6dd30f03d6641760878c702fd6c36017425d453c34`):

```text
members 256 N 2560000
sub-chip whole r<=2: K 775 p 3.0273e-04 wilson95 [2.8216e-04, 3.2481e-04]
H1 in [1.9e-4, 4.6e-4]: holds
H2 upper < 4.6514e-4: holds
H3 D 243.5 (cutoff 293.2): holds
max k_m 10 (member 216)
sub-chip whole r<=0 K 1, r<=1 K 25; whole-chip whole r<=2 K 165
k_m histogram: 0:12 1:35 2:52 3:70 4:42 5:27 6:9 7:6 8:1 9:1 10:1
```

The runs used rustc 1.97.1 on a 4-core Intel Xeon at 2.10 GHz with 15 GiB of memory (Linux 6.18), one run at a time, limited to 8 GiB of virtual memory with `MALLOC_ARENA_MAX=2`. Run times go to standard error, outside the digests. `Cargo.lock` digest: `67846c4a218c0fc49cd50fa64c245a5d3330f56aed408caaa13aff010c3bbce6`.

## Appendix: the rows of run `F`

<details>
<summary>All 256 members, six rows each (1,536 rows)</summary>

| Member | Phases | Word | r ≤ 0 | r ≤ 1 | r ≤ 2 |
|---|---|---|---|---|---|
| 0 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 0 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 0 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 0 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 0 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 0 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 1 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 1 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 1 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 1 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 1 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 1 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 2 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 2 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 2 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 2 | sub-chip | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 2 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 2 | all | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 3 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 3 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 3 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 3 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 3 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 3 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 4 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 4 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 4 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 4 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 4 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 4 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 5 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 5 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 5 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 5 | sub-chip | strong | 9948 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 5 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 5 | all | strong | 9948 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 6 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 6 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 6 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 6 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 6 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 6 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 7 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 7 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 7 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 7 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 7 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 7 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 8 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 8 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 8 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 8 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 8 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 8 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 9 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 9 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 9 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 9 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 9 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 9 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 10 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 10 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 10 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 10 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 10 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 10 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 11 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 11 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 11 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 11 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 11 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 11 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 12 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 12 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 12 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 12 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 12 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 12 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 13 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 13 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 13 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 13 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 13 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 13 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 14 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 14 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 14 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 14 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 14 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 14 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 15 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 15 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 15 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 15 | sub-chip | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 15 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 15 | all | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 16 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 16 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 16 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 16 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 16 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 16 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 17 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 17 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 17 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 17 | sub-chip | strong | 9939 (9.9e-1; 9.9e-1–1.0e0) | 9994 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 17 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 17 | all | strong | 9939 (9.9e-1; 9.9e-1–1.0e0) | 9994 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 18 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 18 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 18 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 18 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 18 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 18 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 19 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 19 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 19 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 19 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 19 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 19 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 20 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 20 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 20 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 20 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 20 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 20 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 21 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 21 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 21 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 21 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 21 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 21 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 22 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 22 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 22 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 22 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 22 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 22 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 23 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 23 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 23 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 23 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 23 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 23 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 24 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 24 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 24 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 24 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 24 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 24 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 25 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 25 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 25 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 25 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 25 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 25 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 26 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 26 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 26 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 26 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 26 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 26 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 27 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 27 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 27 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 27 | sub-chip | strong | 9980 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 27 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 27 | all | strong | 9980 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 28 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 28 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 28 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 28 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 28 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 28 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 29 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 29 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 29 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 29 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 29 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 29 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 30 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 30 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 30 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 30 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 30 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 30 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 31 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 31 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 31 | sub-chip | whole | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 31 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 31 | all | whole | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 31 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 32 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 32 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 32 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 32 | sub-chip | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 32 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 32 | all | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 33 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 33 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 33 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 33 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 33 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 33 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 34 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 34 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 34 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 34 | sub-chip | strong | 9979 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 34 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 34 | all | strong | 9979 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 35 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 35 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 35 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 35 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 35 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 35 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 36 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 36 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 36 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 36 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 36 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 36 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 37 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 37 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 37 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 37 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 37 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 37 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 38 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 38 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 38 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 38 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 38 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 38 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 39 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 39 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 39 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 39 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 39 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 39 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 40 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 40 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 40 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 40 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 40 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 40 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 41 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 41 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 41 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 41 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 41 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 41 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 42 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 42 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 42 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 42 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 42 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 42 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 43 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 43 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 43 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 43 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 43 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 43 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 44 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 44 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 44 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 44 | sub-chip | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 44 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 44 | all | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 45 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 45 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 45 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 45 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 45 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 45 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 46 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 46 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 46 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 46 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 46 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 46 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 47 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 47 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 47 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 47 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 47 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 47 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 48 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 48 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 48 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 48 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 48 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 48 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 49 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 49 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 49 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 49 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 49 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 49 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 50 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 50 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 50 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 50 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 50 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 50 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 51 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 51 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 51 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 51 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 51 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 51 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 52 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 52 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 52 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 52 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 52 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 52 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 53 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 53 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 53 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 53 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 53 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 53 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 54 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 54 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 54 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 54 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 54 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 54 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 55 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 55 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 55 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 55 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 55 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 55 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 56 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 56 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 56 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 56 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 56 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 56 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 57 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 57 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 57 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 57 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 57 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 57 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 58 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 58 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 58 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 58 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 58 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 58 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 59 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 59 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 59 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 59 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 59 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 59 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 60 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 60 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 60 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 60 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 60 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 60 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 61 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 61 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 61 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 61 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 61 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 61 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 62 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 62 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 62 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 62 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 62 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 62 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 63 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 63 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 63 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 63 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 63 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 63 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 64 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 64 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 64 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 64 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 64 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 64 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 65 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 65 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 65 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 65 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 65 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 65 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 66 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 66 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 66 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 66 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 66 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 66 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 67 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 67 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 67 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 67 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 67 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 67 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 68 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 68 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 68 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 68 | sub-chip | strong | 9950 (9.9e-1; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 68 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 68 | all | strong | 9950 (9.9e-1; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 69 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 69 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 69 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 69 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 69 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 69 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 70 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 70 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 70 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 70 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 70 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 70 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 71 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 71 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 71 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 71 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 71 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 71 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 72 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 72 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 72 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 72 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 72 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 72 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 73 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 73 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 73 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 73 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 73 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 73 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 74 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 74 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 74 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 74 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 74 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 74 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 75 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 75 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 75 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 9 (9.0e-4; 4.7e-4–1.7e-3) |
| 75 | sub-chip | strong | 9947 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 75 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 9 (9.0e-4; 4.7e-4–1.7e-3) |
| 75 | all | strong | 9947 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 76 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 76 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 76 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 76 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 76 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 76 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 77 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 77 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 77 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 77 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 77 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 77 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 78 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 78 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 78 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 78 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 78 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 78 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 79 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 79 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 79 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 79 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 79 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 79 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 80 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 80 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 80 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 80 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 80 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 80 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 81 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 81 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 81 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 81 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 81 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 81 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 82 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 82 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 82 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 82 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 82 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 82 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 83 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 83 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 83 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 83 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 83 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 83 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 84 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 84 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 84 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 84 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 84 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 84 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 85 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 85 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 85 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 85 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 85 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 85 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 86 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 86 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 86 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 86 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 86 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 86 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 87 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 87 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 87 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 87 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 87 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 87 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 88 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 88 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 88 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 88 | sub-chip | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 88 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 88 | all | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 89 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 89 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 89 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 89 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 89 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 89 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 90 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 90 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 90 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 90 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 90 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 90 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 91 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 91 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 91 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 91 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 91 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 91 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 92 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 92 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 92 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 92 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 92 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 92 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 93 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 93 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 93 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 93 | sub-chip | strong | 9945 (9.9e-1; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 93 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 93 | all | strong | 9945 (9.9e-1; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 94 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 94 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 94 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 94 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 94 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 94 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 95 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 95 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 95 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 95 | sub-chip | strong | 9949 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 95 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 95 | all | strong | 9949 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 96 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 96 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 96 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 96 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 96 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 96 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 97 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 97 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 97 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 97 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 97 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 97 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 98 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 98 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 98 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 98 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 98 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 98 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 99 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 99 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 99 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 99 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 99 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 99 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 100 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 100 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 100 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 100 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 100 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 100 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 101 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 101 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 101 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 101 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 101 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 101 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 102 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 102 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 102 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 102 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 102 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 102 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 103 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 103 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 103 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 103 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 103 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 103 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 104 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 104 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 104 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 104 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 104 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 104 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 105 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 105 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 105 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 105 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 105 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 105 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 106 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 106 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 106 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 106 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 106 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 106 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 107 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 107 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 107 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 107 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 107 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 107 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 108 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 108 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 108 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 108 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 108 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 108 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 109 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 109 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 109 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 109 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 109 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 109 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 110 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 110 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 110 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 110 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 110 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 110 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 111 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 111 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 111 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 111 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 111 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 111 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 112 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 112 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 112 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 112 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 112 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 112 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 113 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 113 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 113 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 113 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 113 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 113 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 114 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 114 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 114 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 114 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 114 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 114 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 115 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 115 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 115 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 115 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 115 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 115 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 116 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 116 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 116 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 116 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 116 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 116 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 117 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 117 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 117 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 117 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 117 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 117 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 118 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 118 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 118 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 118 | sub-chip | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 118 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 118 | all | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 119 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 119 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 119 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 119 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 119 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 119 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 120 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 120 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 120 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 120 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 120 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 120 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 121 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 121 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 121 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 121 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 121 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 121 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 122 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 122 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 122 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 122 | sub-chip | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 122 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 122 | all | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 123 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 123 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 123 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 123 | sub-chip | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 123 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 123 | all | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 124 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 124 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 124 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 124 | sub-chip | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 124 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 124 | all | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 125 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 125 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 125 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 125 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 125 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 125 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 126 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 126 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 126 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 126 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 126 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 126 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 127 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 127 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 127 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 127 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 127 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 127 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 128 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 128 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 128 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 128 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 128 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 128 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 129 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 129 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 129 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 129 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 129 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 129 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 130 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 130 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 130 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 130 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 130 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 130 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 131 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 131 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 131 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 131 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 131 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 131 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 132 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 132 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 132 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 132 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 132 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 132 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 133 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 133 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 133 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 133 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 133 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 133 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 134 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 134 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 134 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 134 | sub-chip | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 134 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 134 | all | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 135 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 135 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 135 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 8 (8.0e-4; 4.1e-4–1.6e-3) |
| 135 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 135 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 8 (8.0e-4; 4.1e-4–1.6e-3) |
| 135 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 136 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 136 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 136 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 136 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 136 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 136 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 137 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 137 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 137 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 137 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 137 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 137 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 138 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 138 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 138 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 138 | sub-chip | strong | 9972 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 138 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 138 | all | strong | 9972 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 139 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 139 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 139 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 139 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 139 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 139 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 140 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 140 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 140 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 140 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 140 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 140 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 141 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 141 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 141 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 141 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 141 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 141 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 142 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 142 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 142 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 142 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 142 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 142 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 143 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 143 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 143 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 143 | sub-chip | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 143 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 143 | all | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 144 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 144 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 144 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 144 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 144 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 144 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 145 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 145 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 145 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 145 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 145 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 145 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 146 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 146 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 146 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 146 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 146 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 146 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 147 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 147 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 147 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 147 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 147 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 147 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 148 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 148 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 148 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 148 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 148 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 148 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 149 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 149 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 149 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 149 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 149 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 149 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 150 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 150 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 150 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 150 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 150 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 150 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 151 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 151 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 151 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 151 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 151 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 151 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 152 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 152 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 152 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 152 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 152 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 152 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 153 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 153 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 153 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 153 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 153 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 153 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 154 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 154 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 154 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 154 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 154 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 154 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 155 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 155 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 155 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 155 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 155 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 155 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 156 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 156 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 156 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 156 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 156 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 156 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 157 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 157 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 157 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 157 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 157 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 157 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 158 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 158 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 158 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 158 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 158 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 158 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 159 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 159 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 159 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 159 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 159 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 159 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 160 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 160 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 160 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 160 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 160 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 160 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 161 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 161 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 161 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 161 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 161 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 161 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 162 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 162 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 162 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 162 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 162 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 162 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 163 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 163 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 163 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 163 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 163 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 163 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 164 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 164 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 164 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 164 | sub-chip | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 164 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 164 | all | strong | 9959 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 165 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 165 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 165 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 165 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 165 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 165 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 166 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 166 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 166 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 166 | sub-chip | strong | 9978 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 166 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 166 | all | strong | 9978 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 167 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 167 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 167 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 167 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 167 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 167 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 168 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 168 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 168 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 168 | sub-chip | strong | 9974 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 168 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 168 | all | strong | 9974 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 169 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 169 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 169 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 169 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 169 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 169 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 170 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 170 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 170 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 170 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 170 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 170 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 171 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 171 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 171 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 171 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 171 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 171 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 172 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 172 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 172 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 172 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 172 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 172 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 173 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 173 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 173 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 173 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 173 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 173 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 174 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 174 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 174 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 174 | sub-chip | strong | 9979 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 174 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 174 | all | strong | 9979 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 175 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 175 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 175 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 175 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 175 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 175 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 176 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 176 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 176 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 176 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 176 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 176 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 177 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 177 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 177 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 177 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 177 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 177 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 178 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 178 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 178 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 178 | sub-chip | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 178 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 178 | all | strong | 9971 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 179 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 179 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 179 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 179 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 179 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 179 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 180 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 180 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 180 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 180 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 180 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 180 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 181 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 181 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 181 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 181 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 181 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 181 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 182 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 182 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 182 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 182 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 182 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 182 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 183 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 183 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 183 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 183 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 183 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 183 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 184 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 184 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 184 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 184 | sub-chip | strong | 9952 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 184 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 184 | all | strong | 9952 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 185 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 185 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 185 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 185 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 185 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 185 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 186 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 186 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 186 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 186 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 186 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 186 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 187 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 187 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 187 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 187 | sub-chip | strong | 9952 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 187 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 187 | all | strong | 9952 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 188 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 188 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 188 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 188 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 188 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 188 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 189 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 189 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 189 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 189 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 189 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 189 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 190 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 190 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 190 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 190 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 190 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 190 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 191 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 191 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 191 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 191 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 191 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 191 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 192 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 192 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 192 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 192 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 192 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 192 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 193 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 193 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 193 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 193 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 193 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 193 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 194 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 194 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 194 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 194 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 194 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 194 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 195 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 195 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 195 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 195 | sub-chip | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 195 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 195 | all | strong | 9954 (1.0e0; 9.9e-1–1.0e0) | 9995 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 196 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 196 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 196 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 196 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 196 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 196 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 197 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 197 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 197 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 197 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 197 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 197 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 198 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 198 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 198 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 198 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 198 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 198 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 199 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 199 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 199 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 199 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 199 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 199 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 200 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 200 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 200 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 200 | sub-chip | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 200 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 200 | all | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 201 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 201 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 201 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 201 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 201 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 201 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 202 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 202 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 202 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 202 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 202 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 202 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 203 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 203 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 203 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 203 | sub-chip | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 203 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 203 | all | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 204 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 204 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 204 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 204 | sub-chip | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 204 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 204 | all | strong | 9969 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 205 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 205 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 205 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 205 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 205 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 205 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 206 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 206 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 206 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 206 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 206 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 206 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 207 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 207 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 207 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 207 | sub-chip | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 207 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 207 | all | strong | 9951 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 208 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 208 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 208 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 208 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 208 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 208 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 209 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 209 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 209 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 209 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 209 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 209 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 210 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 210 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 210 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 210 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 210 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 210 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 211 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 211 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 211 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 211 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 211 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 211 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 212 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 212 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 212 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 212 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 212 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 212 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 213 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 213 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 213 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 213 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 213 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 213 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 214 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 214 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 214 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 214 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 214 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 214 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 215 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 215 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 215 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 215 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 215 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 215 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 216 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 216 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 216 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 10 (1.0e-3; 5.4e-4–1.8e-3) |
| 216 | sub-chip | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 216 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 10 (1.0e-3; 5.4e-4–1.8e-3) |
| 216 | all | strong | 9958 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 217 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 217 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 217 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 217 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 217 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 217 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 218 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 218 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 218 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 218 | sub-chip | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 218 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 218 | all | strong | 9973 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 219 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 219 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 219 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 219 | sub-chip | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 219 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 219 | all | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 220 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 220 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 220 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 220 | sub-chip | strong | 9950 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 220 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 6 (6.0e-4; 2.8e-4–1.3e-3) |
| 220 | all | strong | 9950 (9.9e-1; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 221 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 221 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 221 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 221 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 221 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 221 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 222 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 222 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 222 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 222 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 222 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 222 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 223 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 223 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 223 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 223 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 223 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 223 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 224 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 224 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 224 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 224 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 224 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 224 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 225 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 225 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 225 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 225 | sub-chip | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 225 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 225 | all | strong | 9963 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 226 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 226 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 226 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 226 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 226 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 226 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 227 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 227 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 227 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 227 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 227 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 227 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 228 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 228 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 228 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 228 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 228 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 228 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) |
| 229 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 229 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 229 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 229 | sub-chip | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 229 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 229 | all | strong | 9968 (1.0e0; 1.0e0–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 230 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 230 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 230 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 230 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 230 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 230 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 231 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 231 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 231 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 231 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 231 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 231 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 232 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 232 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 232 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 232 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 232 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 232 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 233 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 233 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 233 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 233 | sub-chip | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 233 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 233 | all | strong | 9955 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 234 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 234 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 234 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 234 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 234 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 234 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 235 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 235 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 235 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 235 | sub-chip | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 235 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 235 | all | strong | 9966 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 236 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 236 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 236 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 236 | sub-chip | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 236 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 236 | all | strong | 9961 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 237 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 237 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 237 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 237 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 237 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 237 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 238 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 238 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 238 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 238 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 238 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 238 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 239 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 239 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 239 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 239 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 239 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 239 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 240 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 240 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 240 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 240 | sub-chip | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 240 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 240 | all | strong | 9953 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 241 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 241 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 241 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 241 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 241 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 241 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 242 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 242 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 242 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 242 | sub-chip | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 242 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 242 | all | strong | 9956 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 243 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 243 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 243 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 243 | sub-chip | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 243 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 243 | all | strong | 9967 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 244 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 244 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 244 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 244 | sub-chip | strong | 9972 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 244 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 244 | all | strong | 9972 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 245 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 245 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 245 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 245 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 245 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 245 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 246 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 246 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 246 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 246 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 246 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 246 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 247 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 247 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 247 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 247 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 247 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 247 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 9997 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 248 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 248 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 248 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 248 | sub-chip | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 248 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 4 (4.0e-4; 1.6e-4–1.0e-3) |
| 248 | all | strong | 9962 (1.0e0; 9.9e-1–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 249 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 249 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 249 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 249 | sub-chip | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 249 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 249 | all | strong | 9960 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 250 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 250 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 250 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 250 | sub-chip | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 250 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 5 (5.0e-4; 2.1e-4–1.2e-3) |
| 250 | all | strong | 9957 (1.0e0; 9.9e-1–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 251 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 251 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 251 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 251 | sub-chip | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 251 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 251 | all | strong | 9970 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 252 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 252 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 252 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 252 | sub-chip | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 252 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 7 (7.0e-4; 3.4e-4–1.4e-3) |
| 252 | all | strong | 9964 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 253 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 253 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 1 (1.0e-4; 1.8e-5–5.7e-4) |
| 253 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 253 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 253 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 3 (3.0e-4; 1.0e-4–8.8e-4) |
| 253 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9998 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 254 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 254 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 254 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 254 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 254 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 254 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9999 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 255 | whole-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 255 | whole-chip | strong | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) |
| 255 | sub-chip | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 255 | sub-chip | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |
| 255 | all | whole | 0 (0.0e0; 0.0e0–3.8e-4) | 0 (0.0e0; 0.0e0–3.8e-4) | 2 (2.0e-4; 5.5e-5–7.3e-4) |
| 255 | all | strong | 9965 (1.0e0; 1.0e0–1.0e0) | 9996 (1.0e0; 1.0e0–1.0e0) | 10000 (1.0e0; 1.0e0–1.0e0) |

</details>
