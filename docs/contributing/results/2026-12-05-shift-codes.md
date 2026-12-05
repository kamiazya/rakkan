# Shifted tiles read as another ID: a distance condition, exact counts, and codes that are invariant under shifts (2026-12-05)

**A mark moved by a whole-chip map is read as another ID exactly when the mark's difference from its own moved copy is close to a nonzero packet difference; the key and the ID enter only through that difference (derived). On this form all 2³² IDs were counted exactly, for both packet codes, the 63 cyclic shifts of the tile and all 511 maps with turns and mirrors. Level `L` (`t = 0`): 102 IDs for member 0 (the earlier count, reproduced), 62 to 2,278 over the 256 family members. Level `M` and `H` (`t = 1`) at whole-chip phases: the condition without read errors (distance ≤ 1) gives the same 102 IDs, because every packet has even weight and so does every moved read (derived); the condition with `t` read errors (distance ≤ 2) fails for 382,446 IDs of member 0 (8.9 · 10⁻⁵), 206,553 to 494,380 over the family. At `t = 2`, distance ≤ 4 fails for 1.9 % of the IDs (shifts) and 14 % (all 511 maps). At the 960 sub-chip phases of `c = 4`, on the existing model and a sample of 10⁵ IDs per member, the whole model word fails "distance > 1" for 0 to 2 IDs (at most 7.3 · 10⁻⁵) and "distance > 2" for 2.8 to 3.3 · 10⁻⁴ of the IDs, below the value for uniform words (4.7 · 10⁻⁴). With the weak positions free (erasures), the worst-case condition fails for 99.6 % of the IDs even at distance 0: there the condition is vacuous, and only an expectation over the weak bits, the risk of the earlier report, says anything. Some shifts interact with the code's structure: the horizontal shift by one chip has rank 8 in the ID (of 32), so for a key whose syndrome falls in the wrong place, at least 2²⁴ IDs would be misread there at once; no family member does at distance ≤ 2. As a mathematical proposal, not implemented: a mark code that is invariant under the tile's shifts (an ideal of the torus's group algebra, as in the 2009 shift-tolerant code) turns the question from one per ID into one per key. With the code of even rows and columns, `[64, 49, 4]`, a key whose row and column parities are suitable keeps every shifted read at least 4 bits from every codeword, for all IDs at once; but such codes on the 8 × 8 torus are repeated-root codes with small distances, and they do nothing for sub-chip phases. Excluding IDs at issue and rejecting words at detection protect against different events; neither alone covers both (section 4). Nothing in the library, the formats or the default changed.**

**Question.** `2026-12-04-risky-ids.md` found that 102 IDs of member 0 read as another packet when the tile is shifted at level `L`, and gave a risk model for the phases of `c = 4`. Published work on shift-tolerant two-dimensional codes, comma-free codes and fiducial markers states conditions of distance under moves of a word. So: (1) write the event "a moved mark reads as another ID" as a condition of distance, with and without read errors, and simplify it where the code is linear; (2) count the IDs that fail the sufficient conditions "distance > t" and "distance > 2t", exactly where possible, for both packet codes and family members 0, 11 and 38 (and the rest where cheap), at `L`, `M` and `H`; (3) compare with the published constructions, and say what a shift-invariant construction would change; (4) separate excluding IDs at issue from rejecting words at detection.

Notation. `p(x)` is the packet of ID `x` under a code (`parity`, the code of every level, or `plain`, the legacy code), `g` the 64 chip bits of a key, `m(x) = p(x) ⊕ g` the mark (the sign pattern on the tile). `σ` is a whole-chip map of the 8 × 8 torus: one of the 64 cyclic shifts `(dx, dy)`, optionally after one of the 8 turns and mirrors (`gf2::perms`, 512 maps, the identity among them). The reader moves the word and removes its own mask, so it reads `σ(m(x)) ⊕ g`. `s(w)` is the 32-bit syndrome (zero exactly on packets), `s_lin(w) = s(w) ⊕ s(0)` its linear part, `ℓ(x) = p(x) ⊕ p(0)` and `L = {ℓ(δ)}`, the 2³²-word linear code of packet differences. `B_r` is the set of patterns of weight at most `r`.

