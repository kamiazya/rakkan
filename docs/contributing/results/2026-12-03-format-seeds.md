# Formats that differ only in their seed (2026-12-03)

**A seed changes nothing in a mark except a 64-bit mask XORed onto the packet, and that mask is a GF(2)-linear function of the seed. So for two formats with the same layout and the same parity code, whether a reader of one accepts the marks of the other is decided, at the aligned tile, by one 32-bit syndrome of the seed difference: either every ID of B is read as a valid mark of A (with the ID shifted by a fixed `δ`), or none is, until noise flips at least the coset distance minus the radius. The map from seed difference to syndrome has rank 31, not 32: the seed difference `0xcf3f755e` gives the same set of valid words, and in fact the same pixels (seed `s ⊕ 0xcf3f755e` with ID `id ⊕ 0x2f89e5e9` embeds exactly the pattern of seed `s` with `id`). Different seeds therefore do not separate formats by themselves; they separate them only as far as the coset distance and the alias counts below, which have to be checked for each pair.** Four candidate public seeds, derived from format names with a domain-separated hash, are at coset distance 8 from `rakkan-poc` and from each other (the minimum distance of the code inside one format is also 8). Read with each other's key on 100 synthetic and 40 real images, they gave no wrong ID at level `L` (20 ordered pairs) or `H` (one pair), and one at level `M` (8 ordered pairs; one synthetic image under JPEG 85, at a shifted half-chip hypothesis with `Z_min` 0.10, within the fair-coin expectation of the runs); separately, one unmarked real image was detected by `M` under one of the candidate keys, also within the fair-coin expectation. Two constructed seeds confirm the algebra end to end: the kernel seed is read as `id ⊕ 0x2f89e5e9` exactly as often as `rakkan-poc` reads its own marks, and a seed at coset distance 1 is read by `M` and `H` (radius 1) almost as often, and never by `L` (radius 0). Shifted and turned tiles are a property of the layout and code, not of the seeds: for every pair, about 80 to 170 of the `2³²` IDs of B have a shifted tile that a reader of A accepts at radius 0, the same order as for a seed with itself, and a few shifts have low rank, so for a small set of seed pairs a whole family of `2¹⁶` or `2²⁴` IDs aliases. Nothing in the current default changes.

**Question.** If public formats share the 8 × 8 layout and the parity code and differ only in the seed of the pseudorandom chips, can a reader configured for format A misidentify an image marked with format B? Changing the seed costs no ID bits, but does it separate the formats' sets of valid words, and by how much?

## How the seed enters (from the code)

Everything below is read from `crates/rakkan-format/src/lib.rs` and `crates/rakkan-detect/src/lib.rs`.

- **Seed.** `seed_from_namespace`: the first 4 bytes of SHA-256 of the UTF-8 namespace, big-endian; 0 is rejected.
- **Chips.** `Key::from_seed`: `g_k` is the top bit of the `(k + 1)`-th xorshift32 state. One xorshift32 step is `x ^= x << 13; x ^= x >> 17; x ^= x << 5`, a linear map over GF(2), and taking a bit is linear, so the 64-bit chip mask is `G = T · seed` for a fixed `64 × 32` matrix `T` (rank 32). Hence `G(a ⊕ b) = G(a) ⊕ G(b)`, checked on 10,000 random pairs and in the new test.
- **Where it is used.** Only in `signs_coded`: the sign at tile position `k` is `(−1)^(b_k ⊕ g_k)`, and in `decode_phase`, which multiplies the residual mean of position `k` by `(−1)^(g_k)`. There is **no permutation, no whitening and no seed-dependent tile position**: position `k` is `(x mod 8, y mod 8)` (`position`) for every seed. So the embedded word is `c ⊕ G_B` and a reader with key A reads `c ⊕ G_B ⊕ G_A = c ⊕ ΔG` at the aligned tile, where `c` is B's packet.
- **The code is affine.** `packet_coded(a ⊕ b) = packet_coded(a) ⊕ packet_coded(b) ⊕ packet_coded(0)` (test `coded_packets`), so the valid packets are `V = p₀ ⊕ L` with `L` a linear subspace of dimension 32 inside the `[64, 48]` parity code, and the decoder's syndrome `S` (head and CRC against those recomputed from the ID bits) is affine with linear part `S_lin(x) = S(x) ⊕ S(0)`. `S(r) = 0` exactly when `r ∈ V`.

