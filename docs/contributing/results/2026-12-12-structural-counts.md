# How many IDs the structural criteria remove: exact counts over all 2³² IDs (2026-12-12)

**Status of this file.** The section "Preregistration" was written and committed before any count below was run. The sections after it were added once the counts had run. The preregistration is not edited afterwards. Where a result departs from it, the departure is stated in the results.

Terms follow [valid IDs](../../reference/valid-id-space.md) (`vids-0.1`): the nominal IDs `N`, the structurally admissible IDs `A` (`A = N` for the current formats), and per criterion the status `pass`, `fail` or `unknown`.

## Preregistration

### Question

For each current format, how many of the 2³² IDs does each structural criterion set to `fail`, and how many does it set to `fail` under both criteria? The formats and levels are those of [formats](../../reference/formats.md):

| Format | Code | Levels | Decoder radius `t` |
|---|---|---|---|
| `rakkan-poc/parity/c1-blue` | parity | `L` | 0 |
| `rakkan-poc/parity/c4-luma` | parity | `M`, `H` | 1 |
| `rakkan-poc/plain/c1-blue` | plain | (legacy, no level) | 0 |

Keys: member 0 (the PoC seed) and members 11 and 38 of the seed family.

### The two criteria

The notation follows [shifted tiles](2026-12-05-shift-codes.md): `p(x)` is the packet of ID `x` under the format's code, `g` the key's 64 chips, `m(x) = p(x) ⊕ g` the mark, and `σ` one of the 63 cyclic shifts of the 8 × 8 tile by whole chips (not the identity).

- **Shift criterion `C_shift(t)`.** It fails for `x` if some shift `σ` makes the moved, unmasked read `σ(m(x)) ⊕ g` lie within `t` bits of the packet of another ID `y ≠ x`. This is the criterion of F-092 (102 IDs at `L`, member 0). Reads within `t` bits of `x`'s own packet do not count. At `M` and `H` this covers only the 63 whole-chip phases (sub-chip offset `(0, 0)`). The sub-chip phases of `c = 4` are the risk model of F-093 to F-095, which is not structural and is out of scope here.
- **Smoothness criterion `C_smooth(T)`.** It fails for `x` if `smoothness(p(x) ⊕ g) ≥ T`, with `T = 88` (F-097). `smoothness` is `rakkan_detect::smoothness`.

For each format, key and radius the counts reported are `|fail(C_shift)|`, `|fail(C_smooth)|` and `|fail(C_shift) ∩ fail(C_smooth)|`. The union follows from these three.

### How it is counted

A new subcommand, `rakkan-phases structural`, does the counting.

- **`fail(C_shift)`.** These IDs are the solutions of the linear systems of `moved_reads` (the 63 maps with `sym = 0`, error patterns of weight at most `t`, `other` true). Every solution is checked by computing its read word, as `moved_reads` already does. The partner `y` is the ID of the packet read.
- **`fail(C_smooth)`.** Every one of the 2³² IDs is enumerated in Gray-code order, as in `rakkan-phases smooth`, but with the code and the key as parameters. The output is a histogram of smoothness and the list of IDs at or above 88.
- **The overlap.** The smoothness of each ID in `fail(C_shift)` is computed directly, and checked against the list.
- **The partner relation, F-092's open question.** For each `x` in `fail(C_shift)` the program records every pair `(σ, y)`. It reports:
  - whether every `y` is in `fail(C_shift)`;
  - whether the relation is symmetric, that is whether `y` reads as `x` through some shift (derived for `t = 0` through `σ⁻¹`, but checked here by computation);
  - the sizes of the connected components of the relation.

  The hypothesis is that at `L`, member 0, the 102 IDs form **51 components of size 2**, each a pair whose marks are shifts of each other. No size is predicted for the other keys or codes.

Heavy work runs on at most 3 threads under `ulimit -v 8388608` and `MALLOC_ARENA_MAX=2`. The machine has no shared lock script for heavy runs.

### Expected values: member 0, parity

The first four values are reproduced counts. They are not new predictions.

