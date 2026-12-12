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