## The syndrome of a seed difference, and the distance between the cosets

A reader of A accepts word `r` at radius `t` if `r` is within `t` flips of `V`. The set of words that A accepts is `G_A ⊕ V`, and the set B produces is `G_B ⊕ V`; both are cosets of `L`.

1. **One syndrome per pair, the same for every ID.** For a mark of B read by A at the aligned tile, `S(c ⊕ ΔG) = S_lin(ΔG)` for every packet `c ∈ V`, so the syndrome does not depend on B's ID: `σ(A, B) = S_lin(T · (s_A ⊕ s_B)) = Q · Δs`, with `Q = S_lin ∘ T` a `32 × 32` matrix.
2. **The distance between the two sets** of valid words is `min_{ℓ ∈ L} |ΔG ⊕ ℓ|`, the weight of the lightest word in the coset `ΔG ⊕ L`; it is the coset leader weight of `σ`. In the noiseless hard-bit model:
   - If it is at most `t`, A accepts **every** mark of B, as the ID `id_B ⊕ δ` with `δ` the ID bits of the nearest `ℓ`: the misreading is all-or-nothing per pair of seeds, not a probability per image.
   - If it is `D > t`, A accepts no mark of B at the aligned tile until noise flips at least `D − t` bits in a pattern that leads to `G_A ⊕ V`.
3. **The same coset: the same marks.** `σ = 0` exactly when `ΔG ∈ L`. Then the two formats have the same set of valid words, and, since `ΔG = ℓ(δ)`, the mark of seed `s_B` with ID `id ⊕ δ` is pixel for pixel the mark of seed `s_A` with ID `id`. No detector can tell them apart. This happens for the nonzero seed differences in the kernel of `Q`.
4. **`Q` has rank 31.** Its kernel is `{0, 0xcf3f755e}` (`ΔG = 0x19c22f89e5e9c52b = ℓ(0x2f89e5e9)`), so every seed `s` has exactly one other seed, `s ⊕ 0xcf3f755e`, that gives the same marks, and `Q` maps seed differences 2-to-1 onto half of the `2³²` syndromes. This is a property of xorshift32 (13, 17, 5) with 64 output top bits together with the parity code and this layout, independent of how seeds are derived. The new test `seeds_whose_masks_differ_by_a_packet_difference_give_the_same_patterns` checks the rank, the kernel and the equality of the patterns for 100 random seeds and IDs.
5. **Exact counts at small distances.** Because `Q` is 2-to-1 onto its image, the nonzero seed differences at coset distance at most `w` are `2 · |{syndromes of patterns of weight ≤ w} ∩ image(Q)| − 1`:

| Coset distance at most | Syndromes of patterns of that weight or less | In the image of `Q` | Nonzero seed differences (of `2³² − 1`) |
|---|---|---|---|
| 0 | 1 | 1 | 1 (`0xcf3f755e`) |
| 1 | 65 | 34 | 67 |
| 2 | 2,081 | 1,027 | 2,053 |
| 3 | 43,745 | 21,828 | 43,655 |

So a uniformly random pair of seeds is read across at radius 1 with probability `67 · 2⁻³²`, and at radius 0 with probability `2⁻³²`; but a registry of formats can check each pair exactly instead of relying on these rates. On 2,000 random seed differences the coset distance was 5 (3 times), 6 (27), 7 (244), 8 (885), 9 (729) and 10 (112); the code's own minimum distance is 8, so a random seed is about as far from another format as two packets of one format are from each other, and in about 14 % of pairs nearer.

6. **Weight parity.** The generator of the parity code has the factor `x + 1`, so every packet has even weight (checked). The weight of `G` is odd or even according to the linear function `popcount(seed & 0x250f64d2) mod 2`. When `ΔG` has even weight, every word B produces has the parity A expects, the coset distance is even, and a radius of 1 adds nothing at any hypothesis; when it is odd, radius 0 never accepts a mark of B at any tile, aligned, shifted or turned, and radius 1, which then accepts the 64 single-bit neighbours of the packets, accepts about 64 times as many IDs at the shifted and turned tiles as radius 0 does for an even pair (table below). All five named seeds have odd-weight masks (`rakkan-poc`: 29), so all their pairs are of the even kind.