| Quantity | Expected | Source |
|---|---|---|
| `\|fail(C_shift(0))\|` | 102 | F-092, `rakkan-phases exact` |
| `\|fail(C_shift(1))\|` | 102, the same set as at `t = 0` | F-092, F-006 (weight parity) |
| `\|fail(C_smooth(88))\|` | 177,487 | F-097, `rakkan-phases smooth` |
| overlap | 0 | F-097, note |
| components of the partner relation at `t = 0` | 51 of size 2 | hypothesis (this file) |

For members 11 and 38 and for the plain code there is no prediction for the smoothness or overlap counts. The shift counts at `r ≤ 0` are already published: member 11, parity: 110; member 38, parity: 102; member 0, plain: 72 ([shifted tiles](2026-12-05-shift-codes.md) §2). These are reproduced and must match.

### If a value does not match

- If a reproduced count (the table above, or a published shift count) differs:
  - stop and report the discrepancy as a result;
  - find which count is wrong using the independent oracle below and the existing tools (`exact`, `smooth`, `shifts`);
  - do not change the new code until it matches. A change is made only once a defect is named, and the defect is reported.
- If the pair hypothesis fails, report the component sizes as found. A failed hypothesis is a result, not an error.
- If the oracle disagrees with the algebra for any sampled ID, the counts are not reported as `counted` until the cause is found.

### Independent oracle (tested)

A test decodes with `rakkan_detect::Decoder::new(code, t)`, a separate implementation from the linear algebra. The sample is every ID in `fail(C_shift)` plus 20,000 random IDs, for member 0 and member 11 and both codes at their radii. For each sampled ID and each of the 63 shifts, the test:
- shifts the mark;
- removes the mask;
- decodes the result with all-equal `z`.

An ID is in `fail(C_shift)` if and only if some shift decodes to a packet of another ID. The decoder refuses a tie between two packets. No tie can occur at these radii: two packets within `t` bits of one word would be at most `2t ≤ 2` apart, below the minimum distances 8 (parity) and 4 (plain).

### Negative controls

Each control breaks one part of a criterion on purpose. The count it gives must differ from the unbroken count. A control whose count does not change is reported as **without power**, not as passed.

1. **Threshold 87 instead of 88.** `|fail(C_smooth)|` must change.
2. **The "another ID" filter removed.** Reads of an ID's own packet are counted too. `|fail(C_shift)|` must change for at least one row. If own reads are 0 for every row at these radii, this control is without power.
3. **The wrong key.** The shift criterion is computed with member 1's mask while the reads are checked with member 0's. `fail(C_shift)` must differ from the unbroken set.
4. **One contributing shift left out.** The shift giving the most IDs is dropped. `|fail(C_shift)|` must fall.
5. **A broken partner.** The partner is taken as `y ⊕ 1` instead of `y`. The pair check must fail: "every partner is in `fail(C_shift)`" must not hold.

### What this does not count

- Reading quality on images: misattribution and missed reads. That is the next stage of kamiazya/rakkan#37.
- The 448 maps with a turn or mirror: no level reads them (F-122).
- Members other than 0, 11 and 38.
- Any change of format, default, or issuing rule. Nothing here changes what is issued.

## Results

Each count below is over all 2³² IDs (counted), from `rakkan-phases structural 0,11,38 3`. The partner groups also come from `rakkan-phases exact`. The oracle and the hand-built relation are tests.

### Counts per format, key and radius

`fail` counts the IDs that the criterion sets to `fail`. Every other ID passes it: both criteria are counted, so no ID is `unknown` under either.

| Format | Level | `t` | Member | Shift criterion | Smoothness criterion (`T = 88`) | Both | Either | Partner groups |
|---|---|---|---|---|---|---|---|---|
| parity, `c1-blue` | `L` | 0 | 0 | **102** | **177,487** | **0** | 177,589 | **51 pairs** |
| parity, `c4-luma` | `M`, `H` | 1 | 0 | **102** | 177,487 | 0 | 177,589 | 51 pairs |
| parity, `c1-blue` | `L` | 0 | 11 | 110 | 176,777 | 0 | 176,887 | 55 pairs |
| parity, `c4-luma` | `M`, `H` | 1 | 11 | 110 | 176,777 | 0 | 176,887 | 55 pairs |
| parity, `c1-blue` | `L` | 0 | 38 | 102 | 176,503 | 0 | 176,605 | 51 pairs |
| parity, `c4-luma` | `M`, `H` | 1 | 38 | 102 | 176,503 | 0 | 176,605 | 51 pairs |
| plain, `c1-blue` | (legacy) | 0 | 0 | 72 | 28,775 | 0 | 28,847 | 36 pairs |
| plain, `c1-blue` | (legacy) | 0 | 11 | 48 | 32,362 | 0 | 32,410 | 24 pairs |
| plain, `c1-blue` | (legacy) | 0 | 38 | 40 | 4,207 | 0 | 4,247 | 20 pairs |

