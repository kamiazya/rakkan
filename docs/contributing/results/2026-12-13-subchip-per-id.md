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

## Results

The runs were made on 2026-12-13 at commit `6179318`, in three parts: members 0–99 (3,295 s), 100–199 (3,641 s) and 200–255 (2,037 s), each on 3 threads.

### Controls

Both controls hold in every part:

- **Same sample.** Every member's six rows equal the third stage's rows, byte for byte.
- **Hit counts.** The number of listed hits for each member equals its `k_m`. Over all members the lists hold 775 hits (291, 292 and 192 per part), the third stage's `K`.

### H2′ with the ID as the unit

| Quantity | Value |
|---|---|
| `n` (IDs) | 10,000 |
| `μ̂` | 3.03 · 10⁻⁴ |
| `s` | 1.09 · 10⁻³ |
| `s / √n` | 1.09 · 10⁻⁵ |
| 95 % interval | [2.81 · 10⁻⁴, 3.24 · 10⁻⁴] |
| Fair-coin reference | 4.65 · 10⁻⁴ |

**H2′ holds.** The upper end, `3.24 · 10⁻⁴`, is below `4.65 · 10⁻⁴`. The interval is almost the Wilson interval of the third stage (`[2.82 · 10⁻⁴, 3.25 · 10⁻⁴]`), because the hits are spread over distinct IDs:

| `h_i` (members at which the ID hits) | IDs |
|---|---|
| 0 | 9,253 |
| 1 | 721 |
| 2 | 24 |
| 3 | 2 |

747 distinct IDs hit. The largest `h_i` is 3, reached by two IDs: `1424782025` (members 81, 129, 160) and `3091629559` (members 100, 123, 237). The 26 IDs with `h_i ≥ 2` are in the appendix.

So H2 of the third stage holds with the ID as the unit: under the model of `rakkan-phases`, the fraction of (member, ID) pairs with a sub-chip phase whose whole word is within 2 bits of another packet is below the fair-coin value. As that file's correction says, the fair-coin value is a reference for comparison, not a bound derived for this model.

### Departures from the preregistration

1. The preregistration asks for "the largest `h_i` and its ID". Two IDs share the largest value, so both are given.

No other departures.

### What is measured, derived and not covered

- **Measured** (a sample, under the model): `h_i` for each of the 10⁴ IDs over the 256 members, and the quantities above.
- **Derived:** the normal 95 % interval, treating the IDs as independent draws.
- **Not covered:** as in the preregistration.

## Reproduce

```sh
cargo +1.97.1 build --release --locked -p rakkan-eval --bin rakkan-phases
ulimit -v 8388608; export MALLOC_ARENA_MAX=2
P=target/release/rakkan-phases
$P shift-sample 10000 0x72150037 3 "$(seq -s, 0 99)" hits > P1.md      # 3,295 s on 3 threads
$P shift-sample 10000 0x72150037 3 "$(seq -s, 100 199)" hits > P2.md   # 3,641 s
$P shift-sample 10000 0x72150037 3 "$(seq -s, 200 255)" hits > P3.md   # 2,037 s
for p in P1 P2 P3; do sed -n '/^## Hits/,$p' $p.md | grep -E '^\| [0-9]' \
  | awk -F'|' '{gsub(/ /,""); print $2, $3}'; done > pairs.txt          # member ID, one line per hit
awk -f an.awk pairs.txt
```

`an.awk`:

```awk
# input: "member id" lines, one per hit; n IDs, M members
{ h[$2]++ ; K++ }
END {
  n = 10000; M = 256
  for (i in h) { d++; x = h[i]/M; sx += x; sxx += x*x; hist[h[i]]++; if (h[i] > mx) { mx = h[i]; mid = i } }
  mu = sx/n; s2 = (sxx - n*mu*mu)/(n-1); se = sqrt(s2/n)
  lo = mu - 1.96*se; if (lo < 0) lo = 0; hi = mu + 1.96*se
  printf "K %d  distinct %d  mu %.4e  s %.4e  se %.4e  CI [%.4e, %.4e]  H2' %s\n", K, d, mu, sqrt(s2), se, lo, hi, (hi < 4.65e-4 ? "holds" : "fails")
  printf "max h %d at ID %s\n", mx, mid
  printf "hist (h: IDs): 0: %d", n - d; for (k = 1; k <= mx; k++) if (k in hist) printf "  %d: %d", k, hist[k]; print ""
}
```

Its output:

```
K 775  distinct 747  mu 3.0273e-04  s 1.0875e-03  se 1.0875e-05  CI [2.8142e-04, 3.2405e-04]  H2' holds
max h 3 at ID 1424782025
hist (h: IDs): 0: 9253  1: 721  2: 24  3: 2
```

SHA-256 of the outputs: `P1.md` `e3704bcf33136d29…`, `P2.md` `5005b2a3812f8e66…`, `P3.md` `778a7c8ab0e70a46…`, `pairs.txt` `5700c9b38b683219…`.

## Appendix: IDs that hit at two or more members

| ID | `h_i` | Members |
|---|---|---|
| `1424782025` | 3 | 81, 129, 160 |
| `3091629559` | 3 | 100, 123, 237 |
| `275009352` | 2 | 208, 232 |
| `299006707` | 2 | 48, 205 |
| `389742064` | 2 | 41, 112 |
| `399550246` | 2 | 22, 191 |
| `440587325` | 2 | 40, 151 |
| `476939655` | 2 | 91, 231 |
| `565777950` | 2 | 76, 217 |
| `1031826152` | 2 | 119, 171 |
| `1049370113` | 2 | 23, 122 |
| `1071951490` | 2 | 132, 213 |
| `1204854667` | 2 | 49, 193 |
| `1290760011` | 2 | 62, 79 |
| `1416923140` | 2 | 50, 216 |
| `1428591502` | 2 | 9, 111 |
| `1868434442` | 2 | 142, 201 |
| `2055067077` | 2 | 61, 70 |
| `2193010011` | 2 | 75, 155 |
| `2276440001` | 2 | 23, 40 |
| `2904124613` | 2 | 122, 164 |
| `3160184225` | 2 | 135, 159 |
| `3238955973` | 2 | 65, 248 |
| `3338918343` | 2 | 3, 10 |
| `3706921492` | 2 | 203, 242 |
| `4005417073` | 2 | 153, 183 |