## Shifted and turned tiles

The reader searches 64 phases; a phase other than the aligned one reads the embedded word through a cyclic shift `π` of the 8 × 8 positions (the pattern repeats in every tile, and the shifted window still holds each position once). A detector that synchronizes (`H`) may also read the tile through one of the 8 symmetries of the square (a 90° turn or a mirror leaves the lattice unchanged, so the identity map is then a turned tile). For such a `π`, the syndrome is `M_π · id_B ⊕ v_π(A, B)`, affine in B's ID, so the IDs of B that A accepts at that hypothesis are the solutions of a linear system: none, or `2^(32 − rank M_π)` per accepted syndrome. The tool solves it exactly for every pair, every one of the 63 shifts and every one of the 448 symmetries combined with shifts, and checks each solution on the detector's `Decoder`.

| Pair (A, B) | Aligned, `t = 0` or 1 | 63 shifts, `t = 0` | 63 shifts, `t = 1` | 448 symmetries × shifts, `t = 0` | `t = 1` |
|---|---|---|---|---|---|
| a seed with itself (5 named seeds) | all `2³²` (the right ID) | 78–118 | the same | 3,242–3,346 | the same |
| two named seeds (20 ordered pairs) | 0 | 82–166 | the same | 806–990 | the same |
| `rakkan-poc` and the kernel seed | all `2³²` (ID `⊕ 0x2f89e5e9`) | 102 | the same | 3,242 | the same |
| a named seed and the distance-1 seed (odd `ΔG`) | 0, or all `2³²` from `rakkan-poc` at `t = 1` | 0 | 6,944–11,600 | 0 | 57,604–59,844 |

Counts are IDs of B out of `2³²` (about 2 to 4 · 10⁻⁸ of them over the shifts for the named pairs). The maps of 16 shifts have rank below 29 (likely because a shift by a column is nearly a cyclic shift of the 64 payload bits, under which the shortened cyclic parity code is nearly closed; not examined): rank 8 for the shifts `(1, 0)` and `(7, 0)`, 16 for `(2, 0)`, `(6, 0)`, `(0, 1)`, `(0, 7)`, and 21 to 27 for the others. For a reader of `rakkan-poc`, a seed B makes one of these shifts accept `2^(32 − r)` IDs of B for exactly:

| Shift | Rank | Seeds B (of `2³²`) | IDs of B each |
|---|---|---|---|
| `(1, 0)`, `(7, 0)` | 8 | 256 each | 16,777,216 |
| `(2, 0)`, `(6, 0)`, `(0, 1)`, `(0, 7)` | 16 | 65,536 each | 65,536 |
| `(3, 0)`, `(5, 0)` | 24 | 16,777,216 each | 256 |
| `(1, 1)`, `(7, 7)` | 22 | 4,194,304 each | 1,024 |
| `(7, 1)`, `(1, 7)` | 21 | 2,097,152 each | 2,048 |
| `(6, 1)`, `(2, 7)` | 26 | 67,108,864 each | 64 |
| `(2, 1)`, `(6, 7)` | 27 | 134,217,728 each | 32 |

None of the named pairs falls into these sets (their totals stay below 256). The alias counts of a seed with itself are of the same size as those of two seeds: shifted aliases come from the layout and the code, and choosing different seeds neither removes nor adds them. What changes is the consequence: with its own key, a shifted alias competes with the aligned reading (two IDs give `unknown`), while a mark of another format has no aligned reading, so an alias becomes a clean `detected` with a wrong ID.

**Half-chip offsets** (chips of 4 pixels: a hypothesis at sub-chip offset 2 sums two chips along x or y, or four). This is not a permutation: positions whose chips cancel are read from noise. Modelling those as fair coins and the others by their sign, the mean probability that one of the 192 half-chip hypotheses of A accepts a mark of B, over 1,000 random IDs, is within 0.9 to 1.0 times the fair-coin value `192 · N_t · 2⁻³²` for every pair of named seeds, and 1.2 to 2.7 times for a seed with itself; the largest single probability was 6.1 · 10⁻⁵ at `t = 1` between named seeds. This is a model of the read signs, not of the detector (prefilter, JPEG and content are not in it).

