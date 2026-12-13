# The structural counts over the whole seed family (2026-12-13)

**Status of this file.** The section "Preregistration" was written and committed before any count below was run. Sections after it are added once the counts have run. The preregistration is not edited afterwards. Where a result departs from it, the departure is stated in the results.

Terms follow [valid IDs](../../reference/valid-id-space.md) (`vids-0.1`). The criteria, the counting method, the oracle and the negative controls are those of [the structural counts](2026-12-12-structural-counts.md) (F-157), unchanged. This is the second stage of kamiazya/rakkan#37.

## Preregistration

### Question

The first stage counted the two structural criteria, the shift criterion `C_shift(t)` and the smoothness criterion `C_smooth(88)`, for three keys: members 0, 11 and 38 of the seed family. The shift counts of all 256 members are already published ([shifted tiles](2026-12-05-shift-codes.md) §2), but the smoothness counts, their overlap with the shift counts, the union, and the partner groups are not. So the IDs left by the structural criteria, `|E| = 2³² − |fail(C_shift) ∪ fail(C_smooth)|`, are known for three keys only.

kamiazya/rakkan#37 asks to separate the fixed-key value from the key-average. For each of the 256 members (the fixed keys of [formats](../../reference/formats.md), "Seed family and registry"), both codes, and the radii of the first stage (parity at `t = 0` and `t = 1`, plain at `t = 0`), this stage counts:

- `|fail(C_shift)|`, `|fail(C_smooth)|`, their overlap and their union, over all 2³² IDs;
- the partner groups of the shift criterion, and whether the relation is closed and symmetric.

It reports, per code and radius, the minimum, median, maximum and mean over the 256 members, and the members at the extremes. The mean over the family is the average over these 256 keys. It is not the average over uniform keys, and nothing here estimates that.

### How it is run

No new code. The first stage's subcommand is run for every member:

```sh
target/release/rakkan-phases structural "$(seq -s, 0 255)" 3
```

The summary statistics are computed from its table with a short `awk` command, which is given in the reproduce section with its output digest. The run uses at most 3 threads under `ulimit -v 8388608` and `MALLOC_ARENA_MAX=2`. The first stage took 48 s for three members, so about 70 minutes is expected.

### Expected values

Reproduced values. They are not new predictions, and they must match:

| Quantity | Expected | Source |
|---|---|---|
| Rows of members 0, 11 and 38 | the same as in the first stage, row for row | F-157 |
| `\|fail(C_shift(0))\|`, parity, over the 256 members | min 62, median 94, max 2,278 (member 101) | [shifted tiles](2026-12-05-shift-codes.md) §2 |
| `\|fail(C_shift(1))\|`, parity | the same set as at `t = 0`, for every member | F-006 (weight parity) |

Hypothesis (new): at `L` (parity, `t = 0`), **for every member the partner relation is closed and symmetric, and every group has size 2.** That is, the shift failures of every key are pairs of IDs whose marks are shifts of each other, as for members 0, 11 and 38. Symmetry at `t = 0` is derived (`σ⁻¹`). The group size is not derived.

No prediction is made for the smoothness counts, the overlaps, the unions, or the plain code's groups. These are descriptive.

### If a value does not match

- If a reproduced value differs, stop and report the discrepancy as a result. Find which count is wrong with the existing tools (`shifts`, `exact`, `smooth`) and the oracle test. Do not change code until a defect is named.
- If the pair hypothesis fails for some member, report that member's group sizes as found. A failed hypothesis is a result, not an error.

### Negative controls

The five controls of the first stage are printed for every member and row, and the same rules apply: a control whose count does not change is reported as **without power**, not as passed. The first stage found controls 1 (`T` 88 → 87, smoothness is always even) and 2 (own reads, none at these radii) without power, so they are expected to stay without power. Control 1' (`T` 88 → 86) and controls 3 to 5 must change their counts for every row where the shift set is not empty.

### What this does not count

As in the first stage:

- the sub-chip phases at `M` and `H` (the risk model of F-093);
- turns and mirrors, which no level reads (F-122);
- reading quality on images;
- any change of format, default or issuing rule.

## Results

Each count below is over all 2³² IDs (counted), from `rakkan-phases structural "$(seq -s, 0 255)" 3`. The program's whole output is in the appendix. The summary statistics come from the `awk` script in the reproduce section.

### Checks against the preregistration

| Preregistered | Found |
|---|---|
| rows of members 0, 11 and 38, the same as in the first stage | the same, in every column of the counts table and of the controls table |
| `\|fail(C_shift(0))\|`, parity: min 62, median 94, max 2,278 (member 101) | min 62 (member 157), median 94, max 2,278 (member 101). Members 3 and 195 have 598 each, as published. |
| `\|fail(C_shift(1))\|`, parity: the same set as at `t = 0` for every member | the same row, column for column, for every member (see Departures, item 1) |
| hypothesis: at `L`, closed, symmetric, every group of size 2, for every member | **holds** for all 256 members |

Every reproduced value matched, so the mismatch rule was not used.

### Summary over the 256 members

`fail` counts the IDs that the criterion sets to `fail`. The mean is over the 256 family keys, not over uniform keys.

| Code | `t` | Quantity | Min (member) | Median | Max (member) | Mean |
|---|---|---|---|---|---|---|
| parity | 0 and 1 | shift fails | 62 (157) | 94 | 2,278 (101) | 114.00 |
| parity | 0 and 1 | smoothness fails | 176,361 (16) | 177,328 | 178,256 (46) | 177,311.04 |
| parity | 0 and 1 | both | 0 | 0 | 0 | 0 |
| parity | 0 and 1 | either | 176,447 (16) | 177,422 | 179,661 (101) | 177,425.04 |
| plain | 0 | shift fails | 24 (9) | 48 | 131,224 (231) | 1,164.00 |
| plain | 0 | smoothness fails | 106 (154) | 28,276 | 5,577,637 (129) | 131,911.79 |
| plain | 0 | both | 0 | 0 | 2 (193) | 0.01 |
| plain | 0 | either | 250 (154) | 28,562.5 | 5,577,685 (129) | 133,075.79 |