## 1. The event as a distance condition (derived)

**The two events.** For ID `x`, key `g` and map `σ ≠ id`:

- without read errors, another ID `x'` passes a decoder of radius `t` if `d(σ(m(x)) ⊕ g, p(x')) ≤ t` for some `x' ≠ x`;
- with up to `t` read errors (the word is read with `t` bits wrong before decoding), some error pattern makes another ID pass if `d(σ(m(x)) ⊕ g, p(x')) ≤ 2t`.

The sufficient conditions are their negations: every moved read is more than `t` (no errors) or more than `2t` (with errors) from every other packet. The second is the form of the published codes (section 3): two different decoded results at distance at least `2t + 1`.

**The key moves with the word.** `σ(m) ⊕ g = σ(p(x)) ⊕ σ(g) ⊕ g`, so the key does not cancel: it leaves `(I ⊕ σ) g`, the key's difference from its own shift.

**Reduction.** Since `p(x) ⊕ p(x') = ℓ(x ⊕ x')`,

`σ(m) ⊕ g ⊕ p(x') = (m ⊕ σ(m)) ⊕ ℓ(x ⊕ x')`.

So, with the **difference pattern** `Δ_σ(x, g) = m(x) ⊕ σ(m(x)) = (I ⊕ σ)(p(x) ⊕ g)`:

- the event with radius `r` holds iff `d(Δ_σ(x, g), L ∖ {0}) ≤ r`, and the ID read is `x ⊕ δ` for the nearest `ℓ(δ)`;
- the moved mark reads as its own ID iff `wt(Δ_σ) ≤ r` (the mark is nearly periodic under `σ`; harmless for the ID, it is counted apart).

The key and the ID enter only through `Δ_σ`, the positions where the mark disagrees with its moved copy. This is the self-covering of the comma-free literature in Hamming form: a mark is dangerous for `σ` when `Δ_σ` is near a codeword of `L` other than 0, and nearly periodic when `Δ_σ` is near 0.

**Syndrome form, for exact counting.** Applying `s_lin` (its kernel is `L`):

`s_lin(Δ_σ) = A_σ x ⊕ κ_σ(g)`, with `A_σ x = s_lin(σ ℓ(x))` (a 32 × 32 matrix over GF(2)) and `κ_σ(g) = s_lin((I ⊕ σ)(p(0) ⊕ g))`.

The IDs with radius-`r` event at `σ` are the solutions of `A_σ x = κ_σ(g) ⊕ s_lin(e)` over the patterns `e ∈ B_r`. Each consistent right-hand side gives `2^(32 − rank A_σ)` IDs. `A_σ` does not depend on the key; the key is the single 32-bit vector `κ_σ(g)` per map. Over the seed family the chips are linear in the seed, so `κ_σ` is affine in the member number.

**Parity of weights (derived).** `wt(Δ) = 2 wt(m) − 2 wt(m ∧ σ(m))` is even for every map that permutes positions. Every packet difference has even weight too: the parity code's generator `0x13D65` and the CRC's `0x11021` have an even number of terms, so both are divisible by `x + 1`, and the words of `L` are multiples of them. Hence every distance from a whole-chip moved read to a packet is even, and:

- at `t = 1`, "distance ≤ 1" is the same as "distance 0", and "distance ≤ 2" adds only distance 2;
- `A_σ` maps into the 31-dimensional subspace of syndromes of even words, so only the even patterns of `B_r` are consistent. Over keys with `κ` uniform in that subspace, a map hits on average `2 · |even patterns in B_r|` IDs: 2 at `r = 0`, 4,034 at `r ≤ 2`, 1,274,786 at `r ≤ 4` (parity code). The counts at odd radii below equal the next lower even radius, as this predicts.

