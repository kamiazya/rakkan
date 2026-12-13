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