- **For the parity code the structural criteria remove nearly the same number of IDs for every key.** The union ranges from 176,447 to 179,661, so `|E| = 2³² − (either)` differs by at most 3,214 IDs over the family, under 0.0001 % of `2³²`. The fixed-key value of member 0 (177,589) is within 0.1 % of the family mean (177,425.04). Smoothness is more than 98.7 % of the union for every parity key (the lowest share is member 101's, 177,383 of 179,661).
- **The two criteria never overlap for the parity code.** No member has an ID that fails both.
- **The pair structure holds for every member and code.** At both parity radii and for the plain code, every row reads closed, symmetric, and all groups of size 2. So every shift failure is one of a pair of IDs whose marks are shifts of each other. The hypothesis was stated for parity at `t = 0`; the other rows are descriptive.
- **The plain code varies much more over the keys.** Its smoothness count runs from 106 to 5,577,637. Four members have more than a million IDs at smoothness 88 or above: 25 (2,689,233), 86 (1,415,425), 111 (2,853,322) and 129 (5,577,637). Its shift count runs from 24 to 131,224; members 153 (131,096) and 231 (131,224) are far above the rest, whose largest is 8,224 (member 142). One member, 193, has 2 IDs that fail both criteria. The plain code is the legacy format, and F-097's smoothness rule was stated for the parity packet, so these counts only show what the same criteria would remove there.

### Negative controls

Over the 768 rows (256 members, three code and radius pairs):

| Control | Result |
|---|---|
| 1. `T` 88 → 87 | **without power** in every row, as expected: every smoothness is even (0 IDs at an odd value in every row) |
| 1'. `T` 88 → 86 | changes the count in every row |
| 2. Own reads counted | **without power** in every row, as expected: no ID is read as its own packet at these radii for any member |
| 3. Key of member `n ⊕ 1` | changes the set in every row, and no ID is shared with the true set in any row |
| 4. The most frequent shift left out | the count falls in every row |
| 5. Partner `y ⊕ 1` | the pair check fails in every row ("not closed") |

Controls 1 and 2 had no power, for the reasons of the first stage. They count as neither passed nor failed. Controls 1', 3, 4 and 5 changed as required in every row. The tallies come from the controls table of the appendix (see Reproduce).

### Departures from the preregistration

The preregistration above is unchanged. These are the ways the run differs from it:

1. **The `t = 1` set is compared by its counts, not ID by ID.** For every member the `t = 1` row equals the `t = 0` row in every column: shift fails, the overlap with the smoothness list, the union, and the partner groups. The `structural` subcommand does not compare the two sets of IDs directly. `exact` asserts that they are equal, but only for member 0. For the other members, the equality of the sets is derived (F-006: whole-chip shifts keep the weight parity, so no read is one bit from a packet). Equal counts in every column are consistent with it but do not prove it.
2. **The run took longer than expected:** 5,545 s instead of about 70 minutes.

### What is counted, tested, derived and not covered

- **Counted** (all 2³² IDs, all 256 members): every number in the summary table and the appendix, the overlaps, the partner groups, and the controls' counts.
- **Tested:** nothing new. The decoder oracle and the hand-built relation of the first stage cover the counting code, which was not changed.
- **Derived:**
  - all smoothness values are even;
  - the partner relation is symmetric at `t = 0` (`σ⁻¹`), which the count also shows;
  - radius 1 gives the same set as radius 0 for the parity code (F-006).
- **Not covered:**
  - the average over uniform keys, which the family does not sample;
  - the sub-chip phases at `M` and `H` (F-093);
  - turns and mirrors;
  - reading quality on images, and a profile based on use (the next stages of kamiazya/rakkan#37).

## Reproduce

```sh
cargo +1.97.1 build --release -p rakkan-eval --bin rakkan-phases
ulimit -v 8388608; export MALLOC_ARENA_MAX=2
target/release/rakkan-phases structural "$(seq -s, 0 255)" 3 > structural.md   # 5,545 s on 3 threads
sha256sum structural.md   # 4b802d206f4c628d230a010fc10d262fb3398931b89a8e8c984d6afde505c0d1
awk -f summary.awk structural.md | sha256sum   # f61bc08b0c3017e95e1b96aac9de0b4d6648b75eac62e1e3fbe5a3f50b0552af
```

`summary.awk` (sha256 `a7142e9bb1845bdfcc2358b99c1c72c1fb7078599bc1f5c40ba3112be94a03e0`):

```awk
# Input: the main table of `rakkan-phases structural`. Output: per code and t,
# min / median / max / mean over members of shift, smoothness, both, either.
BEGIN { FS = " *\\| *" }
$2 ~ /^(parity|plain)$/ && $5 ~ /^[0-9]+$/ && NF == 13 {
  k = $2 " t=" $4; n[k]++
  for (c = 6; c <= 9; c++) { v[k, c, n[k]] = $c + 0; s[k, c] += $c; m[k, c, $c] = (m[k, c, $c] == "" ? $5 : m[k, c, $c]) }
  g = $10; sub(/ of size 2/, "", g); if ($10 !~ /^[0-9]+ of size 2$/ || $11 != "true" || $12 != "true") bad[k]++
  if ($8 + 0 != 0) ovl[k]++
  if ($6 + $7 - $8 != $9) arith[k]++
}
END {
  split("shift smooth both either", name, " ")
  nk = split("parity t=0|parity t=1|plain t=0", order, "|")
  for (o = 1; o <= nk; o++) { k = order[o]
    printf "%s members=%d not-all-pairs-closed-symmetric=%d nonzero-overlap=%d union-arith-errors=%d\n", k, n[k], bad[k] + 0, ovl[k] + 0, arith[k] + 0
    for (c = 6; c <= 9; c++) {
      cnt = n[k]; for (i = 1; i <= cnt; i++) a[i] = v[k, c, i]
      for (i = 2; i <= cnt; i++) { x = a[i]; j = i - 1; while (j > 0 && a[j] > x) { a[j + 1] = a[j]; j-- } a[j + 1] = x }
      med = (cnt % 2) ? a[(cnt + 1) / 2] : (a[cnt / 2] + a[cnt / 2 + 1]) / 2
      printf "  %-6s min %d (member %s) median %s max %d (member %s) mean %.2f\n", name[c - 5], a[1], m[k, c, a[1]], med, a[cnt], m[k, c, a[cnt]], s[k, c] / cnt
    }
  }
}
```

It prints, per code and radius, the number of members, the rows that are not all pairs, closed and symmetric, the rows with a nonzero overlap, the rows where shift + smoothness − both ≠ either, and the min, median, max and mean of each count. Its output:

```text
parity t=0 members=256 not-all-pairs-closed-symmetric=0 nonzero-overlap=0 union-arith-errors=0
  shift  min 62 (member 157) median 94 max 2278 (member 101) mean 114.00
  smooth min 176361 (member 16) median 177328 max 178256 (member 46) mean 177311.04
  both   min 0 (member 0) median 0 max 0 (member 0) mean 0.00
  either min 176447 (member 16) median 177422 max 179661 (member 101) mean 177425.04
parity t=1 members=256 not-all-pairs-closed-symmetric=0 nonzero-overlap=0 union-arith-errors=0
  shift  min 62 (member 157) median 94 max 2278 (member 101) mean 114.00
  smooth min 176361 (member 16) median 177328 max 178256 (member 46) mean 177311.04
  both   min 0 (member 0) median 0 max 0 (member 0) mean 0.00
  either min 176447 (member 16) median 177422 max 179661 (member 101) mean 177425.04
plain t=0 members=256 not-all-pairs-closed-symmetric=0 nonzero-overlap=1 union-arith-errors=0
  shift  min 24 (member 9) median 48 max 131224 (member 231) mean 1164.00
  smooth min 106 (member 154) median 28276 max 5577637 (member 129) mean 131911.79
  both   min 0 (member 0) median 0 max 2 (member 193) mean 0.01
  either min 250 (member 154) median 28562.5 max 5577685 (member 129) mean 133075.79
```

The controls were tallied from the controls table with:

```sh
sed -n '/## Negative controls/,$p' structural.md | grep -E '^\| (parity|plain)' | awk -F' *\\| *' '{k=$2" t="$3; n[k]++; if($5~/WITHOUT/)c1[k]++; if($5!~/\(0 odd values\)/)odd[k]++; if($6~/WITHOUT/)c1p[k]++; if($7~/WITHOUT/)c2[k]++; if($8~/WITHOUT/)c3[k]++; if($8!~/ 0 shared/)c3s[k]++; if($9~/WITHOUT/)c4[k]++; if($10!="not closed")c5[k]++} END{for(k in n)printf "%s rows=%d c1_nopower=%d odd_nonzero=%d c1p_nopower=%d c2_nopower=%d c3_nopower=%d c3_shared_nonzero=%d c4_nopower=%d c5_not_notclosed=%d\n",k,n[k],c1[k],odd[k],c1p[k],c2[k],c3[k],c3s[k],c4[k],c5[k]}' | sort
```

```text
parity t=0 rows=256 c1_nopower=256 odd_nonzero=0 c1p_nopower=0 c2_nopower=256 c3_nopower=0 c3_shared_nonzero=0 c4_nopower=0 c5_not_notclosed=0
parity t=1 rows=256 c1_nopower=256 odd_nonzero=0 c1p_nopower=0 c2_nopower=256 c3_nopower=0 c3_shared_nonzero=0 c4_nopower=0 c5_not_notclosed=0
plain t=0 rows=256 c1_nopower=256 odd_nonzero=0 c1p_nopower=0 c2_nopower=256 c3_nopower=0 c3_shared_nonzero=0 c4_nopower=0 c5_not_notclosed=0
```

The run used rustc 1.97.1 on a 4-core Intel Xeon at 2.10 GHz with 15 GiB of memory (Linux 6.18), the machine of the first stage. The process was limited to 8 GiB of virtual memory, and `MALLOC_ARENA_MAX=2` was set. It ran once. The rows of members 0, 11 and 38 are the same as in the first stage's run, which was the same byte for byte on two runs. The run time goes to standard error, outside the digest. `Cargo.lock` digest: `67846c4a218c0fc49cd50fa64c245a5d3330f56aed408caaa13aff010c3bbce6`.

## Appendix: the program's output

The tables below are the output of the run, without its title and introduction lines.

<details>
<summary>Counts and controls for all 256 members (1,536 rows)</summary>

| Code | Level | `t` | Member | Shift fails | Smoothness fails | Both | Either | Partner groups | Closed | Symmetric |
|---|---|---|---|---|---|---|---|---|---|---|
| parity | `L` | 0 | 0 | 102 | 177487 | 0 | 177589 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 0 | 102 | 177487 | 0 | 177589 | 51 of size 2 | true | true |
| parity | `L` | 0 | 1 | 150 | 177512 | 0 | 177662 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 1 | 150 | 177512 | 0 | 177662 | 75 of size 2 | true | true |
| parity | `L` | 0 | 2 | 102 | 177409 | 0 | 177511 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 2 | 102 | 177409 | 0 | 177511 | 51 of size 2 | true | true |
| parity | `L` | 0 | 3 | 598 | 177772 | 0 | 178370 | 299 of size 2 | true | true |
| parity | `M`, `H` | 1 | 3 | 598 | 177772 | 0 | 178370 | 299 of size 2 | true | true |
| parity | `L` | 0 | 4 | 102 | 177450 | 0 | 177552 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 4 | 102 | 177450 | 0 | 177552 | 51 of size 2 | true | true |
| parity | `L` | 0 | 5 | 86 | 177126 | 0 | 177212 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 5 | 86 | 177126 | 0 | 177212 | 43 of size 2 | true | true |
| parity | `L` | 0 | 6 | 86 | 177395 | 0 | 177481 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 6 | 86 | 177395 | 0 | 177481 | 43 of size 2 | true | true |
| parity | `L` | 0 | 7 | 102 | 176895 | 0 | 176997 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 7 | 102 | 176895 | 0 | 176997 | 51 of size 2 | true | true |
| parity | `L` | 0 | 8 | 94 | 177718 | 0 | 177812 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 8 | 94 | 177718 | 0 | 177812 | 47 of size 2 | true | true |
| parity | `L` | 0 | 9 | 94 | 176668 | 0 | 176762 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 9 | 94 | 176668 | 0 | 176762 | 47 of size 2 | true | true |
| parity | `L` | 0 | 10 | 78 | 177442 | 0 | 177520 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 10 | 78 | 177442 | 0 | 177520 | 39 of size 2 | true | true |
| parity | `L` | 0 | 11 | 110 | 176777 | 0 | 176887 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 11 | 110 | 176777 | 0 | 176887 | 55 of size 2 | true | true |
| parity | `L` | 0 | 12 | 78 | 177393 | 0 | 177471 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 12 | 78 | 177393 | 0 | 177471 | 39 of size 2 | true | true |
| parity | `L` | 0 | 13 | 110 | 177310 | 0 | 177420 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 13 | 110 | 177310 | 0 | 177420 | 55 of size 2 | true | true |
| parity | `L` | 0 | 14 | 78 | 177089 | 0 | 177167 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 14 | 78 | 177089 | 0 | 177167 | 39 of size 2 | true | true |
| parity | `L` | 0 | 15 | 110 | 177610 | 0 | 177720 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 15 | 110 | 177610 | 0 | 177720 | 55 of size 2 | true | true |
| parity | `L` | 0 | 16 | 86 | 176361 | 0 | 176447 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 16 | 86 | 176361 | 0 | 176447 | 43 of size 2 | true | true |
| parity | `L` | 0 | 17 | 86 | 177549 | 0 | 177635 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 17 | 86 | 177549 | 0 | 177635 | 43 of size 2 | true | true |
| parity | `L` | 0 | 18 | 70 | 177031 | 0 | 177101 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 18 | 70 | 177031 | 0 | 177101 | 35 of size 2 | true | true |
| parity | `L` | 0 | 19 | 102 | 176928 | 0 | 177030 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 19 | 102 | 176928 | 0 | 177030 | 51 of size 2 | true | true |
| parity | `L` | 0 | 20 | 134 | 177511 | 0 | 177645 | 67 of size 2 | true | true |
| parity | `M`, `H` | 1 | 20 | 134 | 177511 | 0 | 177645 | 67 of size 2 | true | true |
| parity | `L` | 0 | 21 | 102 | 177060 | 0 | 177162 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 21 | 102 | 177060 | 0 | 177162 | 51 of size 2 | true | true |
| parity | `L` | 0 | 22 | 70 | 177550 | 0 | 177620 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 22 | 70 | 177550 | 0 | 177620 | 35 of size 2 | true | true |
| parity | `L` | 0 | 23 | 102 | 176839 | 0 | 176941 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 23 | 102 | 176839 | 0 | 176941 | 51 of size 2 | true | true |
| parity | `L` | 0 | 24 | 94 | 177520 | 0 | 177614 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 24 | 94 | 177520 | 0 | 177614 | 47 of size 2 | true | true |
| parity | `L` | 0 | 25 | 78 | 177308 | 0 | 177386 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 25 | 78 | 177308 | 0 | 177386 | 39 of size 2 | true | true |
| parity | `L` | 0 | 26 | 94 | 177591 | 0 | 177685 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 26 | 94 | 177591 | 0 | 177685 | 47 of size 2 | true | true |
| parity | `L` | 0 | 27 | 78 | 176784 | 0 | 176862 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 27 | 78 | 176784 | 0 | 176862 | 39 of size 2 | true | true |
| parity | `L` | 0 | 28 | 94 | 177559 | 0 | 177653 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 28 | 94 | 177559 | 0 | 177653 | 47 of size 2 | true | true |
| parity | `L` | 0 | 29 | 78 | 177814 | 0 | 177892 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 29 | 78 | 177814 | 0 | 177892 | 39 of size 2 | true | true |
| parity | `L` | 0 | 30 | 78 | 176771 | 0 | 176849 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 30 | 78 | 176771 | 0 | 176849 | 39 of size 2 | true | true |
| parity | `L` | 0 | 31 | 94 | 177410 | 0 | 177504 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 31 | 94 | 177410 | 0 | 177504 | 47 of size 2 | true | true |
| parity | `L` | 0 | 32 | 150 | 178008 | 0 | 178158 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 32 | 150 | 178008 | 0 | 178158 | 75 of size 2 | true | true |
| parity | `L` | 0 | 33 | 86 | 177193 | 0 | 177279 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 33 | 86 | 177193 | 0 | 177279 | 43 of size 2 | true | true |
| parity | `L` | 0 | 34 | 86 | 177237 | 0 | 177323 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 34 | 86 | 177237 | 0 | 177323 | 43 of size 2 | true | true |
| parity | `L` | 0 | 35 | 86 | 177245 | 0 | 177331 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 35 | 86 | 177245 | 0 | 177331 | 43 of size 2 | true | true |
| parity | `L` | 0 | 36 | 86 | 176789 | 0 | 176875 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 36 | 86 | 176789 | 0 | 176875 | 43 of size 2 | true | true |
| parity | `L` | 0 | 37 | 86 | 177301 | 0 | 177387 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 37 | 86 | 177301 | 0 | 177387 | 43 of size 2 | true | true |
| parity | `L` | 0 | 38 | 102 | 176503 | 0 | 176605 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 38 | 102 | 176503 | 0 | 176605 | 51 of size 2 | true | true |
| parity | `L` | 0 | 39 | 70 | 177561 | 0 | 177631 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 39 | 70 | 177561 | 0 | 177631 | 35 of size 2 | true | true |
| parity | `L` | 0 | 40 | 78 | 176457 | 0 | 176535 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 40 | 78 | 176457 | 0 | 176535 | 39 of size 2 | true | true |
| parity | `L` | 0 | 41 | 94 | 177561 | 0 | 177655 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 41 | 94 | 177561 | 0 | 177655 | 47 of size 2 | true | true |
| parity | `L` | 0 | 42 | 94 | 177343 | 0 | 177437 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 42 | 94 | 177343 | 0 | 177437 | 47 of size 2 | true | true |
| parity | `L` | 0 | 43 | 78 | 177336 | 0 | 177414 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 43 | 78 | 177336 | 0 | 177414 | 39 of size 2 | true | true |
| parity | `L` | 0 | 44 | 94 | 177509 | 0 | 177603 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 44 | 94 | 177509 | 0 | 177603 | 47 of size 2 | true | true |
| parity | `L` | 0 | 45 | 78 | 177436 | 0 | 177514 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 45 | 78 | 177436 | 0 | 177514 | 39 of size 2 | true | true |
| parity | `L` | 0 | 46 | 94 | 178256 | 0 | 178350 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 46 | 94 | 178256 | 0 | 178350 | 47 of size 2 | true | true |
| parity | `L` | 0 | 47 | 590 | 177132 | 0 | 177722 | 295 of size 2 | true | true |
| parity | `M`, `H` | 1 | 47 | 590 | 177132 | 0 | 177722 | 295 of size 2 | true | true |
| parity | `L` | 0 | 48 | 86 | 177454 | 0 | 177540 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 48 | 86 | 177454 | 0 | 177540 | 43 of size 2 | true | true |
| parity | `L` | 0 | 49 | 102 | 177375 | 0 | 177477 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 49 | 102 | 177375 | 0 | 177477 | 51 of size 2 | true | true |
| parity | `L` | 0 | 50 | 102 | 177655 | 0 | 177757 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 50 | 102 | 177655 | 0 | 177757 | 51 of size 2 | true | true |
| parity | `L` | 0 | 51 | 86 | 177404 | 0 | 177490 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 51 | 86 | 177404 | 0 | 177490 | 43 of size 2 | true | true |
| parity | `L` | 0 | 52 | 102 | 176864 | 0 | 176966 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 52 | 102 | 176864 | 0 | 176966 | 51 of size 2 | true | true |
| parity | `L` | 0 | 53 | 150 | 177250 | 0 | 177400 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 53 | 150 | 177250 | 0 | 177400 | 75 of size 2 | true | true |
| parity | `L` | 0 | 54 | 102 | 177160 | 0 | 177262 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 54 | 102 | 177160 | 0 | 177262 | 51 of size 2 | true | true |
| parity | `L` | 0 | 55 | 86 | 177059 | 0 | 177145 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 55 | 86 | 177059 | 0 | 177145 | 43 of size 2 | true | true |
| parity | `L` | 0 | 56 | 94 | 176436 | 0 | 176530 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 56 | 94 | 176436 | 0 | 176530 | 47 of size 2 | true | true |
| parity | `L` | 0 | 57 | 94 | 177165 | 0 | 177259 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 57 | 94 | 177165 | 0 | 177259 | 47 of size 2 | true | true |
| parity | `L` | 0 | 58 | 94 | 176927 | 0 | 177021 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 58 | 94 | 176927 | 0 | 177021 | 47 of size 2 | true | true |
| parity | `L` | 0 | 59 | 94 | 177965 | 0 | 178059 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 59 | 94 | 177965 | 0 | 178059 | 47 of size 2 | true | true |
| parity | `L` | 0 | 60 | 94 | 177728 | 0 | 177822 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 60 | 94 | 177728 | 0 | 177822 | 47 of size 2 | true | true |
| parity | `L` | 0 | 61 | 94 | 177118 | 0 | 177212 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 61 | 94 | 177118 | 0 | 177212 | 47 of size 2 | true | true |
| parity | `L` | 0 | 62 | 110 | 177377 | 0 | 177487 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 62 | 110 | 177377 | 0 | 177487 | 55 of size 2 | true | true |
| parity | `L` | 0 | 63 | 78 | 177637 | 0 | 177715 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 63 | 78 | 177637 | 0 | 177715 | 39 of size 2 | true | true |
| parity | `L` | 0 | 64 | 86 | 177314 | 0 | 177400 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 64 | 86 | 177314 | 0 | 177400 | 43 of size 2 | true | true |
| parity | `L` | 0 | 65 | 86 | 177148 | 0 | 177234 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 65 | 86 | 177148 | 0 | 177234 | 43 of size 2 | true | true |
| parity | `L` | 0 | 66 | 70 | 177588 | 0 | 177658 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 66 | 70 | 177588 | 0 | 177658 | 35 of size 2 | true | true |
| parity | `L` | 0 | 67 | 230 | 176973 | 0 | 177203 | 115 of size 2 | true | true |
| parity | `M`, `H` | 1 | 67 | 230 | 176973 | 0 | 177203 | 115 of size 2 | true | true |
| parity | `L` | 0 | 68 | 86 | 177016 | 0 | 177102 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 68 | 86 | 177016 | 0 | 177102 | 43 of size 2 | true | true |
| parity | `L` | 0 | 69 | 86 | 177560 | 0 | 177646 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 69 | 86 | 177560 | 0 | 177646 | 43 of size 2 | true | true |
| parity | `L` | 0 | 70 | 86 | 177620 | 0 | 177706 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 70 | 86 | 177620 | 0 | 177706 | 43 of size 2 | true | true |
| parity | `L` | 0 | 71 | 86 | 177121 | 0 | 177207 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 71 | 86 | 177121 | 0 | 177207 | 43 of size 2 | true | true |
| parity | `L` | 0 | 72 | 78 | 177663 | 0 | 177741 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 72 | 78 | 177663 | 0 | 177741 | 39 of size 2 | true | true |
| parity | `L` | 0 | 73 | 94 | 177090 | 0 | 177184 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 73 | 94 | 177090 | 0 | 177184 | 47 of size 2 | true | true |
| parity | `L` | 0 | 74 | 78 | 177110 | 0 | 177188 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 74 | 78 | 177110 | 0 | 177188 | 39 of size 2 | true | true |
| parity | `L` | 0 | 75 | 158 | 176914 | 0 | 177072 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 75 | 158 | 176914 | 0 | 177072 | 79 of size 2 | true | true |
| parity | `L` | 0 | 76 | 94 | 176405 | 0 | 176499 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 76 | 94 | 176405 | 0 | 176499 | 47 of size 2 | true | true |
| parity | `L` | 0 | 77 | 206 | 177466 | 0 | 177672 | 103 of size 2 | true | true |
| parity | `M`, `H` | 1 | 77 | 206 | 177466 | 0 | 177672 | 103 of size 2 | true | true |
| parity | `L` | 0 | 78 | 78 | 177162 | 0 | 177240 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 78 | 78 | 177162 | 0 | 177240 | 39 of size 2 | true | true |
| parity | `L` | 0 | 79 | 94 | 177440 | 0 | 177534 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 79 | 94 | 177440 | 0 | 177534 | 47 of size 2 | true | true |
| parity | `L` | 0 | 80 | 86 | 177536 | 0 | 177622 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 80 | 86 | 177536 | 0 | 177622 | 43 of size 2 | true | true |
| parity | `L` | 0 | 81 | 102 | 177661 | 0 | 177763 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 81 | 102 | 177661 | 0 | 177763 | 51 of size 2 | true | true |
| parity | `L` | 0 | 82 | 86 | 177138 | 0 | 177224 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 82 | 86 | 177138 | 0 | 177224 | 43 of size 2 | true | true |
| parity | `L` | 0 | 83 | 102 | 177396 | 0 | 177498 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 83 | 102 | 177396 | 0 | 177498 | 51 of size 2 | true | true |
| parity | `L` | 0 | 84 | 102 | 177887 | 0 | 177989 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 84 | 102 | 177887 | 0 | 177989 | 51 of size 2 | true | true |
| parity | `L` | 0 | 85 | 86 | 177108 | 0 | 177194 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 85 | 86 | 177108 | 0 | 177194 | 43 of size 2 | true | true |
| parity | `L` | 0 | 86 | 86 | 177571 | 0 | 177657 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 86 | 86 | 177571 | 0 | 177657 | 43 of size 2 | true | true |
| parity | `L` | 0 | 87 | 102 | 177172 | 0 | 177274 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 87 | 102 | 177172 | 0 | 177274 | 51 of size 2 | true | true |
| parity | `L` | 0 | 88 | 94 | 177081 | 0 | 177175 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 88 | 94 | 177081 | 0 | 177175 | 47 of size 2 | true | true |
| parity | `L` | 0 | 89 | 94 | 177612 | 0 | 177706 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 89 | 94 | 177612 | 0 | 177706 | 47 of size 2 | true | true |
| parity | `L` | 0 | 90 | 78 | 177894 | 0 | 177972 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 90 | 78 | 177894 | 0 | 177972 | 39 of size 2 | true | true |
| parity | `L` | 0 | 91 | 110 | 177046 | 0 | 177156 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 91 | 110 | 177046 | 0 | 177156 | 55 of size 2 | true | true |
| parity | `L` | 0 | 92 | 94 | 177505 | 0 | 177599 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 92 | 94 | 177505 | 0 | 177599 | 47 of size 2 | true | true |
| parity | `L` | 0 | 93 | 94 | 177193 | 0 | 177287 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 93 | 94 | 177193 | 0 | 177287 | 47 of size 2 | true | true |
| parity | `L` | 0 | 94 | 158 | 177390 | 0 | 177548 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 94 | 158 | 177390 | 0 | 177548 | 79 of size 2 | true | true |
| parity | `L` | 0 | 95 | 94 | 177373 | 0 | 177467 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 95 | 94 | 177373 | 0 | 177467 | 47 of size 2 | true | true |
| parity | `L` | 0 | 96 | 86 | 177511 | 0 | 177597 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 96 | 86 | 177511 | 0 | 177597 | 43 of size 2 | true | true |
| parity | `L` | 0 | 97 | 102 | 177023 | 0 | 177125 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 97 | 102 | 177023 | 0 | 177125 | 51 of size 2 | true | true |
| parity | `L` | 0 | 98 | 102 | 177275 | 0 | 177377 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 98 | 102 | 177275 | 0 | 177377 | 51 of size 2 | true | true |
| parity | `L` | 0 | 99 | 86 | 177435 | 0 | 177521 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 99 | 86 | 177435 | 0 | 177521 | 43 of size 2 | true | true |
| parity | `L` | 0 | 100 | 86 | 176847 | 0 | 176933 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 100 | 86 | 176847 | 0 | 176933 | 43 of size 2 | true | true |
| parity | `L` | 0 | 101 | 2278 | 177383 | 0 | 179661 | 1139 of size 2 | true | true |
| parity | `M`, `H` | 1 | 101 | 2278 | 177383 | 0 | 179661 | 1139 of size 2 | true | true |
| parity | `L` | 0 | 102 | 86 | 177134 | 0 | 177220 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 102 | 86 | 177134 | 0 | 177220 | 43 of size 2 | true | true |
| parity | `L` | 0 | 103 | 102 | 177149 | 0 | 177251 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 103 | 102 | 177149 | 0 | 177251 | 51 of size 2 | true | true |
| parity | `L` | 0 | 104 | 110 | 177381 | 0 | 177491 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 104 | 110 | 177381 | 0 | 177491 | 55 of size 2 | true | true |
| parity | `L` | 0 | 105 | 78 | 177041 | 0 | 177119 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 105 | 78 | 177041 | 0 | 177119 | 39 of size 2 | true | true |
| parity | `L` | 0 | 106 | 174 | 177271 | 0 | 177445 | 87 of size 2 | true | true |
| parity | `M`, `H` | 1 | 106 | 174 | 177271 | 0 | 177445 | 87 of size 2 | true | true |
| parity | `L` | 0 | 107 | 206 | 177705 | 0 | 177911 | 103 of size 2 | true | true |
| parity | `M`, `H` | 1 | 107 | 206 | 177705 | 0 | 177911 | 103 of size 2 | true | true |
| parity | `L` | 0 | 108 | 94 | 177156 | 0 | 177250 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 108 | 94 | 177156 | 0 | 177250 | 47 of size 2 | true | true |
| parity | `L` | 0 | 109 | 94 | 177101 | 0 | 177195 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 109 | 94 | 177101 | 0 | 177195 | 47 of size 2 | true | true |
| parity | `L` | 0 | 110 | 110 | 177366 | 0 | 177476 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 110 | 110 | 177366 | 0 | 177476 | 55 of size 2 | true | true |
| parity | `L` | 0 | 111 | 78 | 177546 | 0 | 177624 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 111 | 78 | 177546 | 0 | 177624 | 39 of size 2 | true | true |
| parity | `L` | 0 | 112 | 102 | 177081 | 0 | 177183 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 112 | 102 | 177081 | 0 | 177183 | 51 of size 2 | true | true |
| parity | `L` | 0 | 113 | 70 | 177451 | 0 | 177521 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 113 | 70 | 177451 | 0 | 177521 | 35 of size 2 | true | true |
| parity | `L` | 0 | 114 | 102 | 177608 | 0 | 177710 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 114 | 102 | 177608 | 0 | 177710 | 51 of size 2 | true | true |
| parity | `L` | 0 | 115 | 70 | 177114 | 0 | 177184 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 115 | 70 | 177114 | 0 | 177184 | 35 of size 2 | true | true |
| parity | `L` | 0 | 116 | 86 | 176947 | 0 | 177033 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 116 | 86 | 176947 | 0 | 177033 | 43 of size 2 | true | true |
| parity | `L` | 0 | 117 | 86 | 177840 | 0 | 177926 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 117 | 86 | 177840 | 0 | 177926 | 43 of size 2 | true | true |
| parity | `L` | 0 | 118 | 102 | 177336 | 0 | 177438 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 118 | 102 | 177336 | 0 | 177438 | 51 of size 2 | true | true |
| parity | `L` | 0 | 119 | 70 | 177298 | 0 | 177368 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 119 | 70 | 177298 | 0 | 177368 | 35 of size 2 | true | true |
| parity | `L` | 0 | 120 | 78 | 176568 | 0 | 176646 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 120 | 78 | 176568 | 0 | 176646 | 39 of size 2 | true | true |
| parity | `L` | 0 | 121 | 94 | 177971 | 0 | 178065 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 121 | 94 | 177971 | 0 | 178065 | 47 of size 2 | true | true |
| parity | `L` | 0 | 122 | 94 | 176568 | 0 | 176662 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 122 | 94 | 176568 | 0 | 176662 | 47 of size 2 | true | true |
| parity | `L` | 0 | 123 | 78 | 177685 | 0 | 177763 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 123 | 78 | 177685 | 0 | 177763 | 39 of size 2 | true | true |
| parity | `L` | 0 | 124 | 78 | 177554 | 0 | 177632 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 124 | 78 | 177554 | 0 | 177632 | 39 of size 2 | true | true |
| parity | `L` | 0 | 125 | 94 | 176620 | 0 | 176714 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 125 | 94 | 176620 | 0 | 176714 | 47 of size 2 | true | true |
| parity | `L` | 0 | 126 | 78 | 178001 | 0 | 178079 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 126 | 78 | 178001 | 0 | 178079 | 39 of size 2 | true | true |
| parity | `L` | 0 | 127 | 158 | 177074 | 0 | 177232 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 127 | 158 | 177074 | 0 | 177232 | 79 of size 2 | true | true |
| parity | `L` | 0 | 128 | 102 | 177760 | 0 | 177862 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 128 | 102 | 177760 | 0 | 177862 | 51 of size 2 | true | true |
| parity | `L` | 0 | 129 | 150 | 176914 | 0 | 177064 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 129 | 150 | 176914 | 0 | 177064 | 75 of size 2 | true | true |
| parity | `L` | 0 | 130 | 102 | 177396 | 0 | 177498 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 130 | 102 | 177396 | 0 | 177498 | 51 of size 2 | true | true |
| parity | `L` | 0 | 131 | 86 | 177396 | 0 | 177482 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 131 | 86 | 177396 | 0 | 177482 | 43 of size 2 | true | true |
| parity | `L` | 0 | 132 | 118 | 177025 | 0 | 177143 | 59 of size 2 | true | true |
| parity | `M`, `H` | 1 | 132 | 118 | 177025 | 0 | 177143 | 59 of size 2 | true | true |
| parity | `L` | 0 | 133 | 70 | 177077 | 0 | 177147 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 133 | 70 | 177077 | 0 | 177147 | 35 of size 2 | true | true |
| parity | `L` | 0 | 134 | 102 | 177065 | 0 | 177167 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 134 | 102 | 177065 | 0 | 177167 | 51 of size 2 | true | true |
| parity | `L` | 0 | 135 | 86 | 178040 | 0 | 178126 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 135 | 86 | 178040 | 0 | 178126 | 43 of size 2 | true | true |
| parity | `L` | 0 | 136 | 94 | 178216 | 0 | 178310 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 136 | 94 | 178216 | 0 | 178310 | 47 of size 2 | true | true |
| parity | `L` | 0 | 137 | 94 | 177305 | 0 | 177399 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 137 | 94 | 177305 | 0 | 177399 | 47 of size 2 | true | true |
| parity | `L` | 0 | 138 | 78 | 177240 | 0 | 177318 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 138 | 78 | 177240 | 0 | 177318 | 39 of size 2 | true | true |
| parity | `L` | 0 | 139 | 110 | 177606 | 0 | 177716 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 139 | 110 | 177606 | 0 | 177716 | 55 of size 2 | true | true |
| parity | `L` | 0 | 140 | 94 | 177297 | 0 | 177391 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 140 | 94 | 177297 | 0 | 177391 | 47 of size 2 | true | true |
| parity | `L` | 0 | 141 | 94 | 177636 | 0 | 177730 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 141 | 94 | 177636 | 0 | 177730 | 47 of size 2 | true | true |
| parity | `L` | 0 | 142 | 94 | 177007 | 0 | 177101 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 142 | 94 | 177007 | 0 | 177101 | 47 of size 2 | true | true |
| parity | `L` | 0 | 143 | 94 | 177562 | 0 | 177656 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 143 | 94 | 177562 | 0 | 177656 | 47 of size 2 | true | true |
| parity | `L` | 0 | 144 | 86 | 177103 | 0 | 177189 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 144 | 86 | 177103 | 0 | 177189 | 43 of size 2 | true | true |
| parity | `L` | 0 | 145 | 86 | 177558 | 0 | 177644 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 145 | 86 | 177558 | 0 | 177644 | 43 of size 2 | true | true |
| parity | `L` | 0 | 146 | 70 | 177666 | 0 | 177736 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 146 | 70 | 177666 | 0 | 177736 | 35 of size 2 | true | true |
| parity | `L` | 0 | 147 | 102 | 176910 | 0 | 177012 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 147 | 102 | 176910 | 0 | 177012 | 51 of size 2 | true | true |
| parity | `L` | 0 | 148 | 150 | 177010 | 0 | 177160 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 148 | 150 | 177010 | 0 | 177160 | 75 of size 2 | true | true |
| parity | `L` | 0 | 149 | 86 | 177587 | 0 | 177673 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 149 | 86 | 177587 | 0 | 177673 | 43 of size 2 | true | true |
| parity | `L` | 0 | 150 | 86 | 177241 | 0 | 177327 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 150 | 86 | 177241 | 0 | 177327 | 43 of size 2 | true | true |
| parity | `L` | 0 | 151 | 86 | 177190 | 0 | 177276 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 151 | 86 | 177190 | 0 | 177276 | 43 of size 2 | true | true |
| parity | `L` | 0 | 152 | 94 | 177083 | 0 | 177177 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 152 | 94 | 177083 | 0 | 177177 | 47 of size 2 | true | true |
| parity | `L` | 0 | 153 | 78 | 177457 | 0 | 177535 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 153 | 78 | 177457 | 0 | 177535 | 39 of size 2 | true | true |
| parity | `L` | 0 | 154 | 94 | 177498 | 0 | 177592 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 154 | 94 | 177498 | 0 | 177592 | 47 of size 2 | true | true |
| parity | `L` | 0 | 155 | 78 | 177778 | 0 | 177856 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 155 | 78 | 177778 | 0 | 177856 | 39 of size 2 | true | true |
| parity | `L` | 0 | 156 | 110 | 177712 | 0 | 177822 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 156 | 110 | 177712 | 0 | 177822 | 55 of size 2 | true | true |
| parity | `L` | 0 | 157 | 62 | 176887 | 0 | 176949 | 31 of size 2 | true | true |
| parity | `M`, `H` | 1 | 157 | 62 | 176887 | 0 | 176949 | 31 of size 2 | true | true |
| parity | `L` | 0 | 158 | 94 | 177863 | 0 | 177957 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 158 | 94 | 177863 | 0 | 177957 | 47 of size 2 | true | true |
| parity | `L` | 0 | 159 | 78 | 177006 | 0 | 177084 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 159 | 78 | 177006 | 0 | 177084 | 39 of size 2 | true | true |
| parity | `L` | 0 | 160 | 150 | 176835 | 0 | 176985 | 75 of size 2 | true | true |
| parity | `M`, `H` | 1 | 160 | 150 | 176835 | 0 | 176985 | 75 of size 2 | true | true |
| parity | `L` | 0 | 161 | 86 | 177600 | 0 | 177686 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 161 | 86 | 177600 | 0 | 177686 | 43 of size 2 | true | true |
| parity | `L` | 0 | 162 | 86 | 177477 | 0 | 177563 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 162 | 86 | 177477 | 0 | 177563 | 43 of size 2 | true | true |
| parity | `L` | 0 | 163 | 86 | 177819 | 0 | 177905 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 163 | 86 | 177819 | 0 | 177905 | 43 of size 2 | true | true |
| parity | `L` | 0 | 164 | 70 | 177349 | 0 | 177419 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 164 | 70 | 177349 | 0 | 177419 | 35 of size 2 | true | true |
| parity | `L` | 0 | 165 | 102 | 177422 | 0 | 177524 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 165 | 102 | 177422 | 0 | 177524 | 51 of size 2 | true | true |
| parity | `L` | 0 | 166 | 86 | 177683 | 0 | 177769 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 166 | 86 | 177683 | 0 | 177769 | 43 of size 2 | true | true |
| parity | `L` | 0 | 167 | 86 | 177192 | 0 | 177278 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 167 | 86 | 177192 | 0 | 177278 | 43 of size 2 | true | true |
| parity | `L` | 0 | 168 | 78 | 178109 | 0 | 178187 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 168 | 78 | 178109 | 0 | 178187 | 39 of size 2 | true | true |
| parity | `L` | 0 | 169 | 94 | 176899 | 0 | 176993 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 169 | 94 | 176899 | 0 | 176993 | 47 of size 2 | true | true |
| parity | `L` | 0 | 170 | 94 | 177481 | 0 | 177575 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 170 | 94 | 177481 | 0 | 177575 | 47 of size 2 | true | true |
| parity | `L` | 0 | 171 | 78 | 177073 | 0 | 177151 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 171 | 78 | 177073 | 0 | 177151 | 39 of size 2 | true | true |
| parity | `L` | 0 | 172 | 78 | 176934 | 0 | 177012 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 172 | 78 | 176934 | 0 | 177012 | 39 of size 2 | true | true |
| parity | `L` | 0 | 173 | 94 | 177703 | 0 | 177797 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 173 | 94 | 177703 | 0 | 177797 | 47 of size 2 | true | true |
| parity | `L` | 0 | 174 | 78 | 177304 | 0 | 177382 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 174 | 78 | 177304 | 0 | 177382 | 39 of size 2 | true | true |
| parity | `L` | 0 | 175 | 94 | 177316 | 0 | 177410 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 175 | 94 | 177316 | 0 | 177410 | 47 of size 2 | true | true |
| parity | `L` | 0 | 176 | 86 | 177281 | 0 | 177367 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 176 | 86 | 177281 | 0 | 177367 | 43 of size 2 | true | true |
| parity | `L` | 0 | 177 | 102 | 177410 | 0 | 177512 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 177 | 102 | 177410 | 0 | 177512 | 51 of size 2 | true | true |
| parity | `L` | 0 | 178 | 102 | 176926 | 0 | 177028 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 178 | 102 | 176926 | 0 | 177028 | 51 of size 2 | true | true |
| parity | `L` | 0 | 179 | 86 | 178061 | 0 | 178147 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 179 | 86 | 178061 | 0 | 178147 | 43 of size 2 | true | true |
| parity | `L` | 0 | 180 | 86 | 177541 | 0 | 177627 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 180 | 86 | 177541 | 0 | 177627 | 43 of size 2 | true | true |
| parity | `L` | 0 | 181 | 166 | 176709 | 0 | 176875 | 83 of size 2 | true | true |
| parity | `M`, `H` | 1 | 181 | 166 | 176709 | 0 | 176875 | 83 of size 2 | true | true |
| parity | `L` | 0 | 182 | 86 | 177164 | 0 | 177250 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 182 | 86 | 177164 | 0 | 177250 | 43 of size 2 | true | true |
| parity | `L` | 0 | 183 | 102 | 177360 | 0 | 177462 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 183 | 102 | 177360 | 0 | 177462 | 51 of size 2 | true | true |
| parity | `L` | 0 | 184 | 94 | 177813 | 0 | 177907 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 184 | 94 | 177813 | 0 | 177907 | 47 of size 2 | true | true |
| parity | `L` | 0 | 185 | 94 | 177355 | 0 | 177449 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 185 | 94 | 177355 | 0 | 177449 | 47 of size 2 | true | true |
| parity | `L` | 0 | 186 | 94 | 176846 | 0 | 176940 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 186 | 94 | 176846 | 0 | 176940 | 47 of size 2 | true | true |
| parity | `L` | 0 | 187 | 94 | 177231 | 0 | 177325 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 187 | 94 | 177231 | 0 | 177325 | 47 of size 2 | true | true |
| parity | `L` | 0 | 188 | 78 | 177364 | 0 | 177442 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 188 | 78 | 177364 | 0 | 177442 | 39 of size 2 | true | true |
| parity | `L` | 0 | 189 | 110 | 177196 | 0 | 177306 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 189 | 110 | 177196 | 0 | 177306 | 55 of size 2 | true | true |
| parity | `L` | 0 | 190 | 94 | 177550 | 0 | 177644 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 190 | 94 | 177550 | 0 | 177644 | 47 of size 2 | true | true |
| parity | `L` | 0 | 191 | 94 | 177312 | 0 | 177406 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 191 | 94 | 177312 | 0 | 177406 | 47 of size 2 | true | true |
| parity | `L` | 0 | 192 | 102 | 177640 | 0 | 177742 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 192 | 102 | 177640 | 0 | 177742 | 51 of size 2 | true | true |
| parity | `L` | 0 | 193 | 70 | 177405 | 0 | 177475 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 193 | 70 | 177405 | 0 | 177475 | 35 of size 2 | true | true |
| parity | `L` | 0 | 194 | 86 | 177583 | 0 | 177669 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 194 | 86 | 177583 | 0 | 177669 | 43 of size 2 | true | true |
| parity | `L` | 0 | 195 | 598 | 177617 | 0 | 178215 | 299 of size 2 | true | true |
| parity | `M`, `H` | 1 | 195 | 598 | 177617 | 0 | 178215 | 299 of size 2 | true | true |
| parity | `L` | 0 | 196 | 86 | 176529 | 0 | 176615 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 196 | 86 | 176529 | 0 | 176615 | 43 of size 2 | true | true |
| parity | `L` | 0 | 197 | 214 | 177949 | 0 | 178163 | 107 of size 2 | true | true |
| parity | `M`, `H` | 1 | 197 | 214 | 177949 | 0 | 178163 | 107 of size 2 | true | true |
| parity | `L` | 0 | 198 | 86 | 177264 | 0 | 177350 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 198 | 86 | 177264 | 0 | 177350 | 43 of size 2 | true | true |
| parity | `L` | 0 | 199 | 86 | 177438 | 0 | 177524 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 199 | 86 | 177438 | 0 | 177524 | 43 of size 2 | true | true |
| parity | `L` | 0 | 200 | 94 | 176942 | 0 | 177036 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 200 | 94 | 176942 | 0 | 177036 | 47 of size 2 | true | true |
| parity | `L` | 0 | 201 | 78 | 177940 | 0 | 178018 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 201 | 78 | 177940 | 0 | 178018 | 39 of size 2 | true | true |
| parity | `L` | 0 | 202 | 94 | 176483 | 0 | 176577 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 202 | 94 | 176483 | 0 | 176577 | 47 of size 2 | true | true |
| parity | `L` | 0 | 203 | 270 | 177990 | 0 | 178260 | 135 of size 2 | true | true |
| parity | `M`, `H` | 1 | 203 | 270 | 177990 | 0 | 178260 | 135 of size 2 | true | true |
| parity | `L` | 0 | 204 | 94 | 177331 | 0 | 177425 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 204 | 94 | 177331 | 0 | 177425 | 47 of size 2 | true | true |
| parity | `L` | 0 | 205 | 78 | 177998 | 0 | 178076 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 205 | 78 | 177998 | 0 | 178076 | 39 of size 2 | true | true |
| parity | `L` | 0 | 206 | 78 | 177101 | 0 | 177179 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 206 | 78 | 177101 | 0 | 177179 | 39 of size 2 | true | true |
| parity | `L` | 0 | 207 | 94 | 176938 | 0 | 177032 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 207 | 94 | 176938 | 0 | 177032 | 47 of size 2 | true | true |
| parity | `L` | 0 | 208 | 102 | 177189 | 0 | 177291 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 208 | 102 | 177189 | 0 | 177291 | 51 of size 2 | true | true |
| parity | `L` | 0 | 209 | 86 | 177767 | 0 | 177853 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 209 | 86 | 177767 | 0 | 177853 | 43 of size 2 | true | true |
| parity | `L` | 0 | 210 | 102 | 177242 | 0 | 177344 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 210 | 102 | 177242 | 0 | 177344 | 51 of size 2 | true | true |
| parity | `L` | 0 | 211 | 86 | 177325 | 0 | 177411 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 211 | 86 | 177325 | 0 | 177411 | 43 of size 2 | true | true |
| parity | `L` | 0 | 212 | 102 | 177217 | 0 | 177319 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 212 | 102 | 177217 | 0 | 177319 | 51 of size 2 | true | true |
| parity | `L` | 0 | 213 | 86 | 177211 | 0 | 177297 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 213 | 86 | 177211 | 0 | 177297 | 43 of size 2 | true | true |
| parity | `L` | 0 | 214 | 86 | 176720 | 0 | 176806 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 214 | 86 | 176720 | 0 | 176806 | 43 of size 2 | true | true |
| parity | `L` | 0 | 215 | 102 | 177194 | 0 | 177296 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 215 | 102 | 177194 | 0 | 177296 | 51 of size 2 | true | true |
| parity | `L` | 0 | 216 | 110 | 176861 | 0 | 176971 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 216 | 110 | 176861 | 0 | 176971 | 55 of size 2 | true | true |
| parity | `L` | 0 | 217 | 78 | 178072 | 0 | 178150 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 217 | 78 | 178072 | 0 | 178150 | 39 of size 2 | true | true |
| parity | `L` | 0 | 218 | 94 | 177417 | 0 | 177511 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 218 | 94 | 177417 | 0 | 177511 | 47 of size 2 | true | true |
| parity | `L` | 0 | 219 | 94 | 177281 | 0 | 177375 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 219 | 94 | 177281 | 0 | 177375 | 47 of size 2 | true | true |
| parity | `L` | 0 | 220 | 94 | 177652 | 0 | 177746 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 220 | 94 | 177652 | 0 | 177746 | 47 of size 2 | true | true |
| parity | `L` | 0 | 221 | 94 | 177392 | 0 | 177486 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 221 | 94 | 177392 | 0 | 177486 | 47 of size 2 | true | true |
| parity | `L` | 0 | 222 | 158 | 177408 | 0 | 177566 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 222 | 158 | 177408 | 0 | 177566 | 79 of size 2 | true | true |
| parity | `L` | 0 | 223 | 94 | 176408 | 0 | 176502 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 223 | 94 | 176408 | 0 | 176502 | 47 of size 2 | true | true |
| parity | `L` | 0 | 224 | 70 | 177079 | 0 | 177149 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 224 | 70 | 177079 | 0 | 177149 | 35 of size 2 | true | true |
| parity | `L` | 0 | 225 | 118 | 177547 | 0 | 177665 | 59 of size 2 | true | true |
| parity | `M`, `H` | 1 | 225 | 118 | 177547 | 0 | 177665 | 59 of size 2 | true | true |
| parity | `L` | 0 | 226 | 86 | 177837 | 0 | 177923 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 226 | 86 | 177837 | 0 | 177923 | 43 of size 2 | true | true |
| parity | `L` | 0 | 227 | 230 | 176937 | 0 | 177167 | 115 of size 2 | true | true |
| parity | `M`, `H` | 1 | 227 | 230 | 176937 | 0 | 177167 | 115 of size 2 | true | true |
| parity | `L` | 0 | 228 | 86 | 177722 | 0 | 177808 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 228 | 86 | 177722 | 0 | 177808 | 43 of size 2 | true | true |
| parity | `L` | 0 | 229 | 102 | 176987 | 0 | 177089 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 229 | 102 | 176987 | 0 | 177089 | 51 of size 2 | true | true |
| parity | `L` | 0 | 230 | 86 | 177285 | 0 | 177371 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 230 | 86 | 177285 | 0 | 177371 | 43 of size 2 | true | true |
| parity | `L` | 0 | 231 | 102 | 176962 | 0 | 177064 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 231 | 102 | 176962 | 0 | 177064 | 51 of size 2 | true | true |
| parity | `L` | 0 | 232 | 94 | 177498 | 0 | 177592 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 232 | 94 | 177498 | 0 | 177592 | 47 of size 2 | true | true |
| parity | `L` | 0 | 233 | 94 | 177223 | 0 | 177317 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 233 | 94 | 177223 | 0 | 177317 | 47 of size 2 | true | true |
| parity | `L` | 0 | 234 | 158 | 177086 | 0 | 177244 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 234 | 158 | 177086 | 0 | 177244 | 79 of size 2 | true | true |
| parity | `L` | 0 | 235 | 94 | 177122 | 0 | 177216 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 235 | 94 | 177122 | 0 | 177216 | 47 of size 2 | true | true |
| parity | `L` | 0 | 236 | 94 | 177397 | 0 | 177491 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 236 | 94 | 177397 | 0 | 177491 | 47 of size 2 | true | true |
| parity | `L` | 0 | 237 | 222 | 177571 | 0 | 177793 | 111 of size 2 | true | true |
| parity | `M`, `H` | 1 | 237 | 222 | 177571 | 0 | 177793 | 111 of size 2 | true | true |
| parity | `L` | 0 | 238 | 110 | 177064 | 0 | 177174 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 238 | 110 | 177064 | 0 | 177174 | 55 of size 2 | true | true |
| parity | `L` | 0 | 239 | 590 | 178038 | 0 | 178628 | 295 of size 2 | true | true |
| parity | `M`, `H` | 1 | 239 | 590 | 178038 | 0 | 178628 | 295 of size 2 | true | true |
| parity | `L` | 0 | 240 | 86 | 176765 | 0 | 176851 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 240 | 86 | 176765 | 0 | 176851 | 43 of size 2 | true | true |
| parity | `L` | 0 | 241 | 86 | 177723 | 0 | 177809 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 241 | 86 | 177723 | 0 | 177809 | 43 of size 2 | true | true |
| parity | `L` | 0 | 242 | 86 | 176920 | 0 | 177006 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 242 | 86 | 176920 | 0 | 177006 | 43 of size 2 | true | true |
| parity | `L` | 0 | 243 | 86 | 176793 | 0 | 176879 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 243 | 86 | 176793 | 0 | 176879 | 43 of size 2 | true | true |
| parity | `L` | 0 | 244 | 86 | 177566 | 0 | 177652 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 244 | 86 | 177566 | 0 | 177652 | 43 of size 2 | true | true |
| parity | `L` | 0 | 245 | 86 | 176722 | 0 | 176808 | 43 of size 2 | true | true |
| parity | `M`, `H` | 1 | 245 | 86 | 176722 | 0 | 176808 | 43 of size 2 | true | true |
| parity | `L` | 0 | 246 | 102 | 177350 | 0 | 177452 | 51 of size 2 | true | true |
| parity | `M`, `H` | 1 | 246 | 102 | 177350 | 0 | 177452 | 51 of size 2 | true | true |
| parity | `L` | 0 | 247 | 70 | 177094 | 0 | 177164 | 35 of size 2 | true | true |
| parity | `M`, `H` | 1 | 247 | 70 | 177094 | 0 | 177164 | 35 of size 2 | true | true |
| parity | `L` | 0 | 248 | 62 | 177112 | 0 | 177174 | 31 of size 2 | true | true |
| parity | `M`, `H` | 1 | 248 | 62 | 177112 | 0 | 177174 | 31 of size 2 | true | true |
| parity | `L` | 0 | 249 | 110 | 177608 | 0 | 177718 | 55 of size 2 | true | true |
| parity | `M`, `H` | 1 | 249 | 110 | 177608 | 0 | 177718 | 55 of size 2 | true | true |
| parity | `L` | 0 | 250 | 78 | 177311 | 0 | 177389 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 250 | 78 | 177311 | 0 | 177389 | 39 of size 2 | true | true |
| parity | `L` | 0 | 251 | 94 | 176386 | 0 | 176480 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 251 | 94 | 176386 | 0 | 176480 | 47 of size 2 | true | true |
| parity | `L` | 0 | 252 | 78 | 177553 | 0 | 177631 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 252 | 78 | 177553 | 0 | 177631 | 39 of size 2 | true | true |
| parity | `L` | 0 | 253 | 94 | 177527 | 0 | 177621 | 47 of size 2 | true | true |
| parity | `M`, `H` | 1 | 253 | 94 | 177527 | 0 | 177621 | 47 of size 2 | true | true |
| parity | `L` | 0 | 254 | 78 | 177080 | 0 | 177158 | 39 of size 2 | true | true |
| parity | `M`, `H` | 1 | 254 | 78 | 177080 | 0 | 177158 | 39 of size 2 | true | true |
| parity | `L` | 0 | 255 | 158 | 177579 | 0 | 177737 | 79 of size 2 | true | true |
| parity | `M`, `H` | 1 | 255 | 158 | 177579 | 0 | 177737 | 79 of size 2 | true | true |
| plain | plain (legacy) | 0 | 0 | 72 | 28775 | 0 | 28847 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 1 | 56 | 351665 | 0 | 351721 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 2 | 32 | 13083 | 0 | 13115 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 3 | 64 | 148746 | 0 | 148810 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 4 | 64 | 32496 | 0 | 32560 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 5 | 96 | 13013 | 0 | 13109 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 6 | 40 | 2035 | 0 | 2075 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 7 | 88 | 711 | 0 | 799 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 8 | 72 | 28280 | 0 | 28352 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 9 | 24 | 1501 | 0 | 1525 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 10 | 80 | 12910 | 0 | 12990 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 11 | 48 | 32362 | 0 | 32410 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 12 | 64 | 154941 | 0 | 155005 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 13 | 32 | 14816 | 0 | 14848 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 14 | 88 | 11205 | 0 | 11293 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 15 | 104 | 28997 | 0 | 29101 | 52 of size 2 | true | true |
| plain | plain (legacy) | 0 | 16 | 32 | 337319 | 0 | 337351 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 17 | 176 | 163982 | 0 | 164158 | 88 of size 2 | true | true |
| plain | plain (legacy) | 0 | 18 | 40 | 146580 | 0 | 146620 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 19 | 40 | 78009 | 0 | 78049 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 20 | 24 | 10802 | 0 | 10826 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 21 | 24 | 4443 | 0 | 4467 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 22 | 48 | 20618 | 0 | 20666 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 23 | 128 | 9935 | 0 | 10063 | 64 of size 2 | true | true |
| plain | plain (legacy) | 0 | 24 | 48 | 65455 | 0 | 65503 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 25 | 128 | 2689233 | 0 | 2689361 | 64 of size 2 | true | true |
| plain | plain (legacy) | 0 | 26 | 40 | 26049 | 0 | 26089 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 27 | 72 | 54174 | 0 | 54246 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 28 | 40 | 13879 | 0 | 13919 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 29 | 72 | 28299 | 0 | 28371 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 30 | 48 | 28482 | 0 | 28530 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 31 | 64 | 1423 | 0 | 1487 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 32 | 88 | 352165 | 0 | 352253 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 33 | 24 | 680269 | 0 | 680293 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 34 | 48 | 4211 | 0 | 4259 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 35 | 64 | 319548 | 0 | 319612 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 36 | 32 | 64609 | 0 | 64641 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 37 | 48 | 138880 | 0 | 138928 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 38 | 40 | 4207 | 0 | 4247 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 39 | 40 | 363421 | 0 | 363461 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 40 | 152 | 1426 | 0 | 1578 | 76 of size 2 | true | true |
| plain | plain (legacy) | 0 | 41 | 632 | 24670 | 0 | 25302 | 316 of size 2 | true | true |
| plain | plain (legacy) | 0 | 42 | 64 | 513 | 0 | 577 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 43 | 80 | 14864 | 0 | 14944 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 44 | 96 | 63186 | 0 | 63282 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 45 | 112 | 28028 | 0 | 28140 | 56 of size 2 | true | true |
| plain | plain (legacy) | 0 | 46 | 56 | 137456 | 0 | 137512 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 47 | 88 | 63598 | 0 | 63686 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 48 | 48 | 4420 | 0 | 4468 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 49 | 48 | 401047 | 0 | 401095 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 50 | 56 | 75051 | 0 | 75107 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 51 | 584 | 182996 | 0 | 183580 | 292 of size 2 | true | true |
| plain | plain (legacy) | 0 | 52 | 2104 | 24671 | 0 | 26775 | 1052 of size 2 | true | true |
| plain | plain (legacy) | 0 | 53 | 72 | 71197 | 0 | 71269 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 54 | 112 | 60591 | 0 | 60703 | 56 of size 2 | true | true |
| plain | plain (legacy) | 0 | 55 | 48 | 4426 | 0 | 4474 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 56 | 32 | 3896 | 0 | 3928 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 57 | 32 | 63701 | 0 | 63733 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 58 | 56 | 2082 | 0 | 2138 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 59 | 40 | 26134 | 0 | 26174 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 60 | 40 | 6117 | 0 | 6157 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 61 | 24 | 72933 | 0 | 72957 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 62 | 112 | 232 | 0 | 344 | 56 of size 2 | true | true |
| plain | plain (legacy) | 0 | 63 | 48 | 4228 | 0 | 4276 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 64 | 32 | 327057 | 0 | 327089 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 65 | 608 | 4185 | 0 | 4793 | 304 of size 2 | true | true |
| plain | plain (legacy) | 0 | 66 | 104 | 184691 | 0 | 184795 | 52 of size 2 | true | true |
| plain | plain (legacy) | 0 | 67 | 24 | 72329 | 0 | 72353 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 68 | 40 | 71354 | 0 | 71394 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 69 | 24 | 667 | 0 | 691 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 70 | 544 | 3812 | 0 | 4356 | 272 of size 2 | true | true |
| plain | plain (legacy) | 0 | 71 | 96 | 1787 | 0 | 1883 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 72 | 32 | 1708 | 0 | 1740 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 73 | 64 | 4532 | 0 | 4596 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 74 | 120 | 37048 | 0 | 37168 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 75 | 40 | 75462 | 0 | 75502 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 76 | 40 | 64338 | 0 | 64378 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 77 | 24 | 4670 | 0 | 4694 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 78 | 48 | 170624 | 0 | 170672 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 79 | 80 | 11505 | 0 | 11585 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 80 | 40 | 5016 | 0 | 5056 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 81 | 72 | 60763 | 0 | 60835 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 82 | 32 | 78543 | 0 | 78575 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 83 | 48 | 27984 | 0 | 28032 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 84 | 112 | 26664 | 0 | 26776 | 56 of size 2 | true | true |
| plain | plain (legacy) | 0 | 85 | 64 | 9121 | 0 | 9185 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 86 | 24 | 1415425 | 0 | 1415449 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 87 | 56 | 22129 | 0 | 22185 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 88 | 24 | 132228 | 0 | 132252 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 89 | 56 | 9632 | 0 | 9688 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 90 | 32 | 63043 | 0 | 63075 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 91 | 80 | 4765 | 0 | 4845 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 92 | 96 | 163772 | 0 | 163868 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 93 | 80 | 12094 | 0 | 12174 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 94 | 24 | 313985 | 0 | 314009 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 95 | 56 | 29911 | 0 | 29967 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 96 | 32 | 23320 | 0 | 23352 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 97 | 80 | 59664 | 0 | 59744 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 98 | 552 | 11672 | 0 | 12224 | 276 of size 2 | true | true |
| plain | plain (legacy) | 0 | 99 | 552 | 28272 | 0 | 28824 | 276 of size 2 | true | true |
| plain | plain (legacy) | 0 | 100 | 24 | 32676 | 0 | 32700 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 101 | 88 | 1764 | 0 | 1852 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 102 | 48 | 56783 | 0 | 56831 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 103 | 96 | 4729 | 0 | 4825 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 104 | 32 | 31943 | 0 | 31975 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 105 | 48 | 9783 | 0 | 9831 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 106 | 24 | 10486 | 0 | 10510 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 107 | 24 | 148034 | 0 | 148058 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 108 | 24 | 146297 | 0 | 146321 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 109 | 88 | 62912 | 0 | 63000 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 110 | 32 | 336865 | 0 | 336897 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 111 | 48 | 2853322 | 0 | 2853370 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 112 | 40 | 240 | 0 | 280 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 113 | 24 | 470 | 0 | 494 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 114 | 32 | 5492 | 0 | 5524 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 115 | 96 | 12350 | 0 | 12446 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 116 | 32 | 12892 | 0 | 12924 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 117 | 32 | 31894 | 0 | 31926 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 118 | 40 | 28123 | 0 | 28163 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 119 | 24 | 56820 | 0 | 56844 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 120 | 56 | 1402 | 0 | 1458 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 121 | 680 | 29312 | 0 | 29992 | 340 of size 2 | true | true |
| plain | plain (legacy) | 0 | 122 | 32 | 24922 | 0 | 24954 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 123 | 128 | 10609 | 0 | 10737 | 64 of size 2 | true | true |
| plain | plain (legacy) | 0 | 124 | 48 | 373650 | 0 | 373698 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 125 | 80 | 197038 | 0 | 197118 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 126 | 40 | 748055 | 0 | 748095 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 127 | 152 | 13430 | 0 | 13582 | 76 of size 2 | true | true |
| plain | plain (legacy) | 0 | 128 | 48 | 27103 | 0 | 27151 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 129 | 48 | 5577637 | 0 | 5577685 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 130 | 40 | 11257 | 0 | 11297 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 131 | 56 | 147634 | 0 | 147690 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 132 | 120 | 28533 | 0 | 28653 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 133 | 72 | 318257 | 0 | 318329 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 134 | 32 | 63887 | 0 | 63919 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 135 | 32 | 22409 | 0 | 22441 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 136 | 32 | 24432 | 0 | 24464 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 137 | 96 | 69055 | 0 | 69151 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 138 | 40 | 9787 | 0 | 9827 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 139 | 24 | 28571 | 0 | 28595 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 140 | 104 | 4208 | 0 | 4312 | 52 of size 2 | true | true |
| plain | plain (legacy) | 0 | 141 | 24 | 12908 | 0 | 12932 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 142 | 8224 | 9866 | 0 | 18090 | 4112 of size 2 | true | true |
| plain | plain (legacy) | 0 | 143 | 96 | 23768 | 0 | 23864 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 144 | 24 | 66524 | 0 | 66548 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 145 | 24 | 32850 | 0 | 32874 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 146 | 96 | 23838 | 0 | 23934 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 147 | 48 | 373096 | 0 | 373144 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 148 | 32 | 68777 | 0 | 68809 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 149 | 48 | 31538 | 0 | 31586 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 150 | 24 | 4830 | 0 | 4854 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 151 | 24 | 84426 | 0 | 84450 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 152 | 56 | 217 | 0 | 273 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 153 | 131096 | 30264 | 0 | 161360 | 65548 of size 2 | true | true |
| plain | plain (legacy) | 0 | 154 | 144 | 106 | 0 | 250 | 72 of size 2 | true | true |
| plain | plain (legacy) | 0 | 155 | 96 | 13881 | 0 | 13977 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 156 | 64 | 81573 | 0 | 81637 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 157 | 80 | 150330 | 0 | 150410 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 158 | 72 | 4037 | 0 | 4109 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 159 | 40 | 9186 | 0 | 9226 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 160 | 32 | 11353 | 0 | 11385 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 161 | 48 | 28747 | 0 | 28795 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 162 | 24 | 5012 | 0 | 5036 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 163 | 88 | 12582 | 0 | 12670 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 164 | 24 | 84876 | 0 | 84900 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 165 | 536 | 153079 | 0 | 153615 | 268 of size 2 | true | true |
| plain | plain (legacy) | 0 | 166 | 32 | 3965 | 0 | 3997 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 167 | 48 | 11728 | 0 | 11776 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 168 | 48 | 1481 | 0 | 1529 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 169 | 64 | 28056 | 0 | 28120 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 170 | 24 | 25429 | 0 | 25453 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 171 | 120 | 13230 | 0 | 13350 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 172 | 40 | 77547 | 0 | 77587 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 173 | 72 | 31979 | 0 | 32051 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 174 | 32 | 164284 | 0 | 164316 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 175 | 48 | 1669 | 0 | 1717 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 176 | 40 | 21410 | 0 | 21450 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 177 | 88 | 64139 | 0 | 64227 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 178 | 48 | 9038 | 0 | 9086 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 179 | 80 | 28681 | 0 | 28761 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 180 | 32 | 148101 | 0 | 148133 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 181 | 128 | 13097 | 0 | 13225 | 64 of size 2 | true | true |
| plain | plain (legacy) | 0 | 182 | 56 | 362173 | 0 | 362229 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 183 | 104 | 31760 | 0 | 31864 | 52 of size 2 | true | true |
| plain | plain (legacy) | 0 | 184 | 72 | 26855 | 0 | 26927 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 185 | 24 | 9782 | 0 | 9806 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 186 | 64 | 241 | 0 | 305 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 187 | 32 | 4311 | 0 | 4343 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 188 | 64 | 745579 | 0 | 745643 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 189 | 96 | 312264 | 0 | 312360 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 190 | 72 | 69149 | 0 | 69221 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 191 | 24 | 646171 | 0 | 646195 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 192 | 56 | 57046 | 0 | 57102 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 193 | 2152 | 27993 | 2 | 30143 | 1076 of size 2 | true | true |
| plain | plain (legacy) | 0 | 194 | 32 | 30229 | 0 | 30261 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 195 | 32 | 11205 | 0 | 11237 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 196 | 48 | 11421 | 0 | 11469 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 197 | 48 | 4376 | 0 | 4424 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 198 | 40 | 25042 | 0 | 25082 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 199 | 24 | 9748 | 0 | 9772 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 200 | 40 | 9559 | 0 | 9599 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 201 | 152 | 680260 | 0 | 680412 | 76 of size 2 | true | true |
| plain | plain (legacy) | 0 | 202 | 64 | 148218 | 0 | 148282 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 203 | 96 | 325664 | 0 | 325760 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 204 | 32 | 11342 | 0 | 11374 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 205 | 64 | 29063 | 0 | 29127 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 206 | 72 | 773653 | 0 | 773725 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 207 | 120 | 60176 | 0 | 60296 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 208 | 48 | 3846 | 0 | 3894 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 209 | 96 | 54113 | 0 | 54209 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 210 | 40 | 78277 | 0 | 78317 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 211 | 40 | 773536 | 0 | 773576 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 212 | 552 | 903 | 0 | 1455 | 276 of size 2 | true | true |
| plain | plain (legacy) | 0 | 213 | 40 | 230 | 0 | 270 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 214 | 48 | 2119 | 0 | 2167 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 215 | 160 | 587 | 0 | 747 | 80 of size 2 | true | true |
| plain | plain (legacy) | 0 | 216 | 48 | 163583 | 0 | 163631 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 217 | 128 | 13674 | 0 | 13802 | 64 of size 2 | true | true |
| plain | plain (legacy) | 0 | 218 | 24 | 70913 | 0 | 70937 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 219 | 24 | 183049 | 0 | 183073 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 220 | 40 | 148151 | 0 | 148191 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 221 | 40 | 10557 | 0 | 10597 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 222 | 32 | 11377 | 0 | 11409 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 223 | 176 | 33377 | 0 | 33553 | 88 of size 2 | true | true |
| plain | plain (legacy) | 0 | 224 | 24 | 4486 | 0 | 4510 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 225 | 120 | 12532 | 0 | 12652 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 226 | 64 | 72473 | 0 | 72537 | 32 of size 2 | true | true |
| plain | plain (legacy) | 0 | 227 | 80 | 5293 | 0 | 5373 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 228 | 32 | 170071 | 0 | 170103 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 229 | 48 | 11713 | 0 | 11761 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 230 | 120 | 320148 | 0 | 320268 | 60 of size 2 | true | true |
| plain | plain (legacy) | 0 | 231 | 131224 | 524 | 0 | 131748 | 65612 of size 2 | true | true |
| plain | plain (legacy) | 0 | 232 | 40 | 4949 | 0 | 4989 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 233 | 72 | 1484 | 0 | 1556 | 36 of size 2 | true | true |
| plain | plain (legacy) | 0 | 234 | 32 | 68720 | 0 | 68752 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 235 | 80 | 32512 | 0 | 32592 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 236 | 48 | 36219 | 0 | 36267 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 237 | 96 | 13255 | 0 | 13351 | 48 of size 2 | true | true |
| plain | plain (legacy) | 0 | 238 | 88 | 68453 | 0 | 68541 | 44 of size 2 | true | true |
| plain | plain (legacy) | 0 | 239 | 56 | 26488 | 0 | 26544 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 240 | 624 | 320304 | 0 | 320928 | 312 of size 2 | true | true |
| plain | plain (legacy) | 0 | 241 | 48 | 23402 | 0 | 23450 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 242 | 40 | 163941 | 0 | 163981 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 243 | 24 | 326425 | 0 | 326449 | 12 of size 2 | true | true |
| plain | plain (legacy) | 0 | 244 | 56 | 13470 | 0 | 13526 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 245 | 2088 | 536 | 0 | 2624 | 1044 of size 2 | true | true |
| plain | plain (legacy) | 0 | 246 | 32 | 29317 | 0 | 29349 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 247 | 32 | 60071 | 0 | 60103 | 16 of size 2 | true | true |
| plain | plain (legacy) | 0 | 248 | 112 | 64061 | 0 | 64173 | 56 of size 2 | true | true |
| plain | plain (legacy) | 0 | 249 | 80 | 33983 | 0 | 34063 | 40 of size 2 | true | true |
| plain | plain (legacy) | 0 | 250 | 1080 | 30683 | 0 | 31763 | 540 of size 2 | true | true |
| plain | plain (legacy) | 0 | 251 | 40 | 12065 | 0 | 12105 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 252 | 56 | 313100 | 0 | 313156 | 28 of size 2 | true | true |
| plain | plain (legacy) | 0 | 253 | 40 | 3946 | 0 | 3986 | 20 of size 2 | true | true |
| plain | plain (legacy) | 0 | 254 | 48 | 653510 | 0 | 653558 | 24 of size 2 | true | true |
| plain | plain (legacy) | 0 | 255 | 80 | 10389 | 0 | 10469 | 40 of size 2 | true | true |

**Negative controls**

Each column breaks one part of a criterion; the count must change. `WITHOUT POWER` marks a control that did not change it.

| Code | `t` | Member | `T` 88 → 87 | `T` 88 → 86 | Own reads counted | Key of member `n ⊕ 1` | Most frequent shift left out | Partner `y ⊕ 1` |
|---|---|---|---|---|---|---|---|---|
| parity | 0 | 0 | 177487 → 177487, WITHOUT POWER (0 odd values) | 177487 → 636883 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 0 | 177487 → 177487, WITHOUT POWER (0 odd values) | 177487 → 636883 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 1 | 177512 → 177512, WITHOUT POWER (0 odd values) | 177512 → 636453 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 1 | 177512 → 177512, WITHOUT POWER (0 odd values) | 177512 → 636453 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 2 | 177409 → 177409, WITHOUT POWER (0 odd values) | 177409 → 637171 | 102 → 102, WITHOUT POWER | 598 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 2 | 177409 → 177409, WITHOUT POWER (0 odd values) | 177409 → 637171 | 102 → 102, WITHOUT POWER | 598 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 3 | 177772 → 177772, WITHOUT POWER (0 odd values) | 177772 → 636966 | 598 → 598, WITHOUT POWER | 102 IDs, 0 shared | (3, 0): 598 → 342 | not closed |
| parity | 1 | 3 | 177772 → 177772, WITHOUT POWER (0 odd values) | 177772 → 636966 | 598 → 598, WITHOUT POWER | 102 IDs, 0 shared | (3, 0): 598 → 342 | not closed |
| parity | 0 | 4 | 177450 → 177450, WITHOUT POWER (0 odd values) | 177450 → 636101 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 4 | 177450 → 177450, WITHOUT POWER (0 odd values) | 177450 → 636101 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 5 | 177126 → 177126, WITHOUT POWER (0 odd values) | 177126 → 635333 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 5 | 177126 → 177126, WITHOUT POWER (0 odd values) | 177126 → 635333 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 6 | 177395 → 177395, WITHOUT POWER (0 odd values) | 177395 → 636354 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 6 | 177395 → 177395, WITHOUT POWER (0 odd values) | 177395 → 636354 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 7 | 176895 → 176895, WITHOUT POWER (0 odd values) | 176895 → 635317 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 7 | 176895 → 176895, WITHOUT POWER (0 odd values) | 176895 → 635317 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 8 | 177718 → 177718, WITHOUT POWER (0 odd values) | 177718 → 637172 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 8 | 177718 → 177718, WITHOUT POWER (0 odd values) | 177718 → 637172 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 9 | 176668 → 176668, WITHOUT POWER (0 odd values) | 176668 → 635661 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 9 | 176668 → 176668, WITHOUT POWER (0 odd values) | 176668 → 635661 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 10 | 177442 → 177442, WITHOUT POWER (0 odd values) | 177442 → 636783 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 10 | 177442 → 177442, WITHOUT POWER (0 odd values) | 177442 → 636783 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 11 | 176777 → 176777, WITHOUT POWER (0 odd values) | 176777 → 635872 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 11 | 176777 → 176777, WITHOUT POWER (0 odd values) | 176777 → 635872 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 12 | 177393 → 177393, WITHOUT POWER (0 odd values) | 177393 → 636050 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 12 | 177393 → 177393, WITHOUT POWER (0 odd values) | 177393 → 636050 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 13 | 177310 → 177310, WITHOUT POWER (0 odd values) | 177310 → 636735 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 13 | 177310 → 177310, WITHOUT POWER (0 odd values) | 177310 → 636735 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 14 | 177089 → 177089, WITHOUT POWER (0 odd values) | 177089 → 635656 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 14 | 177089 → 177089, WITHOUT POWER (0 odd values) | 177089 → 635656 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 15 | 177610 → 177610, WITHOUT POWER (0 odd values) | 177610 → 637689 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 15 | 177610 → 177610, WITHOUT POWER (0 odd values) | 177610 → 637689 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 16 | 176361 → 176361, WITHOUT POWER (0 odd values) | 176361 → 635267 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 16 | 176361 → 176361, WITHOUT POWER (0 odd values) | 176361 → 635267 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 17 | 177549 → 177549, WITHOUT POWER (0 odd values) | 177549 → 636969 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 17 | 177549 → 177549, WITHOUT POWER (0 odd values) | 177549 → 636969 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 18 | 177031 → 177031, WITHOUT POWER (0 odd values) | 177031 → 635672 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 70 → 66 | not closed |
| parity | 1 | 18 | 177031 → 177031, WITHOUT POWER (0 odd values) | 177031 → 635672 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 70 → 66 | not closed |
| parity | 0 | 19 | 176928 → 176928, WITHOUT POWER (0 odd values) | 176928 → 636810 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 19 | 176928 → 176928, WITHOUT POWER (0 odd values) | 176928 → 636810 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 20 | 177511 → 177511, WITHOUT POWER (0 odd values) | 177511 → 637526 | 134 → 134, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 134 → 102 | not closed |
| parity | 1 | 20 | 177511 → 177511, WITHOUT POWER (0 odd values) | 177511 → 637526 | 134 → 134, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 134 → 102 | not closed |
| parity | 0 | 21 | 177060 → 177060, WITHOUT POWER (0 odd values) | 177060 → 636088 | 102 → 102, WITHOUT POWER | 134 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 21 | 177060 → 177060, WITHOUT POWER (0 odd values) | 177060 → 636088 | 102 → 102, WITHOUT POWER | 134 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 22 | 177550 → 177550, WITHOUT POWER (0 odd values) | 177550 → 636451 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 70 → 66 | not closed |
| parity | 1 | 22 | 177550 → 177550, WITHOUT POWER (0 odd values) | 177550 → 636451 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 70 → 66 | not closed |
| parity | 0 | 23 | 176839 → 176839, WITHOUT POWER (0 odd values) | 176839 → 636706 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 23 | 176839 → 176839, WITHOUT POWER (0 odd values) | 176839 → 636706 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 24 | 177520 → 177520, WITHOUT POWER (0 odd values) | 177520 → 636672 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 24 | 177520 → 177520, WITHOUT POWER (0 odd values) | 177520 → 636672 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 25 | 177308 → 177308, WITHOUT POWER (0 odd values) | 177308 → 635563 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 25 | 177308 → 177308, WITHOUT POWER (0 odd values) | 177308 → 635563 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 26 | 177591 → 177591, WITHOUT POWER (0 odd values) | 177591 → 636423 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 26 | 177591 → 177591, WITHOUT POWER (0 odd values) | 177591 → 636423 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 27 | 176784 → 176784, WITHOUT POWER (0 odd values) | 176784 → 636413 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 27 | 176784 → 176784, WITHOUT POWER (0 odd values) | 176784 → 636413 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 28 | 177559 → 177559, WITHOUT POWER (0 odd values) | 177559 → 636884 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 28 | 177559 → 177559, WITHOUT POWER (0 odd values) | 177559 → 636884 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 29 | 177814 → 177814, WITHOUT POWER (0 odd values) | 177814 → 637064 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 29 | 177814 → 177814, WITHOUT POWER (0 odd values) | 177814 → 637064 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 30 | 176771 → 176771, WITHOUT POWER (0 odd values) | 176771 → 636007 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 30 | 176771 → 176771, WITHOUT POWER (0 odd values) | 176771 → 636007 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 31 | 177410 → 177410, WITHOUT POWER (0 odd values) | 177410 → 637536 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 31 | 177410 → 177410, WITHOUT POWER (0 odd values) | 177410 → 637536 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 32 | 178008 → 178008, WITHOUT POWER (0 odd values) | 178008 → 636316 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 32 | 178008 → 178008, WITHOUT POWER (0 odd values) | 178008 → 636316 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 33 | 177193 → 177193, WITHOUT POWER (0 odd values) | 177193 → 636133 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 33 | 177193 → 177193, WITHOUT POWER (0 odd values) | 177193 → 636133 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 34 | 177237 → 177237, WITHOUT POWER (0 odd values) | 177237 → 637014 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 34 | 177237 → 177237, WITHOUT POWER (0 odd values) | 177237 → 637014 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 35 | 177245 → 177245, WITHOUT POWER (0 odd values) | 177245 → 636152 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 35 | 177245 → 177245, WITHOUT POWER (0 odd values) | 177245 → 636152 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 36 | 176789 → 176789, WITHOUT POWER (0 odd values) | 176789 → 636107 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 36 | 176789 → 176789, WITHOUT POWER (0 odd values) | 176789 → 636107 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 37 | 177301 → 177301, WITHOUT POWER (0 odd values) | 177301 → 635898 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 37 | 177301 → 177301, WITHOUT POWER (0 odd values) | 177301 → 635898 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 38 | 176503 → 176503, WITHOUT POWER (0 odd values) | 176503 → 636505 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 38 | 176503 → 176503, WITHOUT POWER (0 odd values) | 176503 → 636505 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 39 | 177561 → 177561, WITHOUT POWER (0 odd values) | 177561 → 637197 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 70 → 66 | not closed |
| parity | 1 | 39 | 177561 → 177561, WITHOUT POWER (0 odd values) | 177561 → 637197 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 70 → 66 | not closed |
| parity | 0 | 40 | 176457 → 176457, WITHOUT POWER (0 odd values) | 176457 → 636431 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 40 | 176457 → 176457, WITHOUT POWER (0 odd values) | 176457 → 636431 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 41 | 177561 → 177561, WITHOUT POWER (0 odd values) | 177561 → 637283 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 41 | 177561 → 177561, WITHOUT POWER (0 odd values) | 177561 → 637283 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 42 | 177343 → 177343, WITHOUT POWER (0 odd values) | 177343 → 637010 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 42 | 177343 → 177343, WITHOUT POWER (0 odd values) | 177343 → 637010 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 43 | 177336 → 177336, WITHOUT POWER (0 odd values) | 177336 → 636372 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 43 | 177336 → 177336, WITHOUT POWER (0 odd values) | 177336 → 636372 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 44 | 177509 → 177509, WITHOUT POWER (0 odd values) | 177509 → 637156 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 44 | 177509 → 177509, WITHOUT POWER (0 odd values) | 177509 → 637156 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 45 | 177436 → 177436, WITHOUT POWER (0 odd values) | 177436 → 636615 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 45 | 177436 → 177436, WITHOUT POWER (0 odd values) | 177436 → 636615 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 46 | 178256 → 178256, WITHOUT POWER (0 odd values) | 178256 → 636211 | 94 → 94, WITHOUT POWER | 590 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 46 | 178256 → 178256, WITHOUT POWER (0 odd values) | 178256 → 636211 | 94 → 94, WITHOUT POWER | 590 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 47 | 177132 → 177132, WITHOUT POWER (0 odd values) | 177132 → 635965 | 590 → 590, WITHOUT POWER | 94 IDs, 0 shared | (3, 0): 590 → 334 | not closed |
| parity | 1 | 47 | 177132 → 177132, WITHOUT POWER (0 odd values) | 177132 → 635965 | 590 → 590, WITHOUT POWER | 94 IDs, 0 shared | (3, 0): 590 → 334 | not closed |
| parity | 0 | 48 | 177454 → 177454, WITHOUT POWER (0 odd values) | 177454 → 636432 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 48 | 177454 → 177454, WITHOUT POWER (0 odd values) | 177454 → 636432 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 49 | 177375 → 177375, WITHOUT POWER (0 odd values) | 177375 → 636436 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 49 | 177375 → 177375, WITHOUT POWER (0 odd values) | 177375 → 636436 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 50 | 177655 → 177655, WITHOUT POWER (0 odd values) | 177655 → 637252 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 50 | 177655 → 177655, WITHOUT POWER (0 odd values) | 177655 → 637252 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 51 | 177404 → 177404, WITHOUT POWER (0 odd values) | 177404 → 635566 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 51 | 177404 → 177404, WITHOUT POWER (0 odd values) | 177404 → 635566 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 52 | 176864 → 176864, WITHOUT POWER (0 odd values) | 176864 → 635703 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 52 | 176864 → 176864, WITHOUT POWER (0 odd values) | 176864 → 635703 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 53 | 177250 → 177250, WITHOUT POWER (0 odd values) | 177250 → 637484 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 53 | 177250 → 177250, WITHOUT POWER (0 odd values) | 177250 → 637484 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 54 | 177160 → 177160, WITHOUT POWER (0 odd values) | 177160 → 635503 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 54 | 177160 → 177160, WITHOUT POWER (0 odd values) | 177160 → 635503 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 55 | 177059 → 177059, WITHOUT POWER (0 odd values) | 177059 → 636694 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 55 | 177059 → 177059, WITHOUT POWER (0 odd values) | 177059 → 636694 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 56 | 176436 → 176436, WITHOUT POWER (0 odd values) | 176436 → 635933 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 56 | 176436 → 176436, WITHOUT POWER (0 odd values) | 176436 → 635933 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 57 | 177165 → 177165, WITHOUT POWER (0 odd values) | 177165 → 636713 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 57 | 177165 → 177165, WITHOUT POWER (0 odd values) | 177165 → 636713 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 58 | 176927 → 176927, WITHOUT POWER (0 odd values) | 176927 → 635964 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 58 | 176927 → 176927, WITHOUT POWER (0 odd values) | 176927 → 635964 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 59 | 177965 → 177965, WITHOUT POWER (0 odd values) | 177965 → 637198 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 59 | 177965 → 177965, WITHOUT POWER (0 odd values) | 177965 → 637198 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 60 | 177728 → 177728, WITHOUT POWER (0 odd values) | 177728 → 636045 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 94 → 90 | not closed |
| parity | 1 | 60 | 177728 → 177728, WITHOUT POWER (0 odd values) | 177728 → 636045 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 94 → 90 | not closed |
| parity | 0 | 61 | 177118 → 177118, WITHOUT POWER (0 odd values) | 177118 → 636379 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 61 | 177118 → 177118, WITHOUT POWER (0 odd values) | 177118 → 636379 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 62 | 177377 → 177377, WITHOUT POWER (0 odd values) | 177377 → 636693 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 110 → 106 | not closed |
| parity | 1 | 62 | 177377 → 177377, WITHOUT POWER (0 odd values) | 177377 → 636693 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 110 → 106 | not closed |
| parity | 0 | 63 | 177637 → 177637, WITHOUT POWER (0 odd values) | 177637 → 635049 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 63 | 177637 → 177637, WITHOUT POWER (0 odd values) | 177637 → 635049 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 64 | 177314 → 177314, WITHOUT POWER (0 odd values) | 177314 → 635447 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 64 | 177314 → 177314, WITHOUT POWER (0 odd values) | 177314 → 635447 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 65 | 177148 → 177148, WITHOUT POWER (0 odd values) | 177148 → 636270 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 65 | 177148 → 177148, WITHOUT POWER (0 odd values) | 177148 → 636270 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 66 | 177588 → 177588, WITHOUT POWER (0 odd values) | 177588 → 636555 | 70 → 70, WITHOUT POWER | 230 IDs, 0 shared | (1, 5): 70 → 66 | not closed |
| parity | 1 | 66 | 177588 → 177588, WITHOUT POWER (0 odd values) | 177588 → 636555 | 70 → 70, WITHOUT POWER | 230 IDs, 0 shared | (1, 5): 70 → 66 | not closed |
| parity | 0 | 67 | 176973 → 176973, WITHOUT POWER (0 odd values) | 176973 → 635859 | 230 → 230, WITHOUT POWER | 70 IDs, 0 shared | (2, 7): 230 → 166 | not closed |
| parity | 1 | 67 | 176973 → 176973, WITHOUT POWER (0 odd values) | 176973 → 635859 | 230 → 230, WITHOUT POWER | 70 IDs, 0 shared | (2, 7): 230 → 166 | not closed |
| parity | 0 | 68 | 177016 → 177016, WITHOUT POWER (0 odd values) | 177016 → 636831 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 68 | 177016 → 177016, WITHOUT POWER (0 odd values) | 177016 → 636831 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 69 | 177560 → 177560, WITHOUT POWER (0 odd values) | 177560 → 636132 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 69 | 177560 → 177560, WITHOUT POWER (0 odd values) | 177560 → 636132 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 70 | 177620 → 177620, WITHOUT POWER (0 odd values) | 177620 → 637353 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 70 | 177620 → 177620, WITHOUT POWER (0 odd values) | 177620 → 637353 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 71 | 177121 → 177121, WITHOUT POWER (0 odd values) | 177121 → 636310 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 71 | 177121 → 177121, WITHOUT POWER (0 odd values) | 177121 → 636310 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 72 | 177663 → 177663, WITHOUT POWER (0 odd values) | 177663 → 637594 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 72 | 177663 → 177663, WITHOUT POWER (0 odd values) | 177663 → 637594 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 73 | 177090 → 177090, WITHOUT POWER (0 odd values) | 177090 → 636146 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 73 | 177090 → 177090, WITHOUT POWER (0 odd values) | 177090 → 636146 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 74 | 177110 → 177110, WITHOUT POWER (0 odd values) | 177110 → 635976 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 74 | 177110 → 177110, WITHOUT POWER (0 odd values) | 177110 → 635976 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 75 | 176914 → 176914, WITHOUT POWER (0 odd values) | 176914 → 636211 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 75 | 176914 → 176914, WITHOUT POWER (0 odd values) | 176914 → 636211 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 0 | 76 | 176405 → 176405, WITHOUT POWER (0 odd values) | 176405 → 636422 | 94 → 94, WITHOUT POWER | 206 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 76 | 176405 → 176405, WITHOUT POWER (0 odd values) | 176405 → 636422 | 94 → 94, WITHOUT POWER | 206 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 77 | 177466 → 177466, WITHOUT POWER (0 odd values) | 177466 → 637037 | 206 → 206, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 206 → 142 | not closed |
| parity | 1 | 77 | 177466 → 177466, WITHOUT POWER (0 odd values) | 177466 → 637037 | 206 → 206, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 206 → 142 | not closed |
| parity | 0 | 78 | 177162 → 177162, WITHOUT POWER (0 odd values) | 177162 → 635487 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 78 | 177162 → 177162, WITHOUT POWER (0 odd values) | 177162 → 635487 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 79 | 177440 → 177440, WITHOUT POWER (0 odd values) | 177440 → 636996 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 79 | 177440 → 177440, WITHOUT POWER (0 odd values) | 177440 → 636996 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 80 | 177536 → 177536, WITHOUT POWER (0 odd values) | 177536 → 635037 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 80 | 177536 → 177536, WITHOUT POWER (0 odd values) | 177536 → 635037 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 81 | 177661 → 177661, WITHOUT POWER (0 odd values) | 177661 → 637208 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 81 | 177661 → 177661, WITHOUT POWER (0 odd values) | 177661 → 637208 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 82 | 177138 → 177138, WITHOUT POWER (0 odd values) | 177138 → 636152 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 82 | 177138 → 177138, WITHOUT POWER (0 odd values) | 177138 → 636152 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 83 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 636674 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 83 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 636674 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 84 | 177887 → 177887, WITHOUT POWER (0 odd values) | 177887 → 636734 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 84 | 177887 → 177887, WITHOUT POWER (0 odd values) | 177887 → 636734 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 85 | 177108 → 177108, WITHOUT POWER (0 odd values) | 177108 → 637113 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 85 | 177108 → 177108, WITHOUT POWER (0 odd values) | 177108 → 637113 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 86 | 177571 → 177571, WITHOUT POWER (0 odd values) | 177571 → 636861 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 86 | 177571 → 177571, WITHOUT POWER (0 odd values) | 177571 → 636861 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 87 | 177172 → 177172, WITHOUT POWER (0 odd values) | 177172 → 636049 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 87 | 177172 → 177172, WITHOUT POWER (0 odd values) | 177172 → 636049 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 88 | 177081 → 177081, WITHOUT POWER (0 odd values) | 177081 → 636818 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 88 | 177081 → 177081, WITHOUT POWER (0 odd values) | 177081 → 636818 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 89 | 177612 → 177612, WITHOUT POWER (0 odd values) | 177612 → 636262 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 94 → 90 | not closed |
| parity | 1 | 89 | 177612 → 177612, WITHOUT POWER (0 odd values) | 177612 → 636262 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 94 → 90 | not closed |
| parity | 0 | 90 | 177894 → 177894, WITHOUT POWER (0 odd values) | 177894 → 636683 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 90 | 177894 → 177894, WITHOUT POWER (0 odd values) | 177894 → 636683 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 91 | 177046 → 177046, WITHOUT POWER (0 odd values) | 177046 → 637098 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 110 → 106 | not closed |
| parity | 1 | 91 | 177046 → 177046, WITHOUT POWER (0 odd values) | 177046 → 637098 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 110 → 106 | not closed |
| parity | 0 | 92 | 177505 → 177505, WITHOUT POWER (0 odd values) | 177505 → 635726 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 92 | 177505 → 177505, WITHOUT POWER (0 odd values) | 177505 → 635726 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 93 | 177193 → 177193, WITHOUT POWER (0 odd values) | 177193 → 636900 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 93 | 177193 → 177193, WITHOUT POWER (0 odd values) | 177193 → 636900 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 94 | 177390 → 177390, WITHOUT POWER (0 odd values) | 177390 → 635238 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 94 | 177390 → 177390, WITHOUT POWER (0 odd values) | 177390 → 635238 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 0 | 95 | 177373 → 177373, WITHOUT POWER (0 odd values) | 177373 → 635579 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 95 | 177373 → 177373, WITHOUT POWER (0 odd values) | 177373 → 635579 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 96 | 177511 → 177511, WITHOUT POWER (0 odd values) | 177511 → 636571 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 1 | 96 | 177511 → 177511, WITHOUT POWER (0 odd values) | 177511 → 636571 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 86 → 82 | not closed |
| parity | 0 | 97 | 177023 → 177023, WITHOUT POWER (0 odd values) | 177023 → 636027 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 97 | 177023 → 177023, WITHOUT POWER (0 odd values) | 177023 → 636027 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 98 | 177275 → 177275, WITHOUT POWER (0 odd values) | 177275 → 638124 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 98 | 177275 → 177275, WITHOUT POWER (0 odd values) | 177275 → 638124 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 99 | 177435 → 177435, WITHOUT POWER (0 odd values) | 177435 → 635556 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 99 | 177435 → 177435, WITHOUT POWER (0 odd values) | 177435 → 635556 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 100 | 176847 → 176847, WITHOUT POWER (0 odd values) | 176847 → 635857 | 86 → 86, WITHOUT POWER | 2278 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 100 | 176847 → 176847, WITHOUT POWER (0 odd values) | 176847 → 635857 | 86 → 86, WITHOUT POWER | 2278 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 101 | 177383 → 177383, WITHOUT POWER (0 odd values) | 177383 → 637022 | 2278 → 2278, WITHOUT POWER | 86 IDs, 0 shared | (1, 1): 2278 → 1254 | not closed |
| parity | 1 | 101 | 177383 → 177383, WITHOUT POWER (0 odd values) | 177383 → 637022 | 2278 → 2278, WITHOUT POWER | 86 IDs, 0 shared | (1, 1): 2278 → 1254 | not closed |
| parity | 0 | 102 | 177134 → 177134, WITHOUT POWER (0 odd values) | 177134 → 636450 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 102 | 177134 → 177134, WITHOUT POWER (0 odd values) | 177134 → 636450 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 103 | 177149 → 177149, WITHOUT POWER (0 odd values) | 177149 → 636594 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 103 | 177149 → 177149, WITHOUT POWER (0 odd values) | 177149 → 636594 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 104 | 177381 → 177381, WITHOUT POWER (0 odd values) | 177381 → 636864 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 104 | 177381 → 177381, WITHOUT POWER (0 odd values) | 177381 → 636864 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 105 | 177041 → 177041, WITHOUT POWER (0 odd values) | 177041 → 635985 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 105 | 177041 → 177041, WITHOUT POWER (0 odd values) | 177041 → 635985 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 106 | 177271 → 177271, WITHOUT POWER (0 odd values) | 177271 → 636435 | 174 → 174, WITHOUT POWER | 206 IDs, 0 shared | (2, 1): 174 → 142 | not closed |
| parity | 1 | 106 | 177271 → 177271, WITHOUT POWER (0 odd values) | 177271 → 636435 | 174 → 174, WITHOUT POWER | 206 IDs, 0 shared | (2, 1): 174 → 142 | not closed |
| parity | 0 | 107 | 177705 → 177705, WITHOUT POWER (0 odd values) | 177705 → 636143 | 206 → 206, WITHOUT POWER | 174 IDs, 0 shared | (2, 7): 206 → 142 | not closed |
| parity | 1 | 107 | 177705 → 177705, WITHOUT POWER (0 odd values) | 177705 → 636143 | 206 → 206, WITHOUT POWER | 174 IDs, 0 shared | (2, 7): 206 → 142 | not closed |
| parity | 0 | 108 | 177156 → 177156, WITHOUT POWER (0 odd values) | 177156 → 636046 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 108 | 177156 → 177156, WITHOUT POWER (0 odd values) | 177156 → 636046 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 109 | 177101 → 177101, WITHOUT POWER (0 odd values) | 177101 → 635845 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 109 | 177101 → 177101, WITHOUT POWER (0 odd values) | 177101 → 635845 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 110 | 177366 → 177366, WITHOUT POWER (0 odd values) | 177366 → 637027 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 110 | 177366 → 177366, WITHOUT POWER (0 odd values) | 177366 → 637027 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 111 | 177546 → 177546, WITHOUT POWER (0 odd values) | 177546 → 636511 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 111 | 177546 → 177546, WITHOUT POWER (0 odd values) | 177546 → 636511 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 112 | 177081 → 177081, WITHOUT POWER (0 odd values) | 177081 → 635675 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 112 | 177081 → 177081, WITHOUT POWER (0 odd values) | 177081 → 635675 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 113 | 177451 → 177451, WITHOUT POWER (0 odd values) | 177451 → 635408 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 70 → 66 | not closed |
| parity | 1 | 113 | 177451 → 177451, WITHOUT POWER (0 odd values) | 177451 → 635408 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 70 → 66 | not closed |
| parity | 0 | 114 | 177608 → 177608, WITHOUT POWER (0 odd values) | 177608 → 636711 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 114 | 177608 → 177608, WITHOUT POWER (0 odd values) | 177608 → 636711 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 115 | 177114 → 177114, WITHOUT POWER (0 odd values) | 177114 → 635236 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 70 → 66 | not closed |
| parity | 1 | 115 | 177114 → 177114, WITHOUT POWER (0 odd values) | 177114 → 635236 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 70 → 66 | not closed |
| parity | 0 | 116 | 176947 → 176947, WITHOUT POWER (0 odd values) | 176947 → 636344 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 116 | 176947 → 176947, WITHOUT POWER (0 odd values) | 176947 → 636344 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 117 | 177840 → 177840, WITHOUT POWER (0 odd values) | 177840 → 636157 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 117 | 177840 → 177840, WITHOUT POWER (0 odd values) | 177840 → 636157 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 118 | 177336 → 177336, WITHOUT POWER (0 odd values) | 177336 → 635892 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 118 | 177336 → 177336, WITHOUT POWER (0 odd values) | 177336 → 635892 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 119 | 177298 → 177298, WITHOUT POWER (0 odd values) | 177298 → 636726 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 70 → 66 | not closed |
| parity | 1 | 119 | 177298 → 177298, WITHOUT POWER (0 odd values) | 177298 → 636726 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 4): 70 → 66 | not closed |
| parity | 0 | 120 | 176568 → 176568, WITHOUT POWER (0 odd values) | 176568 → 635913 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 1 | 120 | 176568 → 176568, WITHOUT POWER (0 odd values) | 176568 → 635913 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 4): 78 → 74 | not closed |
| parity | 0 | 121 | 177971 → 177971, WITHOUT POWER (0 odd values) | 177971 → 636323 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 121 | 177971 → 177971, WITHOUT POWER (0 odd values) | 177971 → 636323 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 122 | 176568 → 176568, WITHOUT POWER (0 odd values) | 176568 → 636314 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 122 | 176568 → 176568, WITHOUT POWER (0 odd values) | 176568 → 636314 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 123 | 177685 → 177685, WITHOUT POWER (0 odd values) | 177685 → 637022 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 123 | 177685 → 177685, WITHOUT POWER (0 odd values) | 177685 → 637022 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 124 | 177554 → 177554, WITHOUT POWER (0 odd values) | 177554 → 636436 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 124 | 177554 → 177554, WITHOUT POWER (0 odd values) | 177554 → 636436 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 125 | 176620 → 176620, WITHOUT POWER (0 odd values) | 176620 → 635922 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 125 | 176620 → 176620, WITHOUT POWER (0 odd values) | 176620 → 635922 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 126 | 178001 → 178001, WITHOUT POWER (0 odd values) | 178001 → 636290 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 126 | 178001 → 178001, WITHOUT POWER (0 odd values) | 178001 → 636290 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 127 | 177074 → 177074, WITHOUT POWER (0 odd values) | 177074 → 634635 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 127 | 177074 → 177074, WITHOUT POWER (0 odd values) | 177074 → 634635 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 0 | 128 | 177760 → 177760, WITHOUT POWER (0 odd values) | 177760 → 636759 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 128 | 177760 → 177760, WITHOUT POWER (0 odd values) | 177760 → 636759 | 102 → 102, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 129 | 176914 → 176914, WITHOUT POWER (0 odd values) | 176914 → 635723 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 129 | 176914 → 176914, WITHOUT POWER (0 odd values) | 176914 → 635723 | 150 → 150, WITHOUT POWER | 102 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 130 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 636518 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 130 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 636518 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 131 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 634391 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 131 | 177396 → 177396, WITHOUT POWER (0 odd values) | 177396 → 634391 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 132 | 177025 → 177025, WITHOUT POWER (0 odd values) | 177025 → 636193 | 118 → 118, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 118 → 114 | not closed |
| parity | 1 | 132 | 177025 → 177025, WITHOUT POWER (0 odd values) | 177025 → 636193 | 118 → 118, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 118 → 114 | not closed |
| parity | 0 | 133 | 177077 → 177077, WITHOUT POWER (0 odd values) | 177077 → 636754 | 70 → 70, WITHOUT POWER | 118 IDs, 0 shared | (4, 1): 70 → 66 | not closed |
| parity | 1 | 133 | 177077 → 177077, WITHOUT POWER (0 odd values) | 177077 → 636754 | 70 → 70, WITHOUT POWER | 118 IDs, 0 shared | (4, 1): 70 → 66 | not closed |
| parity | 0 | 134 | 177065 → 177065, WITHOUT POWER (0 odd values) | 177065 → 635819 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 134 | 177065 → 177065, WITHOUT POWER (0 odd values) | 177065 → 635819 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 135 | 178040 → 178040, WITHOUT POWER (0 odd values) | 178040 → 637891 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 135 | 178040 → 178040, WITHOUT POWER (0 odd values) | 178040 → 637891 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 136 | 178216 → 178216, WITHOUT POWER (0 odd values) | 178216 → 636070 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 136 | 178216 → 178216, WITHOUT POWER (0 odd values) | 178216 → 636070 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 137 | 177305 → 177305, WITHOUT POWER (0 odd values) | 177305 → 637624 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 137 | 177305 → 177305, WITHOUT POWER (0 odd values) | 177305 → 637624 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 138 | 177240 → 177240, WITHOUT POWER (0 odd values) | 177240 → 635413 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 1 | 138 | 177240 → 177240, WITHOUT POWER (0 odd values) | 177240 → 635413 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 0 | 139 | 177606 → 177606, WITHOUT POWER (0 odd values) | 177606 → 636212 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 139 | 177606 → 177606, WITHOUT POWER (0 odd values) | 177606 → 636212 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 140 | 177297 → 177297, WITHOUT POWER (0 odd values) | 177297 → 636121 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 140 | 177297 → 177297, WITHOUT POWER (0 odd values) | 177297 → 636121 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 141 | 177636 → 177636, WITHOUT POWER (0 odd values) | 177636 → 636604 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 141 | 177636 → 177636, WITHOUT POWER (0 odd values) | 177636 → 636604 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 142 | 177007 → 177007, WITHOUT POWER (0 odd values) | 177007 → 636397 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 142 | 177007 → 177007, WITHOUT POWER (0 odd values) | 177007 → 636397 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 143 | 177562 → 177562, WITHOUT POWER (0 odd values) | 177562 → 635966 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 143 | 177562 → 177562, WITHOUT POWER (0 odd values) | 177562 → 635966 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 144 | 177103 → 177103, WITHOUT POWER (0 odd values) | 177103 → 636580 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 144 | 177103 → 177103, WITHOUT POWER (0 odd values) | 177103 → 636580 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 145 | 177558 → 177558, WITHOUT POWER (0 odd values) | 177558 → 636462 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 145 | 177558 → 177558, WITHOUT POWER (0 odd values) | 177558 → 636462 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 146 | 177666 → 177666, WITHOUT POWER (0 odd values) | 177666 → 636567 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 70 → 66 | not closed |
| parity | 1 | 146 | 177666 → 177666, WITHOUT POWER (0 odd values) | 177666 → 636567 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 70 → 66 | not closed |
| parity | 0 | 147 | 176910 → 176910, WITHOUT POWER (0 odd values) | 176910 → 635987 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 147 | 176910 → 176910, WITHOUT POWER (0 odd values) | 176910 → 635987 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 148 | 177010 → 177010, WITHOUT POWER (0 odd values) | 177010 → 635577 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 148 | 177010 → 177010, WITHOUT POWER (0 odd values) | 177010 → 635577 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 149 | 177587 → 177587, WITHOUT POWER (0 odd values) | 177587 → 636826 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 149 | 177587 → 177587, WITHOUT POWER (0 odd values) | 177587 → 636826 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 150 | 177241 → 177241, WITHOUT POWER (0 odd values) | 177241 → 636861 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 150 | 177241 → 177241, WITHOUT POWER (0 odd values) | 177241 → 636861 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 151 | 177190 → 177190, WITHOUT POWER (0 odd values) | 177190 → 636863 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 151 | 177190 → 177190, WITHOUT POWER (0 odd values) | 177190 → 636863 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 152 | 177083 → 177083, WITHOUT POWER (0 odd values) | 177083 → 636366 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 152 | 177083 → 177083, WITHOUT POWER (0 odd values) | 177083 → 636366 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 153 | 177457 → 177457, WITHOUT POWER (0 odd values) | 177457 → 635673 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 153 | 177457 → 177457, WITHOUT POWER (0 odd values) | 177457 → 635673 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 154 | 177498 → 177498, WITHOUT POWER (0 odd values) | 177498 → 636543 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 154 | 177498 → 177498, WITHOUT POWER (0 odd values) | 177498 → 636543 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 155 | 177778 → 177778, WITHOUT POWER (0 odd values) | 177778 → 637497 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 155 | 177778 → 177778, WITHOUT POWER (0 odd values) | 177778 → 637497 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 156 | 177712 → 177712, WITHOUT POWER (0 odd values) | 177712 → 635617 | 110 → 110, WITHOUT POWER | 62 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 156 | 177712 → 177712, WITHOUT POWER (0 odd values) | 177712 → 635617 | 110 → 110, WITHOUT POWER | 62 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 157 | 176887 → 176887, WITHOUT POWER (0 odd values) | 176887 → 635902 | 62 → 62, WITHOUT POWER | 110 IDs, 0 shared | (0, 2): 62 → 60 | not closed |
| parity | 1 | 157 | 176887 → 176887, WITHOUT POWER (0 odd values) | 176887 → 635902 | 62 → 62, WITHOUT POWER | 110 IDs, 0 shared | (0, 2): 62 → 60 | not closed |
| parity | 0 | 158 | 177863 → 177863, WITHOUT POWER (0 odd values) | 177863 → 636308 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 158 | 177863 → 177863, WITHOUT POWER (0 odd values) | 177863 → 636308 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 159 | 177006 → 177006, WITHOUT POWER (0 odd values) | 177006 → 636383 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 159 | 177006 → 177006, WITHOUT POWER (0 odd values) | 177006 → 636383 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 160 | 176835 → 176835, WITHOUT POWER (0 odd values) | 176835 → 635888 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 1 | 160 | 176835 → 176835, WITHOUT POWER (0 odd values) | 176835 → 635888 | 150 → 150, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 150 → 118 | not closed |
| parity | 0 | 161 | 177600 → 177600, WITHOUT POWER (0 odd values) | 177600 → 636183 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 161 | 177600 → 177600, WITHOUT POWER (0 odd values) | 177600 → 636183 | 86 → 86, WITHOUT POWER | 150 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 162 | 177477 → 177477, WITHOUT POWER (0 odd values) | 177477 → 636099 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 162 | 177477 → 177477, WITHOUT POWER (0 odd values) | 177477 → 636099 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 163 | 177819 → 177819, WITHOUT POWER (0 odd values) | 177819 → 636825 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 163 | 177819 → 177819, WITHOUT POWER (0 odd values) | 177819 → 636825 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 164 | 177349 → 177349, WITHOUT POWER (0 odd values) | 177349 → 637706 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (4, 2): 70 → 66 | not closed |
| parity | 1 | 164 | 177349 → 177349, WITHOUT POWER (0 odd values) | 177349 → 637706 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (4, 2): 70 → 66 | not closed |
| parity | 0 | 165 | 177422 → 177422, WITHOUT POWER (0 odd values) | 177422 → 636306 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 165 | 177422 → 177422, WITHOUT POWER (0 odd values) | 177422 → 636306 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 166 | 177683 → 177683, WITHOUT POWER (0 odd values) | 177683 → 636341 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 166 | 177683 → 177683, WITHOUT POWER (0 odd values) | 177683 → 636341 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 167 | 177192 → 177192, WITHOUT POWER (0 odd values) | 177192 → 635647 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 167 | 177192 → 177192, WITHOUT POWER (0 odd values) | 177192 → 635647 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 168 | 178109 → 178109, WITHOUT POWER (0 odd values) | 178109 → 637828 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 168 | 178109 → 178109, WITHOUT POWER (0 odd values) | 178109 → 637828 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 169 | 176899 → 176899, WITHOUT POWER (0 odd values) | 176899 → 635877 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 169 | 176899 → 176899, WITHOUT POWER (0 odd values) | 176899 → 635877 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 170 | 177481 → 177481, WITHOUT POWER (0 odd values) | 177481 → 637000 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 170 | 177481 → 177481, WITHOUT POWER (0 odd values) | 177481 → 637000 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 171 | 177073 → 177073, WITHOUT POWER (0 odd values) | 177073 → 635868 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 1 | 171 | 177073 → 177073, WITHOUT POWER (0 odd values) | 177073 → 635868 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 0 | 172 | 176934 → 176934, WITHOUT POWER (0 odd values) | 176934 → 635726 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 172 | 176934 → 176934, WITHOUT POWER (0 odd values) | 176934 → 635726 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 173 | 177703 → 177703, WITHOUT POWER (0 odd values) | 177703 → 636411 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 173 | 177703 → 177703, WITHOUT POWER (0 odd values) | 177703 → 636411 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 174 | 177304 → 177304, WITHOUT POWER (0 odd values) | 177304 → 634829 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 174 | 177304 → 177304, WITHOUT POWER (0 odd values) | 177304 → 634829 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 175 | 177316 → 177316, WITHOUT POWER (0 odd values) | 177316 → 636254 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 175 | 177316 → 177316, WITHOUT POWER (0 odd values) | 177316 → 636254 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 176 | 177281 → 177281, WITHOUT POWER (0 odd values) | 177281 → 636175 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 176 | 177281 → 177281, WITHOUT POWER (0 odd values) | 177281 → 636175 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 177 | 177410 → 177410, WITHOUT POWER (0 odd values) | 177410 → 636815 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 177 | 177410 → 177410, WITHOUT POWER (0 odd values) | 177410 → 636815 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 178 | 176926 → 176926, WITHOUT POWER (0 odd values) | 176926 → 635582 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 178 | 176926 → 176926, WITHOUT POWER (0 odd values) | 176926 → 635582 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 179 | 178061 → 178061, WITHOUT POWER (0 odd values) | 178061 → 636051 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 86 → 82 | not closed |
| parity | 1 | 179 | 178061 → 178061, WITHOUT POWER (0 odd values) | 178061 → 636051 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 86 → 82 | not closed |
| parity | 0 | 180 | 177541 → 177541, WITHOUT POWER (0 odd values) | 177541 → 636800 | 86 → 86, WITHOUT POWER | 166 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 180 | 177541 → 177541, WITHOUT POWER (0 odd values) | 177541 → 636800 | 86 → 86, WITHOUT POWER | 166 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 181 | 176709 → 176709, WITHOUT POWER (0 odd values) | 176709 → 636310 | 166 → 166, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 166 → 134 | not closed |
| parity | 1 | 181 | 176709 → 176709, WITHOUT POWER (0 odd values) | 176709 → 636310 | 166 → 166, WITHOUT POWER | 86 IDs, 0 shared | (2, 1): 166 → 134 | not closed |
| parity | 0 | 182 | 177164 → 177164, WITHOUT POWER (0 odd values) | 177164 → 635978 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 182 | 177164 → 177164, WITHOUT POWER (0 odd values) | 177164 → 635978 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 183 | 177360 → 177360, WITHOUT POWER (0 odd values) | 177360 → 635276 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 183 | 177360 → 177360, WITHOUT POWER (0 odd values) | 177360 → 635276 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 184 | 177813 → 177813, WITHOUT POWER (0 odd values) | 177813 → 637362 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 184 | 177813 → 177813, WITHOUT POWER (0 odd values) | 177813 → 637362 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 185 | 177355 → 177355, WITHOUT POWER (0 odd values) | 177355 → 636711 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 185 | 177355 → 177355, WITHOUT POWER (0 odd values) | 177355 → 636711 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 186 | 176846 → 176846, WITHOUT POWER (0 odd values) | 176846 → 637071 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 186 | 176846 → 176846, WITHOUT POWER (0 odd values) | 176846 → 637071 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 187 | 177231 → 177231, WITHOUT POWER (0 odd values) | 177231 → 635770 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 187 | 177231 → 177231, WITHOUT POWER (0 odd values) | 177231 → 635770 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 188 | 177364 → 177364, WITHOUT POWER (0 odd values) | 177364 → 636421 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (4, 1): 78 → 74 | not closed |
| parity | 1 | 188 | 177364 → 177364, WITHOUT POWER (0 odd values) | 177364 → 636421 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (4, 1): 78 → 74 | not closed |
| parity | 0 | 189 | 177196 → 177196, WITHOUT POWER (0 odd values) | 177196 → 636403 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 189 | 177196 → 177196, WITHOUT POWER (0 odd values) | 177196 → 636403 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 190 | 177550 → 177550, WITHOUT POWER (0 odd values) | 177550 → 636155 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 190 | 177550 → 177550, WITHOUT POWER (0 odd values) | 177550 → 636155 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 191 | 177312 → 177312, WITHOUT POWER (0 odd values) | 177312 → 636830 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 191 | 177312 → 177312, WITHOUT POWER (0 odd values) | 177312 → 636830 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 192 | 177640 → 177640, WITHOUT POWER (0 odd values) | 177640 → 637151 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 192 | 177640 → 177640, WITHOUT POWER (0 odd values) | 177640 → 637151 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 193 | 177405 → 177405, WITHOUT POWER (0 odd values) | 177405 → 635139 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (4, 2): 70 → 66 | not closed |
| parity | 1 | 193 | 177405 → 177405, WITHOUT POWER (0 odd values) | 177405 → 635139 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (4, 2): 70 → 66 | not closed |
| parity | 0 | 194 | 177583 → 177583, WITHOUT POWER (0 odd values) | 177583 → 636105 | 86 → 86, WITHOUT POWER | 598 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 194 | 177583 → 177583, WITHOUT POWER (0 odd values) | 177583 → 636105 | 86 → 86, WITHOUT POWER | 598 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 195 | 177617 → 177617, WITHOUT POWER (0 odd values) | 177617 → 636079 | 598 → 598, WITHOUT POWER | 86 IDs, 0 shared | (3, 0): 598 → 342 | not closed |
| parity | 1 | 195 | 177617 → 177617, WITHOUT POWER (0 odd values) | 177617 → 636079 | 598 → 598, WITHOUT POWER | 86 IDs, 0 shared | (3, 0): 598 → 342 | not closed |
| parity | 0 | 196 | 176529 → 176529, WITHOUT POWER (0 odd values) | 176529 → 635622 | 86 → 86, WITHOUT POWER | 214 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 196 | 176529 → 176529, WITHOUT POWER (0 odd values) | 176529 → 635622 | 86 → 86, WITHOUT POWER | 214 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 197 | 177949 → 177949, WITHOUT POWER (0 odd values) | 177949 → 636139 | 214 → 214, WITHOUT POWER | 86 IDs, 0 shared | (2, 7): 214 → 150 | not closed |
| parity | 1 | 197 | 177949 → 177949, WITHOUT POWER (0 odd values) | 177949 → 636139 | 214 → 214, WITHOUT POWER | 86 IDs, 0 shared | (2, 7): 214 → 150 | not closed |
| parity | 0 | 198 | 177264 → 177264, WITHOUT POWER (0 odd values) | 177264 → 635627 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 198 | 177264 → 177264, WITHOUT POWER (0 odd values) | 177264 → 635627 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 199 | 177438 → 177438, WITHOUT POWER (0 odd values) | 177438 → 637213 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 199 | 177438 → 177438, WITHOUT POWER (0 odd values) | 177438 → 637213 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 200 | 176942 → 176942, WITHOUT POWER (0 odd values) | 176942 → 637140 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 200 | 176942 → 176942, WITHOUT POWER (0 odd values) | 176942 → 637140 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 201 | 177940 → 177940, WITHOUT POWER (0 odd values) | 177940 → 637469 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 201 | 177940 → 177940, WITHOUT POWER (0 odd values) | 177940 → 637469 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 202 | 176483 → 176483, WITHOUT POWER (0 odd values) | 176483 → 636481 | 94 → 94, WITHOUT POWER | 270 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 202 | 176483 → 176483, WITHOUT POWER (0 odd values) | 176483 → 636481 | 94 → 94, WITHOUT POWER | 270 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 203 | 177990 → 177990, WITHOUT POWER (0 odd values) | 177990 → 636643 | 270 → 270, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 270 → 206 | not closed |
| parity | 1 | 203 | 177990 → 177990, WITHOUT POWER (0 odd values) | 177990 → 636643 | 270 → 270, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 270 → 206 | not closed |
| parity | 0 | 204 | 177331 → 177331, WITHOUT POWER (0 odd values) | 177331 → 636628 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 204 | 177331 → 177331, WITHOUT POWER (0 odd values) | 177331 → 636628 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 205 | 177998 → 177998, WITHOUT POWER (0 odd values) | 177998 → 635708 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 1 | 205 | 177998 → 177998, WITHOUT POWER (0 odd values) | 177998 → 635708 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 78 → 74 | not closed |
| parity | 0 | 206 | 177101 → 177101, WITHOUT POWER (0 odd values) | 177101 → 637462 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 1 | 206 | 177101 → 177101, WITHOUT POWER (0 odd values) | 177101 → 637462 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (3, 5): 78 → 74 | not closed |
| parity | 0 | 207 | 176938 → 176938, WITHOUT POWER (0 odd values) | 176938 → 635782 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 207 | 176938 → 176938, WITHOUT POWER (0 odd values) | 176938 → 635782 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 208 | 177189 → 177189, WITHOUT POWER (0 odd values) | 177189 → 637073 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 102 → 98 | not closed |
| parity | 1 | 208 | 177189 → 177189, WITHOUT POWER (0 odd values) | 177189 → 637073 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 102 → 98 | not closed |
| parity | 0 | 209 | 177767 → 177767, WITHOUT POWER (0 odd values) | 177767 → 636109 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 209 | 177767 → 177767, WITHOUT POWER (0 odd values) | 177767 → 636109 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 210 | 177242 → 177242, WITHOUT POWER (0 odd values) | 177242 → 636177 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 210 | 177242 → 177242, WITHOUT POWER (0 odd values) | 177242 → 636177 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 211 | 177325 → 177325, WITHOUT POWER (0 odd values) | 177325 → 635965 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 211 | 177325 → 177325, WITHOUT POWER (0 odd values) | 177325 → 635965 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 212 | 177217 → 177217, WITHOUT POWER (0 odd values) | 177217 → 635455 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 1 | 212 | 177217 → 177217, WITHOUT POWER (0 odd values) | 177217 → 635455 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 102 → 98 | not closed |
| parity | 0 | 213 | 177211 → 177211, WITHOUT POWER (0 odd values) | 177211 → 636446 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 213 | 177211 → 177211, WITHOUT POWER (0 odd values) | 177211 → 636446 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 214 | 176720 → 176720, WITHOUT POWER (0 odd values) | 176720 → 635718 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 86 → 82 | not closed |
| parity | 1 | 214 | 176720 → 176720, WITHOUT POWER (0 odd values) | 176720 → 635718 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 86 → 82 | not closed |
| parity | 0 | 215 | 177194 → 177194, WITHOUT POWER (0 odd values) | 177194 → 635620 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 215 | 177194 → 177194, WITHOUT POWER (0 odd values) | 177194 → 635620 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 216 | 176861 → 176861, WITHOUT POWER (0 odd values) | 176861 → 635844 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 216 | 176861 → 176861, WITHOUT POWER (0 odd values) | 176861 → 635844 | 110 → 110, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 217 | 178072 → 178072, WITHOUT POWER (0 odd values) | 178072 → 636113 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (4, 1): 78 → 74 | not closed |
| parity | 1 | 217 | 178072 → 178072, WITHOUT POWER (0 odd values) | 178072 → 636113 | 78 → 78, WITHOUT POWER | 110 IDs, 0 shared | (4, 1): 78 → 74 | not closed |
| parity | 0 | 218 | 177417 → 177417, WITHOUT POWER (0 odd values) | 177417 → 635914 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 218 | 177417 → 177417, WITHOUT POWER (0 odd values) | 177417 → 635914 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 219 | 177281 → 177281, WITHOUT POWER (0 odd values) | 177281 → 635356 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 219 | 177281 → 177281, WITHOUT POWER (0 odd values) | 177281 → 635356 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 220 | 177652 → 177652, WITHOUT POWER (0 odd values) | 177652 → 636868 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 220 | 177652 → 177652, WITHOUT POWER (0 odd values) | 177652 → 636868 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 221 | 177392 → 177392, WITHOUT POWER (0 odd values) | 177392 → 636025 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 221 | 177392 → 177392, WITHOUT POWER (0 odd values) | 177392 → 636025 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 222 | 177408 → 177408, WITHOUT POWER (0 odd values) | 177408 → 638063 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 222 | 177408 → 177408, WITHOUT POWER (0 odd values) | 177408 → 638063 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 0 | 223 | 176408 → 176408, WITHOUT POWER (0 odd values) | 176408 → 636872 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 223 | 176408 → 176408, WITHOUT POWER (0 odd values) | 176408 → 636872 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 224 | 177079 → 177079, WITHOUT POWER (0 odd values) | 177079 → 635386 | 70 → 70, WITHOUT POWER | 118 IDs, 0 shared | (4, 1): 70 → 66 | not closed |
| parity | 1 | 224 | 177079 → 177079, WITHOUT POWER (0 odd values) | 177079 → 635386 | 70 → 70, WITHOUT POWER | 118 IDs, 0 shared | (4, 1): 70 → 66 | not closed |
| parity | 0 | 225 | 177547 → 177547, WITHOUT POWER (0 odd values) | 177547 → 635695 | 118 → 118, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 118 → 114 | not closed |
| parity | 1 | 225 | 177547 → 177547, WITHOUT POWER (0 odd values) | 177547 → 635695 | 118 → 118, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 118 → 114 | not closed |
| parity | 0 | 226 | 177837 → 177837, WITHOUT POWER (0 odd values) | 177837 → 635378 | 86 → 86, WITHOUT POWER | 230 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 226 | 177837 → 177837, WITHOUT POWER (0 odd values) | 177837 → 635378 | 86 → 86, WITHOUT POWER | 230 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 227 | 176937 → 176937, WITHOUT POWER (0 odd values) | 176937 → 636877 | 230 → 230, WITHOUT POWER | 86 IDs, 0 shared | (2, 7): 230 → 166 | not closed |
| parity | 1 | 227 | 176937 → 176937, WITHOUT POWER (0 odd values) | 176937 → 636877 | 230 → 230, WITHOUT POWER | 86 IDs, 0 shared | (2, 7): 230 → 166 | not closed |
| parity | 0 | 228 | 177722 → 177722, WITHOUT POWER (0 odd values) | 177722 → 636265 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 228 | 177722 → 177722, WITHOUT POWER (0 odd values) | 177722 → 636265 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 229 | 176987 → 176987, WITHOUT POWER (0 odd values) | 176987 → 636468 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 229 | 176987 → 176987, WITHOUT POWER (0 odd values) | 176987 → 636468 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 230 | 177285 → 177285, WITHOUT POWER (0 odd values) | 177285 → 636489 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 230 | 177285 → 177285, WITHOUT POWER (0 odd values) | 177285 → 636489 | 86 → 86, WITHOUT POWER | 102 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 231 | 176962 → 176962, WITHOUT POWER (0 odd values) | 176962 → 636850 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 231 | 176962 → 176962, WITHOUT POWER (0 odd values) | 176962 → 636850 | 102 → 102, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 232 | 177498 → 177498, WITHOUT POWER (0 odd values) | 177498 → 636632 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 232 | 177498 → 177498, WITHOUT POWER (0 odd values) | 177498 → 636632 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 233 | 177223 → 177223, WITHOUT POWER (0 odd values) | 177223 → 636008 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 1 | 233 | 177223 → 177223, WITHOUT POWER (0 odd values) | 177223 → 636008 | 94 → 94, WITHOUT POWER | 94 IDs, 0 shared | (3, 2): 94 → 90 | not closed |
| parity | 0 | 234 | 177086 → 177086, WITHOUT POWER (0 odd values) | 177086 → 636660 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 234 | 177086 → 177086, WITHOUT POWER (0 odd values) | 177086 → 636660 | 158 → 158, WITHOUT POWER | 94 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 0 | 235 | 177122 → 177122, WITHOUT POWER (0 odd values) | 177122 → 634913 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 1 | 235 | 177122 → 177122, WITHOUT POWER (0 odd values) | 177122 → 634913 | 94 → 94, WITHOUT POWER | 158 IDs, 0 shared | (2, 2): 94 → 90 | not closed |
| parity | 0 | 236 | 177397 → 177397, WITHOUT POWER (0 odd values) | 177397 → 636253 | 94 → 94, WITHOUT POWER | 222 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 236 | 177397 → 177397, WITHOUT POWER (0 odd values) | 177397 → 636253 | 94 → 94, WITHOUT POWER | 222 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 237 | 177571 → 177571, WITHOUT POWER (0 odd values) | 177571 → 636786 | 222 → 222, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 222 → 158 | not closed |
| parity | 1 | 237 | 177571 → 177571, WITHOUT POWER (0 odd values) | 177571 → 636786 | 222 → 222, WITHOUT POWER | 94 IDs, 0 shared | (2, 7): 222 → 158 | not closed |
| parity | 0 | 238 | 177064 → 177064, WITHOUT POWER (0 odd values) | 177064 → 635316 | 110 → 110, WITHOUT POWER | 590 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 238 | 177064 → 177064, WITHOUT POWER (0 odd values) | 177064 → 635316 | 110 → 110, WITHOUT POWER | 590 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 239 | 178038 → 178038, WITHOUT POWER (0 odd values) | 178038 → 635491 | 590 → 590, WITHOUT POWER | 110 IDs, 0 shared | (3, 0): 590 → 334 | not closed |
| parity | 1 | 239 | 178038 → 178038, WITHOUT POWER (0 odd values) | 178038 → 635491 | 590 → 590, WITHOUT POWER | 110 IDs, 0 shared | (3, 0): 590 → 334 | not closed |
| parity | 0 | 240 | 176765 → 176765, WITHOUT POWER (0 odd values) | 176765 → 636148 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 240 | 176765 → 176765, WITHOUT POWER (0 odd values) | 176765 → 636148 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 241 | 177723 → 177723, WITHOUT POWER (0 odd values) | 177723 → 636117 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 1 | 241 | 177723 → 177723, WITHOUT POWER (0 odd values) | 177723 → 636117 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (3, 2): 86 → 82 | not closed |
| parity | 0 | 242 | 176920 → 176920, WITHOUT POWER (0 odd values) | 176920 → 635041 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 242 | 176920 → 176920, WITHOUT POWER (0 odd values) | 176920 → 635041 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 243 | 176793 → 176793, WITHOUT POWER (0 odd values) | 176793 → 636154 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 243 | 176793 → 176793, WITHOUT POWER (0 odd values) | 176793 → 636154 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 244 | 177566 → 177566, WITHOUT POWER (0 odd values) | 177566 → 637140 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 1 | 244 | 177566 → 177566, WITHOUT POWER (0 odd values) | 177566 → 637140 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (1, 5): 86 → 82 | not closed |
| parity | 0 | 245 | 176722 → 176722, WITHOUT POWER (0 odd values) | 176722 → 635996 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 1 | 245 | 176722 → 176722, WITHOUT POWER (0 odd values) | 176722 → 635996 | 86 → 86, WITHOUT POWER | 86 IDs, 0 shared | (2, 2): 86 → 82 | not closed |
| parity | 0 | 246 | 177350 → 177350, WITHOUT POWER (0 odd values) | 177350 → 635953 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 1 | 246 | 177350 → 177350, WITHOUT POWER (0 odd values) | 177350 → 635953 | 102 → 102, WITHOUT POWER | 70 IDs, 0 shared | (1, 5): 102 → 98 | not closed |
| parity | 0 | 247 | 177094 → 177094, WITHOUT POWER (0 odd values) | 177094 → 636115 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 70 → 66 | not closed |
| parity | 1 | 247 | 177094 → 177094, WITHOUT POWER (0 odd values) | 177094 → 636115 | 70 → 70, WITHOUT POWER | 102 IDs, 0 shared | (3, 5): 70 → 66 | not closed |
| parity | 0 | 248 | 177112 → 177112, WITHOUT POWER (0 odd values) | 177112 → 636608 | 62 → 62, WITHOUT POWER | 110 IDs, 0 shared | (0, 2): 62 → 60 | not closed |
| parity | 1 | 248 | 177112 → 177112, WITHOUT POWER (0 odd values) | 177112 → 636608 | 62 → 62, WITHOUT POWER | 110 IDs, 0 shared | (0, 2): 62 → 60 | not closed |
| parity | 0 | 249 | 177608 → 177608, WITHOUT POWER (0 odd values) | 177608 → 635813 | 110 → 110, WITHOUT POWER | 62 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 1 | 249 | 177608 → 177608, WITHOUT POWER (0 odd values) | 177608 → 635813 | 110 → 110, WITHOUT POWER | 62 IDs, 0 shared | (1, 5): 110 → 106 | not closed |
| parity | 0 | 250 | 177311 → 177311, WITHOUT POWER (0 odd values) | 177311 → 636311 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 250 | 177311 → 177311, WITHOUT POWER (0 odd values) | 177311 → 636311 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 251 | 176386 → 176386, WITHOUT POWER (0 odd values) | 176386 → 636090 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 251 | 176386 → 176386, WITHOUT POWER (0 odd values) | 176386 → 636090 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 252 | 177553 → 177553, WITHOUT POWER (0 odd values) | 177553 → 636256 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 1 | 252 | 177553 → 177553, WITHOUT POWER (0 odd values) | 177553 → 636256 | 78 → 78, WITHOUT POWER | 94 IDs, 0 shared | (2, 2): 78 → 74 | not closed |
| parity | 0 | 253 | 177527 → 177527, WITHOUT POWER (0 odd values) | 177527 → 636579 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 1 | 253 | 177527 → 177527, WITHOUT POWER (0 odd values) | 177527 → 636579 | 94 → 94, WITHOUT POWER | 78 IDs, 0 shared | (1, 5): 94 → 90 | not closed |
| parity | 0 | 254 | 177080 → 177080, WITHOUT POWER (0 odd values) | 177080 → 636482 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 1 | 254 | 177080 → 177080, WITHOUT POWER (0 odd values) | 177080 → 636482 | 78 → 78, WITHOUT POWER | 158 IDs, 0 shared | (3, 2): 78 → 74 | not closed |
| parity | 0 | 255 | 177579 → 177579, WITHOUT POWER (0 odd values) | 177579 → 635842 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| parity | 1 | 255 | 177579 → 177579, WITHOUT POWER (0 odd values) | 177579 → 635842 | 158 → 158, WITHOUT POWER | 78 IDs, 0 shared | (2, 1): 158 → 126 | not closed |
| plain | 0 | 0 | 28775 → 28775, WITHOUT POWER (0 odd values) | 28775 → 133900 | 72 → 72, WITHOUT POWER | 56 IDs, 0 shared | (2, 3): 72 → 64 | not closed |
| plain | 0 | 1 | 351665 → 351665, WITHOUT POWER (0 odd values) | 351665 → 1345551 | 56 → 56, WITHOUT POWER | 72 IDs, 0 shared | (2, 5): 56 → 48 | not closed |
| plain | 0 | 2 | 13083 → 13083, WITHOUT POWER (0 odd values) | 13083 → 63811 | 32 → 32, WITHOUT POWER | 64 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 3 | 148746 → 148746, WITHOUT POWER (0 odd values) | 148746 → 624862 | 64 → 64, WITHOUT POWER | 32 IDs, 0 shared | (3, 6): 64 → 48 | not closed |
| plain | 0 | 4 | 32496 → 32496, WITHOUT POWER (0 odd values) | 32496 → 150287 | 64 → 64, WITHOUT POWER | 96 IDs, 0 shared | (2, 5): 64 → 56 | not closed |
| plain | 0 | 5 | 13013 → 13013, WITHOUT POWER (0 odd values) | 13013 → 63125 | 96 → 96, WITHOUT POWER | 64 IDs, 0 shared | (3, 6): 96 → 80 | not closed |
| plain | 0 | 6 | 2035 → 2035, WITHOUT POWER (0 odd values) | 2035 → 10610 | 40 → 40, WITHOUT POWER | 88 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 7 | 711 → 711, WITHOUT POWER (0 odd values) | 711 → 3791 | 88 → 88, WITHOUT POWER | 40 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 8 | 28280 → 28280, WITHOUT POWER (0 odd values) | 28280 → 133258 | 72 → 72, WITHOUT POWER | 24 IDs, 0 shared | (3, 2): 72 → 56 | not closed |
| plain | 0 | 9 | 1501 → 1501, WITHOUT POWER (0 odd values) | 1501 → 8899 | 24 → 24, WITHOUT POWER | 72 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 10 | 12910 → 12910, WITHOUT POWER (0 odd values) | 12910 → 62713 | 80 → 80, WITHOUT POWER | 48 IDs, 0 shared | (3, 2): 80 → 64 | not closed |
| plain | 0 | 11 | 32362 → 32362, WITHOUT POWER (0 odd values) | 32362 → 150157 | 48 → 48, WITHOUT POWER | 80 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 12 | 154941 → 154941, WITHOUT POWER (0 odd values) | 154941 → 646733 | 64 → 64, WITHOUT POWER | 32 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 13 | 14816 → 14816, WITHOUT POWER (0 odd values) | 14816 → 69492 | 32 → 32, WITHOUT POWER | 64 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 14 | 11205 → 11205, WITHOUT POWER (0 odd values) | 11205 → 55132 | 88 → 88, WITHOUT POWER | 104 IDs, 0 shared | (3, 2): 88 → 72 | not closed |
| plain | 0 | 15 | 28997 → 28997, WITHOUT POWER (0 odd values) | 28997 → 134466 | 104 → 104, WITHOUT POWER | 88 IDs, 0 shared | (1, 3): 104 → 72 | not closed |
| plain | 0 | 16 | 337319 → 337319, WITHOUT POWER (0 odd values) | 337319 → 1312925 | 32 → 32, WITHOUT POWER | 176 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 17 | 163982 → 163982, WITHOUT POWER (0 odd values) | 163982 → 666948 | 176 → 176, WITHOUT POWER | 32 IDs, 0 shared | (1, 3): 176 → 144 | not closed |
| plain | 0 | 18 | 146580 → 146580, WITHOUT POWER (0 odd values) | 146580 → 619927 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 19 | 78009 → 78009, WITHOUT POWER (0 odd values) | 78009 → 333157 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 20 | 10802 → 10802, WITHOUT POWER (0 odd values) | 10802 → 53505 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 21 | 4443 → 4443, WITHOUT POWER (0 odd values) | 4443 → 23750 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 22 | 20618 → 20618, WITHOUT POWER (0 odd values) | 20618 → 103426 | 48 → 48, WITHOUT POWER | 128 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 23 | 9935 → 9935, WITHOUT POWER (0 odd values) | 9935 → 50072 | 128 → 128, WITHOUT POWER | 48 IDs, 0 shared | (1, 5): 128 → 96 | not closed |
| plain | 0 | 24 | 65455 → 65455, WITHOUT POWER (0 odd values) | 65455 → 289501 | 48 → 48, WITHOUT POWER | 128 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 25 | 2689233 → 2689233, WITHOUT POWER (0 odd values) | 2689233 → 8873378 | 128 → 128, WITHOUT POWER | 48 IDs, 0 shared | (1, 3): 128 → 96 | not closed |
| plain | 0 | 26 | 26049 → 26049, WITHOUT POWER (0 odd values) | 26049 → 125869 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 27 | 54174 → 54174, WITHOUT POWER (0 odd values) | 54174 → 252551 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 28 | 13879 → 13879, WITHOUT POWER (0 odd values) | 13879 → 66786 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 29 | 28299 → 28299, WITHOUT POWER (0 odd values) | 28299 → 133475 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 30 | 28482 → 28482, WITHOUT POWER (0 odd values) | 28482 → 133429 | 48 → 48, WITHOUT POWER | 64 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 31 | 1423 → 1423, WITHOUT POWER (0 odd values) | 1423 → 8124 | 64 → 64, WITHOUT POWER | 48 IDs, 0 shared | (2, 3): 64 → 56 | not closed |
| plain | 0 | 32 | 352165 → 352165, WITHOUT POWER (0 odd values) | 352165 → 1342781 | 88 → 88, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 33 | 680269 → 680269, WITHOUT POWER (0 odd values) | 680269 → 2510145 | 24 → 24, WITHOUT POWER | 88 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 34 | 4211 → 4211, WITHOUT POWER (0 odd values) | 4211 → 22467 | 48 → 48, WITHOUT POWER | 64 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 35 | 319548 → 319548, WITHOUT POWER (0 odd values) | 319548 → 1267121 | 64 → 64, WITHOUT POWER | 48 IDs, 0 shared | (2, 3): 64 → 56 | not closed |
| plain | 0 | 36 | 64609 → 64609, WITHOUT POWER (0 odd values) | 64609 → 292247 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 37 | 138880 → 138880, WITHOUT POWER (0 odd values) | 138880 → 598882 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 38 | 4207 → 4207, WITHOUT POWER (0 odd values) | 4207 → 23043 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 39 | 363421 → 363421, WITHOUT POWER (0 odd values) | 363421 → 1374176 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 40 | 1426 → 1426, WITHOUT POWER (0 odd values) | 1426 → 7976 | 152 → 152, WITHOUT POWER | 632 IDs, 0 shared | (1, 3): 152 → 120 | not closed |
| plain | 0 | 41 | 24670 → 24670, WITHOUT POWER (0 odd values) | 24670 → 119130 | 632 → 632, WITHOUT POWER | 152 IDs, 0 shared | (2, 2): 632 → 376 | not closed |
| plain | 0 | 42 | 513 → 513, WITHOUT POWER (0 odd values) | 513 → 3332 | 64 → 64, WITHOUT POWER | 80 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 43 | 14864 → 14864, WITHOUT POWER (0 odd values) | 14864 → 69969 | 80 → 80, WITHOUT POWER | 64 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 44 | 63186 → 63186, WITHOUT POWER (0 odd values) | 63186 → 281059 | 96 → 96, WITHOUT POWER | 112 IDs, 0 shared | (3, 2): 96 → 80 | not closed |
| plain | 0 | 45 | 28028 → 28028, WITHOUT POWER (0 odd values) | 28028 → 132795 | 112 → 112, WITHOUT POWER | 96 IDs, 0 shared | (3, 6): 112 → 96 | not closed |
| plain | 0 | 46 | 137456 → 137456, WITHOUT POWER (0 odd values) | 137456 → 579341 | 56 → 56, WITHOUT POWER | 88 IDs, 0 shared | (3, 2): 56 → 40 | not closed |
| plain | 0 | 47 | 63598 → 63598, WITHOUT POWER (0 odd values) | 63598 → 282756 | 88 → 88, WITHOUT POWER | 56 IDs, 0 shared | (1, 5): 88 → 56 | not closed |
| plain | 0 | 48 | 4420 → 4420, WITHOUT POWER (0 odd values) | 4420 → 23762 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 49 | 401047 → 401047, WITHOUT POWER (0 odd values) | 401047 → 1491028 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 50 | 75051 → 75051, WITHOUT POWER (0 odd values) | 75051 → 324688 | 56 → 56, WITHOUT POWER | 584 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 51 | 182996 → 182996, WITHOUT POWER (0 odd values) | 182996 → 738573 | 584 → 584, WITHOUT POWER | 56 IDs, 0 shared | (2, 2): 584 → 328 | not closed |
| plain | 0 | 52 | 24671 → 24671, WITHOUT POWER (0 odd values) | 24671 → 119156 | 2104 → 2104, WITHOUT POWER | 72 IDs, 0 shared | (3, 1): 2104 → 1080 | not closed |
| plain | 0 | 53 | 71197 → 71197, WITHOUT POWER (0 odd values) | 71197 → 317292 | 72 → 72, WITHOUT POWER | 2104 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 54 | 60591 → 60591, WITHOUT POWER (0 odd values) | 60591 → 275145 | 112 → 112, WITHOUT POWER | 48 IDs, 0 shared | (1, 3): 112 → 80 | not closed |
| plain | 0 | 55 | 4426 → 4426, WITHOUT POWER (0 odd values) | 4426 → 23133 | 48 → 48, WITHOUT POWER | 112 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 56 | 3896 → 3896, WITHOUT POWER (0 odd values) | 3896 → 21540 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 57 | 63701 → 63701, WITHOUT POWER (0 odd values) | 63701 → 282666 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 58 | 2082 → 2082, WITHOUT POWER (0 odd values) | 2082 → 11014 | 56 → 56, WITHOUT POWER | 40 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 59 | 26134 → 26134, WITHOUT POWER (0 odd values) | 26134 → 125417 | 40 → 40, WITHOUT POWER | 56 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 60 | 6117 → 6117, WITHOUT POWER (0 odd values) | 6117 → 30515 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 61 | 72933 → 72933, WITHOUT POWER (0 odd values) | 72933 → 320108 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 62 | 232 → 232, WITHOUT POWER (0 odd values) | 232 → 1342 | 112 → 112, WITHOUT POWER | 48 IDs, 0 shared | (1, 3): 112 → 80 | not closed |
| plain | 0 | 63 | 4228 → 4228, WITHOUT POWER (0 odd values) | 4228 → 22526 | 48 → 48, WITHOUT POWER | 112 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 64 | 327057 → 327057, WITHOUT POWER (0 odd values) | 327057 → 1283063 | 32 → 32, WITHOUT POWER | 608 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 65 | 4185 → 4185, WITHOUT POWER (0 odd values) | 4185 → 22566 | 608 → 608, WITHOUT POWER | 32 IDs, 0 shared | (2, 6): 608 → 352 | not closed |
| plain | 0 | 66 | 184691 → 184691, WITHOUT POWER (0 odd values) | 184691 → 722901 | 104 → 104, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 104 → 72 | not closed |
| plain | 0 | 67 | 72329 → 72329, WITHOUT POWER (0 odd values) | 72329 → 319725 | 24 → 24, WITHOUT POWER | 104 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 68 | 71354 → 71354, WITHOUT POWER (0 odd values) | 71354 → 313134 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 69 | 667 → 667, WITHOUT POWER (0 odd values) | 667 → 3898 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 70 | 3812 → 3812, WITHOUT POWER (0 odd values) | 3812 → 21713 | 544 → 544, WITHOUT POWER | 96 IDs, 0 shared | (0, 3): 544 → 288 | not closed |
| plain | 0 | 71 | 1787 → 1787, WITHOUT POWER (0 odd values) | 1787 → 9882 | 96 → 96, WITHOUT POWER | 544 IDs, 0 shared | (1, 5): 96 → 64 | not closed |
| plain | 0 | 72 | 1708 → 1708, WITHOUT POWER (0 odd values) | 1708 → 9808 | 32 → 32, WITHOUT POWER | 64 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 73 | 4532 → 4532, WITHOUT POWER (0 odd values) | 4532 → 23525 | 64 → 64, WITHOUT POWER | 32 IDs, 0 shared | (3, 6): 64 → 48 | not closed |
| plain | 0 | 74 | 37048 → 37048, WITHOUT POWER (0 odd values) | 37048 → 164168 | 120 → 120, WITHOUT POWER | 40 IDs, 0 shared | (1, 3): 120 → 88 | not closed |
| plain | 0 | 75 | 75462 → 75462, WITHOUT POWER (0 odd values) | 75462 → 325858 | 40 → 40, WITHOUT POWER | 120 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 76 | 64338 → 64338, WITHOUT POWER (0 odd values) | 64338 → 292211 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 77 | 4670 → 4670, WITHOUT POWER (0 odd values) | 4670 → 24058 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 78 | 170624 → 170624, WITHOUT POWER (0 odd values) | 170624 → 686695 | 48 → 48, WITHOUT POWER | 80 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 79 | 11505 → 11505, WITHOUT POWER (0 odd values) | 11505 → 55984 | 80 → 80, WITHOUT POWER | 48 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 80 | 5016 → 5016, WITHOUT POWER (0 odd values) | 5016 → 25701 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 81 | 60763 → 60763, WITHOUT POWER (0 odd values) | 60763 → 274464 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 82 | 78543 → 78543, WITHOUT POWER (0 odd values) | 78543 → 332908 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 83 | 27984 → 27984, WITHOUT POWER (0 odd values) | 27984 → 132929 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 84 | 26664 → 26664, WITHOUT POWER (0 odd values) | 26664 → 127524 | 112 → 112, WITHOUT POWER | 64 IDs, 0 shared | (1, 3): 112 → 80 | not closed |
| plain | 0 | 85 | 9121 → 9121, WITHOUT POWER (0 odd values) | 9121 → 47350 | 64 → 64, WITHOUT POWER | 112 IDs, 0 shared | (2, 3): 64 → 56 | not closed |
| plain | 0 | 86 | 1415425 → 1415425, WITHOUT POWER (0 odd values) | 1415425 → 4932063 | 24 → 24, WITHOUT POWER | 56 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 87 | 22129 → 22129, WITHOUT POWER (0 odd values) | 22129 → 109594 | 56 → 56, WITHOUT POWER | 24 IDs, 0 shared | (3, 6): 56 → 40 | not closed |
| plain | 0 | 88 | 132228 → 132228, WITHOUT POWER (0 odd values) | 132228 → 567819 | 24 → 24, WITHOUT POWER | 56 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 89 | 9632 → 9632, WITHOUT POWER (0 odd values) | 9632 → 49403 | 56 → 56, WITHOUT POWER | 24 IDs, 0 shared | (3, 2): 56 → 40 | not closed |
| plain | 0 | 90 | 63043 → 63043, WITHOUT POWER (0 odd values) | 63043 → 281194 | 32 → 32, WITHOUT POWER | 80 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 91 | 4765 → 4765, WITHOUT POWER (0 odd values) | 4765 → 24030 | 80 → 80, WITHOUT POWER | 32 IDs, 0 shared | (3, 2): 80 → 64 | not closed |
| plain | 0 | 92 | 163772 → 163772, WITHOUT POWER (0 odd values) | 163772 → 664744 | 96 → 96, WITHOUT POWER | 80 IDs, 0 shared | (1, 3): 96 → 64 | not closed |
| plain | 0 | 93 | 12094 → 12094, WITHOUT POWER (0 odd values) | 12094 → 60746 | 80 → 80, WITHOUT POWER | 96 IDs, 0 shared | (3, 2): 80 → 64 | not closed |
| plain | 0 | 94 | 313985 → 313985, WITHOUT POWER (0 odd values) | 313985 → 1245356 | 24 → 24, WITHOUT POWER | 56 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 95 | 29911 → 29911, WITHOUT POWER (0 odd values) | 29911 → 138886 | 56 → 56, WITHOUT POWER | 24 IDs, 0 shared | (3, 2): 56 → 40 | not closed |
| plain | 0 | 96 | 23320 → 23320, WITHOUT POWER (0 odd values) | 23320 → 112484 | 32 → 32, WITHOUT POWER | 80 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 97 | 59664 → 59664, WITHOUT POWER (0 odd values) | 59664 → 267882 | 80 → 80, WITHOUT POWER | 32 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 98 | 11672 → 11672, WITHOUT POWER (0 odd values) | 11672 → 56645 | 552 → 552, WITHOUT POWER | 552 IDs, 0 shared | (0, 3): 552 → 296 | not closed |
| plain | 0 | 99 | 28272 → 28272, WITHOUT POWER (0 odd values) | 28272 → 133647 | 552 → 552, WITHOUT POWER | 552 IDs, 0 shared | (2, 2): 552 → 296 | not closed |
| plain | 0 | 100 | 32676 → 32676, WITHOUT POWER (0 odd values) | 32676 → 147744 | 24 → 24, WITHOUT POWER | 88 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 101 | 1764 → 1764, WITHOUT POWER (0 odd values) | 1764 → 9672 | 88 → 88, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 102 | 56783 → 56783, WITHOUT POWER (0 odd values) | 56783 → 262400 | 48 → 48, WITHOUT POWER | 96 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 103 | 4729 → 4729, WITHOUT POWER (0 odd values) | 4729 → 24128 | 96 → 96, WITHOUT POWER | 48 IDs, 0 shared | (3, 6): 96 → 80 | not closed |
| plain | 0 | 104 | 31943 → 31943, WITHOUT POWER (0 odd values) | 31943 → 145003 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 105 | 9783 → 9783, WITHOUT POWER (0 odd values) | 9783 → 50510 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 106 | 10486 → 10486, WITHOUT POWER (0 odd values) | 10486 → 54245 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 107 | 148034 → 148034, WITHOUT POWER (0 odd values) | 148034 → 624525 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 108 | 146297 → 146297, WITHOUT POWER (0 odd values) | 146297 → 620980 | 24 → 24, WITHOUT POWER | 88 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 109 | 62912 → 62912, WITHOUT POWER (0 odd values) | 62912 → 281135 | 88 → 88, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 110 | 336865 → 336865, WITHOUT POWER (0 odd values) | 336865 → 1312530 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 111 | 2853322 → 2853322, WITHOUT POWER (0 odd values) | 2853322 → 9172703 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 112 | 240 → 240, WITHOUT POWER (0 odd values) | 240 → 1462 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 113 | 470 → 470, WITHOUT POWER (0 odd values) | 470 → 3121 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 114 | 5492 → 5492, WITHOUT POWER (0 odd values) | 5492 → 28102 | 32 → 32, WITHOUT POWER | 96 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 115 | 12350 → 12350, WITHOUT POWER (0 odd values) | 12350 → 60087 | 96 → 96, WITHOUT POWER | 32 IDs, 0 shared | (1, 3): 96 → 64 | not closed |
| plain | 0 | 116 | 12892 → 12892, WITHOUT POWER (0 odd values) | 12892 → 63343 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 117 | 31894 → 31894, WITHOUT POWER (0 odd values) | 31894 → 145348 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 118 | 28123 → 28123, WITHOUT POWER (0 odd values) | 28123 → 132833 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 119 | 56820 → 56820, WITHOUT POWER (0 odd values) | 56820 → 261343 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 120 | 1402 → 1402, WITHOUT POWER (0 odd values) | 1402 → 7804 | 56 → 56, WITHOUT POWER | 680 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 121 | 29312 → 29312, WITHOUT POWER (0 odd values) | 29312 → 136841 | 680 → 680, WITHOUT POWER | 56 IDs, 0 shared | (2, 2): 680 → 424 | not closed |
| plain | 0 | 122 | 24922 → 24922, WITHOUT POWER (0 odd values) | 24922 → 122892 | 32 → 32, WITHOUT POWER | 128 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 123 | 10609 → 10609, WITHOUT POWER (0 odd values) | 10609 → 53848 | 128 → 128, WITHOUT POWER | 32 IDs, 0 shared | (1, 3): 128 → 96 | not closed |
| plain | 0 | 124 | 373650 → 373650, WITHOUT POWER (0 odd values) | 373650 → 1429834 | 48 → 48, WITHOUT POWER | 80 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 125 | 197038 → 197038, WITHOUT POWER (0 odd values) | 197038 → 771551 | 80 → 80, WITHOUT POWER | 48 IDs, 0 shared | (3, 2): 80 → 64 | not closed |
| plain | 0 | 126 | 748055 → 748055, WITHOUT POWER (0 odd values) | 748055 → 2705231 | 40 → 40, WITHOUT POWER | 152 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 127 | 13430 → 13430, WITHOUT POWER (0 odd values) | 13430 → 65499 | 152 → 152, WITHOUT POWER | 40 IDs, 0 shared | (1, 5): 152 → 120 | not closed |
| plain | 0 | 128 | 27103 → 27103, WITHOUT POWER (0 odd values) | 27103 → 129671 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 129 | 5577637 → 5577637, WITHOUT POWER (0 odd values) | 5577637 → 16765749 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 130 | 11257 → 11257, WITHOUT POWER (0 odd values) | 11257 → 56788 | 40 → 40, WITHOUT POWER | 56 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 131 | 147634 → 147634, WITHOUT POWER (0 odd values) | 147634 → 623077 | 56 → 56, WITHOUT POWER | 40 IDs, 0 shared | (3, 6): 56 → 40 | not closed |
| plain | 0 | 132 | 28533 → 28533, WITHOUT POWER (0 odd values) | 28533 → 134125 | 120 → 120, WITHOUT POWER | 72 IDs, 0 shared | (1, 3): 120 → 88 | not closed |
| plain | 0 | 133 | 318257 → 318257, WITHOUT POWER (0 odd values) | 318257 → 1261370 | 72 → 72, WITHOUT POWER | 120 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 134 | 63887 → 63887, WITHOUT POWER (0 odd values) | 63887 → 282486 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 135 | 22409 → 22409, WITHOUT POWER (0 odd values) | 22409 → 109487 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 136 | 24432 → 24432, WITHOUT POWER (0 odd values) | 24432 → 116704 | 32 → 32, WITHOUT POWER | 96 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 137 | 69055 → 69055, WITHOUT POWER (0 odd values) | 69055 → 299583 | 96 → 96, WITHOUT POWER | 32 IDs, 0 shared | (1, 5): 96 → 64 | not closed |
| plain | 0 | 138 | 9787 → 9787, WITHOUT POWER (0 odd values) | 9787 → 50655 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 139 | 28571 → 28571, WITHOUT POWER (0 odd values) | 28571 → 134273 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 140 | 4208 → 4208, WITHOUT POWER (0 odd values) | 4208 → 22159 | 104 → 104, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 104 → 72 | not closed |
| plain | 0 | 141 | 12908 → 12908, WITHOUT POWER (0 odd values) | 12908 → 63761 | 24 → 24, WITHOUT POWER | 104 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 142 | 9866 → 9866, WITHOUT POWER (0 odd values) | 9866 → 50697 | 8224 → 8224, WITHOUT POWER | 96 IDs, 0 shared | (1, 6): 8224 → 4128 | not closed |
| plain | 0 | 143 | 23768 → 23768, WITHOUT POWER (0 odd values) | 23768 → 116149 | 96 → 96, WITHOUT POWER | 8224 IDs, 0 shared | (1, 5): 96 → 64 | not closed |
| plain | 0 | 144 | 66524 → 66524, WITHOUT POWER (0 odd values) | 66524 → 293253 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 145 | 32850 → 32850, WITHOUT POWER (0 odd values) | 32850 → 147456 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 146 | 23838 → 23838, WITHOUT POWER (0 odd values) | 23838 → 116810 | 96 → 96, WITHOUT POWER | 48 IDs, 0 shared | (1, 3): 96 → 64 | not closed |
| plain | 0 | 147 | 373096 → 373096, WITHOUT POWER (0 odd values) | 373096 → 1426470 | 48 → 48, WITHOUT POWER | 96 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 148 | 68777 → 68777, WITHOUT POWER (0 odd values) | 68777 → 306970 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 149 | 31538 → 31538, WITHOUT POWER (0 odd values) | 31538 → 147762 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 150 | 4830 → 4830, WITHOUT POWER (0 odd values) | 4830 → 25160 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 151 | 84426 → 84426, WITHOUT POWER (0 odd values) | 84426 → 350173 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 152 | 217 → 217, WITHOUT POWER (0 odd values) | 217 → 1390 | 56 → 56, WITHOUT POWER | 131096 IDs, 0 shared | (3, 2): 56 → 40 | not closed |
| plain | 0 | 153 | 30264 → 30264, WITHOUT POWER (0 odd values) | 30264 → 136848 | 131096 → 131096, WITHOUT POWER | 56 IDs, 0 shared | (4, 0): 131096 → 24 | not closed |
| plain | 0 | 154 | 106 → 106, WITHOUT POWER (0 odd values) | 106 → 604 | 144 → 144, WITHOUT POWER | 96 IDs, 0 shared | (1, 3): 144 → 112 | not closed |
| plain | 0 | 155 | 13881 → 13881, WITHOUT POWER (0 odd values) | 13881 → 66962 | 96 → 96, WITHOUT POWER | 144 IDs, 0 shared | (3, 6): 96 → 80 | not closed |
| plain | 0 | 156 | 81573 → 81573, WITHOUT POWER (0 odd values) | 81573 → 343801 | 64 → 64, WITHOUT POWER | 80 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 157 | 150330 → 150330, WITHOUT POWER (0 odd values) | 150330 → 630056 | 80 → 80, WITHOUT POWER | 64 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 158 | 4037 → 4037, WITHOUT POWER (0 odd values) | 4037 → 21491 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 2): 72 → 56 | not closed |
| plain | 0 | 159 | 9186 → 9186, WITHOUT POWER (0 odd values) | 9186 → 47549 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 160 | 11353 → 11353, WITHOUT POWER (0 odd values) | 11353 → 57311 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 161 | 28747 → 28747, WITHOUT POWER (0 odd values) | 28747 → 134194 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 162 | 5012 → 5012, WITHOUT POWER (0 odd values) | 5012 → 26441 | 24 → 24, WITHOUT POWER | 88 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 163 | 12582 → 12582, WITHOUT POWER (0 odd values) | 12582 → 62692 | 88 → 88, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 164 | 84876 → 84876, WITHOUT POWER (0 odd values) | 84876 → 352994 | 24 → 24, WITHOUT POWER | 536 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 165 | 153079 → 153079, WITHOUT POWER (0 odd values) | 153079 → 641410 | 536 → 536, WITHOUT POWER | 24 IDs, 0 shared | (2, 6): 536 → 280 | not closed |
| plain | 0 | 166 | 3965 → 3965, WITHOUT POWER (0 odd values) | 3965 → 22215 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 167 | 11728 → 11728, WITHOUT POWER (0 odd values) | 11728 → 56252 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 168 | 1481 → 1481, WITHOUT POWER (0 odd values) | 1481 → 8080 | 48 → 48, WITHOUT POWER | 64 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 169 | 28056 → 28056, WITHOUT POWER (0 odd values) | 28056 → 132120 | 64 → 64, WITHOUT POWER | 48 IDs, 0 shared | (2, 3): 64 → 56 | not closed |
| plain | 0 | 170 | 25429 → 25429, WITHOUT POWER (0 odd values) | 25429 → 123310 | 24 → 24, WITHOUT POWER | 120 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 171 | 13230 → 13230, WITHOUT POWER (0 odd values) | 13230 → 63713 | 120 → 120, WITHOUT POWER | 24 IDs, 0 shared | (1, 3): 120 → 88 | not closed |
| plain | 0 | 172 | 77547 → 77547, WITHOUT POWER (0 odd values) | 77547 → 331371 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 173 | 31979 → 31979, WITHOUT POWER (0 odd values) | 31979 → 148499 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 6): 72 → 56 | not closed |
| plain | 0 | 174 | 164284 → 164284, WITHOUT POWER (0 odd values) | 164284 → 673392 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 175 | 1669 → 1669, WITHOUT POWER (0 odd values) | 1669 → 9520 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 176 | 21410 → 21410, WITHOUT POWER (0 odd values) | 21410 → 105849 | 40 → 40, WITHOUT POWER | 88 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 177 | 64139 → 64139, WITHOUT POWER (0 odd values) | 64139 → 282687 | 88 → 88, WITHOUT POWER | 40 IDs, 0 shared | (1, 5): 88 → 56 | not closed |
| plain | 0 | 178 | 9038 → 9038, WITHOUT POWER (0 odd values) | 9038 → 47068 | 48 → 48, WITHOUT POWER | 80 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 179 | 28681 → 28681, WITHOUT POWER (0 odd values) | 28681 → 134280 | 80 → 80, WITHOUT POWER | 48 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 180 | 148101 → 148101, WITHOUT POWER (0 odd values) | 148101 → 623156 | 32 → 32, WITHOUT POWER | 128 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 181 | 13097 → 13097, WITHOUT POWER (0 odd values) | 13097 → 63070 | 128 → 128, WITHOUT POWER | 32 IDs, 0 shared | (1, 3): 128 → 96 | not closed |
| plain | 0 | 182 | 362173 → 362173, WITHOUT POWER (0 odd values) | 362173 → 1371908 | 56 → 56, WITHOUT POWER | 104 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 183 | 31760 → 31760, WITHOUT POWER (0 odd values) | 31760 → 145091 | 104 → 104, WITHOUT POWER | 56 IDs, 0 shared | (1, 5): 104 → 72 | not closed |
| plain | 0 | 184 | 26855 → 26855, WITHOUT POWER (0 odd values) | 26855 → 127806 | 72 → 72, WITHOUT POWER | 24 IDs, 0 shared | (3, 2): 72 → 56 | not closed |
| plain | 0 | 185 | 9782 → 9782, WITHOUT POWER (0 odd values) | 9782 → 50100 | 24 → 24, WITHOUT POWER | 72 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 186 | 241 → 241, WITHOUT POWER (0 odd values) | 241 → 1383 | 64 → 64, WITHOUT POWER | 32 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 187 | 4311 → 4311, WITHOUT POWER (0 odd values) | 4311 → 22911 | 32 → 32, WITHOUT POWER | 64 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 188 | 745579 → 745579, WITHOUT POWER (0 odd values) | 745579 → 2702348 | 64 → 64, WITHOUT POWER | 96 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 189 | 312264 → 312264, WITHOUT POWER (0 odd values) | 312264 → 1242975 | 96 → 96, WITHOUT POWER | 64 IDs, 0 shared | (1, 3): 96 → 64 | not closed |
| plain | 0 | 190 | 69149 → 69149, WITHOUT POWER (0 odd values) | 69149 → 300045 | 72 → 72, WITHOUT POWER | 24 IDs, 0 shared | (3, 2): 72 → 56 | not closed |
| plain | 0 | 191 | 646171 → 646171, WITHOUT POWER (0 odd values) | 646171 → 2433765 | 24 → 24, WITHOUT POWER | 72 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 192 | 57046 → 57046, WITHOUT POWER (0 odd values) | 57046 → 262275 | 56 → 56, WITHOUT POWER | 2152 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 193 | 27993 → 27993, WITHOUT POWER (0 odd values) | 27993 → 132334 | 2152 → 2152, WITHOUT POWER | 56 IDs, 0 shared | (3, 7): 2152 → 1128 | not closed |
| plain | 0 | 194 | 30229 → 30229, WITHOUT POWER (0 odd values) | 30229 → 139640 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 195 | 11205 → 11205, WITHOUT POWER (0 odd values) | 11205 → 56731 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 196 | 11421 → 11421, WITHOUT POWER (0 odd values) | 11421 → 55435 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 197 | 4376 → 4376, WITHOUT POWER (0 odd values) | 4376 → 23157 | 48 → 48, WITHOUT POWER | 48 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 198 | 25042 → 25042, WITHOUT POWER (0 odd values) | 25042 → 118516 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 199 | 9748 → 9748, WITHOUT POWER (0 odd values) | 9748 → 49619 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 200 | 9559 → 9559, WITHOUT POWER (0 odd values) | 9559 → 49710 | 40 → 40, WITHOUT POWER | 152 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 201 | 680260 → 680260, WITHOUT POWER (0 odd values) | 680260 → 2512039 | 152 → 152, WITHOUT POWER | 40 IDs, 0 shared | (1, 3): 152 → 120 | not closed |
| plain | 0 | 202 | 148218 → 148218, WITHOUT POWER (0 odd values) | 148218 → 624324 | 64 → 64, WITHOUT POWER | 96 IDs, 0 shared | (2, 5): 64 → 56 | not closed |
| plain | 0 | 203 | 325664 → 325664, WITHOUT POWER (0 odd values) | 325664 → 1281281 | 96 → 96, WITHOUT POWER | 64 IDs, 0 shared | (3, 2): 96 → 80 | not closed |
| plain | 0 | 204 | 11342 → 11342, WITHOUT POWER (0 odd values) | 11342 → 57170 | 32 → 32, WITHOUT POWER | 64 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 205 | 29063 → 29063, WITHOUT POWER (0 odd values) | 29063 → 134165 | 64 → 64, WITHOUT POWER | 32 IDs, 0 shared | (3, 2): 64 → 48 | not closed |
| plain | 0 | 206 | 773653 → 773653, WITHOUT POWER (0 odd values) | 773653 → 2770418 | 72 → 72, WITHOUT POWER | 120 IDs, 0 shared | (2, 3): 72 → 64 | not closed |
| plain | 0 | 207 | 60176 → 60176, WITHOUT POWER (0 odd values) | 60176 → 274582 | 120 → 120, WITHOUT POWER | 72 IDs, 0 shared | (3, 2): 120 → 104 | not closed |
| plain | 0 | 208 | 3846 → 3846, WITHOUT POWER (0 odd values) | 3846 → 20904 | 48 → 48, WITHOUT POWER | 96 IDs, 0 shared | (2, 5): 48 → 40 | not closed |
| plain | 0 | 209 | 54113 → 54113, WITHOUT POWER (0 odd values) | 54113 → 252878 | 96 → 96, WITHOUT POWER | 48 IDs, 0 shared | (3, 6): 96 → 80 | not closed |
| plain | 0 | 210 | 78277 → 78277, WITHOUT POWER (0 odd values) | 78277 → 332667 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 211 | 773536 → 773536, WITHOUT POWER (0 odd values) | 773536 → 2769168 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 212 | 903 → 903, WITHOUT POWER (0 odd values) | 903 → 4933 | 552 → 552, WITHOUT POWER | 40 IDs, 0 shared | (0, 3): 552 → 296 | not closed |
| plain | 0 | 213 | 230 → 230, WITHOUT POWER (0 odd values) | 230 → 1368 | 40 → 40, WITHOUT POWER | 552 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 214 | 2119 → 2119, WITHOUT POWER (0 odd values) | 2119 → 11177 | 48 → 48, WITHOUT POWER | 160 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 215 | 587 → 587, WITHOUT POWER (0 odd values) | 587 → 3491 | 160 → 160, WITHOUT POWER | 48 IDs, 0 shared | (1, 3): 160 → 128 | not closed |
| plain | 0 | 216 | 163583 → 163583, WITHOUT POWER (0 odd values) | 163583 → 665349 | 48 → 48, WITHOUT POWER | 128 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 217 | 13674 → 13674, WITHOUT POWER (0 odd values) | 13674 → 66517 | 128 → 128, WITHOUT POWER | 48 IDs, 0 shared | (1, 5): 128 → 96 | not closed |
| plain | 0 | 218 | 70913 → 70913, WITHOUT POWER (0 odd values) | 70913 → 311823 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 219 | 183049 → 183049, WITHOUT POWER (0 odd values) | 183049 → 738513 | 24 → 24, WITHOUT POWER | 24 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 220 | 148151 → 148151, WITHOUT POWER (0 odd values) | 148151 → 624317 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 221 | 10557 → 10557, WITHOUT POWER (0 odd values) | 10557 → 54015 | 40 → 40, WITHOUT POWER | 40 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 222 | 11377 → 11377, WITHOUT POWER (0 odd values) | 11377 → 56108 | 32 → 32, WITHOUT POWER | 176 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 223 | 33377 → 33377, WITHOUT POWER (0 odd values) | 33377 → 151241 | 176 → 176, WITHOUT POWER | 32 IDs, 0 shared | (1, 3): 176 → 144 | not closed |
| plain | 0 | 224 | 4486 → 4486, WITHOUT POWER (0 odd values) | 4486 → 23798 | 24 → 24, WITHOUT POWER | 120 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 225 | 12532 → 12532, WITHOUT POWER (0 odd values) | 12532 → 62999 | 120 → 120, WITHOUT POWER | 24 IDs, 0 shared | (1, 5): 120 → 88 | not closed |
| plain | 0 | 226 | 72473 → 72473, WITHOUT POWER (0 odd values) | 72473 → 313272 | 64 → 64, WITHOUT POWER | 80 IDs, 0 shared | (2, 5): 64 → 56 | not closed |
| plain | 0 | 227 | 5293 → 5293, WITHOUT POWER (0 odd values) | 5293 → 27218 | 80 → 80, WITHOUT POWER | 64 IDs, 0 shared | (2, 3): 80 → 72 | not closed |
| plain | 0 | 228 | 170071 → 170071, WITHOUT POWER (0 odd values) | 170071 → 688120 | 32 → 32, WITHOUT POWER | 48 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 229 | 11713 → 11713, WITHOUT POWER (0 odd values) | 11713 → 57971 | 48 → 48, WITHOUT POWER | 32 IDs, 0 shared | (2, 3): 48 → 40 | not closed |
| plain | 0 | 230 | 320148 → 320148, WITHOUT POWER (0 odd values) | 320148 → 1269298 | 120 → 120, WITHOUT POWER | 131224 IDs, 0 shared | (1, 3): 120 → 88 | not closed |
| plain | 0 | 231 | 524 → 524, WITHOUT POWER (0 odd values) | 524 → 3095 | 131224 → 131224, WITHOUT POWER | 120 IDs, 0 shared | (4, 0): 131224 → 152 | not closed |
| plain | 0 | 232 | 4949 → 4949, WITHOUT POWER (0 odd values) | 4949 → 25045 | 40 → 40, WITHOUT POWER | 72 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 233 | 1484 → 1484, WITHOUT POWER (0 odd values) | 1484 → 8319 | 72 → 72, WITHOUT POWER | 40 IDs, 0 shared | (3, 2): 72 → 56 | not closed |
| plain | 0 | 234 | 68720 → 68720, WITHOUT POWER (0 odd values) | 68720 → 306767 | 32 → 32, WITHOUT POWER | 80 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 235 | 32512 → 32512, WITHOUT POWER (0 odd values) | 32512 → 147217 | 80 → 80, WITHOUT POWER | 32 IDs, 0 shared | (3, 2): 80 → 64 | not closed |
| plain | 0 | 236 | 36219 → 36219, WITHOUT POWER (0 odd values) | 36219 → 161061 | 48 → 48, WITHOUT POWER | 96 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 237 | 13255 → 13255, WITHOUT POWER (0 odd values) | 13255 → 64020 | 96 → 96, WITHOUT POWER | 48 IDs, 0 shared | (3, 2): 96 → 80 | not closed |
| plain | 0 | 238 | 68453 → 68453, WITHOUT POWER (0 odd values) | 68453 → 306035 | 88 → 88, WITHOUT POWER | 56 IDs, 0 shared | (1, 3): 88 → 56 | not closed |
| plain | 0 | 239 | 26488 → 26488, WITHOUT POWER (0 odd values) | 26488 → 125614 | 56 → 56, WITHOUT POWER | 88 IDs, 0 shared | (3, 2): 56 → 40 | not closed |
| plain | 0 | 240 | 320304 → 320304, WITHOUT POWER (0 odd values) | 320304 → 1268235 | 624 → 624, WITHOUT POWER | 48 IDs, 0 shared | (0, 3): 624 → 368 | not closed |
| plain | 0 | 241 | 23402 → 23402, WITHOUT POWER (0 odd values) | 23402 → 113060 | 48 → 48, WITHOUT POWER | 624 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 242 | 163941 → 163941, WITHOUT POWER (0 odd values) | 163941 → 664327 | 40 → 40, WITHOUT POWER | 24 IDs, 0 shared | (2, 3): 40 → 32 | not closed |
| plain | 0 | 243 | 326425 → 326425, WITHOUT POWER (0 odd values) | 326425 → 1280342 | 24 → 24, WITHOUT POWER | 40 IDs, 0 shared | (0, 4): 24 → 22 | not closed |
| plain | 0 | 244 | 13470 → 13470, WITHOUT POWER (0 odd values) | 13470 → 64596 | 56 → 56, WITHOUT POWER | 2088 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 245 | 536 → 536, WITHOUT POWER (0 odd values) | 536 → 3113 | 2088 → 2088, WITHOUT POWER | 56 IDs, 0 shared | (3, 1): 2088 → 1064 | not closed |
| plain | 0 | 246 | 29317 → 29317, WITHOUT POWER (0 odd values) | 29317 → 136778 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 247 | 60071 → 60071, WITHOUT POWER (0 odd values) | 60071 → 270239 | 32 → 32, WITHOUT POWER | 32 IDs, 0 shared | (3, 5): 32 → 28 | not closed |
| plain | 0 | 248 | 64061 → 64061, WITHOUT POWER (0 odd values) | 64061 → 283000 | 112 → 112, WITHOUT POWER | 80 IDs, 0 shared | (1, 3): 112 → 80 | not closed |
| plain | 0 | 249 | 33983 → 33983, WITHOUT POWER (0 odd values) | 33983 → 151521 | 80 → 80, WITHOUT POWER | 112 IDs, 0 shared | (3, 6): 80 → 64 | not closed |
| plain | 0 | 250 | 30683 → 30683, WITHOUT POWER (0 odd values) | 30683 → 139003 | 1080 → 1080, WITHOUT POWER | 40 IDs, 0 shared | (4, 1): 1080 → 568 | not closed |
| plain | 0 | 251 | 12065 → 12065, WITHOUT POWER (0 odd values) | 12065 → 60819 | 40 → 40, WITHOUT POWER | 1080 IDs, 0 shared | (4, 2): 40 → 32 | not closed |
| plain | 0 | 252 | 313100 → 313100, WITHOUT POWER (0 odd values) | 313100 → 1244843 | 56 → 56, WITHOUT POWER | 40 IDs, 0 shared | (2, 3): 56 → 48 | not closed |
| plain | 0 | 253 | 3946 → 3946, WITHOUT POWER (0 odd values) | 3946 → 21426 | 40 → 40, WITHOUT POWER | 56 IDs, 0 shared | (2, 5): 40 → 32 | not closed |
| plain | 0 | 254 | 653510 → 653510, WITHOUT POWER (0 odd values) | 653510 → 2442431 | 48 → 48, WITHOUT POWER | 80 IDs, 0 shared | (4, 2): 48 → 40 | not closed |
| plain | 0 | 255 | 10389 → 10389, WITHOUT POWER (0 odd values) | 10389 → 52518 | 80 → 80, WITHOUT POWER | 48 IDs, 0 shared | (3, 6): 80 → 64 | not closed |

</details>