**Ranks and keys.** `A_σ` has full rank 32 for no map: the ranks for the 63 shifts are 8 (2 maps), 16 (4), 21 to 29 (11), 30 (15) and 31 (31); rank 32 is impossible, since the image lies in the 31-dimensional subspace above for the parity code (table in section 2). Where the rank `ρ` is low, the count for a key is 0 or a multiple of `2^(32 − ρ)`: **at a low-rank map the key decides, for many IDs at once**. The horizontal shifts by 1 and 7 chips have rank 8: a key with `κ_σ(g) ∈ Im A_σ ⊕ s_lin(B_r)` would have at least 2²⁴ IDs (0.39 %) read as others at that shift. For `κ` uniform this has probability at most `|even patterns in B_r| · 2^ρ / 2³¹`, about `2.4 · 10⁻⁴` per such map at `r ≤ 2`. Why the horizontal shifts have such low rank was not worked out; it is a property of the two polynomials and the row-major layout (rows are the bytes of the packet).

**Sub-chip phases.** At `c > 1` a phase with a sub-chip offset does not permute positions: each position reads a weighted sum of up to four chips. The existing model of `rakkan-phases` gives the model word `W` (the sign of `64 r_k / c² − S` at each position) and the weak positions (`r_k = 0` or a zero value). There, the distance condition is taken in two forms: the **whole word** (weak positions at the sign of the tile-mean term, as the earlier "whole-word phases") and the **strong positions** alone (weak positions free, as erasures). Linearity does not reduce these; they were sampled.

## 2. Counts

### Whole-chip maps: all 2³² IDs, exact (`rakkan-phases shifts`)

IDs `x` for which some map reads `σ(m(x)) ⊕ g` within `r` bits of **another** ID's packet. Columns are cumulative in `r`. "Own" counts IDs read within the largest `r` as their own packet (not a misread). The condition "distance > t" (no errors) fails at `r = t`, the condition "distance > 2t" (with errors) at `r = 2t`.

| Code | Member | Maps | r ≤ 0 | r ≤ 1 | r ≤ 2 | r ≤ 3 | r ≤ 4 | Own, r ≤ 4 |
|---|---|---|---|---|---|---|---|---|
| parity | 0 | 63 shifts | **102** | 102 | 382,446 | 382,446 | 81,350,234 | 224 |
| parity | 0 | 511 maps | 968 | 968 | 2,202,031 | 2,202,031 | 606,881,068 | 754,810 |
| parity | 11 | 63 shifts | 110 | 110 | 222,231 | 222,231 | 109,388,734 | 225 |
| parity | 11 | 511 maps | 992 | 992 | 2,046,354 | 2,046,354 | 631,468,507 | 754,922 |
| parity | 38 | 63 shifts | 102 | 102 | 235,905 | 235,905 | 77,332,003 | 224 |
| parity | 38 | 511 maps | 968 | 968 | 2,059,674 | 2,059,674 | 603,459,024 | 755,075 |
| plain | 0 | 63 shifts | 72 | 72 | 142,191 | 142,191 | 30,357,538 | 128 |
| plain | 0 | 511 maps | 1,754 | 1,754 | 3,926,631 | 3,926,631 | 524,000,316 | 467,473 |
| plain | 11 | 63 shifts | 48 | 48 | 166,407 | 166,407 | 31,038,157 | 128 |
| plain | 11 | 511 maps | 2,282 | 2,282 | 4,651,340 | 4,651,340 | 674,077,988 | 733,806 |
| plain | 38 | 63 shifts | 40 | 40 | 133,821 | 133,821 | 29,680,876 | 129 |
| plain | 38 | 511 maps | 1,866 | 1,866 | 3,879,418 | 3,879,418 | 504,023,146 | 460,282 |