- **The structural criteria leave `|E| = 2³² − (either)` IDs.** For member 0 that is `2³² − 177,589`, the baseline of [valid IDs](../../reference/valid-id-space.md) §4, now counted directly rather than added up from two sources. For members 11 and 38 the union is 176,887 and 176,605. For each parity key, smoothness accounts for more than 99.9 % of the union.
- **The two criteria never overlap.** No row has an ID that fails both. This is counted, not explained: the largest smoothness among member 0's 102 IDs is 78, below 84 (`exact`).
- **Radius 1 adds nothing.** At `M` and `H` the shift criterion gives the same set as at `L` for every parity key. The weight-parity argument predicts this (F-006).
- **The partner relation is a perfect matching in every row.** It is closed (every partner is itself a failure) and symmetric. Each component is a pair `{x, y}` whose marks are shifts of each other: `m(y) = σ(m(x))` for one shift `σ`, and `m(x) = σ⁻¹(m(y))`. No ID has two partners and no group has three IDs. For member 0, `exact` lists the 51 pairs with their shifts. The first is `41,814,695 ↔ 4,086,189,328` at `(1, 4)`, the pair of example C3 in [valid IDs](../../reference/valid-id-space.md) §5.
- **Plain counts are for the legacy format.** F-097's rule was stated for the parity packet, so the plain smoothness counts only show what the same criterion would remove there.

### Checks against the preregistration

| Preregistered | Found |
|---|---|
| member 0, parity, `t = 0`: 102 | 102 |
| member 0, parity, `t = 1`: 102, the same set | 102, the same set (`exact` asserts it) |
| member 0, parity, smoothness ≥ 88: 177,487 | 177,487 (also `rakkan-phases smooth`, unchanged) |
| member 0, overlap 0 | 0, by the list and by direct computation (asserted equal) |
| published `r ≤ 0` shift counts: member 11 parity 110, member 38 parity 102, member 0 plain 72 | 110, 102, 72 |
| hypothesis: 51 pairs | 51 pairs; holds |

Every reproduced count matched on the first run, so the mismatch rule was not used. The algebra (`moved_reads`) and the earlier path (`aliases` in `exact`) give the same 102 IDs; `exact` asserts it.

### The independent oracle (tested)

`shift_fails_agree_with_the_decoder` decodes every one of the 63 shifts of each sampled mark with `rakkan_detect::Decoder`. Members 0 and 11 are sampled, for parity at `t = 0, 1, 2` and plain at `t = 0`. For every sampled ID, the set of `(shift, ID read)` that the decoder finds equals the one the algebra finds.

**Departure from the plan.** Radius 2 was added to the oracle. At `t ≤ 1` no ID is read as its own packet, and no error pattern of nonzero weight solves (all distances are even). A mutation that counted own reads, or that dropped the error pattern from the partner, therefore passed the planned test. With radius 2 both are caught.

Mutation checks, each applied alone:
- own reads counted as failures: test fails;
- the partner computed without the error pattern: test fails;
- error patterns of weight `t` dropped: test fails;
- symmetry computed with `or` instead of `and`: the hand-built relation test fails;
- components never merged: the hand-built relation test fails.

### Negative controls

