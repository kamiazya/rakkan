# Formats whose shifted reads do not depend on the ID: the design space as a model with variables (2026-12-05)

**A research note: nothing in the library, the formats, the levels or the default changed, and no image was read. The format is treated as a set of variables — the tile group `T = Z_{n₁} × Z_{n₂}`, the code `K` that contains the packets, the radius `t`, the set of keys, the maps `Σ` a reader may meet — and the properties that can be proven are stated for those variables; the current format (`n₁ = n₂ = 8`, the parity packet, `t ∈ {0, 1}`) and the candidates are examples. (1) If the packets lie in a linear code `K` with `σ(K) = K` for every map `σ` in `Σ`, a mark moved by `σ` is at least `d((I ⊕ σ) g, K)` bits from every packet, for every ID at once (derived): the question "which IDs are misread at a shift" becomes "which keys", as the earlier note proposed. (2) On the `2^m × 2^m` torus such codes are repeated-root codes. The monomial ideals have minimum distance `min 2^(s(i) + s(j))` over their cells (`s` the binary digit sum; derived), which on 8 × 8 gives `[64, 55, 4]`, `[64, 35, 8]`, `[64, 17, 16]`, all invariant under the 512 maps; a sample of 3,000 other ideals found `[64, 40, 8]` (shifts only) and nothing of distance 8 above dimension 40. So 32-bit IDs at the present packet distance 8 fit. (3) But the key condition costs a fixed share of keys on 8 × 8: for the half-tile shift, `(I ⊕ σ) g` modulo `K` takes only `2⁷` (`[64, 35, 8]`) or `2⁸` (`[64, 40, 8]`) values, and 25.8 % and 12.9 % of all keys fall within 2 bits of `K` there (exact). Keys passing every shift at `r ≤ 2` (the condition for `t = 1`): 61 % and 86 % of 10⁵ stream keys, 64 and 191 of the 256 current family members; at `r ≤ 4` (`t = 2`): 12 % and 3 %. On the 7 × 9 torus, which is the cyclic group of order 63, the cyclic codes are semisimple: BCH `[63, 39, 9]` and `[63, 36, ≥ 11]` exist, the shifted key's image is large, and 254 and 256 of the 256 members pass (63 of their chips used). (4) Reading through the shifts, as the 2009 construction does (the shift recovered from the word; checked on `[63, 39, 9]`, 10,000 of 10,000), needs `(I ⊕ σ) g ∈ K` for every shift, which forces the key into `K` plus a small space (derived): the key then no longer randomizes the read, and the fair-coin proof, which needs a uniform key, does not apply. Keeping the key and the phase search, and screening keys, keeps the proof up to a factor `1/q` (`q` the share of keys that pass). (5) Why the horizontal shift by one chip has rank 8 is now derived: with rows as the bytes of the packet and both generators of the form `(z + 1) · Q` with `Q` irreducible of degree 15, a packet difference moved by one column is again a packet difference exactly when its column 0 is zero, so the rank is the rank of 8 coordinates on the code (computed: 8); the same argument bounds the shift by `s` columns by `8 · min(s, 8 − s)`, which is reached for `s ≠ 4`. In the current format no key choice removes the 31 shifts of full rank: each reads 2 IDs (at `r = 0`) and 4,034 (at `r ≤ 2`) as other IDs for every key (derived), the floor 62 seen in the earlier family counts. (6) None of this touches sub-chip phases, turns other than those the code is invariant under, or scale.**

## Question

The earlier note on shifted tiles (`2026-12-05-shift-codes.md`) found that a mark moved by whole chips is read as another ID for a few IDs per key, proposed a mark code invariant under the tile's shifts as mathematics, and left open why the horizontal shift by one chip has rank 8. Here: (1) lay out the design space — invariant codes on the 8 × 8 torus, other tile sizes, codes that carry the shift, keys chosen per condition — and say for each what becomes invariant and what is left; (2) count the parameters of the candidates exhaustively where small; (3) derive the rank 8; (4) state the effect on compatibility, synchronization and the error budget; (5) list what is open. Following the project's direction, the format is a set of variables of a model, not a fixed choice.

## 1. The model and its variables