Every family member, parity code (min / median / max over the 256 members):

| Maps | r ≤ 0 | r ≤ 2 | Own, r ≤ 2 | Per-map average over keys times the maps, `r ≤ 0` and `r ≤ 2` (derived; an upper value for the union) |
|---|---|---|---|---|
| 63 shifts | 62 / 94 / 2,278 | 206,553 / 231,738 / 494,380 | 160 / 224 / 224 | 126 and 254,142 |
| 511 maps | 848 / 1,000 / 3,120 | 2,033,031 / 2,054,348 / 2,313,033 | 64,762 / 65,728 / 66,010 | 1,022 and 2,061,374 |

- The members with the most IDs at `r ≤ 0` (shifts) are 101 (2,278), 195 and 3 (598 each); at `r ≤ 2`, 207 (494,380) and 178 (483,653). The maximum at `r ≤ 2` is below 2²⁴, so no member hits a rank-8 shift there.
- Per shift (member 0, parity, `r ≤ 0` and `r ≤ 2`): the rank-31 shifts give 2 and 4,034 IDs each, as derived; the rank-8 shifts (1, 0) and (7, 0) and the rank-16 shifts (0, 1) and (0, 7) give none; (2, 0) and (6, 0), rank 16, give 65,536 each at `r ≤ 2`, and (3, 0), (5, 0), rank 24, 15,360. These four horizontal shifts give 161,792 solutions, against 382,446 IDs in all.
- The "own" reads with turns and mirrors (about 66,000 IDs at `r ≤ 2`) are marks nearly symmetric under a turn or mirror and a shift. They read the right ID.

**By level.**

| Level | Condition | Phases or maps | IDs failing, member 0 (fraction) |
|---|---|---|---|
| `L` (`c = 1`, `t = 0`) | both (`r ≤ 0`) | its 63 phases | 102 (2.4 · 10⁻⁸); plain code (legacy): 72 |
| `M` (`c = 4`, `t = 1`) | no errors (`r ≤ 1`) | the 63 whole-chip phases | 102 |
| `M` | with errors (`r ≤ 2`) | the 63 whole-chip phases | 382,446 (8.9 · 10⁻⁵) |
| `M` | no errors / with errors | the 960 sub-chip phases, whole model word (sample) | 0 in 10⁵ / 2.8 · 10⁻⁴ |
| `M` | either | the 960 sub-chip phases, weak positions free (sample) | 99.6 % (vacuous) |
| `H` (`t = 1`) | as `M` at its identity map | | as `M` |
| `H` | no errors / with errors | 511 whole-chip maps (a read after a wrong turn or mirror) | 968 / 2,202,031 (5.1 · 10⁻⁴) |
| `t = 2` (not a level) | no errors (`r ≤ 2`) / with errors (`r ≤ 4`) | 63 shifts | 382,446 / 81,350,234 (1.9 · 10⁻²) |
| `t = 2` | same | 511 maps | 2,202,031 / 606,881,068 (1.4 · 10⁻¹) |

`H` searches its identity map and up to 2 estimated maps per image (with the turn chosen by its lattice estimate); the 511 maps bound what a wrong turn or mirror would read, not what `H` reads.

The counts agree with the earlier exhaustive count: 102 for member 0 at `L`, the same set of IDs as `aliases` (test `moved_reads_agree_with_the_aliases_and_the_model`).

### Sub-chip phases at `c = 4`: a sample (`rakkan-phases shift-sample`)

IDs drawn from the xorshift32 stream of `0x72150005` (10⁵, the same IDs for each member), read by the model of `rakkan-phases` at all 1,023 phases. "Whole": the whole model word, weak positions at the sign of the tile-mean term. "Strong": some other packet agrees with the model word on the strong positions up to `r` bits, the weak positions taking any value. Counts of IDs, with the fraction and its Wilson 95 % interval.

