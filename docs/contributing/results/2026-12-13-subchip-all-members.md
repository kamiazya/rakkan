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