| Variable | Meaning | Current value |
|---|---|---|
| `T = Z_{n₁} × Z_{n₂}` | the tile as a group of positions (`n = n₁ n₂`) | `Z₈ × Z₈`, `n = 64` |
| `R_T = GF(2)[T] = GF(2)[x, y] / (x^{n₁} − 1, y^{n₂} − 1)` | words on the tile; a cyclic shift is a multiplication by `x^p y^q` | |
| `P ⊆ GF(2)^n`, `|P| = 2^b` | the packets (affine; `L = P ⊕ p₀` linear) | parity packet, `b = 32` |
| `K ⊇ L` | a linear code containing the packet differences | `K = L` (not invariant) |
| `d_P` | minimum distance between packets | 8 |
| `t` | correction radius of the decoder | `L`: 0, `M`, `H`: 1 |
| `g ∈ G ⊆ GF(2)^n` | the key's chips and the set keys are drawn from | uniform 64-bit words, and the family of 256 |
| `Σ` | the whole-chip maps a reader may meet: the shifts of `T`, optionally turns and mirrors | 63 shifts; 511 maps with turns and mirrors |
| `H`, `N_t(n) = Σ_{i ≤ t} C(n, i)`, `A` | hypotheses, words of the decoding ball, accepted packets | `L`: 64, 1, `2³²` |

The mark is `m(x) = p(x) ⊕ g`; a reader moved by `σ ∈ Σ` reads `σ(m) ⊕ g`.

## 2. Propositions (with their status)

**P1. The ID drops out when `K` is invariant (derived).** If `σ(K) = K` and `L ⊆ K` and `p₀ ∈ K`, then for all IDs `x, x'`:

`σ(m(x)) ⊕ g ⊕ p(x') = (σ(p(x)) ⊕ p(x')) ⊕ (I ⊕ σ) g`, with `σ(p(x)) ⊕ p(x') ∈ K`,

so `d(σ(m(x)) ⊕ g, P) ≥ w_K((I ⊕ σ) g)`, the weight of the lightest word of the coset `(I ⊕ σ) g ⊕ K`. Hence **if `w_K((I ⊕ σ) g) > 2t` for every `σ ∈ Σ ∖ {id}`, no ID passes at any map of `Σ` with up to `t` read errors, whatever the ID** (and if it is `> t`, none passes without read errors). The condition depends on the key and the map only. (In the current format `K = L` is not invariant and the condition is per ID, `2026-12-05-shift-codes.md`, section 1.)

**P2. The share of keys that fail, exactly (derived).** `g ↦ (I ⊕ σ) g mod K` is linear, so for a uniform key it is uniform on its image `V_σ ⊆ GF(2)^n / K`, and `P_g[w_K((I ⊕ σ) g) ≤ r] = |{cosets of weight ≤ r} ∩ V_σ| / |V_σ|`. A small `V_σ` that contains light cosets makes a fixed share of keys fail.

**P3. Screening keys and the fair-coin term (derived).** If keys are drawn uniformly from the set `G*` of keys that pass, with share `q = |G*| / 2^n`, then for any event `E` on unmarked images `E_{g ∈ G*}[P(E | g)] ≤ E_g[P(E | g)] / q`. So `B` becomes at most `B / q`. The bound for one fixed member is not given (as before).

**P4. Reading through the shifts needs a key in `(K : J)` (derived).** If the decoder is to accept moved reads as codewords (so that it need not search the `n` tile phases), `(I ⊕ σ) g ∈ K` for every shift. Since the shifts `x` and `y` generate `T`, this is `J g ⊆ K` with `J = (x + 1, y + 1)` the augmentation ideal, i.e. `g ∈ (K : J)`.
- For odd `n₁, n₂` (`R_T` semisimple, a sum of fields), `(K : J) = K ⊕ span{1}`: the key is a codeword, up to the all-ones word.
- For `n₁ = n₂ = 2^m` and a monomial `K`, `(K : J)` is `K` plus the span of the staircase's corner monomials.

In both cases the keys lie in a fixed space of dimension at most `dim K` plus a few, so the read `w ⊕ g` of an unmarked image is not uniform over `GF(2)^n`, and the fair-coin proof (`docs/poc-algorithm.md`, section 16) does not apply. Two keys differ by a word of that space, so whether one key's reader accepts another key's marks no longer depends on a random 64-bit difference. **Reading through shifts and a masking key pull against each other; the key protects because it is not invariant.**

**P5. Distances of monomial ideals on the `2^{m₁} × 2^{m₂}` torus (derived).** Write `a = x + 1`, `b = y + 1`; then `R_T = GF(2)[a, b] / (a^{2^{m₁}}, b^{2^{m₂}})`, and the monomials `a^i b^j` form a basis. The span of an upper set `S` of monomials is an ideal (so shift-invariant), and