| Member | Phases | Word | r ≤ 0 | r ≤ 1 | r ≤ 2 |
|---|---|---|---|---|---|
| 0 | 63 whole-chip | whole | 0 | 0 | 9 (9.0 · 10⁻⁵; 4.7–17 · 10⁻⁵) |
| 0 | 960 sub-chip | whole | 0 | 0 | 28 (2.8 · 10⁻⁴; 1.9–4.0 · 10⁻⁴) |
| 0 | 960 sub-chip | strong | 99,631 | 99,984 | 99,999 |
| 11 | 63 whole-chip | whole | 0 | 0 | 6 (6.0 · 10⁻⁵; 2.7–13 · 10⁻⁵) |
| 11 | 960 sub-chip | whole | 0 | 2 (2.0 · 10⁻⁵; 0.55–7.3 · 10⁻⁵) | 33 (3.3 · 10⁻⁴; 2.3–4.6 · 10⁻⁴) |
| 11 | 960 sub-chip | strong | 99,594 | 99,976 | 99,999 |
| 38 | 63 whole-chip | whole | 0 | 0 | 6 (6.0 · 10⁻⁵; 2.7–13 · 10⁻⁵) |
| 38 | 960 sub-chip | whole | 0 | 0 | 31 (3.1 · 10⁻⁴; 2.2–4.4 · 10⁻⁴) |
| 38 | 960 sub-chip | strong | 99,686 | 99,991 | 100,000 |
| uniform words | 960 sub-chip | | 2.2 · 10⁻⁷ | 1.5 · 10⁻⁵ | 4.7 · 10⁻⁴ |

- **The whole-chip rows agree with the exact counts**: 9 and 6 in 10⁵ against 8.9 · 10⁻⁵ and 5.2 · 10⁻⁵ (member 0 and 11, exact) and 5.5 · 10⁻⁵ (member 38). At whole-chip phases the strong and whole rows are equal (no weak positions).
- **Every whole-chip hit in the sample is also a sub-chip hit** (the union over all phases equals the sub-chip count): a phase one pixel off a whole-chip phase reads most positions from the same chip, so it inherits the moved word.
- **The whole word at sub-chip phases** fails "distance > 2" for about 3 · 10⁻⁴ of the IDs, 0.6 to 0.7 times the value for uniform words at 960 phases. "Distance > 1" fails for 0 to 2 IDs in 10⁵; the earlier report found 6 · 10⁻⁶ with a whole-word phase or a phase of risk 1 in 10⁶ IDs.
- **The strong positions alone** fail for almost every ID. Phases half a chip off have many weak positions (up to half the tile) whose syndrome columns span all 32 bits, so some assignment of the weak bits reaches another packet. A worst-case distance condition cannot hold there for any code with 32 check bits. The risk model, which averages over the weak bits, is the usable quantity at these phases.
- Time: 6.0 to 7.2 ms of one thread per ID and member (2 threads, shared machine).

## 3. Comparison with published constructions

