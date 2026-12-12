# Numbering the issuable IDs: reversible logical-to-physical maps (2026-12-12)

**Question.** An issuer that does not issue some 32-bit IDs (the 102 IDs of level `L` that read as another ID, the smooth packets of rule `T`, the risky IDs of rule `θ`) issues from a smaller set. If applications number their IDs `0, 1, 2, …` (logical IDs) while the mark carries a 32-bit word (the physical ID), how can the two be mapped one to one and back, and what does each way cost in IDs lost, issuing time, table size, versioning and the decoder? Four ways are compared: rejection sampling from a stream (what the harness does today), an explicit table, enumerative rank/unrank over the table of excluded IDs, and structured encodings.

## Result in short

- **No map fits all 2³² logical IDs.** Any injective map from logical IDs into the issuable IDs needs a logical domain no larger than the issuable set (pigeonhole). With the 102 IDs of `L` excluded, the logical domain is at most `2³² − 102`; a permutation of the 32-bit words alone cannot change this. Either the logical domain shrinks to `[0, |S|)` or the physical word grows. *Proved (counting).*
- **Rank/unrank over the sorted table of excluded IDs is a bijection between `[0, |S|)` and the issuable IDs**, with a binary search in each direction and a definite "used up" answer at `|S|`. *Tested* on every ID of 13 small universes (2, 8 and 1,024 words, including no exclusion, everything excluded and all but one excluded), against an independent oracle (the issuable IDs listed by a filter), and on 10⁵ sampled IDs of the full 32-bit universe. Four mutations of the code were each caught.
- **Its costs, measured** on uniformly random excluded sets of the sizes the results report (one machine, see Method): the table is 4 bytes per excluded ID (408 bytes for `L`'s 102, 0.7 MB with rule `T = 88` at `L`, 3.4 MB for `T = 88, θ = 10⁻³` at `M`/`H`, 82 MB for `T = 88, θ = 10⁻⁴`); a logical-to-physical step takes 47 ns to 0.52 µs (medians) and the inverse 10 ns to 0.58 µs. The IDs lost are the excluded fraction: 2.4 · 10⁻⁸ to 4.8 · 10⁻³ of the IDs, or 3.4 · 10⁻⁸ to 6.9 · 10⁻³ bits.
- **Rejection sampling from a stream needs no table but has no cheap inverse.** Issuing the `i`-th ID costs `1/(1 − f)` draws (1.0000 to 1.0049 measured, for excluded fraction `f`), each needing one decision whether the ID is issuable; going back from a physical ID to its index replays the stream, linear in the index: 2 ms at index 10⁶ with no exclusion, up to 0.49 s with the 82 MB table (medians). *Measured.*
- **The table needs the excluded set in full; the stream does not.** For `L`'s 102 IDs and for rule `T` the sets are counted exhaustively, so a table can be built. For rule `θ` at `M` and `H` the risk has not been computed for all 2³² IDs (65 to 100 core-days at 1.3–2.1 ms per ID, from [Risky IDs](2026-12-04-risky-ids.md)); a rank/unrank map needs that computation first, while a stream evaluates the risk only for the IDs it draws (about 2 ms per issue). *Estimated from that report; not run.*
- **Rank, then cycle walking under a keyed permutation**, gives a bijection with the same domain whose consecutive logical IDs are not neighbouring physical IDs, at a mean of `1/(1 − f)` permutation steps (1.000000 to 1.0048 measured). *Tested* as above (every ID of the small universes). The permutation used is a stand-in, not a cipher.
- **A rank map is only stable for a fixed table.** Adding one excluded ID `x` changes the logical ID of every issuable ID above `x`, including IDs already issued. So the table (or its digest) is part of the map's version, and the record of an issued ID has to keep its physical ID, or its logical ID together with the version. *Follows from the definition; the tests do not cover a change of table.*
- **The detector is unaffected by every map.** All of them choose which 32-bit word is embedded; none changes the word, the code or the detector, and a detector that reports the physical ID needs no table. Only a component that reports logical IDs needs the map and its version.
- **No structured encoding was found for these sets.** The measured excluded sets have no known structure that a closed-form encoding could use. The structured maps that are simple (for example, reserving a prefix of the word) lose far more than the sets need: one reserved bit costs half the IDs, against 4.8 · 10⁻³ for the largest set here. *Not searched for systematically.*

Nothing in the embedding, the detector, the formats, the defaults or the harness's issuing changed. The prototype is a research binary, `rakkan-idmap`, used by nothing else.

## Terms

The sets are those of the valid-ID-space specification proposed in kamiazya/rakkan#41 (`docs/reference/valid-id-space.md`, version `vids-0.1`, not merged yet). If that specification changes, this report follows it.

- **Nominal IDs** `N`: all `2³²` 32-bit words. For the current formats the structurally admissible set `A` equals `N`. The issuing rules below are criteria of a quality profile, not part of `A`, because they depend on the key.
- **Excluded IDs**: those a profile's criteria rule out. Here: the 102 IDs of `L`, the IDs of smoothness at least `T`, and the IDs of risk at least `θ` or with a whole-word phase.
- **Issuable IDs** `S`: the set the maps number, `N` minus the excluded IDs. For `L`'s 102 IDs and rule `T = 88` at member 0, every excluded ID is known by a count, and `S` is the evidence-supported set `E(Π, ℓ)` of such a profile: `|E| = 2³² − 177,589` in that specification. For rule `θ` the excluded set is not known (below).
- **Physical ID**: the word embedded and read. **Logical ID**: the number an application uses, here an integer in `[0, |S|)`. The specification writes `λ` for the number of logical IDs an application needs; they fit only if `λ ≤ |S|`.

## The maps

Let `X = x₀ < x₁ < … < x_{k−1}` be the excluded IDs, sorted (`X`, since `E` is the evidence-supported set).

1. **Stream (rejection sampling).** Logical `i` is the `i`-th issuable ID of the xorshift32 stream from a seed. This is how the harness issues IDs today in `rakkan-tiles marked` (member `m`'s stream from `ID_SEED ⊕ (m + 1)`, skipping excluded IDs). Inverse: replay the stream until the ID appears. xorshift32 with shifts 13, 17, 5 runs through all nonzero words before it repeats (Marsaglia, "Xorshift RNGs", J. Stat. Softw. 8(14), 2003), so the stream never issues 0 and has `2³² − 1 − |X ∖ {0}|` issuable IDs before it repeats. *Cited, not tested here.* An issuer has to stop at that point; the harness does not check, since it draws at most thousands.
2. **Explicit table.** Store every issued (logical, physical) pair. It is the most general and the easiest to change. It costs 8 bytes per issued ID (or 4 for the physical ID alone, with the logical ID as its position), so it grows with issue rather than with `|X|`. Not prototyped: this is what an issuer's registry already is.
3. **Rank/unrank.** `rank(p) = p − |{x ∈ X : x < p}|` for issuable `p`. `unrank(ℓ)` for `ℓ < |S|` is `ℓ + j`, where `j` is the number of `i` with `x_i − i ≤ ℓ`. `x_i − i` is the number of issuable IDs below `x_i` and does not decrease in `i`, so `j` is found by a binary search. Both directions take `O(log |X|)` steps and need the table.
4. **Rank, then walk.** `encode(ℓ) = walk(unrank(ℓ))`, where `walk(p)` applies a keyed permutation `π` of the 32-bit words until the result is issuable. From an issuable ID the walk returns to that ID's cycle of `π`, so it ends, and restricted to the issuable IDs it is a permutation (cycle walking; Black and Rogaway, "Ciphers with Arbitrary Finite Domains", CT-RSA 2002). The inverse walks with `π⁻¹` and then ranks. The prototype's `π` is a xorshift step and an XOR with a key, which is invertible but not a cipher. A real issuer that wants unpredictable IDs would use a keyed format-preserving permutation, for example FF1 of NIST SP 800-38G (*not tested here*).
5. **Structured encodings.** The physical ID is computed in closed form from the logical one, for example by reserving bits or by mapping into the complement of a subspace. These need structure in `X`. The 102 IDs of `L` come from an algebraic condition (a shifted tile that is another packet, counted with GF(2) algebra in [Shifted tiles read as another ID](2026-12-05-shift-codes.md)), but whether they form a set with a cheap complement encoding was not examined. The smoothness and risk sets are thresholds on a score and have no known structure.

## Tests

`cargo test --locked -p rakkan-eval --bin rakkan-idmap` (6 tests, 4 seconds):

- **Rank and unrank on every ID.** 13 tables: universes of 2, 8 and 1,024 words; with no exclusion, only the first, only the last, all but one, all, the first 100, and random sets of 1, 7, 102, 512 and 1,000 IDs. For every logical ID below `|S|`, `unrank` equals the oracle's entry and `rank` inverts it. For every word, `rank` answers exactly for the issuable ones. `unrank(|S|)` and `unrank(2⁶⁴ − 1)` answer "used up".
- **The permutation inverts on every word** for 1, 2, 3, 5, 10 and 16 bits and three keys, and is injective there; at 32 bits it inverts on 10⁵ sampled words.
- **Rank then walk is a bijection onto the issuable IDs.** On the same 13 tables, the image of `[0, |S|)` sorted equals the oracle's issuable list, `decode` inverts `encode` for every logical ID, and every excluded ID decodes to nothing.
- **Full width.** 10⁵ random excluded IDs of 32 bits: round trips for logical IDs `0`, `1`, `|S| − 1` and 10⁵ sampled ones, under both maps. With no exclusion, `unrank(2³² − 1) = 2³² − 1`.
- **The stream is inverted by replay** for its first 10⁴ issued IDs against 10⁶ random excluded IDs, and those IDs are distinct and issuable.
- **Negative control.** "Use the logical ID, and move to the next issuable ID when it is excluded" is not injective once one ID is excluded (logical 5 and 6 give the same ID when 5 is excluded). The rank map gives them different IDs.

**Mutation checks** (each applied alone, then reverted; the tests must fail):

| Mutation | Tests failing |
|---|---|
| `x_i − i ≤ ℓ` replaced by `<` in `unrank` | 3 of 6 |
| one of the three steps dropped from the inverse permutation | 2 of 6 |
| `walk` stops after one step whether or not the result is issuable | 3 of 6 |
| `rank` off by one above the first excluded ID | 3 of 6 |

## Measured costs

`./target/release/rakkan-idmap 3` draws each excluded set uniformly at random (seed `0x38`), in the sizes of [Ignoring smooth packets](2026-12-04-smooth-packets.md):

- `L`: the 102 IDs alone; and with `T = 88`, 177,589 (both exhaustive counts there).
- `M` and `H`: `T = 88` with `θ = 10⁻³` or with `θ = 10⁻⁴`. These are fractions 1.99 · 10⁻⁴ and 4.80 · 10⁻³, sample estimates there, taken as counts over `2³²`.

Real excluded sets are not uniform. A binary search's cost depends on the table size, not on where the entries lie, so the times should carry over. The walk's step count depends on how excluded IDs fall along `π`'s cycles, and *this was not measured* on real sets.

Each cell is 10⁶ operations on random logical IDs. Medians of the three repeats:

| Excluded set | Size | Bits lost | Table, bytes | unrank, ns | rank, ns | Walk steps, mean | rank + walk, ns | inverse, ns | Stream draws per issue | Stream inverse at index 10⁶, ms |
|---|---|---|---|---|---|---|---|---|---|---|
| none | 0 | 0 | 0 | 4.7 | 1.1 | 1 | 10.0 | 79.9 | 1 | 2.2 |
| `L`: the 102 IDs | 102 | 3.4 · 10⁻⁸ | 408 | 46.6 | 9.6 | 1 | 45.3 | 91.5 | 1 | 8.2 |
| `L`: `T = 88` and the 102 | 177,589 | 6.0 · 10⁻⁵ | 710,356 | 133.7 | 43.1 | 1.000038 | 146.2 | 243.4 | 1.000047 | 41.6 |
| `M`, `H`: `T = 88`, `θ = 10⁻³` | 854,698 | 2.9 · 10⁻⁴ | 3,418,792 | 170.0 | 96.8 | 1.000211 | 267.4 | 457.3 | 1.000215 | 117.9 |
| `M`, `H`: `T = 88`, `θ = 10⁻⁴` | 20,615,843 | 6.9 · 10⁻³ | 82,463,372 | 522.8 | 575.9 | 1.004765 | 1,126.9 | 2,327.8 | 1.004900 | 491.5 |

- The inverse of rank + walk is slower than the forward map because the prototype inverts each xorshift step by 32 rounds of fixed-point iteration; a closed-form inverse would be faster. Rank's time with no exclusion (about 1 ns) is the loop of additions, not a search.
- The stream's inverse grows linearly with the index. Index 10⁹ would take about 10³ times as long (2 s to 8 min on this machine). *Extrapolated, not run.*
- These costs are small next to the decision itself for rule `θ`: about 2 ms per ID ([Risky IDs](2026-12-04-risky-ids.md)). This holds as long as that decision is computed rather than looked up.

## Comparison

| | Stream (rejection) | Explicit table | Rank/unrank | Rank + walk | Structured |
|---|---|---|---|---|---|
| Domain of logical IDs | issue order `0, 1, …` | the IDs issued | `[0, \|S\|)` | `[0, \|S\|)` | depends on the structure |
| Injective, round trip | yes, by construction; inverse by replay | yes | yes, tested exhaustively on small universes | yes, tested exhaustively on small universes | — |
| IDs lost | the excluded fraction | the excluded fraction | the excluded fraction | the excluded fraction | at least the excluded fraction; much more for a reserved prefix |
| Needs the full excluded set | no, only decisions for the IDs drawn | no | yes | yes | yes, plus structure |
| Issue cost | `1/(1 − f)` draws and decisions | a lookup | `O(log \|X\|)` | `O(log \|X\|)` and `1/(1 − f)` steps on average | closed form |
| Inverse cost | linear in the index | a lookup | `O(log \|X\|)` | `O(log \|X\|)` and walk | closed form |
| Exhaustion | after `2³² − 1 − \|X\|` issues the stream repeats; the issuer must count | issuer counts | definite at `\|S\|` | definite at `\|S\|` | definite |
| When the excluded set grows | IDs not yet drawn change; issued IDs keep their index only if the new rule is applied from that point on | unaffected | logical IDs of every ID above a new exclusion shift | as rank, and the walk changes too | the structure must still hold |
| Version to record | seed and rule set | none | table digest | table digest and key | the encoding |
| Decoder | unchanged; reports physical IDs | unchanged | unchanged; needs the table only to report logical IDs | as rank, plus the key | unchanged; needs the encoding to report logical IDs |

## What follows (not decided here)

- For an issuer that applies only `L`'s 102 IDs, a rank map costs 408 bytes and a few tens of nanoseconds, and gives definite exhaustion. For rule `θ`, either the risk is computed for all IDs first (core-days) or the issuer keeps a stream or registry and records what it issued.
- Whatever the map, an issued ID is identified durably by its physical word. A logical number is meaningful only together with the map's version. This bears on namespace allocation (issue #19), on resolving short identifiers (issue #20) and on versioning payloads (issue #21).

## Method

Command, from the repository root:

```sh
cargo test --locked -p rakkan-eval --bin rakkan-idmap
cargo build --release --locked -p rakkan-eval --bin rakkan-idmap
./target/release/rakkan-idmap 3
```

Environment:

- Ubuntu 24.04, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz;
- rustc 1.97.1 (8bab26f4f 2026-07-14);
- `Cargo.lock` SHA-256 `cdd76c5731387b5b196b4210bde27d68d2c5a52c2f6c3f082d1899b8595a50ce`;
- on the branch that adds this program, from main at `1bfe12f`.

The machine was shared. The 1-minute load average was 0.6 to 0.7 before and after the run, which took 31 seconds and at most about 0.2 GB of memory for the largest table and its query vectors (*estimated from the sizes, not measured*). The output's SHA-256 is `a7a20c3df701b7fa65895c27b935724e2e6a8377e7d1b4f26b36c0465e0229cf`. That digest identifies this run only: the times change from run to run, and the other columns do not.

## Limits

- Excluded sets are uniformly random stand-ins of the right sizes, not the real sets. The real `L` set (102 IDs) and the rule `T` set could be enumerated, but were not written out for this report.
- One machine, one run of three repeats. Times are for random queries on a warm table.
- The permutation is not a cipher. Nothing here measures unpredictability.
- A change of the excluded table between issues is described, not tested.
