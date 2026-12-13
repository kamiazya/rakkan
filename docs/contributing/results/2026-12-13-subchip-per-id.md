# Sub-chip phases over the seed family, with the ID as the unit (2026-12-13)

**Status of this file.** The section "Preregistration" was written and committed before any run below. Sections after it are added once the runs are done. The preregistration is not edited afterwards. Where a result departs from it, the departure is stated in the results.

Terms follow [valid IDs](../../reference/valid-id-space.md) (`vids-0.1`). This follows [sub-chip phases over the whole seed family](2026-12-13-subchip-all-members.md) (kamiazya/rakkan#37, third stage), and settles its hypothesis H2, which that file's correction left undecided.

## Preregistration

### Question

The third stage counted, for each of the 256 members and the same 10⁴ IDs (seed `0x72150037`), the IDs with a sub-chip phase of `c = 4` whose whole model word is within `r ≤ 2` bits of another ID's packet: 775 hits in 2,560,000 member-ID pairs, `μ̂ = 3.03 · 10⁻⁴`. Its H2 asked whether the fraction is below the fair-coin reference `4.65 · 10⁻⁴`. Because every member reads the same IDs, the pairs are not independent, and the output kept only the count per member, so the interval with the ID as the unit could not be computed. The widest case, `[0, 6.4 · 10⁻⁴]`, contains the reference.

This stage reruns the same sample and keeps which IDs hit, so that the interval can be computed with the ID as the unit.

### How it is run

The only code change: `rakkan-phases shift-sample` takes an optional fifth argument `hits`. With it, after the usual output, it lists every (member, ID) counted in the row "sub-chip, whole", column `r ≤ 2`. Nothing else changes.

```sh
target/release/rakkan-phases shift-sample 10000 0x72150037 3 <members> hits
```

The 256 members are run in parts of at most 100 members, one part at a time, because one command may run for at most two hours in this environment. At most 3 threads, under `ulimit -v 8388608` and `MALLOC_ARENA_MAX=2`.

### Controls

- **Same sample.** Every member's six rows must equal the rows of the third stage (its appendix), and the number of listed hits for each member must equal its `k_m`. A difference stops the analysis and is reported.
- A small check run before this file: member 216 alone, with `hits`, gave the third stage's six rows and listed 10 hits, its `k_m`.

### Analysis

For each of the `n = 10⁴` IDs, `h_i` is the number of members (of 256) at which it is listed, and `X_i = h_i / 256`. Then `μ̂ = Σ X_i / n` (equal to `775 / 2,560,000` by the control), `s²` is the sample variance of the `X_i` (divisor `n − 1`), and the 95 % interval is `μ̂ ± 1.96 · s / √n`, its lower end cut at 0. This treats the IDs as independent draws from the stream, which they are not exactly (an xorshift32 stream), but which no earlier result has found to matter.

Also reported, descriptively: the number of distinct IDs that hit, the largest `h_i` and its ID, and the histogram of `h_i`.

### Hypothesis

- **H2′.** The upper end of the 95 % interval above is below `4.65 · 10⁻⁴`.

If the hits are spread over distinct IDs (each `h_i` at most 1 or 2), `s / √n` is close to the independent case and H2′ holds with a wide margin. If a few IDs hit at most keys, it fails. Either is a result. The fair-coin value is a reference for comparison, not a bound for this model, as the third stage's correction says.

### What this does not cover

- other IDs or seeds: this is the same sample, analysed with a different unit;
- reading on images, the average over uniform keys, and an exact count at the sub-chip phases;
- any change of format, default or issuing rule.