| | Shift-tolerant 2-D code (2009) | Comma-free and cylindric codes (2017) | Fiducial markers, ArUco (2014) | rakkan now |
|---|---|---|---|---|
| Moves | 1-D cyclic shifts within each column word, extended to 2-D by shifting the next row's word by an RS symbol | Covering of a picture by code pictures; wrap in one direction (cylindric); torus left open | The 4 rotations of the marker (a black frame locates it); mirroring tested, not formalised | The 63 (or 511) whole-chip maps, and sub-chip phases at `c > 1` |
| Words after a move | Codewords of the same cyclic code; the shift is part of the decoded result | Exact matches only | Distinct words of the dictionary, or rejected | Arbitrary words: another packet, rarely |
| Distance condition | Distinct (message, shift) pairs at distance ≥ `d = 13 = 2t + 1` (derived here: shifts of a cyclic code's words are codewords, and distinct codewords are at least `d` apart; not stated in the paper) | None (no errors) | `τ̂ = min(min S, min D)`, with `D` the distance under rotation between words and `S` a word's distance to its own rotations; corrects `⌊(τ̂ − 1)/2⌋` | None imposed; counted here |
| Self-condition | Shift recovered uniquely (`m'(β) = β^r`) | No code picture is self-covering | `S(m) ≥ τ` | Not needed: reading the own ID at another phase gives the right ID |
| Where it is checked | By construction (cyclic code, every ID) | Decidable for comma-freeness, undecidable for cylindricity | Greedy dictionary generation | Per ID, exactly, at whole-chip maps (this report); per ID, sampled, at sub-chip phases |

- **Our condition "distance > 2t" at whole-chip maps is the condition of the 2009 code and of ArUco**, applied to other IDs only. ArUco's self-distance and the 2009 code's shift recovery concern the word's own moves, which we do not need: a mark read as itself at another phase gives the right ID. The 2017 work has no distances; its "not self-covering" corresponds to `wt(Δ_σ) > 0` for every `σ`, our "own" column.
- **What the published codes have and we do not:** the condition holds by construction for every word. Ours holds for most IDs by count, fails for the listed ones, and depends on the key.
- **What we have and they do not:** sub-chip phases. A read half a chip off is a blurred word, not a permuted one; no shift-invariant algebra covers it.

### Proposal: a mark code invariant under the tile's maps (mathematics only; not implemented, not proposed for adoption)

Let the marks be `k ⊕ g` with `k` in a linear code `K` that is invariant under the maps (`σ(K) = K`), and the IDs a subset of `K`. Then the read is `σ(k ⊕ g) ⊕ g = σ(k) ⊕ (I ⊕ σ) g`, which lies in the coset `K ⊕ (I ⊕ σ) g`. Derived consequences:

1. **The ID drops out.** The distance from a moved read to `K` is the weight of the lightest word in the coset of `(I ⊕ σ) g`, the same for every ID. Either every ID is safe at `σ` or the key is bad at `σ`. The check is per key and per map (63 or 511 coset weights), not per ID.
2. **Two ways to use it.**
   - **Keep shifted reads away.** Choose keys whose `(I ⊕ σ) g` has coset weight above `2t` for every `σ ≠ id`. Then no ID passes at any whole-chip map, with or without `t` errors.
   - **Read through shifts (the 2009 way).** Use keys with `(I ⊕ σ) g ∈ K` (for example `g` itself invariant modulo `K`), so moved reads are codewords. Make (ID, shift) pairs distinct words at distance at least `2t + 1`, with no codeword periodic under a map (the comma-free condition). The decoder then returns the ID and the shift, and the detector need not search the 64 tile phases: 64 times fewer hypotheses, each accepting 64 times as many words, so the fair-coin bound is unchanged (derived).
3. **The torus is a hard place for this.** Shift-invariant linear codes on the 8 × 8 binary torus are ideals of `GF(2)[x, y] / (x⁸ − 1, y⁸ − 1)`, and `x⁸ − 1 = (x + 1)⁸` over GF(2): repeated-root codes. In one dimension, the cyclic codes of length 8 have distances 1, 2, 2, 2, 2, 4, 4, 8 for dimensions 8 down to 1 (enumerated). The 2009 code used length 63, where `x⁶³ − 1` has distinct roots and BCH codes exist. 
   - **An example that works for whole-chip shifts.** `K` = words whose 8 rows and 8 columns all have even parity, `[64, 49, 4]`. It is invariant under all 512 maps, and its distance is 4: a nonzero word has a row with at least 2 ones, whose columns each need a second one. Its syndrome is the row and column parity vectors `(R, C)`. The lightest word with syndrome `(R, C)` has weight `max(wt R, wt C)`: each odd row and column needs a one, and the surplus rows or columns pair up in one line. For `(I ⊕ σ) g` this is `max(wt(R ⊕ σ_y R), wt(C ⊕ σ_x C))`. Of the 256 bytes, 80 differ from every one of their 7 rotations in at least 4 bits (enumerated). A key whose row and column parity vectors are two such bytes of equal parity keeps every shifted read at least 4 bits from `K`, so more than `2t` for `t = 1`, for every ID. Turns and mirrors were not checked.
   - **Its cost.** The IDs would be a 2³²-word subset of a distance-4 code, against distance 8 between packets now. It is a new format. It does nothing for sub-chip phases, where the measured second passes of `2026-12-04-risky-ids.md` come from.
4. **Whether a shift-invariant code with 2³² words, larger distance and a usable check exists on the 8 × 8 torus was not studied.** Other tile sizes (odd sides, where the 1-D factors have distinct roots) would change the format.

## 4. Excluding IDs at issue against rejecting words at detection

| | Excluding at issue | Rejecting at detection |
|---|---|---|
| What it is | The issuer never gives out IDs that fail a condition (here: some map reads the mark as another ID within `r`; earlier: risk `≥ θ`, smoothness `≥ T`) | The detector ignores a decoded passing word in a fixed set (earlier: smooth sign patterns; a key-only property of the packet, like the CRC) |
| What it prevents | A **marked** image of an issued ID being read as another ID at a moved phase: second passes (`unknown`) and, where the own phase is lost, a wrong ID. Exact at whole-chip maps; at sub-chip phases only what the model predicts | **Unmarked** (and marked) passes of the rejected words, whatever their cause, including content-decided ones |
| What it does not prevent | False positives on **unmarked** images: the detector still accepts every one of the 2³² packets, issued or not, so a pass on content reports some ID regardless of what was issued. Content-decided events at sub-chip phases. Maps not modelled (`H`'s estimated maps, scale search). Marks of other keys | Second passes whose word is not in the set. It does not make the passes that remain any rarer |
| Hypotheses and bound | Unchanged (an issuing policy) | Unchanged: it only removes passes after decoding |
| Effect on issued IDs | None on IDs already issued; new IDs only | IDs already issued whose word is in the set stop being read: a detection policy change needs a version (`docs/formats.md`), and the issuer must exclude the same set from then on |
| Cost | The excluded IDs: at whole-chip maps for `t = 1` with errors, 382,446 of 2³² for member 0 (shifts), 2,202,031 (511 maps) | The rejected words; the IDs lost if not also excluded at issue |
| Key dependence | Computed per key; must be recomputed for each family member | The set depends on the key through `p(x) ⊕ g` |

- **Detection-side rejection of shift partners.** Rejecting at detection the IDs that are shifted reads of other IDs would remove a second pass only if the partner is not itself issued. Such a partner `x ⊕ δ` is an ordinary ID, so rejecting it costs its reads. Excluding both `x` and its partners at issue keeps the issued IDs readable; it does not protect unmarked images.
- **Shift-invariant codes (section 3)** move the whole-chip question from IDs to keys. That would be a key check at registration, neither an issuing rule nor a detection rule.

## Hypotheses and false positives

- Nothing here changes what any detector searches: `L` 64 hypotheses with `N_t = 1`, `M` 1,024 and `H` 4,096 with `N_t = 65`; fair-coin bounds 1.49 · 10⁻⁸, 1.55 · 10⁻⁵ and 6.2 · 10⁻⁵ per image, unchanged.
- No candidate construction looks at the key or the ID. The counts are issuer-side computations from the key and the ID, as in `2026-12-04-risky-ids.md`.
- No image was read; no false positive was measured in this report.

## Open decisions

1. **Whether issuers should exclude, per key, the IDs failing "distance > 2t" at whole-chip phases** (382,446 of 2³² for member 0 at `M`; 2,202,031 if turns and mirrors count, which matters only where a wrong turn can be read). This would come on top of the risk rule `θ`, which covers sub-chip phases in expectation, not in the worst case.
2. **Whether the seed registry should check each new member's low-rank maps** (exact, cheap, by `κ_σ`), so that no member is assigned whose key puts 2¹⁶ or 2²⁴ IDs at one shift. No current member does at `r ≤ 2`; member 101 has the most at `r ≤ 0` (2,278).
3. **Whether to study shift-invariant formats further.** The repeated-root constraint and the untouched sub-chip phases are the open costs. This report does not recommend it.
4. **A patent check** before any of these becomes part of the method; no judgement is made here.

## Default level `L` unchanged

Only the research binary `rakkan-phases` changed: two subcommands (`shifts`, `shift-sample`) and one test. The library crates, the levels, the formats and `rakkan-eval` are unchanged. `bash check.sh quick` passed; `cargo test --release --locked` passed (123 tests, 0 failed); `rakkan-eval --synthetic 100` wrote the three files of `default-synthetic-100.sha256` (`sha256sum -c`: all three OK). `bash check.sh full` stopped at clippy, which is not installed for this toolchain on the machine; its remaining steps are the two just listed.

## Run

```
cargo build --release --locked -p rakkan-eval --bin rakkan-phases
P=target/release/rakkan-phases
$P shifts 2 2                    # ranks, per-shift table, all 256 members at r ≤ 2; members 0, 11, 38 (4.7 min, 2 threads)
$P shifts 4 2 0,11,38            # members 0, 11, 38, both codes, r ≤ 4 (15 min, 2 threads)
$P shift-sample 100000 0x72150005 2   # sub-chip phases, members 0, 11, 38
```

Times on the shared 4-core machine with 2 threads; another experiment ran at the same time. Rust 1.97.1. The raw output is under `runs/shift/` and is not committed.

- **Checks of the algebra.** Every solution found is verified by computing the read word and its syndrome (`moved_reads` asserts it). The test `moved_reads_agree_with_the_aliases_and_the_model` checks the affine identity on 1,000 random IDs, maps and members for both codes, the 102 IDs against the earlier `aliases` path, and every solution at `r ≤ 2` for member 0's shifts against the `c = 4` model at the whole-chip phase.
- **Seeds.** The sample stream `0x72150005` was not used before.

## What was not measured or not done

- **Images.** No image was embedded or read. The counts are of the condition, not of events; the earlier reports measured how often the risk model's phases are read on images.
- **All 2³² IDs at sub-chip phases.** Sampled only (10⁵ IDs per member).
- **Members other than 0, 11 and 38 at `r ≤ 4`, the plain code for other members, and turns and mirrors in the proposal's example.**
- **Why the horizontal shifts have low rank.** Observed, not derived.
- **`H`'s estimated maps and the scale search.** Resampled reads are neither permutations nor the sub-chip model.
- **The existence of better shift-invariant codes** on the 8 × 8 torus, beyond the product example.
- **The 2009 paper's body text** (in Japanese) did not render; only its formulas, figures, tables and English abstract were read. The distance statement above is derived from its construction, not quoted.

## References

- Yoshizaki and Inaba, "A two-dimensional error-correcting code robust to position shifts for digital watermarking", IPSJ SIG Technical Report 2009-IOT-4 (43), pp. 247–251 (2009): shift model eq. 1 (p. 248), encoding eq. 2, shift recovery eq. 3, 2-D extension sec. 3.1, sizes tables 1–2.
- Anselmo and Madonia, "Two-dimensional comma-free and cylindric codes", Theoretical Computer Science 658 (2017) 4–17: Def. 5, 6 (p. 7), Def. 10 and Prop. 12, Def. 14 and 16 (p. 11), Prop. 19, 20; the torus left open (p. 17).
- Garrido-Jurado et al., "Automatic generation and detection of highly reliable fiducial markers under occlusion", Pattern Recognition 47 (2014) 2280–2292: eqs. 1, 4–13 (pp. 2282–2284), detection sec. 4 (p. 2285).