## Candidate seeds and their derivation

A candidate derivation, used only by the new tool:

```
seed = first 4 bytes, big-endian, of SHA-256( "rakkan/format-seed/v1" || 0x00 || u32_be(len(name)) || name )
```

with `name` the UTF-8 bytes as given and a zero seed rejected. Four names, chosen before any measurement:

| # | Name | Seed | Mask `G` | Weight of `G` |
|---|---|---|---|---|
| 0 | `rakkan-poc` (current derivation, unchanged) | `0xd5976a94` | `0x5b8ee2c941648457` | 29 |
| 1 | `rakkan/parity/c1-blue/1` | `0x6f218026` | `0xcf35e52363d59399` | 35 |
| 2 | `rakkan/parity/c4-luma/1` | `0x61efa313` | `0x7a10ad3d51aa233e` | 31 |
| 3 | `rakkan/parity/c1-blue/2` | `0x170e251f` | `0xca3fc1469ba6bcb3` | 35 |
| 4 | `rakkan/parity/c4-luma/2` | `0x27e00d5f` | `0xbf2975d6b5fea95d` | 41 |
| 5 | constructed: `0xd5976a94 ⊕ 0xcf3f755e` (kernel of `Q`) | `0x1aa81fca` | `0x424ccd40a48d417c` | 25 |
| 6 | constructed: `0xd5976a94 ⊕ Q⁻¹(one bit)` | `0x9211f34d` | `0x48dd52c3343beef1` | 34 |

**Coset distances.** All 10 pairs of seeds 0–4: **8**, each computed twice, by a meet-in-the-middle search over error patterns and by enumerating all `2³²` IDs in Gray-code order, which agreed. Seed 5 is at distance 0 from seed 0 (and 8 from 1–4); seed 6 at distance 1 from seed 0 (payload bit 1 differs, ID shift `0xb00a755f`) and 9 from 1–4.

## Measured: marks of B read with the key of A