| Control | Result |
|---|---|
| 1. `T` 88 → 87 | **without power**: the count is unchanged in every row. Every smoothness is even. `popcount(x ⊕ π x)` is even for a permutation `π` (derived), and the program counts 0 IDs at an odd value. So `≥ 87` and `≥ 88` are the same criterion. |
| 1'. `T` 88 → 86, **added after the run** in place of 1 | changes every row: member 0 parity 177,487 → 636,883; member 11 176,777 → 635,872; member 38 176,503 → 636,505; plain 28,775 → 133,900, 32,362 → 150,157, 4,207 → 23,043 |
| 2. Own reads counted | **without power**, as the plan allowed: no ID is read as its own packet at `t ≤ 1` for these keys, so the count is unchanged. The oracle covers own reads at `t = 2` instead. |
| 3. Key of member `n ⊕ 1` (run differently from the plan; see Departures) | changes every row: 150, 78, 70 (parity) and 56, 80, 40 (plain) IDs, none shared with the true set |
| 4. The most frequent shift left out | the count falls in every row: for example member 0 parity, `(1, 5)`, 102 → 98; plain member 0, `(2, 3)`, 72 → 64 |
| 5. Partner `y ⊕ 1` | the pair check fails in every row ("not closed") |

Controls 1 and 2 had no power, for the reasons given. They count as neither passed nor failed. Controls 1', 3, 4 and 5 changed their count as required.

### Departures from the preregistration

The preregistration above is unchanged. These are the ways the run differs from it:

1. **The oracle's radii.** Radius 2 was added (above).
2. **Control 1'.** `T` 88 → 86 was added after the run, because control 1 had no power (above).
3. **Control 3 was run with a different key throughout.** The plan was to solve the systems with member `n ⊕ 1`'s mask and check the reads with member `n`'s key. The code (`shift_fails(code, mask(member(n ^ 1)), …)`) instead solves and checks both with member `n ⊕ 1`'s key, and compares the resulting set with the true one. It therefore shows that the set depends on the key: in every row the set changes, and no ID is shared. It does not show what the planned mix of keys would give. A mixed run cannot be made with `moved_reads`, which asserts that every solution reads as a packet under the key it solved with.
4. **The machine.** The preregistration said that "the machine has no shared lock script for heavy runs". That is true of the machine that ran the counts, which was checked again after review. That machine was a 4-core Intel Xeon at 2.10 GHz with 15 GiB of memory, running Ubuntu 24.04.5 on Linux 6.18. Other machines of the project have such a script. Where one exists, a heavy run should go through it. The counts were not re-run through one.

### What is counted, tested, derived and not covered

- **Counted** (all 2³² IDs): every number in the first table, the overlaps, the partner groups, and the controls' counts.
- **Tested** (finite samples): the decoder oracle (up to 5,000 failures, every own read, and 20,000 random IDs per case).
- **Derived:**
  - all smoothness values are even;
  - the partner relation is symmetric at `t = 0` (`σ⁻¹`), which the count also shows;
  - radius 1 adds nothing for the parity code (F-006).
- **Not covered:**
  - the sub-chip phases at `M` and `H`, which are the non-structural risk model of F-093;
  - turns and mirrors;
  - members other than 0, 11 and 38;
  - reading quality on images, the next stage of kamiazya/rakkan#37.

## Reproduce

```sh
cargo build --release -p rakkan-eval --bin rakkan-phases
target/release/rakkan-phases structural 0,11,38 3 > structural.md   # 48 s on 3 threads
sha256sum structural.md   # fa038e9b1c19c97278fad1f0d78eaf0d04742ce2e6ea37a9ecff8ff9f4009cf5
target/release/rakkan-phases exact | sha256sum   # d8620415c8740af48caa7e969c33f762f0a5e8067d18ec7e2265e24352fdae94
target/release/rakkan-phases smooth | head -14   # unchanged by this change
cargo test -p rakkan-eval --bin rakkan-phases   # the oracle and the hand-built relation
```

The run used rustc 1.97.1 on the machine of Departures, item 4 (4 cores, no shared lock script for heavy runs), with load average 1.3 to 1.8 when it started. The process was limited to 8 GiB of virtual memory, and `MALLOC_ARENA_MAX=2` was set. The `structural` output was the same byte for byte on two runs. Its run time goes to standard error, outside the digest. `Cargo.lock` digest: `257d891efb7e5d057d61da58167867b507f76aef87de75ec16ba4a86af7d3f34`.