`d(span S) = min_{(i, j) ∈ S} 2^(s(i) + s(j))`, `s` the binary digit sum.

*Proof.* The word `a^i b^j` has its ones at the `(u, v)` with `u ⊆ i` and `v ⊆ j` bitwise (Lucas's theorem), weight `2^(s(i)+s(j))`: this is the upper bound. For the lower bound, write a nonzero `w ∈ span S` as `Σ_j W_j(x) b^j`, let `j₀` be the least `j` with `W_j ≠ 0` and `i₀` the `a`-order of `W_{j₀}`. The column at each `u` where `W_{j₀}` is nonzero is a nonzero polynomial in `y` of `b`-order `j₀`, so of weight at least `d₁(j₀)`, the distance of the one-dimensional code `((y + 1)^{j₀})`; there are at least `d₁(i₀)` such columns. So `wt(w) ≥ d₁(i₀) d₁(j₀)` with `(i₀, j₀) ∈ S`. With `d₁(i) = min_{i' ≥ i} 2^(s(i'))` (the distances of the repeated-root cyclic codes of length `2^m`; enumerated for length 8 in the earlier note, a known result in general, not checked here for other lengths) and `S` an upper set, the minimum is the formula. □

Turns and mirrors: `x ↦ x⁻¹` sends `a` to `x⁻¹ a` (a unit times `a`) and the swap of axes sends `a ↔ b`, so a monomial ideal whose `S` is symmetric is invariant under all 8 turns and mirrors (derived; checked for each code below).

**P6. Rank of the horizontal shifts of the current packet code (derived, with one computed rank).** Section 4.

**P7. What no key can remove in the current format (derived).** For a shift `σ` whose matrix `A_σ` has rank 31, its image is the whole 31-dimensional space of even syndromes, so for every key the IDs read as others at `σ` within `r` are exactly `2 · |even patterns of weight ≤ r|`: 2 at `r = 0`, 4,034 at `r ≤ 2`. The current packet code has 31 such shifts, so every key has these 62 (at `r = 0`) and 125,054 (at `r ≤ 2`, counted with multiplicity) IDs; per-key screening can only remove the contributions of the low-rank shifts. The family's minimum at `r = 0`, 62 (earlier note), is this floor.

## 3. Counts (exhaustive where stated; `rakkan-phases invariant`)

### The 8 × 8 torus

**Monomial ideals, all 12,870 (exhaustive).** The largest dimension for each distance of P5, with the distance re-checked by search (exact up to 8) and the invariance under all 512 maps checked:

| `d` | largest `dim` | staircase (first `i` of row `j = 0..7`) | search | 512 maps |
|---|---|---|---|---|
| 2 | 63 | 1, 0, 0, … | 2 | yes |
| 4 | 55 | 5, 1, 1, 1, 1, 0, 0, 0 | 4 | yes |
| 8 | 35 | 7, 5, 5, 5, 5, 1, 1, 0 | 8 | yes |
| 16 | 17 | 8, 7, 7, 7, 7, 5, 5, 1 | > 8 | yes |
| 32 | 5 | | | yes |
| (even rows and columns, the earlier note's example) | 49 | `(a b)` | 4 | yes |

**Other ideals: a sample, not exhaustive.** 3,000 ideals generated by 1 to 3 random sums of monomials of total degree at least 2 to 8 (SplitMix64 from `0x72150006`). Largest distance seen by dimension: 8 for every dimension from 32 to 40, 6 at 42, 4 at 41 and 43 to 55, 2 above. The largest of distance 8 is **`[64, 40, 8]`**, generated by the word `0x1d327c71bad77425` (bit `63 − u − 8v` for position `(u, v)`); it is not invariant under turns and mirrors. Adding to `[64, 35, 8]` the ideal of one random even word (1,000 draws) never kept distance 8 (dimensions 47 to 58, distances 4 and 2). Whether an ideal of dimension above 40 with distance 8 exists was not settled.

**Keys (P1, P2).** Columns: the sum over maps of the exact share of uniform keys within `r` of `K` (a union bound), the worst map (dimension of `V_σ`, share), and the keys that pass every map, among the 256 family members and among 10⁵ keys from the xorshift32 stream of `0x72150007`. `r ≤ 2` is the condition for `t = 1` with read errors, `r ≤ 4` for `t = 2`.

| `K` | maps | `r` | Σ exact share | worst map | family passing | stream passing |
|---|---|---|---|---|---|---|
| `[64, 35, 8]` | 63 shifts | ≤ 2 | 0.66 | dim 7, 0.258 | 64 / 256 | 60.8 % |
| `[64, 35, 8]` | 63 shifts | ≤ 4 | 2.29 | dim 7, 0.688 | 57 / 256 | 12.0 % |
| `[64, 35, 8]` | 511 maps | ≤ 2 | 1.45 | dim 7, 0.258 | 35 / 256 | 44.3 % |
| `[64, 35, 8]` | 511 maps | ≤ 4 | 12.6 | dim 7, 0.688 | 0 / 256 | 0.035 % |
| `[64, 40, 8]` | 63 shifts | ≤ 2 | 0.17 | dim 8, 0.129 | 191 / 256 | 86.4 % |
| `[64, 40, 8]` | 63 shifts | ≤ 4 | 5.89 | dim 8, 0.484 | 8 / 256 | 3.1 % |
| `[64, 55, 4]` | 63 shifts | ≤ 2 | 49 | dim 1, 1.0 | 0 | 0 |
| `[64, 49, 4]` (even rows, columns) | 63 shifts | ≤ 2 | 6.0 | dim 4, 0.313 | 16 / 256 | 10.1 % |
| `[64, 49, 4]` | 511 maps | ≤ 2 | 54 | dim 3, 0.5 | 0 | 0 |

- **The repeated root shows in the worst map.** It is a shift of order 2, such as `(4, 0)`: `I ⊕ σ = a⁴`, whose image modulo `[64, 35, 8]` is spanned by the 7 monomials `a^i b^j` with `i ≥ 4` outside the staircase, among them `x⁴ + 1` (weight 2) itself. So a fixed share of keys fails, whatever the key generator. On odd sides the image is large (below).
- `[64, 55, 4]` is useless for this: its 512 cosets all have weight at most 2 in some map's image. The even-rows-and-columns code of the earlier note keeps about 10 % of keys for shifts (the earlier note's 80 of 256 bytes for each of the two parity vectors predict `(80/256)² ≈ 9.8 %`), and none was found for turns and mirrors (0 of 10⁵; not proven).
- Words with a period: in `[64, 35, 8]` the words fixed by `(4, 0)`, `(0, 4)`, `(4, 4)` have dimensions 25, 25, 24; in `[64, 40, 8]` 20, 20, 24. Free orbits under the 64 shifts number at most `2^(dim − 6)`: `2²⁹` for `[64, 35, 8]`, too few for 32-bit IDs with the shift read from the word (counting, derived); `2³⁴` for `[64, 40, 8]`, enough by count.
- On 8 × 8 the shift cannot be recovered as in the 2009 construction: that reads `β^r` at an element `β` of order `n₁`, and `x⁸ − 1 = (x + 1)⁸` has no root but 1 (derived). A canonical orbit representative would be needed instead (not studied).

### The 7 × 9 torus (equally 9 × 7)

`Z₇ × Z₉ ≅ Z₆₃` since `gcd(7, 9) = 1`: position `(u, v)` is `i ∈ Z₆₃` with `i ≡ u (mod 7)`, `i ≡ v (mod 9)`; the shift `(1, 0)` is `x³⁶`, `(0, 1)` is `x²⁸`. Its two-dimensional cyclic codes are the cyclic codes of length 63: 13 cyclotomic cosets, `2¹³` codes. All 3,576 of dimension 32 to 45 were enumerated, with the distance searched exactly up to 8 and the BCH bound (over all steps prime to 63) otherwise:

| dim | codes | codes with `d ≥ 9` | largest BCH bound among them |
|---|---|---|---|
| 32 | 252 | 108 | 12 |
| 33 | 504 | 237 | 12 |
| 36 | 462 | 87 | 11 |
| 39 | 378 | 6 | 9 |
| 40 to 45 | 1,056 | 0 (best `d = 8`) | |

- **BCH `[63, 39, 9]`** (zeros `α¹ … α⁸`): `d = 9` by search to 10. Keys within 2 of `K` under some shift: Σ exact 1.1 · 10⁻²; 254 of 256 family members pass all 62 shifts (their first 63 chips). **`[63, 36]`** (zeros `α¹ … α¹⁰`): no word of weight ≤ 10, BCH bound 11; Σ 1.8 · 10⁻³; 256 of 256 pass.
- **Shift recovery (the 2009 form).** On `[63, 39, 9]` with `c = gen · (q m + 1)`, `q` the minimal polynomial of `β = α¹¹`, the 33 message bits `m` carry the ID and `c(β) / gen(β) = 1`, so a read moved by `x^r` gives `β^r`. Over 10,000 random (message, shift) pairs, the shift and the word were recovered in all 10,000. Distinct (message, shift) pairs are distinct codewords, so at least 9 apart (derived from `β^r` and the code).
- **Turns and mirrors.** Of the tile's symmetries only the two mirrors and the half-turn map 7 × 9 to itself. The mirror of `v` is the multiplier 8 (`≡ 1 mod 7`, `≡ −1 mod 9`), a power of 2, so it maps every cyclic code to itself (derived); the mirror of `u` (multiplier 55) and the half-turn (62) need a zero set closed under negation, which the two BCH codes above do not have (computed). A quarter turn gives the 9 × 7 shape, a different format.
- 7 × 7 and 9 × 9 are not cyclic groups and were not enumerated; 49 positions are fewer than 64, 81 more.

## 4. Why the horizontal shift by one chip has rank 8 (derived; one rank computed)

Notation of the packet: `P(z) = head · z⁴⁸ + M(z)`, `M = id · z¹⁶ + crc` of degree below 48, payload bit `k` the coefficient of `z^(63 − k)`, tile position `(k mod 8, k div 8)`: row `v` is byte `v` of the packet, and column `u = 0` is the top bit of each byte. The linear code of packet differences is

`L = {head · z⁴⁸ + M : C | M, G | M z¹⁶ + head}`,

with `C = z¹⁶ + z¹² + z⁵ + 1` (the CRC) and `G` the parity polynomial `0x13D65`. Factored by trial division: `C = (z + 1) · 0xF01F` and `G = (z + 1) · 0xEB23`, each cofactor irreducible of degree 15 (computed).

The shift `σ = (1, 0)` reads each position from its right neighbour, which on each byte `β(z)` is `z β(z) + t_β (z⁸ + 1)`, `t_β` the top bit. Summed over the bytes: `σW = z W + (z⁸ + 1) T(z)` (within the byte boundaries), with `T(z) = Σ_v t_v z^(8 e_v)` collecting the column-0 bits of `W`. Since the byte boundaries are those of the fields (16, 32 and 16 bits are whole bytes):

1. **The CRC part.** `σM = z M + (z⁸ + 1) T_M`, where `T_M = τ(z⁸) = τ(z)⁸` (Frobenius over GF(2)), `deg τ ≤ 5`. `C | σM` iff `C | (z + 1)⁸ τ⁸` iff `Q | (z + 1)⁷ τ⁸` (`Q = 0xF01F`) iff `τ = 0`, because `Q` is irreducible of degree 15 > 5 and not `z + 1`.
2. **The parity part.** With `τ = 0`, `σM = z M`, and `G | (σM) z¹⁶ + σ(head)` reduces to `G | (z + 1)⁸ τ_h⁸` with `τ_h` of degree ≤ 1. `G(0) = 1` and `G ≠ (z + 1)¹⁶ = z¹⁶ + 1`, so `τ_h = 0`.

So **for `W ∈ L`, `σW ∈ L` iff column 0 of `W` is zero**. The kernel of `A_σ` is the IDs whose packet difference is zero on column 0, and `rank A_σ` is the rank of those 8 coordinates on `L`, at most 8; computed: 8. For a shift by `s` columns the same steps show that a difference zero on the `s` columns that wrap (or on the other `8 − s`, for the inverse direction) maps into `L`, so `rank A_{(s,0)} ≤ 8 · min(s, 8 − s)` without step 1. Computed:

| Shift | `(1,0)` | `(2,0)` | `(3,0)` | `(4,0)` | `(5,0)` | `(6,0)` | `(7,0)` | `(0,1)`, `(0,7)` | `(0,2)` … `(0,6)` |
|---|---|---|---|---|---|---|---|---|---|
| `rank A_σ` | 8 | 16 | 24 | 29 | 24 | 16 | 8 | 16 | 31 |
| bound `8 min(s, 8 − s)` | 8 | 16 | 24 | 32 → 31 | 24 | 16 | 8 | | |

The bound is reached for `s ≠ 4`, and there the kernel is exactly the set zero on the wrapping columns (containment checked, ranks equal). At `s = 4` the rank 29 is below the bound for a reason not found. The vertical shifts move whole bytes across the field boundaries, so this argument does not apply; their rank 16 at one row was not derived.

In terms of the variables: the low rank comes from three choices together — rows equal to the codes' symbol boundary (`n₁ = 8` divides the field lengths), polynomial codes whose generators share the factor `z + 1` with `z^{n₁} − 1 = (z + 1)^{n₁}`, and a horizontal shift that acts as multiplication by `z` inside each row. A layout that interleaves the bytes across columns, or a tile width prime to the code's structure, would break it; that was not studied.

## 5. The design space, per construction

| Construction | What becomes invariant | What is left | Parameters (examples) | 32-bit ID, `t = 1` (`d ≥ 4`; `d ≥ 2t + 1`) |
|---|---|---|---|---|
| (a) invariant ideal on `2^m × 2^m`, key screened (P1, P2) | whole-chip shifts (and turns, mirrors for dihedral `K`): no ID misread for a passing key | sub-chip phases, scale, maps `K` is not invariant under; a fixed share of keys rejected | `[64, 35, 8]` (512 maps), `[64, 40, 8]` (shifts); ≤ 40 dims at `d = 8` in the sample | yes, `d = 8` as now; 61 % / 86 % of keys pass at `t = 1`, 12 % / 3 % at `t = 2` |
| (b) odd tile, `gcd(n₁, n₂) = 1` (7 × 9) | the same, with a semisimple ring: almost every key passes | as (a); a new tile shape (63 positions), rectangular lattice | BCH `[63, 39, 9]`, `[63, 36, ≥ 11]` | yes, `d ≥ 9` |
| (c) the shift carried by the word (2009) | the 64 (63) tile phases collapse into one hypothesis | needs the key in `(K : J)` (P4): no uniform key, no fair-coin proof, weak separation of keys; needs `n₁ n₂` odd for `β^r` | `[63, 39, 9]`, 33 bits plus the shift; on 8 × 8 only by orbit representatives, `[64, 40, 8]` has `2³⁴` free orbits at most | by count yes; not with the current key model |
| (d) per-key condition in the current format | the low-rank shifts' blocks (`2¹⁶`, `2²⁴` IDs) can be avoided | the 31 full-rank shifts: 62 IDs (`r = 0`) and 125,054 (`r ≤ 2`, with multiplicity) for every key (P7) | current packet | unchanged (`d = 8`), floor remains |

Sub-chip phases are a blur of up to four chips, not a permutation, so none of (a)–(d) changes them by an algebraic argument; their risk model (`2026-12-04-risky-ids.md`) for a new code was not computed. Scale is untouched by all four.

## 6. Compatibility, synchronization and the error budget

**Formats.** (a), (b) and (c) change the packet code, and (b) the tile; each is a new format with its own family number (`docs/formats.md`). Marks made today are unaffected; a detector that also reads the new format adds its term to `B`. (b) needs a library whose tile is not fixed at 8 × 8 with a 64-bit packet (`TILE`, the `u64` packet), a larger change than (a). (d) changes no format: it is a rule of the seed registry.

**Synchronization.** (a) and (d) keep the 8 × 8 lattice. (b) has a rectangular `7c × 9c` lattice: level `H` reaches rectangles by stretching the plane (`2026-12-04-tile-shapes.md`, C), measured for 4 × 16 but not for 7 × 9; the phase search has `63 c²` phases. (c) would drop the phase search for whole-chip phases only; sub-chip phases and maps would still be searched.

**The fair-coin term, with the format as variables.** For formats `f` searched by one detector,

`B = Σ_f H_f · N_{t_f}(n_f) · A_f · 2^(−n_f)`, `H_f = n_{1,f} n_{2,f} c_f² · (orientations searched)`,

valid when the decoding balls are disjoint (`2t < d_P`) and the accepted set does not depend on the key; with keys screened to a share `q_f`, the term of `f` is multiplied by `1 / q_f` (P3). Examples (one format, `A = 2³²`):

| Format | `H` | `N_t` | `B` |
|---|---|---|---|
| 8 × 8, `c = 1`, `t = 0` (as `L`), any `K` | 64 | 1 | 1.49 · 10⁻⁸ |
| 8 × 8, `c = 4`, `t = 1` (as `M`) | 1,024 | 65 | 1.55 · 10⁻⁵ |
| same with `[64, 35, 8]`, keys screened at `r ≤ 2` over shifts (`q ≈ 0.61`) | 1,024 | 65 | ≤ 2.5 · 10⁻⁵ |
| same with `[64, 40, 8]` (`q ≈ 0.86`) | 1,024 | 65 | ≤ 1.8 · 10⁻⁵ |
| 7 × 9, `c = 1`, `t = 0` | 63 | 1 | 2.9 · 10⁻⁸ (`2^(32 − 63)` per hypothesis) |
| 7 × 9, `c = 4`, `t = 1` | 1,008 | 64 | 3.0 · 10⁻⁵ |
| (c): `H / |Σ|` hypotheses accepting `|Σ| · A` words | `H / 64` | | the same `B` (derived), but its proof needs a uniform key, which (c) excludes (P4) |

The `q` values are measured on 10⁵ stream keys; the exact per-map shares give only the union bound in section 3.

**The marked terms.** In `r(x) = r_aligned + r_key(x) + r_img + r_maps + r_fmt(x)` (`2026-12-05-error-budget.md`, 3.3):

- guarantee 1 is `w ≤ d_P − 1 − t` wrong bits, so `d_P = 8` (a) or 9 (b) keeps or raises it;
- the whole-chip part of `r_key` becomes 0 for every ID of a passing key (P1), at `t` with read errors; the sub-chip part stays as modelled (not recomputed);
- `r_maps` at whole-chip turns and mirrors becomes 0 only for a `K` invariant under them, with the key screened over the 511 maps (`[64, 35, 8]`: 44 % of keys at `r ≤ 2`);
- `r_img` and `r_fmt` are unchanged by the argument.

**Propositions for Lean, with the format as variables** (statements only; nothing was proven in Lean):

1. For `K : Submodule (ZMod 2) (T → ZMod 2)`, `σ` a permutation of `T` with `K.map σ = K`, `p, p' ∈ p₀ + K` with `p₀ ∈ K`, and any `g`: `hammingDist (σ (p + g) + g) p' ≥ cosetWeight K (g + σ g)` (P1). Corollary: if `cosetWeight K (g + σ g) > 2t` for all `σ ∈ Σ ∖ {1}`, then for every `e` with `wt e ≤ t`, the radius-`t` decoder applied to `σ(p + g) + g + e` returns no packet.
2. For an upper set `S ⊆ [0, 2^{m₁}) × [0, 2^{m₂})`: `minDist (span {a^i b^j : (i, j) ∈ S}) = min_{(i,j) ∈ S} 2^(s i + s j)` (P5), with the one-dimensional distance of `((x + 1)^i)` in `GF(2)[x] / (x^{2^m} − 1)` as a lemma.
3. For `g` uniform on `G* ⊆ G` with `|G*| ≥ q |G|` and a nonnegative `X`: `E_{G*} X ≤ E_G X / q` (P3).
4. For odd `n₁, n₂`: `(∀ σ ∈ T, g + σ g ∈ K) ↔ g ∈ K ⊔ span {1}` (P4).
5. For a packet code given by polynomials `C`, `G` with `C = (z + 1) Q`, `Q` irreducible of degree `> (n − 16)/8 − 1`, and rows of `n₁ = 8` bits aligned with the fields: `rank A_{(1,0)} = rank of the column-0 coordinates on L` (section 4), and `rank A_{(s,0)} ≤ n₂ · min(s, n₁ − s)` without the condition on `Q`.
6. The fair-coin formula of this section for a finite family of formats, as a sum over formats with variables `(H_f, t_f, n_f, A_f, q_f)`.

## Hypotheses and false positives

- Nothing here changes what any detector searches: `L` 64 hypotheses with `N_t = 1`, `M` 1,024 and `H` 4,096 with `N_t = 65`; fair-coin bounds 1.49 · 10⁻⁸, 1.55 · 10⁻⁵ and 6.2 · 10⁻⁵ per image, unchanged. The variants' counts are in section 6; none was implemented in a detector.
- No construction looks at the key or the ID on the detector side. The key conditions are issuer- or registry-side computations.
- No image was read; no false positive was measured.

## Open decisions

1. **Whether to pursue (a) on 8 × 8.** It keeps distance 8 and the 8 × 8 lattice and removes whole-chip misreads for every ID of a passing key; the cost is rejecting a fixed share of keys (14 % to 39 % at `t = 1` on shifts, more with turns and mirrors), a new format, and the `1 / q` factor on `B`. Not recommended over (d) yet: the gain is at whole-chip phases only, which the current exclusion of IDs already covers at `L`.
2. **Whether a tile shape other than 8 × 8 (b) is in scope.** It gives the best algebra here (distance 9 or more, almost every key passes) but changes the tile, the lattice and the library's fixed sizes.
3. **(c) is not compatible with the current key model** (P4). Taking it up would mean a different notion of key; that is a design decision, not a measurement.
4. **The two open decisions stay open:** this note shows that per-key checks alone cannot remove the current format's full-rank floor (P7), and that an invariant format would replace per-ID exclusion by a per-key check. Which rule to adopt, if any, is open.
5. **A patent check** before any of these becomes part of the method; no judgement is made here.

## Default level `L` unchanged

Only the research binary `rakkan-phases` changed: one subcommand (`invariant`) and one test (`invariant_codes_and_the_column_that_wraps`). The library crates, the levels, the formats and `rakkan-eval` are unchanged. `bash check.sh quick` passed; `cargo test --release --locked` passed (124 tests, 0 failed); `rakkan-eval --synthetic 100` wrote the three files of `default-synthetic-100.sha256` (`sha256sum -c`: all three OK). `bash check.sh full` was not run as a whole, since clippy is not installed for this toolchain on the machine; its remaining steps are the two just listed.

## Run

```
cargo build --release --locked -p rakkan-eval --bin rakkan-phases
target/release/rakkan-phases invariant 2      # sections A to E, about 6 min with 2 threads
```

Rust 1.97.1, a shared 4-core machine with 2 threads while another experiment ran. The raw output is under `runs/invariant/` and is not committed.

- **Checks of the tools.** The test compares the minimum-distance search with enumeration of all codewords of 40 random codes of dimension 12 (lengths 63 and 64), checks `[64, 35, 8]` (dimension, distance, invariance under the 512 maps), and checks section 4 on 2,000 random IDs and on the 24-dimensional space of IDs zero on column 0. Every monomial distance in section 3 was re-checked by the search.
- **Seeds.** `0x72150006` (sample of ideals and test messages) and `0x72150007` (stream keys) were not used before.

## What was not measured or not done

- **Images.** Nothing was embedded or read; all statements are about codes and keys.
- **Whether an 8 × 8 ideal of dimension above 40 with distance 8 exists.** Sampled (3,000 ideals), not exhaustive; the lattice of ideals of the local ring was not enumerated.
- **Exact distances above 8 (64) and 10 (63)**; only BCH bounds there.
- **The key condition at `r ≤ 0`** (the condition for `t = 0`, level `L`), and the union over maps exactly (only sampled keys).
- **Sub-chip phases** for any new code, the risk model, and `H`'s estimated maps.
- **Reversible (negation-closed) codes of length 63**, needed for the half-turn and the mirror of `u` on 7 × 9; 7 × 7, 9 × 9 and other odd sizes.
- **The rank 29 at `(4, 0)` and the rank 16 of the vertical shift by one row**: observed, not derived.
- **A shift-recovering decoder with errors** on `[63, 39, 9]`: only the error-free recovery was run; correction up to 4 errors follows from the distance, the decoder was not built.
- **The 1-D distance formula for lengths other than 8**: cited as known, not checked.

## References

- Yoshizaki and Inaba, "A two-dimensional error-correcting code robust to position shifts for digital watermarking", IPSJ SIG Technical Report 2009-IOT-4 (43), pp. 247–251 (2009): the encoding `c = g (q m + 1)` and the shift read at `β` (eqs. 2, 3), BCH `[63, 24, 13]` (tables 1–2). Only formulas, tables and the abstract were read.
- Anselmo and Madonia, "Two-dimensional comma-free and cylindric codes", Theoretical Computer Science 658 (2017) 4–17: self-covering pictures and the open torus case (p. 17).
- Garrido-Jurado et al., "Automatic generation and detection of highly reliable fiducial markers under occlusion", Pattern Recognition 47 (2014) 2280–2292: distance under rotation (eqs. 7–10).
- Massey, Costello and Justesen, "Polynomial weights and code constructions", IEEE Trans. Information Theory 19 (1973) 101–110: weights of `(x + 1)^i` and the distances of repeated-root cyclic codes, the one-dimensional fact used in P5 (recalled, not re-read for this note).