`rakkan-eval` has two new options, `--embed-seed HEX` and `--detect-seed HEX`, which take the keys of raw seeds for the embedding and the detection (either defaults to `rakkan-poc`). Every trial searches all hypotheses of the level, so the 63 shifted phases (and at `M` the sub-chip offsets) are exercised on every image, not only under crops. `--p-value` adds the syndrome weights. "Wrong ID": `detected` with an ID other than the embedded one; for a cross pair every detection is wrong. 15 standard conditions, so 1,500 marked trials per synthetic run (100 images) and 600 per real run (40 images, `datasets/wallpaper-pd-cc0`, all 40 PNGs checked against the manifest's SHA-256).

| Level, pairs | Images | Marked trials | Wrong ID | Unknown | Smallest syndrome weight, marked | Unmarked detected |
|---|---|---|---|---|---|---|
| `L`, all 20 ordered pairs of seeds 0–4 | synthetic | 30,000 | 0 | 0 | 1 (B = 0 read by A = 2, JPEG 75, not detected) | 0 (7,500 distinct: 5 keys × 1,500) |
| `L`, the same 20 pairs | real | 12,000 | 0 | 0 | 2 | 0 (3,000 distinct) |
| `M`, B ∈ 1–4 read by A = 0 and the reverse (8) | synthetic | 12,000 | 2 (one image under two JPEG settings, below) | 0 | 1 | 0 (7,500 distinct) |
| `M`, the same 8 pairs | real | 4,800 | 0 | 0 | 2 | **1** (3,000 distinct; below) |
| `M` embedded (`c = 4` luma), seed 1, read by `--any-level` with seed 0 (the searches of `L` and `H` pooled, so also the `c = 1` blue search) | synthetic | 1,500 | 0 | 0 | 2 | 0 of 1,500 |
| the same | real | 600 | 0 | 0 | 4 | 0 of 600 |
| `L` embedded (`c = 1` blue), seed 1, read by `--any-level` with seed 0 (so also the `c = 4` luma search of `H`) | synthetic | 1,500 | 0 | 0 | 3 | 0 of 1,500 |
| the same | real | 600 | 0 | 0 | 4 | 0 of 600 |
| `H`, seed 1 read by seed 0 | synthetic | 1,500 | 0 | 0 | 3 | 0 of 1,500 |
| `H`, the same | real | 600 | 0 | 0 | 3 | 0 of 600 |

For comparison, the same images with one key: `L` reads 300 of 1,500 synthetic and 113 of 600 real marked trials (none, crop-75 and crop-50: `L` does not survive resizing or JPEG), `M` 1,299 and 456, `H` 1,500 and 582. The unmarked trials repeat across runs with the same detection key, so the distinct ones are counted. The smallest syndrome weight is over all decodable hypotheses of all marked (or unmarked) trials of the runs; 0 means a pass.

**The constructed seeds, read by `rakkan-poc`:**

| Run | Images | Marked trials | Detected | of which `id ⊕ δ` |
|---|---|---|---|---|
| `L`, kernel seed 5 | synthetic | 1,500 | 300 (as many as `L` with its own key) | 300 |
| `M`, kernel seed 5 | synthetic | 1,500 | 1,300 (own key: 1,299) | 1,300 |
| `L`, distance-1 seed 6 | synthetic | 1,500 | 0 (smallest syndrome weight 1) | — |
| `M`, distance-1 seed 6 | synthetic | 1,500 | 1,292 (own key: 1,299) | 1,292 |
| `H`, distance-1 seed 6 | synthetic | 1,500 | 1,500 (own key: 1,500 in `2026-12-01-levels.md`) | 1,500 |
| `L`, kernel seed 5 | real | 600 | 113 (own key: 113) | 113 |
| `M`, kernel seed 5 | real | 600 | 459 (own key: 456) | 459 |
| `L`, distance-1 seed 6 | real | 600 | 0 (smallest syndrome weight 1) | — |
| `M`, distance-1 seed 6 | real | 600 | 429 (own key: 456) | 429 |
| `H`, distance-1 seed 6 | real | 600 | 564 (own key: 582 in `2026-12-01-levels.md`) | 564 |

**The one wrong ID.** Synthetic image 13, marked with seed 2 at `M` (ID `0x81205e14`), read with seed 0 after JPEG 85 (4:2:0 and 4:4:4 gave the same bits): detected as `0x4f4cc0c5` at hypothesis `(20, 26)`, a shift of `(5, 6)` chips with half a chip along y, after one corrected bit, `Z_min` 0.10. Under the half-chip model above that hypothesis accepts this ID with probability 3.6 · 10⁻⁸, so the event is not the algebraic kind; it is consistent with fair coins: each `M` run has 1,500 · 1,024 hypotheses at `65 · 2⁻³²` each, 0.023 expected passes per run and 0.19 over the 8 synthetic cross runs. Per run, the smallest syndrome weights of marked cross trials (1 to 6 at `L`, 1 to 4 at `M`) overlap those of the unmarked trials of the same runs (4 to 5 at `L`, 2 to 4 at `M`). Any `τ` above 0.1 would have rejected it; the decision at `τ = 0` is the default.

**One unmarked false positive, with a candidate key.** Real image `05-landscape`, unmarked and untransformed, was detected by level `M` with the key of seed 3 (`rakkan/parity/c1-blue/2`) as ID `0xe656b719`, at hypothesis `(28, 0)` after one corrected bit, `Z_min` 0.07, p-value 1.5 · 10⁻⁵. This has nothing to do with another format's mark; it is the fair-coin event of guarantee 2 under a key that had not been tried before. The `M` runs had 10,500 distinct unmarked trials (5 keys × 1,500 synthetic and 5 × 600 real) at `1,024 · 65 · 2⁻³² = 1.55 · 10⁻⁵` each, 0.16 expected; one observed is not evidence against the model, but it is a reminder that each new key brings its own unmarked exposure, whatever its distance to the others.

## Domain separation, encoding and compatibility

- **Domain separation.** The tag `rakkan/format-seed/v1` separates format seeds from any other use of SHA-256 in rakkan and from the current namespace derivation, which hashes the bare namespace: a tagged input begins with the tag and a zero byte, which `rakkan-poc` does not. The `v1` in the tag versions the derivation itself; a change of PRNG, seed width or encoding needs a new tag, not a new name.
- **An unambiguous input.** The zero byte ends the tag (which has none), and the 32-bit length makes the name's end explicit, so no two (tag, name) pairs give the same bytes, and a name can never be extended into another (no prefix ambiguity). The name is used as given, without Unicode normalization, as the current derivation does; restricting names to lower-case ASCII letters, digits, `-`, `.` and `/` would avoid look-alike names, which normalization alone would not.
- **Seeds are 32 bits, and equality is not the only collision.** The state of xorshift32 is 32 bits, so only 4 bytes of the hash are used. Besides equal seeds, a pair is unsafe if its difference is the kernel element (the same marks), lies at small coset distance (67 differences at most 1, 2,053 at most 2), or makes a low-rank shift accept a family of IDs (above). A hash makes each of these as likely as for random seeds, which is small but not zero, and the derivation cannot avoid them by itself. A registry of formats with the same layout and code would have to check every new seed against every registered one (all of it is exact linear algebra; `rakkan-seeds` takes a few seconds per pair, most of it in the enumeration that confirms the coset distance), and reject or re-derive (for example with a counter appended to the input) a seed that fails. Which thresholds to require (a coset distance of at least 8, the weight parity of the existing masks, a bound on shifted aliases) is a decision, not made here.
- **Compatibility with the existing formats.** Nothing changes: `rakkan-poc` keeps its seed from the current derivation, and the default level `L` gives the same output byte for byte (below; `--legacy` was not rerun). The rule of `docs/formats.md` that a new format gets its own seed holds only together with such a check: the kernel shows that two different seeds can be the same format in every image.
- **What the seed does not separate.** Formats with another layout (chip size, channel, tile, code) are not cosets of one code, so none of the algebra applies to them; their separation is only what the runs with `--any-level` measured, for the two current patterns.

## Formalizing it in Evident and Lean

Not done here; this is an assessment of the takakazu repository as it is (`experiments/chip-word` models the chip word on `BitVec 32` and proves the generated code equal to it, partly with `bv_decide`; `experiments/crc16` models the CRC). Within reach of the same means:

- **Linearity of the chips in the seed**, `chips (a ^^^ b) = chips a ^^^ chips b`: a statement about the existing model, by `bv_decide` or by induction over the linear step.
- **The kernel statement**, `signs (s ^^^ 0xcf3f755e) (id ^^^ 0x2f89e5e9) = signs s id` for all `s` and `id`: by linearity and the affinity of the packet it reduces to one closed equality of two 64-bit words, which `decide` can check; it needs a Lean model of the parity packet (CRC-16/CCITT-FALSE and the `0x3D65` remainder), which does not exist yet.
- **The rank of `Q`, its kernel, and the shift ranks**: concrete `32 × 32` matrices over GF(2); a Gaussian elimination written in Lean and proved correct once could check each by `decide`, as a verified checker that the registry above could reuse.
- **Coset distances of at least 8** for given pairs: a statement over all `2³²` IDs with a popcount; `bv_decide` may or may not manage it, and a certificate-based proof is not obvious. Not tried.
- **Out of reach of a model of bits:** the detector's floating-point reading, the prefilter, noise, JPEG, half-chip offsets and image content; the measured rows above are the only evidence for those.

## What this gives back to the version management and the detection budget

- **To managing formats independently of software versions.** A format's identity cannot be the seed alone: two seeds can be the same format in every image, and a format ID needs the derivation version, the name and the seed, together with the layout and code. Adding a format that shares a layout and code with a registered one should require the exact checks above (kernel, coset distance, weight parity, shifted aliases), recorded with the format; this is test-vector-like material for the compatibility archive.
- **To a combined detection budget and decision record for several formats.** The fair-coin bound (`H · N_t · 2⁻³²`) is a model for images without a mark; a mark of another format is not fair coins at the aligned tile. For formats that share a layout and code, the cross-format term is deterministic per pair and per ID: 0 or all IDs at the aligned tile (by the coset distance and the radius), and a known, enumerable set of IDs at shifted tiles (about 100 per pair at radius 0, 64 times more at radius 1 when the masks' weight parities differ, and up to `2²⁴` for seed pairs in the low-rank sets). A pooled detector should therefore record which formats were searched and treat two passing formats as `unknown`, and a budget should add these per-pair terms rather than a fair-coin term; an issuer could also avoid the enumerated aliasing IDs. A radius above 0 should not be pooled over formats whose coset distance is at most that radius.

## What this shows and does not show

- **Shown (exact, in the hard-bit model of the code):** how the seed enters; that seed differences act through a rank-31 map, with one nonzero difference that gives identical marks; the coset distances of the named and constructed pairs; the exact numbers of seed differences at distance up to 3; the exact numbers of aliasing IDs for every shift and symmetry for these pairs.
- **Shown (measured):** for the named seeds, no wrong ID at `L` or `H`, one at `M` consistent with the fair-coin rate, on 100 synthetic and 40 real images under the 15 standard conditions; the constructed seeds behave as the algebra predicts.
- **Not shown, and not guaranteed:** any rate for seeds other than the ones listed (a new seed must be checked; the rates for random pairs above are what a hash gives on average, not a bound for a given pair); formats with a different layout, chip size, tile or code (only `c = 1` blue against `c = 4` luma was run, for one pair of seeds, through `--any-level`); turned or mirrored images (no condition of the harness turns an image by 90° or mirrors it, so the symmetry counts are algebra only); the behaviour of the detector near the coset distance under noise (no run brings a mark of B within a few bits of A, except the constructed distance-1 seed); the `H` level beyond the runs listed; marks embedded with masking; anything about combining more than two formats in one image.

## Defaults

Unchanged. With this code, `rakkan-eval --synthetic 100` gives `summary.md` `e0908deb…fcab`, `trials.jsonl` `f278a6b3…8619` and `images.jsonl` `664c039f…9446`, and `--images datasets/wallpaper-pd-cc0/png` gives `b46d409c…10dd`, `d16c4c55…56e3` and `df58abd5…ad0f`, as before. The two options change the parameter line of the key only when given. All 100 tests pass (`cargo test --release --locked`, Rust 1.97.1), 2 of them new: `seeds_whose_masks_differ_by_a_packet_difference_give_the_same_patterns` (`rakkan-format`: linearity, the rank and kernel of `Q`, equal patterns) and `marks_of_another_seed_are_read_only_within_the_coset_distance` (`rakkan-eval`: the distance-1 seed is read by `M` as the shifted ID and not by `L`; a named seed by neither). The tool `rakkan-seeds` also asserts that its two coset-distance methods agree and that every alias it counts passes the detector's `Decoder`.

## Commands

```
cargo build --release --locked
./target/release/rakkan-seeds 2000          # the algebra (about 8 minutes on 4 cores)
E=./target/release/rakkan-eval
S=(d5976a94 6f218026 61efa313 170e251f 27e00d5f 1aa81fca 9211f34d)
for t in syn real; do
  src="--synthetic 100"; [ $t = real ] && src="--images datasets/wallpaper-pd-cc0/png"
  for e in 0 1 2 3 4; do for d in 0 1 2 3 4; do [ $e = $d ] && continue
    $E $src --p-value --level L --embed-seed ${S[$e]} --detect-seed ${S[$d]} --out runs/$t-L-$e-$d; done; done
  for p in "1 0" "2 0" "3 0" "4 0" "0 1" "0 2" "0 3" "0 4" "5 0" "6 0"; do set -- $p
    $E $src --p-value --level M --embed-seed ${S[$1]} --detect-seed ${S[$2]} --out runs/$t-M-$1-$2; done
  for b in 5 6; do $E $src --p-value --level L --embed-seed ${S[$b]} --detect-seed ${S[0]} --out runs/$t-L-$b-0; done
  for l in M L; do $E $src --p-value --level $l --any-level --embed-seed ${S[1]} --detect-seed ${S[0]} --out runs/$t-any$l-1-0; done
  for b in 1 6; do $E $src --p-value --level H --embed-seed ${S[$b]} --detect-seed ${S[0]} --out runs/$t-H-$b-0; done
  for l in L M; do $E $src --p-value --level $l --out runs/$t-$l-self; done
done
```

Rust 1.97.1. Raw output is not committed; the commands regenerate it.
