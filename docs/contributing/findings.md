# Findings: a catalogue of rakkan's conclusions and studies

This file lists, in one place, the conclusions reached in `docs/contributing/results/` and in the guarantees of `docs/reference/specification.md` and `docs/reference/formats.md`: the mathematical results (sections 1–8) and the studies, that is the measurements and the decisions to adopt, leave out or defer a change (sections 9–14). It is kept apart from adoption: a conclusion stays here whether or not anything uses it, because a result that does not fit today's format, budget or images may fit later ones. Proofs, counts, the conditions under which a statement holds, counterexamples, and studies that were not adopted (for example because a gain in reads cost too much time, hypotheses or image quality) are all kept. Each entry is a few lines; the details are in the source it names.

Statements are written with the format as variables (tile shape, code, radius, seeds, maps). The values of the current formats (8 × 8 tile, the parity packet, levels `L`, `M`, `H`) appear only as examples.

## How to read an entry

- **ID.** `F-NNN`, never reused or renumbered.
- **Statement.** The proposition in the variables below, or for a study what was found.
- **Status.** One of:
  - `proved`: derived or proved, possibly under a stated model (the model is named in the statement);
  - `counted`: checked by exhaustive enumeration of a finite case;
  - `measured`: observed on images or a sample, with the sample's size and, where given, its interval;
  - `conjectured`: stated without proof or count, or described after the fact.
  An entry that mixes kinds says which part is which. A design note that derives a cost without reading an image is `proved` (derived) for the arithmetic and says "not measured" for the rest.
- **Evidence.** The file and section that hold the argument or the data.
- **Example.** The values in the current formats.
- **Adoption.** `adopted` (in the default levels `L`, `M`, `H` or the current formats and policies of `docs/reference/formats.md`), `not adopted`, or `pending` (waiting for a decision). Where a policy was decided without it entering a level (for example the decision list of `docs/contributing/results/2026-12-05-error-budget.md`), the entry says so. `n/a` marks a statement with nothing to adopt.
- **Adoption reason.** Why the entry is adopted, not adopted or pending, in a few words with the deciding numbers, for example "not adopted: +9 net reads of 7,140 for +4–7 % time". A reason taken from a decision names its date. `n/a` where nothing was to be adopted; "see source" where the source gives no reason.
- **Preconditions.** The conditions under which the conclusion holds: the format (tile, chip size, channel, code, radius), the level, the image set and size, the stage of the project (which version of a level was compared), `ε` or the time budget, and the scale of the measurement. Each ends with **Revisit if:**, the change of condition that would make the entry a candidate to look at again (for a rejected option, the condition under which it might be adopted; for an adopted one, the condition under which it might stop holding). "n/a" where nothing would change it.
- **Lean.** Empty (`—`) or `planned: general` (a fact that does not depend on watermarks) or `planned: rakkan` (a fact about rakkan's code, tile or keys). These two record a former plan, not work in progress. A theorem name says that the statement is proven in the separate Lean project [`formal/`](../../formal/README.md), about a model of the packet and not about the Rust code. Entries of sections 9–14 carry this field only where it is not `—`.

## How to add a finding

1. Take the next unused ID (the last one in this file plus one) and put the entry in the section of its kind; IDs need not be in order across sections. Add a row to the section's index table where the section has one.
2. Write the statement in the variables, the status (for `measured`: the sample size and the interval, briefly), the source file and section, an example in the current formats, the adoption, the adoption reason, the preconditions with "Revisit if", without the Lean field, which only the older entries fill (in sections 1–8, write `—` in it).
3. Copy numbers from the source; where a number is not in the source, write "see source".
4. If a later result withdraws or corrects an entry, do not delete it: mark it **Withdrawn** or **Corrected**, say by which source, and add or point to the corrected entry.
5. When an entry is decided, update its adoption and its reason, and name the decision's date.
6. When a precondition changes (a new level, a new `ε` for a use, new image sets), check the entries whose "Revisit if" names it, and update the list of revisit candidates below.
7. Keep to what may be published: no names of persons, no patent documents, no references to private discussions, no absolute paths. Where the evidence is a decision, cite the `docs/contributing/results/` file that records it.

## Revisit candidates

Options that were left out or deferred, ordered roughly by how likely a change of precondition would make them worth adopting. Each line: what it is, why it is out today, and the precondition that would change.

| # | Entry | Out today because | Revisit if |
|---|---|---|---|
| 1 | F-122 Orientation search (8 turns and mirrors) at `L` | no level was asked to read turned or mirrored images | turned or mirrored images are expected: at `L` it costs +1 % time and 1.2 · 10⁻⁷ per image, within `ε = 10⁻⁶` |
| 2 | F-130 Radius `t = 2` | 2,081 syndromes per hypothesis: 5.0 · 10⁻⁴ per image at `M` | a key-free first stage cuts the hypotheses (decided in principle 2026-12-05, F-153; 4.8 · 10⁻⁷ at one hypothesis), or a use accepts `ε ≥ 5 · 10⁻⁴`; it read +60 of 1,800 real-image cells |
| 3 | F-087 Log-polar candidates | +9 net of 7,140 reads for +4–7 % time, one read lost | opt-in options for the accuracy end come back (F-150, F-149): it adds no hypothesis, so it fits any `ε` |
| 4 | F-118 Peak voting inside the windows | 4 previously-read trials lost | opt-in options may lose reads if reported (F-149): 13 more net reads than the adopted combination, +4 % time |
| 5 | F-121 Two-stage scale reader at `H` | 1.9 · 10⁻⁴ per unread image, 18 times the time on unread images | a use accepts `ε ≥ 1.9 · 10⁻⁴` (the evidence example at 10⁻³ takes it); +11 of 400 real downscales |
| 6 | F-142 Chip grid estimated from the image | measured: at `M` the estimate loses up to 34 % of reads (the JPEG block grid pulls it); at `H` two offsets per axis lose 0–0.43 % (2.3 % on periodic textures); a statistic without the JPEG block edges removes the pull but loses up to 31.6 % of periodic reads (F-156) | an estimate that resists the JPEG grid: `M` at `t = 1` would drop to 9.7 · 10⁻⁷ per image |
| 7 | F-079 Scale search at `M` (70 factors) | bound 70 times, time about 80 times, fails at phone sizes | images of about 512 pixels, `ε ≥ 1.1 · 10⁻³`, and time to spare |
| 8 | F-128 Masks read with `highpass` | the levels read with `wiener`, which cancels the gain | content is mostly periodic textures at `M` (+12 of 1,500 trials), or a detector without inverse-variance weighting |
| 9 | F-064, F-067 The third shape 2 × 32 (768 formats) | decided on 2026-12-05 not to add it as a format: with the direct estimate (F-154) it reads `H`'s distortions on generated images, but still reads 18–36 points less than 8 × 8 on photographs | 2 × 32 is used at `L` only, or the read on photographs improves |
| 10 | F-138 1 × 64 (1,024 formats) | reads 20 of 40 at `M`, loses crops, not synchronized at `H` on 512-pixel images | images are much larger than 512 pixels (more tile rows; not measured) |
| 11 | F-026 A 7 × 9 tile | changes the tile, the lattice and the library | a tile other than 8 × 8 is in scope: distance ≥ 9 and almost every key passes the shifts |
| 12 | F-119 A third estimated map (`K = 3`) | not built; at most 13 trials to gain | a use accepts 7.7 · 10⁻⁵ per image at `H` |

## Variables

| Symbol | Meaning | Current value (example) |
|---|---|---|
| `w × h`, `n = w h` | tile shape in chips, positions per tile | 8 × 8, 64 |
| `c` | chip size in pixels | 1 (`L`), 4 (`M`, `H`) |
| `k`, `r = n − k` | ID bits, check bits | 32, 32 |
| `P = p₀ ⊕ L` | the packets (affine), `L` the linear code of packet differences | parity packet (`0x3D65`), legacy plain packet |
| `d` | minimum distance between packets | 8 (parity), 4 (plain) |
| `s`, `s_lin` | syndrome (`s(x) = 0` exactly on packets) and its linear part | 32 bits |
| `t`, `N_t = V(n, t) = Σ_{i ≤ t} C(n, i)` | correction radius, accepted error patterns | `L` 0, 1; `M`, `H` 1, 65 |
| `g`, `κ = s(g)` | the key's chips, the key syndrome | 64 chips from xorshift32 |
| family | `seed₀ ⊕ span(d₀ … d_{j−1})`, `n_seed = 2^j` members | `j = 8`, 256 members |
| `Σ` | maps a reader may meet: shifts of the tile, turns and mirrors | 63 shifts; 511 maps with turns and mirrors |
| `H` | hypotheses per image | `L` 64, `M` 1,024, `H` ≤ 7,168 (4,096 with correction, 3,072 without) |
| `a` | share of the `2^k` packets the detector accepts | 1 |
| `B` | fair-coin term per image | `L` 1.49 · 10⁻⁸, `M` 1.55 · 10⁻⁵, `H` 6.27 · 10⁻⁵ |
| `ε` | tolerated error per trial | example 10⁻⁶ |

## 1. Codes and distance

### F-001 The packet code is affine, and its syndrome is affine
- **Statement.** If the packets are `P = p₀ ⊕ L` with `L` linear, then `s(a ⊕ b) = s(a) ⊕ s_lin(b)`, `s(x) = 0` exactly on `P`, and flipping a set `e` of bits changes the syndrome by `s_lin(e)`.
- **Status** proved (from the definitions; test `coded_packets`) · **Adoption** adopted · **Lean** the packet: `packet_xor`; the syndrome: `syndrome_xor`, `syndrome_eq_zero`
- **Example.** Both the parity and the plain packet: `packet(a ⊕ b) = packet(a) ⊕ packet(b) ⊕ packet(0)`.
- **Evidence.** `docs/reference/specification.md` §14 (Decoder, step 1); `docs/contributing/results/2026-12-03-format-seeds.md`, "How the seed enters".
- **Preconditions.** packets form an affine code `p₀ ⊕ L` (true of the parity and the plain packet). **Revisit if:** a non-affine packet or a seed-derived position permutation (F-053) is introduced.
- **Adoption reason.** adopted: the decoder and every syndrome argument of this file rely on it.

### F-002 Minimum distance of the packet codes
- **Statement.** The `2^32` parity packets are at least 8 bits apart; the plain packets at least 4 (the magic is fixed and CRC-16/CCITT-FALSE has distance 4 at this length).
- **Status** counted (syndrome enumeration in tests `parity_code_has_minimum_distance_six`, `minimum_distances_of_the_packet_codes`), and proved for the Lean model · **Adoption** adopted (parity in `L`, `M`, `H`; plain in the legacy format) · **Lean** `parity_minDist`, `plain_minDist`
- **Example.** `d = 8`, parity polynomial `0x3D65` over `id || crc`.
- **Evidence.** `docs/reference/specification.md` §14 "Why this polynomial"; `docs/contributing/results/2026-12-05-error-budget.md` §6.
- **Preconditions.** 64-bit packet of a 32-bit ID and CRC-16/CCITT-FALSE, parity polynomial `0x3D65`; distance counted in Rust tests and proved in Lean for the model. **Revisit if:** the code, the CRC or the field layout changes.
- **Adoption reason.** adopted (2026-12-01, with the levels): distance 8 lets `t = 1` correct without wrong IDs (F-012).

### F-003 No 16-bit parity generator does better than distance 6 alone
- **Statement.** Among all 32,768 degree-16 generators with a constant term, none gives a shortened cyclic `[64, 48]` code of distance above 6; 4,467 reach 6.
- **Status** counted · **Adoption** adopted (`0x3D65` is one of the 4,467) · **Lean** —
- **Example.** Together with the CRC, the packets reach `d = 8` (F-002).
- **Evidence.** `docs/reference/specification.md` §14 "Why this polynomial".
- **Preconditions.** degree-16 generators with a constant term, shortened cyclic `[64, 48]`. **Revisit if:** the packet length or the number of check bits changes.
- **Adoption reason.** adopted: `0x3D65` reaches the best possible 6 alone and 8 with the CRC.

### F-004 Bounded-distance decoding (guarantee 1)
- **Statement.** For a code of minimum distance `d` and a decoder of radius `t` with `2t < d`, at the aligned hypothesis with `w` wrong bits: `w ≤ t` reads the embedded ID, with exactly one matching pattern and no tie; `t < w ≤ d − 1 − t` passes nothing at that hypothesis and never another ID.
- **Status** proved given `d` (tests `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance`, `flipping_whole_positions_reads_up_to_the_radius_and_never_a_wrong_id`) · **Adoption** adopted · **Lean** `decode_corrects`, `decode_rejects`, `decode_never_another`, with `d` of the packet codes in `parity_decode` and `plain_decode`; not the part about patterns and ties, which is about the syndrome table (test `decoder_undoes_every_correctable_pattern`)
- **Example.** `d = 8`: `L` reads 0 wrong bits and rejects 1–7; `M`, `H` read 1 and reject 2–6.
- **Evidence.** `docs/reference/specification.md` §16 "Guarantee 1".
- **Preconditions.** minimum distance `d`, a bounded-distance decoder with `2t < d`, the aligned hypothesis only; bit errors, not image content. **Revisit if:** the decoder stops being bounded-distance (the cheapest-`N` reader of F-034 gives up this guarantee at fixed positions).
- **Adoption reason.** adopted: guarantee 1 of every level.

### F-005 Accepted syndromes per radius
- **Statement.** A radius-`t` decoder accepts `N_t` syndromes; `N_t = V(n, t)` when `2t < d` (the patterns have distinct syndromes); for a code with smaller distance the balls overlap and `N_t < V(n, t)`.
- **Status** counted · **Adoption** adopted (`t = 0`, 1) · **Lean** planned: rakkan (values), planned: general (ball volume)
- **Example.** Parity: 1, 65, 2,081, 43,745 for `t = 0..3`; plain: 1, 65, 1,937, 34,374.
- **Evidence.** `docs/reference/specification.md` §14 table.
- **Preconditions.** `2t < d` for the equality `N_t = V(n, t)`. **Revisit if:** the radius or the code changes.
- **Adoption reason.** adopted for `t = 0`, 1; larger radii not adopted for their exposure (F-043, F-130).

### F-006 Every packet difference has even weight
- **Statement.** If every generator of the code is divisible by `z + 1`, every packet difference has even weight; a read that permutes positions keeps weight parity, so the distance from a permuted read of a mark to a packet has the parity of the mask difference. With equal parity, radius 1 accepts nothing that radius 0 does not at any permutation map.
- **Status** proved · **Adoption** adopted (property of the current code) · **Lean** planned: rakkan
- **Example.** `0x13D65` and `0x11021` have an even number of terms.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §1 "Parity of weights"; `docs/contributing/results/2026-12-03-format-seeds.md` item 6.
- **Preconditions.** every generator divisible by `z + 1`; whole-chip (permutation) maps only, not sub-chip phases. **Revisit if:** a code with an odd-weight generator is used.
- **Adoption reason.** adopted as a property of the current code; it is why radius 1 adds nothing at whole-chip maps (F-092).

### F-007 What the repetition over tiles adds (hard-decision model)
- **Statement.** If each of `n_tiles` chips of a bit is read as its own sign and the bit is their majority, a level of radius `t` reads whenever fewer than `(t + 1) · n_tiles / 2` chips are flipped in all, a share `(t + 1) / (2n)` of the chips; flips spread over the positions lose a bit only through the binomial tail. Random flips with probability `q` scale each position's mean by `1 − 2q`.
- **Status** proved under the hard-decision model (the detector averages real residuals and is not this model) · **Adoption** adopted (describes the levels) · **Lean** —
- **Example.** 0.8 % of chips for `L`, 1.6 % for `M` and `H`; `n_tiles` = 4,096 (`c = 1`) and 256 (`c = 4`) on 512 × 512.
- **Evidence.** `docs/reference/specification.md` §16 "Chips: what the repetition adds".
- **Preconditions.** hard-decision majority model; `n_tiles` from the image size and `c`. **Revisit if:** n/a (a model).
- **Adoption reason.** adopted as a description of the levels' redundancy; the detector's rule is the soft pooling of F-070, not this model.

### F-008 Chip flips on images
- **Statement.** With content present, the levels read far beyond F-004 when damage is spread; whole positions follow F-004.
- **Status** measured (40 real, 100 synthetic images) · **Adoption** adopted (describes the levels) · **Lean** —
- **Example.** At least 90 % of the real images read with 30 % (`L`), 10 % (`M`), 20 % (`H`) of chips negated at random; half the mark removed: 39, 30, 36 of 40; one whole position negated: `L` 0, `M` 35, `H` 40 of 40; no wrong ID.
- **Evidence.** `docs/contributing/results/2026-12-01-levels.md`, "Chip flips".
- **Preconditions.** 40 real and 100 synthetic images at 512 × 512, levels as defined on 2026-12-01, chips negated at random or by whole positions. **Revisit if:** a level's amplitude, chip size or radius changes.
- **Adoption reason.** adopted: the measured chip guarantee in the level table.

### F-009 Capacity and tile size
- **Statement.** With `k` ID bits and `r` check bits in `n = k + r` positions on the same pixels, each bit's margin scales by `√(64 / n)`, the smallest readable area and the phases and fair-coin term by `n / 64`, assuming the margin grows as the square root of the area per bit.
- **Status** proved under that assumption (the assumption is measured only within a factor of 16 in area) · **Adoption** not adopted · **Lean** —
- **Example.** 64 ID bits: −1.76 dB; 128: −3.98 dB; 32 positions: +3.0 dB; at 1080 × 2400 the hardest measured real condition leaves room for about 220 bits.
- **Evidence.** `docs/contributing/results/2026-12-01-capacity.md`, "What a larger or smaller capacity would cost"; `docs/contributing/results/2026-12-04-tile-shapes.md`, "Capacity, quality, time".
- **Preconditions.** margin grows as the square root of the area per bit (measured only within a factor of 16 in area); the same pixels; 32 check bits kept. **Revisit if:** more than 32 ID bits are needed and images are large (about 220 bits fit at 1080 × 2400 by this scaling).
- **Adoption reason.** not adopted: the 32-bit ID is fixed; more bits cost margin, smallest size and bound in proportion.

### F-010 Check bits cannot be traded for ID bits; fewer ID bits buy correction
- **Statement.** On the same tile, a `k`-bit ID leaves `n − k` check bits and a fair-coin term `H · N_t · 2^(−(n − k))` per image. Conversely a smaller ID with a code of distance at least `2t + 1` allows radius `t` at a smaller term.
- **Status** proved (arithmetic; the code for the smaller ID is cited, not built) · **Adoption** not adopted · **Lean** —
- **Example.** 48-bit ID at `L`: 9.8 · 10⁻⁴ per image; 16-bit ID with 48 check bits: `t = 3` at 9.9 · 10⁻⁹ given distance ≥ 7 (an extended BCH `[64, 16, 24]` exists).
- **Evidence.** `docs/contributing/results/2026-12-01-capacity.md`, "What a larger or smaller capacity would cost".
- **Preconditions.** the same 64-position tile; the code for a smaller ID (distance ≥ `2t + 1`) is cited, not built. **Revisit if:** a use needs only about 16-bit IDs.
- **Adoption reason.** not adopted: 32-bit IDs kept; giving up check bits is not viable (16 check bits give about 10⁻³ per image at `L`).

### F-011 Longer codes in larger tiles lose per-bit margin
- **Statement.** A code of `n` bits in a tile of `n` positions gives each bit `64 / n` of the chips, so `z_k` falls by `√(64 / n)`; in a simple model this loss outweighs the extra correction.
- **Status** proved (scaling); the read comparison is a model · **Adoption** not adopted · **Lean** —
- **Example.** 128 bits: −3 dB; at the `z` where 64 bits read 67 % uncorrected, 128 bits read 45 % even with 4 corrections.
- **Evidence.** `docs/reference/specification.md` §14 "The budget"; `docs/contributing/results/2026-12-01-ecc-sync.md`, "Result in short".
- **Preconditions.** Gaussian model with equal per-bit `z`, bounded-distance decoding, not measured on images. **Revisit if:** a soft decoder that correlates the whole codeword is built (named as the next decoder to try).
- **Adoption reason.** not adopted: in the model 64 bits read more than 128 (67 % against 45 %) at any exposure.

### F-012 The parity code corrects without wrong IDs; the plain code corrects into them
- **Statement.** At equal radius, a code of distance 8 gave no wrong ID where the distance-4 code did.
- **Status** measured (real images, `c = 4`, luma, `wiener`, 45 cells of 40 images) · **Adoption** adopted (parity with `t = 1` in `M`, `H`) · **Lean** —
- **Example.** Plain `t = 1`/2: 2/7 wrong IDs; parity `t = 1`/2/3: 0/0/0, detections 1,275/1,335/1,329 against 1,211 uncorrected plain.
- **Evidence.** `docs/contributing/results/2026-12-01-ecc-sync.md`, "Result in short".
- **Preconditions.** 40 real images, `c = 4`, luma, `wiener`, 45 (condition, `A`) cells, `τ = 0`. **Revisit if:** n/a.
- **Adoption reason.** adopted: parity with `t = 1` read at least as much as the plain check everywhere, with no wrong ID, no false positive and no added `unknown`.

### F-013 Margin needed against another packet at the aligned hypothesis
- **Statement.** Under a Gaussian model (`z_k = μ s_k` + unit noise), `P(some other packet within margin M) ≤ Σ_{δ ≥ d} A_δ Φ(−(μδ − M) / √δ)`, with `A_δ` the weight distribution. It covers the aligned hypothesis only.
- **Status** proved under the Gaussian model; `A_δ` of the parity code not enumerated · **Adoption** not adopted · **Lean** —
- **Example.** No numeric margin given (see source).
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §3.0.
- **Preconditions.** Gaussian model; the aligned hypothesis only; `A_δ` not enumerated. **Revisit if:** `A_δ` is enumerated or a margin rule (R3 of the likelihood note) is proposed.
- **Adoption reason.** not adopted: a model only; no margin rule was built.

## 2. Shifts and maps

### F-014 Crops are phases; a whole-chip shift is a permutation
- **Statement.** A pattern that repeats in every tile turns a crop into a phase of the same search; a whole-chip shift reads the tile through a cyclic permutation, and the set of shifts is closed under composition, so placing the pattern at a seed-dependent offset changes nothing.
- **Status** proved · **Adoption** adopted · **Lean** —
- **Example.** 64 phases at `c = 1`, `(8c)²` at chip size `c`.
- **Evidence.** `docs/reference/specification.md` §4, §10; `docs/contributing/results/2026-12-04-format-separation.md` §3.
- **Preconditions.** the pattern repeats identically in every tile. **Revisit if:** a position-varying signal is added (crop location beyond the period, F-146).
- **Adoption reason.** adopted: the basis of the phase search.

### F-015 A moved read is another ID exactly when a difference pattern is near a packet difference
- **Statement.** For key `g`, ID `x` and map `σ`, with `Δ_σ = (I ⊕ σ)(p(x) ⊕ g)`: another ID passes at radius `r` iff `d(Δ_σ, L ∖ {0}) ≤ r`; the sufficient conditions are "distance > t" (no read errors) and "distance > 2t" (with `t` read errors). The key does not cancel: it leaves `(I ⊕ σ) g`.
- **Status** proved · **Adoption** n/a · **Lean** planned: general
- **Example.** At `t = 1` the conditions are `r ≤ 1` and `r ≤ 2`.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §1.
- **Preconditions.** whole-chip permutation maps; an affine code. **Revisit if:** n/a.
- **Adoption reason.** n/a (a condition used by F-016 to F-023).

### F-016 Syndrome form: misreads come in blocks of `2^(k − rank)`
- **Statement.** `s_lin(Δ_σ) = A_σ x ⊕ κ_σ(g)`; `A_σ` depends on the code and layout only, the key enters through one vector per map, and the IDs misread at `σ` number 0 or a multiple of `2^(k − rank A_σ)`. With an even-weight code the image of `A_σ` lies in the `(r − 1)`-dimensional even syndromes, so full rank `r` is impossible.
- **Status** proved; ranks counted · **Adoption** adopted (property of the current format) · **Lean** planned: rakkan
- **Example.** 63 shifts: rank 8 (2 maps), 16 (4), 21–29 (11), 30 (15), 31 (31). 511 maps: 31 (246), 30 (181), 29 (32), ≤ 28 (52).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §1; `docs/contributing/results/2026-12-04-format-separation.md`, "Why misreadings on shifted tiles do not reach 0".
- **Preconditions.** whole-chip maps, the even-weight parity code, rows of the tile as the code's bytes. **Revisit if:** the layout or the code changes.
- **Adoption reason.** adopted as a property; it explains the misread blocks of F-019 and F-020.

### F-017 The full-rank floor that no key removes
- **Statement.** At a map of rank `r − 1` and two masks of equal parity, exactly `2 · |even patterns of weight ≤ ρ|` IDs are read as others within `ρ`, for every key. The number of such maps fixes a floor that key choice cannot lower.
- **Status** proved · **Adoption** adopted (property of the current format; decided on 2026-12-04 to do nothing about shifted and turned misreads for now) · **Lean** planned: rakkan
- **Example.** 2 IDs at `ρ = 0`, 4,034 at `ρ ≤ 2` per map; 31 shifts give 62 and 125,054 (with multiplicity); 246 maps of rank 31 give 492 between two family members.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` P7; `docs/contributing/results/2026-12-04-format-separation.md`.
- **Preconditions.** maps of rank `r − 1`, masks of equal parity, the current 8 × 8 format. **Revisit if:** an invariant code (F-022) or an odd tile (F-026) is adopted.
- **Adoption reason.** decided 2026-12-04 to do nothing for now; no per-key check can remove this floor.

### F-018 Why the horizontal one-chip shift has rank 8
- **Statement.** If tile rows are the code's bytes and the row length divides every field, and both generators are `(z + 1) · Q` with `Q` irreducible of degree 15 (above the degree of the column-0 polynomial), then for `W ∈ L`, `σW ∈ L` iff column 0 of `W` is zero, so `rank A_{(1,0)}` is the rank of those `h` coordinates on `L`; and `rank A_{(s,0)} ≤ h · min(s, w − s)`.
- **Status** proved, one rank computed · **Adoption** adopted (property of the current format) · **Lean** planned: rakkan
- **Example.** `C = (z + 1) · 0xF01F`, `G = (z + 1) · 0xEB23`; ranks 8, 16, 24, 29, 24, 16, 8 for `s = 1..7` (bound reached except `s = 4`, whose 29 is not derived); vertical rank 16 not derived.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` §4.
- **Preconditions.** rows are the code's bytes, the row length divides every field, both generators `(z + 1) · Q` with `Q` irreducible of degree 15. **Revisit if:** the layout or the code changes.
- **Adoption reason.** adopted as a property (explains a rank, nothing to choose).
- **Corrected.** `docs/contributing/results/2026-12-03-format-seeds.md` guessed "nearly a cyclic shift of the payload bits, not examined", and `docs/contributing/results/2026-12-05-shift-codes.md` left it "not worked out"; this entry replaces both.

### F-019 Whole-chip misreads per ID, exact
- **Statement.** For a fixed key, the IDs whose moved mark is read as another ID within `r`, over all `2^k` IDs.
- **Status** counted (all 2³² IDs) · **Adoption** pending (whether to exclude them at issue) · **Lean** —
- **Example.** Member 0, parity, 63 shifts: 102 (`r ≤ 0`), 382,446 (`r ≤ 2`, 8.9 · 10⁻⁵), 81,350,234 (`r ≤ 4`, 1.9 %); 511 maps: 968, 2,202,031, 606,881,068 (14 %). Over the 256 members, shifts: 62–2,278 (`r ≤ 0`), 206,553–494,380 (`r ≤ 2`).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §2.
- **Preconditions.** member 0's key, both packet codes, whole-chip maps, exact over 2³² IDs. **Revisit if:** issuers start excluding IDs at issue.
- **Adoption reason.** pending: excluding 382,446 IDs (`r ≤ 2`, shifts) or 2,202,031 (511 maps) of member 0 is an open decision; it covers marked images only (F-100).

### F-020 Low-rank maps: the key decides for many IDs at once
- **Statement.** A key whose `κ_σ` falls in `Im A_σ ⊕ s_lin(B_ρ)` at a map of rank `q` misreads at least `2^(k − q)` IDs there; for uniform `κ` this has probability at most `|even patterns in B_ρ| · 2^q / 2^(r − 1)`.
- **Status** proved; family counts counted · **Adoption** pending (a registry check per new member was proposed) · **Lean** planned: rakkan
- **Example.** Rank-8 shifts: about 2.4 · 10⁻⁴ per map at `ρ ≤ 2`, and 2²⁴ IDs if hit; no family member hits one at `ρ ≤ 2`; some member pairs hit a rank-16 map (65,536-ID blocks, up to 65,672 IDs per pair at shifts).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §1–2; `docs/contributing/results/2026-12-05-format-count.md` §1; `docs/contributing/results/2026-12-03-format-seeds.md`, "Shifted and turned tiles".
- **Preconditions.** low-rank maps; uniform `κ` for the probability; family counts exact for the 256 members. **Revisit if:** members beyond the 256 are added, or a pair of members is to be pooled in one detector.
- **Adoption reason.** pending: a registry check per new member was proposed; no current member hits a rank-8 map at `ρ ≤ 2`.

### F-021 Sub-chip phases: a worst-case distance condition is vacuous
- **Statement.** At a phase off the chip grid, positions whose chips cancel are weak; with the weak positions free, some assignment reaches another packet for almost every ID, so only an expectation over the weak bits (the risk, F-090) is informative. The whole model word (weak bits at the tile-mean sign) fails "distance > 2" less often than uniform words.
- **Status** measured (10⁵ IDs per member, members 0, 11, 38, 960 sub-chip phases at `c = 4`) · **Adoption** adopted (describes `M`, `H`) · **Lean** —
- **Example.** Weak positions free: 99.6 % of IDs fail at distance 0. Whole word, distance > 2: 2.8–3.3 · 10⁻⁴ (member 0: 1.9–4.0 · 10⁻⁴, Wilson 95 %) against 4.7 · 10⁻⁴ for uniform words.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §2 "Sub-chip phases".
- **Preconditions.** `c = 4`, 960 sub-chip phases, the risk model's word, 10⁵ IDs per member (members 0, 11, 38). **Revisit if:** n/a.
- **Adoption reason.** adopted as a description of `M`, `H`; it is why only an expectation (risk, F-090) is useful there.

### F-022 An invariant code makes the ID drop out
- **Statement.** If `σ(K) = K` for every `σ ∈ Σ`, `L ⊆ K` and `p₀ ∈ K`, then `d(σ(m(x)) ⊕ g, P) ≥ w_K((I ⊕ σ) g)` for every ID; if this coset weight exceeds `2t` for every `σ ≠ id`, no ID passes at any map of `Σ` with up to `t` read errors. The check is per key and map, not per ID.
- **Status** proved · **Adoption** pending (not recommended over per-ID exclusion yet) · **Lean** planned: general
- **Example.** 8 × 8 with `[64, 35, 8]` or `[64, 40, 8]` (F-024).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` P1; `docs/contributing/results/2026-12-05-shift-codes.md` §3.
- **Preconditions.** a linear `K` invariant under every map in `Σ`, `L ⊆ K`, `p₀ ∈ K`; whole-chip maps only (not sub-chip phases, not scale). **Revisit if:** a per-key check is preferred to per-ID exclusion, or sub-chip phases are handled otherwise.
- **Adoption reason.** pending, not recommended yet: the gain is at whole-chip phases only (already covered at `L` by excluding 102 IDs), it rejects a fixed share of keys and is a new format.

### F-023 The share of keys an invariant code rejects, exactly
- **Statement.** `g ↦ (I ⊕ σ) g mod K` is linear, so `P_g[w_K((I ⊕ σ) g) ≤ r] = |{cosets of weight ≤ r} ∩ V_σ| / |V_σ|` with `V_σ` its image; a small `V_σ` containing light cosets rejects a fixed share of keys.
- **Status** proved; per-map shares counted; passing keys counted for the family and measured on 10⁵ stream keys · **Adoption** pending · **Lean** —
- **Example.** Shifts, `r ≤ 2`: `[64, 35, 8]` worst map 25.8 %, 64 of 256 members and 60.8 % of stream keys pass; `[64, 40, 8]` 12.9 %, 191 of 256, 86.4 %. `r ≤ 4`: 12 % and 3 % of stream keys.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` P2, §3.
- **Preconditions.** the map `g ↦ (I ⊕ σ) g mod K` is linear; 10⁵ stream keys and the 256 family members. **Revisit if:** as F-022.
- **Adoption reason.** pending: 14 % to 39 % of keys rejected at `t = 1` on shifts, and the term of `B` grows by `1 / q`.

### F-024 Distances of monomial ideals on a `2^m₁ × 2^m₂` torus
- **Statement.** With `a = x + 1`, `b = y + 1`, the span of an upper set `S` of monomials `a^i b^j` is an ideal (shift-invariant) of distance `min_{(i,j) ∈ S} 2^(s(i) + s(j))`, `s` the binary digit sum; a symmetric `S` is also invariant under the 8 turns and mirrors.
- **Status** proved (the 1-D distance of `((x + 1)^i)` is cited as known, enumerated for length 8 only); 8 × 8 cases counted · **Adoption** not adopted · **Lean** planned: general
- **Example.** 8 × 8, all 12,870 monomial ideals: `[64, 55, 4]`, `[64, 35, 8]`, `[64, 17, 16]`, invariant under 512 maps. A sample of 3,000 other ideals found `[64, 40, 8]` (shifts only) and nothing of distance 8 above dimension 40 (not exhaustive).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` P5, §3.
- **Preconditions.** `2^m₁ × 2^m₂` torus, upper sets of monomials; all 12,870 monomial ideals of 8 × 8 counted, other ideals only sampled (3,000). **Revisit if:** n/a.
- **Adoption reason.** not adopted: mathematics for F-022; a new format would be needed.

### F-025 Reading through shifts forces the key into a small space
- **Statement.** A decoder that accepts moved reads as codewords needs `(I ⊕ σ) g ∈ K` for every shift, i.e. `g ∈ (K : J)` with `J = (x + 1, y + 1)`. For odd sides `(K : J) = K ⊕ span{1}`; for `2^m` sides and monomial `K`, `K` plus the staircase's corners. The read of an unmarked image is then not uniform, and F-031 does not apply.
- **Status** proved · **Adoption** not adopted (incompatible with the current key model; an open design decision) · **Lean** planned: general
- **Example.** A collapse of the 64 phases into one hypothesis would accept 64 times the words: the same `B` (derived), but without its proof.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` P4, §5.
- **Preconditions.** the decoder reads moved reads as codewords; odd sides, or `2^m` sides with monomial `K`. **Revisit if:** a key model without uniform keys is acceptable.
- **Adoption reason.** not adopted: it removes the uniform key and with it the fair-coin proof (F-031); an open design decision.

### F-026 Odd tiles give semisimple codes; 8 × 8 cannot carry the shift
- **Statement.** If `gcd(w, h) = 1` the tile group is cyclic of order `n` and, for odd `n`, its codes are semisimple cyclic codes (BCH available); a shift can be read as `β^r` at an element `β` of order `w`. On `2^m` sides `x^(2^m) − 1 = (x + 1)^(2^m)` has no root but 1, so it cannot.
- **Status** proved; 7 × 9 codes counted (all 3,576 of dimension 32–45); shift recovery measured (10,000 of 10,000, error-free) · **Adoption** pending (whether a non-8 × 8 tile is in scope) · **Lean** planned: general
- **Example.** 7 × 9 ≅ `Z₆₃`: BCH `[63, 39, 9]`, `[63, 36, ≥ 11]`; 254 and 256 of 256 members pass all 62 shifts at `r ≤ 2`. Only the mirror of `v` (multiplier 8) maps every cyclic code to itself.
- **Evidence.** `docs/contributing/results/2026-12-05-shift-invariant-formats.md` §3.
- **Preconditions.** `gcd(w, h) = 1` and `n` odd (7 × 9 ≅ `Z₆₃`); shift recovery measured error-free only. **Revisit if:** a tile other than 8 × 8 is in scope (the library fixes 8 × 8 and a 64-bit packet).
- **Adoption reason.** pending: the best algebra found (distance ≥ 9, 254 and 256 of 256 members pass), but it changes the tile, the lattice and the library.

### F-027 The even-rows-and-columns code
- **Statement.** The words whose rows and columns all have even parity form `[n, (w−1)(h−1), 4]`, invariant under all turns and mirrors of a square; the lightest word with row and column syndromes `(R, C)` has weight `max(wt R, wt C)`.
- **Status** proved; byte counts counted (80 of 256 bytes differ from all 7 rotations by ≥ 4) · **Adoption** not adopted · **Lean** —
- **Example.** `[64, 49, 4]`: about 10 % of stream keys pass the shifts; 0 of 10⁵ pass turns and mirrors (sampled, not proven).
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §3; `docs/contributing/results/2026-12-05-shift-invariant-formats.md` §3.
- **Preconditions.** square tile; turns and mirrors sampled (10⁵ keys), not proven. **Revisit if:** n/a.
- **Adoption reason.** not adopted: distance 4 against 8 today; about 10 % of keys pass the shifts.

### F-028 Which reads across tile shapes are permutations
- **Statement.** A reader of shape `R` reading a mark of shape `K'` (the mark's shape after the turn) averages `m = (K'.w / gcd(R.w, K'.w)) · (K'.h / gcd(R.h, K'.h))` mark positions per bit; with `R.w R.h = K'.w K'.h = n`, `m = 1` iff `K' = R`. So a read is a permutation exactly for equal shapes, or transposed shapes under the turns that swap the axes.
- **Status** proved; checked on all 49 ordered pairs of the 7 shapes of 64 positions × 512 maps (test `class_sizes_follow_the_periods`) · **Adoption** pending (shape-separated formats) · **Lean** planned: rakkan
- **Example.** 8 × 8 reading 4 × 16: `m = 2`; reading 2 × 32: 4.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` B "Proven".
- **Preconditions.** shapes with the same number of positions (64). **Revisit if:** n/a.
- **Adoption reason.** pending: shape-separated formats are an open decision (F-064).

### F-029 Shifts by less than a chip add no certain cross-shape misread
- **Statement.** At half-chip phases, no ID of one shape is read alike on every image by a reader of another shape, except a half chip along a side one chip wide (where the phase is a whole-chip one).
- **Status** counted (7 shapes, members 0–7, radius 0 and 1, 512 maps) · **Adoption** pending · **Lean** —
- **Example.** 0 IDs for every pair; 1 × 64 in `x` repeats its whole-chip counts.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` F.
- **Preconditions.** 7 shapes, members 0–7, radius 0 and 1, half-chip phases, 512 maps. **Revisit if:** members 8–255 are counted.
- **Adoption reason.** pending (with F-064).

### F-157 The structural criteria per format and key, and the partner pairs
- **Statement.** For each of the 256 members of the seed family, the IDs that fail the shift criterion (some whole-chip shift reads the mark within `t` bits of another ID's packet) are disjoint from those that fail the smoothness criterion (smoothness of `p(x) ⊕ g` at least `T`) for the parity code; for the plain code they overlap in 2 IDs of one member (193). The shift failures pair up exactly: the relation "`x`'s shifted mark reads as `y`" is a perfect matching on them, each pair's marks being shifts of each other.
- **Status** counted (all 2³² IDs; three formats, all 256 members); the pairing is counted for these keys, not proved in general; symmetry derived at `t = 0` · **Adoption** n/a · **Lean** —
- **Example.** Parity, member 0: 102 shift failures (51 pairs) at `L` and the same at `M`/`H`, 177,487 smoothness failures, overlap 0, union 177,589. Member 11: 110 (55 pairs), 176,777, union 176,887. Member 38: 102 (51 pairs), 176,503, union 176,605. Plain, members 0, 11, 38: 72, 48, 40 shift failures (all pairs), 28,775, 32,362, 4,207 smoothness failures, overlap 0. Over the 256 members, parity: union 176,447 to 179,661 (mean 177,425.04), shift failures 62 to 2,278 (all pairs); plain: union 250 to 5,577,685.
- **Evidence.** `docs/contributing/results/2026-12-12-structural-counts.md` (preregistered; decoder oracle; negative controls); `docs/contributing/results/2026-12-13-structural-all-members.md` (all members, preregistered).
- **Preconditions.** the 63 whole-chip shifts (not the sub-chip phases of `c = 4`, not turns or mirrors), `T = 88`, the 256 family keys (not an average over uniform keys). **Revisit if:** members outside the family are issued, a level reads turns or mirrors, or `T` changes.
- **Adoption reason.** n/a (a count; the rules it counts are F-092 and F-097).

## 3. False-positive bounds

### F-030 The fair-coin term
- **Statement.** If the read bits of an unmarked image are independent fair coins, a hypothesis passes with probability `N_t · 2^(−r)` and an image with `H` hypotheses with at most `H · N_t · 2^(−r)` (union bound, whatever the dependence between hypotheses).
- **Status** proved under the fair-coin model · **Adoption** adopted · **Lean** planned: general
- **Example.** `L` 64 · 1 · 2⁻³² = 1.5 · 10⁻⁸; `M` 1,024 · 65 → 1.55 · 10⁻⁵; `H` 4,096 · 65 + 3,072 · 1 → 6.27 · 10⁻⁵.
- **Evidence.** `docs/reference/specification.md` §6, §14, §16 "Guarantee 2".
- **Preconditions.** read bits of an unmarked image are fair coins; union bound. **Revisit if:** n/a.
- **Adoption reason.** adopted: the bound each level states.

### F-031 The fair-coin term is exact as an average over uniform keys
- **Statement.** If the key's `n` chips are uniform and the hypotheses are built without the key or the ID, every hypothesis reads `w ⊕ g`, uniform for each fixed content word `w`; so averaged over keys it passes with probability exactly `|accepted set| · 2^(−n)`, for any image and any reader shape, and `B = Σ_f H_f · N_{t_f} · a_f · 2^(−r_f)` over the formats searched.
- **Status** proved · **Adoption** adopted (the basis of the level bounds) · **Lean** for the packets of the 8 × 8 tile and `t ≤ 1`, for hypotheses with the same `t`: `uniform_passes`, `uniform_passes_any` (`formal/README.md`); adding the sums of different `t` is derived by hand
- **Example.** Holds for every tile shape (8 × 8, 4 × 16, 2 × 32, …).
- **Evidence.** `docs/reference/specification.md` §16 "The fair-coin bound is an average over keys"; `docs/contributing/results/2026-12-04-tile-shapes.md` H "Derived"; `docs/contributing/results/2026-12-05-error-budget.md` §3.2.
- **Preconditions.** uniform key, hypotheses built without the key or the ID, accepted set fixed before the key. Keys made from 32-bit seeds are not uniform: over all seeds the parity packet passes with up to about `2 · 2⁻³²` at `t = 0` and `68 · 2⁻³²` at `t = 1` on the least favourable content (`parity_worst_content`, `parity_seeds`). **Revisit if:** a stage looks at the key (keyed ranking of candidates), or a statement for one family member is needed (F-058).
- **Adoption reason.** adopted: the basis of every level's bound.

### F-032 Rules whose accepted set depends on the key do not lower `B`
- **Statement.** The step `P_g(w ⊕ g ∈ S) = |S| · 2^(−n)` needs `S` fixed before `g`. A set chosen from the key (smoothness of `b ⊕ g`, the risk threshold, screening, a registry filled by a key-dependent issuer) keeps only the bound with `a = 1`.
- **Status** proved · **Adoption** n/a (an accounting rule) · **Lean** —
- **Example.** The smooth-packet rule and `θ` leave `B` unchanged.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.2, §3.6.
- **Preconditions.** an accepted set computed from the key. **Revisit if:** a registry independent of the key is built (then `a < 1` is allowed, F-037).
- **Adoption reason.** n/a (an accounting rule).

### F-033 Rules that decide from `|z|` keep the count bound
- **Statement.** `|z_k|` does not depend on the key (only the sign of `c_k` does), so any rule that chooses its accepted error patterns `E_h` from magnitudes and other key-free data has `B = Σ_h a · |E_h| · 2^(−r)` as a key average. Without a floor, "the most likely of all IDs" accepts every word (bound 1); a posterior threshold is a cost threshold (its guarantee is the count, not `α`); a margin only shrinks the set; choosing the best of `C` candidates multiplies the count by `C`.
- **Status** proved · **Adoption** not adopted · **Lean** —
- **Example.** Today `|E_h| = N_t`.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §3.0, §3.1.
- **Preconditions.** accepted patterns chosen from `|z|` and key-free data only. **Revisit if:** a likelihood reader is built (F-034).
- **Adoption reason.** not adopted: no such reader exists.

### F-034 The cheapest-`N` reader
- **Statement.** At a fixed `N`, accepting the `N` error patterns cheapest in `Σ_{k ∈ e} |z_k|` is the reading most likely to read under a Gaussian model with equal means (Neyman–Pearson); its bound is `H · N · a · 2^(−r)`, so the largest `N` is `⌊ε · 2^r / (H · a)⌋`. Its reads are at most the right-plus-`unknown` reads of the radius-3 decoder.
- **Status** proved under the Gaussian model (premises not checked); the read bound is exact by inclusion on measured counts · **Adoption** pending (an experiment was proposed, not run) · **Lean** —
- **Example.** `ε = 10⁻⁶`: `N` = 65 (`L`), 4 (`M`), 1 (`H`). Bound on reads: real `c = 4` ≤ 1,358 against 1,275 at `t = 1`; `c = 1` at most +1.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §2.2, §3.2.
- **Preconditions.** Gaussian model with equal means and independent bits (not checked); `N` fixed before the read; `ε = 10⁻⁶`. **Revisit if:** the planned experiment is run (about 45 core-minutes).
- **Adoption reason.** pending: the gain is bounded (at most +83 reads over `t = 1` on the real `c = 4` set), it gives up guarantee 1 at fixed positions, and the model predicts 2 to 4 times more off-phase second passes.

### F-035 One `ε` for marked and unmarked trials
- **Statement.** For any share `π` of marked trials, `P(error) ≤ max(ε_m, ε_u)`, so one `ε` needs no prior on the share; a wrong ID needs another ID to pass, so `P(wrong ID) ≤ P(another ID passes) ≤ E[#other passes]` (Markov).
- **Status** proved · **Adoption** the decision list of 2026-12-05 (point 1: only wrong IDs and false positives count against `ε`; `unknown` is reported as a read rate); not in a level · **Lean** planned: general
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §1, §3.1, §3.3.
- **Preconditions.** only wrong IDs and false positives count as errors; `unknown` is reported as a read rate. **Revisit if:** a use treats `unknown` as an error.
- **Adoption reason.** decision of 2026-12-05 (point 1): `unknown` gives no wrong answer.

### F-036 What `B ≤ ε` allows
- **Statement.** One format with `a = 1` meets `B ≤ ε` iff `H · N_t ≤ ε · 2^r`; a pool of formats iff `Σ_f H_f N_{t_f} a_f ≤ ε · 2^r`.
- **Status** proved · **Adoption** the decision list of 2026-12-05 (point 3: state each level's proven `ε`; radius 0 only for uses that need 10⁻⁶); levels unchanged · **Lean** planned: rakkan
- **Example.** `ε = 10⁻⁶`: `H · N_t ≤ 4,295`. `L` fits (67 such formats in one pool); `M` and `H` at `t = 1` exceed it 15 and 62 times; at `t = 0` they fit (2.38 · 10⁻⁷, 9.54 · 10⁻⁷).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.2.
- **Preconditions.** `a = 1`, `ε` per trial, one format, no orientation search. **Revisit if:** the `ε` of a use changes (F-151) or a first stage lowers `H` (F-107).
- **Adoption reason.** decision of 2026-12-05 (point 3): state each level's proven `ε`; radius 0 only where 10⁻⁶ is needed (its reads are not measured; a registry needs new infrastructure).

### F-037 A registry of issued IDs lowers `B` only for a key-independent issuer
- **Statement.** A detector that accepts only `A` issued IDs has `a = A / 2^k` and allows `A ≤ ε · 2^(k + r) / Σ H_f N_{t_f}`, but only if the issued set does not depend on the key (F-032).
- **Status** proved · **Adoption** not adopted · **Lean** —
- **Example.** `ε = 10⁻⁶`: 6.9 · 10⁷ IDs for `H` at `t = 1`, 2.8 · 10⁸ for `M`.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.2.
- **Preconditions.** the issued set does not depend on the key; the registry is available at detection. **Revisit if:** detection can consult a registry.
- **Adoption reason.** not adopted: needs registry infrastructure at detection.

### F-038 A statement for one random key
- **Statement.** For a key drawn uniformly and independent of the content, `P_key(rate on D > B / β) ≤ β` (Markov over keys); "rate ≤ ε with probability `1 − β`" needs `B ≤ β ε`. It covers a random key, not a member of a fixed family.
- **Status** proved · **Adoption** not adopted (the decision list of 2026-12-05, point 8: no proof per key; screen members by measurement) · **Lean** planned: general
- **Example.** `β = 0.01`, `ε = 10⁻⁶`: `H · N_t ≤ 43`; even `L` misses it.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.2.
- **Preconditions.** one key drawn uniformly and independent of the content; not a member of a fixed family. **Revisit if:** n/a.
- **Adoption reason.** not adopted (point 8): even `L` misses it at `β = 0.01`, `ε = 10⁻⁶`; screening members by measurement is preferred.

### F-039 A pooled search over formats multiplies the bound
- **Statement.** A detector that searches `F` formats with `h` hypotheses each and `o` orientations has `F · h · o` hypotheses and `B = F · h · o · N_t · 2^(−r)`; to keep `B ≤ β` it can search at most `β · 2^r / (h · o · N_t)` formats. A detector that searches only the formats it is asked for keeps their bound.
- **Status** proved; checked against measured hypotheses · **Adoption** pending (which formats a detector searches is a policy) · **Lean** planned: rakkan
- **Example.** 768 formats: `L` 1.1 · 10⁻⁵, `M` 1.2 · 10⁻², `H` 4.8 · 10⁻²; at `M` without orientations about `β · 64,500` formats.
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md` "The general form", §3.
- **Preconditions.** formats share `h`, `o`, `N_t`; the detector searches every format. **Revisit if:** a format field or pilot read without the ID's key (F-144) lets one format be searched.
- **Adoption reason.** pending: which formats a detector searches is a detection policy; a detector told the format keeps that format's bound.

### F-040 Reading without knowing the level
- **Statement.** If levels share the code and differ only in what the detector must know (chip size and channel), and the strongest search contains the others' hypotheses, pooling one search per embedding reads exactly what the known level reads, at the sum of their bounds; a header would cost chips or visibility and would not remove the search.
- **Status** proved (counting); reads measured equal · **Adoption** adopted (decided 2026-12-01: no header; policy `any-level`) · **Lean** —
- **Example.** `L` + `H`: 7,232 hypotheses, 1.5 · 10⁻⁸ + 6.27 · 10⁻⁵, 1.0002 times `H`.
- **Evidence.** `docs/reference/specification.md` §16 "Reading without knowing the level"; `docs/contributing/results/2026-12-01-levels.md`.
- **Preconditions.** the levels share the code and differ only in chip size and channel; `H`'s search contains `M`'s. **Revisit if:** a level with another code, tile or layout is added.
- **Adoption reason.** adopted (2026-12-01): it reads exactly what the known level reads at 1.0002 times `H`'s bound; a header would cost chips or visibility and still be searched.

### F-041 A two-stage reader pays both stages on every unread image
- **Statement.** If a second search runs only when the first finds nothing, the p-value is valid for the order "first-stage pass, second-stage pass, no pass", and every image not read in the first stage, unmarked ones included, carries the sum of both stages' bounds.
- **Status** proved · **Adoption** not adopted in any level (decided 2026-12-02); the decision list of 2026-12-05 (point 15) allows it with the summed bound · **Lean** —
- **Example.** `H` with a scale fallback: 12,288 hypotheses, 1.9 · 10⁻⁴ per unread image; `M`: 70 times.
- **Evidence.** `docs/reference/specification.md` §11 "Two stages"; `docs/contributing/results/2026-12-02-scale-default.md`.
- **Preconditions.** the second stage runs only when the first passes nothing; the bound per unread image is the sum. **Revisit if:** a use accepts the summed bound (F-121).
- **Adoption reason.** not adopted in any level (2026-12-02): it raises the bound of every unread image, unmarked ones included (3 times at `H`, 70 at `M`) and the time 10 to 25 times; allowed as an opt-in with the summed bound (point 15).

### F-042 Synchronization adds exposure only through the number of maps
- **Statement.** Maps estimated without the key or the ID add hypotheses, not a different kind of risk: an image passes with probability about `(1 + n_maps + h) · 64c² · N_t · 2^(−r)` with `n_maps ≤ K` estimated maps and `h ≤ 1` homography.
- **Status** proved under the fair-coin model · **Adoption** adopted (`H`) · **Lean** planned: rakkan
- **Example.** `K = 2` with windows: at most 4 times the bound without synchronization (4,096 hypotheses at `c = 4`).
- **Evidence.** `docs/reference/specification.md` §15 "Effect on false positives".
- **Preconditions.** maps estimated without the key or the ID; fair-coin model. **Revisit if:** candidates are ranked by a keyed partial decode (then every map looked at counts).
- **Adoption reason.** adopted (`H`).

### F-043 Correction's exposure on images follows `N_t`
- **Statement.** Unmarked pass counts at radius 1–3 were close to the fair-coin estimate with `N_t`.
- **Status** measured (40 real, 100 synthetic images; scale search 300 unmarked trials) · **Adoption** adopted for `t ≤ 1`; `t = 2` not adopted (no level) · **Lean** —
- **Example.** `t = 2` with the scale search: 7 of 300 unmarked trials (fair-coin estimate 10.4); `t = 3`: 13 of 600 (real), 15 of 1,500 (synthetic); `t ≤ 1`: none.
- **Evidence.** `docs/contributing/results/2026-12-01-ecc-sync.md`; `docs/reference/specification.md` §16 "Guarantee 2".
- **Preconditions.** 40 real and 100 synthetic images at 512 × 512, `c = 4` luma `wiener`; the scale search's 300 unmarked trials. **Revisit if:** n/a.
- **Adoption reason.** `t ≤ 1` adopted; `t = 2` not adopted (2,081 times the exposure; F-130).

### F-044 The fair-coin model where it can be counted
- **Statement.** On unmarked hypotheses, syndrome weights followed `B(32, 1/2)` within a small factor down to 4 wrong check bits, and p-value counts stayed at or below `α · n`; a periodic texture can sit near a packet under every condition. The regime of a pass (10⁻⁵ to 10⁻⁸) is not reached.
- **Status** measured (13,500 unmarked trials, 9.8 million hypotheses; synthetic and periodic) · **Adoption** n/a · **Lean** —
- **Example.** Ratios 0.23–1.25 for `w ≤ 4..12`; no hypothesis within 2 bits (about 1.2 expected); one weave (period 36) within 3 bits in each of 12 conditions; synthetic `M` at `α = 0.01`: 18 against 15.
- **Evidence.** `docs/contributing/results/2026-12-01-p-value.md`.
- **Preconditions.** 13,500 unmarked synthetic and periodic trials (real images could not be fetched), levels before the windows; the pass regime (10⁻⁵ to 10⁻⁸) not reached. **Revisit if:** the real-image p-value check is run.
- **Adoption reason.** n/a (supports the model where countable).

### F-045 Unmarked passes concentrate on smooth packets
- **Statement.** Smooth content gives a smooth sign word at every phase, so a pass happens where a packet's pattern `b ⊕ g` is smooth; which ID is reported is decided by the key and the code. The rate averaged over images can still look like the fair-coin value.
- **Status** proved (mechanism, qualitative); measured (concentration) · **Adoption** n/a (rule: F-097) · **Lean** —
- **Example.** 21 of 24 `t = 2` proxy passes among the smoothest 4.9 · 10⁻⁴ of IDs (0.01 expected); at `M` (750,000 unmarked trials) 9 of 10 passing trials had smoothness ≥ 88 against 4.8 · 10⁻⁴ expected (P = 3.5 · 10⁻³⁹); at `M` at 768 × 576 under downscales, the two unmarked passing images (the record's image 15 and one in 169,000 new trials) had smoothness 100 and 92.
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §2; `docs/contributing/results/2026-12-04-smooth-packets.md` §5; `docs/contributing/results/2026-12-05-level-m-image-15.md` §2, §4–5.
- **Preconditions.** smooth content; the `t = 2` proxy and level `M` at 270 × 600, and level `M` at 768 × 576 with the conditions of `--downscales`. **Revisit if:** n/a.
- **Adoption reason.** n/a (the rule it motivates is F-097).

### F-107 · A key-independent first stage bounds the false positives by its candidate count

- **Statement.** If a first stage selects at most `C` hypotheses as a function of the image and of material independent of the ID key `g`, the probability that the ID stage outputs any ID on an unmarked image is at most `C · N_t · a · 2⁻³²`, whatever the stage's own error rate. On marked images the stage's misses cost reads, and cost wrong IDs only through the counted certain-collision IDs, which can be excluded from issue. If the selection uses `g` (including a pilot derived from the same seed), the statement does not hold. A fallback to the full search when the stage finds nothing restores the full bound.
- **Status** proved (by hand, from the key-average bound; not machine-checked); nothing measured · **Adoption** decided 2026-12-05 (not yet built): the first-stage design of F-153 (key-free component allowed, no fallback by default, certain-collision IDs excluded from issue); before that, not adopted · **Lean** planned: general
- **Example.** At `M`, a key-free chip-grid estimate would leave 64 hypotheses, 9.7 · 10⁻⁷ per image; a public or independently keyed pilot gives 1.5 · 10⁻⁸ · `C`.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §2, §4.
- **Preconditions.** the stage chooses its candidates from the image and from material independent of the ID's key; no fallback to the full search (the decided default, F-153); counted certain-collision IDs excluded from issue. A public component can be found by an attacker and removed or forged more easily; the bound holds only while the component is not steered by the attacker toward a wrong candidate (then reads are lost, and wrong IDs only through `X_cert`). **Revisit if:** a detector-only stage is found that loses few reads (F-141 and F-142, measured, do not on every set).
- **Adoption reason.** decided 2026-12-05 (not yet built): a key-free mark component (public pattern or second key) may be added; the default is "nothing found by the first stage means not detected" (no fallback); certain-collision IDs are excluded from issue; details and the remaining open points in F-153. Before that decision: not adopted, because the current mark offers nothing key-free beyond its lattice.

### F-158 No false pass at level `L` on new images, preregistered
- **Statement.** At level `L` with the key of `rakkan-poc`, 600 synthetic images generated after a preregistered plan had no passing hypothesis in any of their 9,600 unmarked trials (the 15 standard conditions and the unchanged flip trial), so the per-image false-pass rate on that population is at most `U(600) = 1 − 0.05^(1/600) ≈ 4.98 · 10⁻³` (one-sided 95 %) for every ID at once.
- **Status** measured (600 images, 0 events, one-sided 95 % bound 4.98 · 10⁻³; confirmatory: threshold, population and decision rules fixed before the data; positive, swapped-label and wrong-key controls passed; two counters agreed) · **Adoption** n/a · **Lean** —
- **Example.** Expected passing hypotheses under fair coins about 1.43 · 10⁻⁴; observed 0. 600 periodic images (descriptive stress set): 0 as well.
- **Evidence.** `docs/contributing/results/2026-12-13-false-pass-confirmation.md` (plan: `docs/contributing/results/2026-12-13-false-pass-confirmation-plan.md`); the profile `poc-levels-L-syn@1` of `docs/reference/valid-id-space.md` §3.2.
- **Preconditions.** the synthetic generator at image seed `0x5eeda1`, 512 × 512, level `L`, family member 0, the 15 standard conditions; no real images, other keys, levels or transformations. **Revisit if:** the level `L` detector, the generator or the conditions change, or a use needs a smaller `ε`.
- **Adoption reason.** n/a (a measurement; it fixes the evidence of a descriptive profile, not a policy).

## 4. Keys and families

### F-046 Chips are linear in the seed
- **Statement.** With an xorshift generator and chips taken as state bits, the chip mask is `G = T · seed` for a fixed `n × 32` matrix `T` over GF(2).
- **Status** proved; checked on 10,000 pairs and in a test · **Adoption** adopted · **Lean** linearity: `chips_xor`, `chips_eq_rows`; the rank is not stated as a theorem
- **Example.** xorshift32 (13, 17, 5), 64 top bits, `rank T = 32`.
- **Evidence.** `docs/contributing/results/2026-12-03-format-seeds.md`, "How the seed enters".
- **Preconditions.** xorshift32 (13, 17, 5), chips taken as state bits. **Revisit if:** the generator changes (a new derivation tag would be needed).
- **Adoption reason.** adopted.

### F-047 At the aligned tile, a seed difference decides acceptance for every ID at once
- **Statement.** A reader of A reading a mark of B at the aligned tile sees syndrome `Q · (s_A ⊕ s_B)`, independent of B's ID; if the coset distance of `ΔG` is at most `t`, every mark of B is accepted (as `id ⊕ δ`), otherwise none until noise flips at least that distance minus `t`.
- **Status** proved · **Adoption** adopted (basis of the family) · **Lean** planned: rakkan
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-03-format-seeds.md`, "The syndrome of a seed difference".
- **Preconditions.** the same layout and code; the aligned tile. **Revisit if:** n/a.
- **Adoption reason.** adopted: the basis of the seed family.

### F-048 A seed alone does not separate formats
- **Statement.** `Q` can have a kernel: two seeds then give pixel-identical marks. The number of seed differences within coset distance `w` follows from `Q`'s image.
- **Status** proved (rank computed; test `seeds_whose_masks_differ_by_a_packet_difference_give_the_same_patterns`); counts counted; distance distribution of random pairs measured (2,000 pairs) · **Adoption** adopted (this is why a check or a family is needed) · **Lean** the kernel element gives the same marks: `twin_marks`; the counts of differences: —
- **Example.** `rank Q = 31`, kernel `0xcf3f755e`: seed `s ⊕ 0xcf3f755e` with ID `id ⊕ 0x2f89e5e9` embeds the pattern of `s` with `id`. Differences within 0, 1, 2, 3: 1, 67, 2,053, 43,655. About 14 % of random pairs nearer than 8.
- **Evidence.** `docs/contributing/results/2026-12-03-format-seeds.md` items 3–5; `docs/reference/formats.md`, "Preview guarantees".
- **Preconditions.** the same layout and code; `rank Q = 31`. **Revisit if:** n/a.
- **Adoption reason.** adopted as the reason a check or a family is needed; seeds hashed from format names were dropped for the family (F-049).
- **Corrected.** The assumption that "a new seed keeps formats apart" was refuted here; deriving seeds by hashing the format name (the candidates of that report) was then replaced by the family (F-049).

### F-049 The seed family: one check for all pairs
- **Statement.** If the seed differences form a linear space `D`, every pair of members differs by an element of `D`, so checking the nonzero elements of `D` checks all pairs. A family whose every nonzero difference has coset distance ≥ `d`, equal mask-weight parity and no zero seed keeps members as far apart on the aligned tile as two IDs of one format.
- **Status** proved (closure); counted (all 255 differences, test `the_family_is_pinned_and_its_members_are_far_apart`) · **Adoption** adopted (decided 2026-12-04; registry in `docs/reference/formats.md`) · **Lean** planned: rakkan
- **Example.** 256 members `0xd5976a94 ⊕ span(d₀ … d₇)`: 222 differences at distance 8, 33 at ≥ 10. A ninth generator was not found in 15 minutes of greedy search; whether more than 256 exist is open.
- **Evidence.** `docs/contributing/results/2026-12-04-format-separation.md` §1; `docs/reference/formats.md`, "Seed family and registry".
- **Preconditions.** the same layout and code (8 × 8, parity); all 255 differences checked. **Revisit if:** more than 256 formats of one layout are needed (a ninth generator was not found in 15 minutes; not shown impossible).
- **Adoption reason.** adopted (2026-12-04): a guarantee for the whole family without per-seed checks, no format bits, no change in quality, capacity or time.

### F-050 The family's guarantee does not depend on the tile shape
- **Statement.** On the aligned tile a reader reads the embedded word in the same order whatever the shape, so the family's distance holds within any shape.
- **Status** proved · **Adoption** adopted for 8 × 8; other shapes pending · **Lean** —
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` B.
- **Preconditions.** the aligned tile. **Revisit if:** n/a.
- **Adoption reason.** adopted for 8 × 8; other shapes pending with F-064.

### F-051 One read can tell which family member marked an image
- **Statement.** Members of one family have distinct syndromes at distance ≥ 8, so the radius-1 regions do not overlap, and one read's syndrome looked up in the family's table identifies the member, without ID bits for a format number.
- **Status** proved · **Adoption** not adopted (not implemented) · **Lean** —
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-04-format-separation.md` §1 "What is guaranteed" item 4.
- **Preconditions.** radius-1 regions disjoint (distance ≥ 8). **Revisit if:** a detector must name the member without being told it.
- **Adoption reason.** not adopted: not implemented.

### F-052 Masks of different weight parity: a radius-0 separation with limits
- **Statement.** If two formats' masks differ in weight parity, a radius-0 reader never accepts the other's mark on any permutation map (parity is invariant under permutations); only two classes exist, and radius 1 accepts about 64 times more than an equal-parity pair.
- **Status** proved; counted (16 + 16 formats) · **Adoption** pending (undecided; usable only for formats read at radius 0) · **Lean** —
- **Example.** Radius 1: 6,112–72,240 IDs over the shifts, up to 65,536 on one map.
- **Evidence.** `docs/contributing/results/2026-12-04-format-separation.md` §2.
- **Preconditions.** formats read at radius 0 only; only two parity classes exist. **Revisit if:** a pair of formats will only ever be read at `t = 0`.
- **Adoption reason.** pending: at most two classes, radius 1 accepts about 64 times more, and it would prevent adding a radius-1 policy later.

### F-053 A seed-derived permutation of positions
- **Statement.** Acceptance stays affine in the ID under any position permutation, so permuting by seed removes the all-or-nothing collision but also the aligned-tile guarantee of zero.
- **Status** counted (56 pairs); measured (10,000 random pairs) · **Adoption** not adopted · **Lean** —
- **Example.** Aligned tile: 0, 2 or 4 IDs per pair; 38 % of 10,000 random pairs accept at least one ID at radius 0.
- **Evidence.** `docs/contributing/results/2026-12-04-format-separation.md` §3.
- **Preconditions.** 56 pairs counted, 10,000 random pairs measured. **Revisit if:** n/a.
- **Adoption reason.** not adopted: acceptance stays affine in the ID and the aligned-tile zero guarantee is lost.

### F-054 Other ways to keep formats apart, compared
- **Statement.** (a) A format number in the packet gives distance but costs `m` ID bits. (b) A reader that compares all formats it knows turns shifted cross-reads into `unknown`, not wrong IDs, but not under turns and mirrors without an orientation search. (c) An issuer can avoid every cross-read ID by enumeration.
- **Status** proved (a, b under the bit model, b also checked on the detector for two shifts); counted (c) · **Adoption** not adopted: (a) contradicts the decision of 2026-12-02 (formats by seed, no version bits); (b), (c) decided 2026-12-04 "do nothing for now" · **Lean** —
- **Example.** (c) 16 formats: 18,400–19,360 IDs per format (4.4 · 10⁻⁶) over all 511 maps.
- **Evidence.** `docs/contributing/results/2026-12-04-format-separation.md` §4–6.
- **Preconditions.** (c) counted for 16 formats over 511 maps. **Revisit if:** many formats are assigned and cross-format misreads become a live risk.
- **Adoption reason.** not adopted: (a) contradicts the decision of 2026-12-02 (formats by seed, no version bits); (b), (c) "do nothing for now" (2026-12-04).

### F-055 A key acts on unmarked images only through its syndrome
- **Statement.** Hypothesis `h` with content word `w_h` passes under chips `g` exactly when `s_lin(w_h) ⊕ s(g)` lies in the set `E` of correctable syndromes. So one key's rate on a kind of content is the mass of content syndromes in `κ ⊕ E`; it exceeds the fair-coin value exactly when content syndromes are not uniform, and the excess sits at the keys whose points meet syndromes with mass.
- **Status** proved · **Adoption** adopted (describes the current detector) · **Lean** planned: rakkan
- **Example.** `t = 1`: `|E| = 65`.
- **Evidence.** `docs/contributing/results/2026-12-05-key-false-passes.md` §2; `docs/reference/specification.md` §16 "Mechanism".
- **Preconditions.** the current detector (accepted syndromes `E`). **Revisit if:** n/a.
- **Adoption reason.** adopted as a description.

### F-056 A recurring (key, ID) pass means a recurring content word
- **Statement.** At `t = 1`, a pair passing on two images needs two content words within distance 2, probability about `2^(−64)` per pair of hypotheses under fair coins; so recurrence means content words recur (atoms of the image distribution). In a family whose key syndromes span an affine space of dimension ≤ `j`, a recurring word hits some member with probability about `2^j · N_t · 2^(−r)`.
- **Status** proved; the predicted count checked against tuning data (measured) · **Adoption** n/a · **Lean** —
- **Example.** `256 · 65 · 2⁻³² ≈ 3.9 · 10⁻⁶`; 298,557 recurring tuning words predict about 1.2 recurring pairs, 3 observed.
- **Evidence.** `docs/contributing/results/2026-12-05-key-false-passes.md` §2, "Rules fixed on the tuning data".
- **Preconditions.** `t = 1`; a family whose key syndromes span an affine space of dimension ≤ `j`. **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-057 Which content words recur
- **Statement.** (a) Where the residual is near-affine across a tile in a common direction (for example the band where the prefilter window is cut at the border), the word is a half-plane of the tile. (b) Where content has the tile's period, the word is the texture at that phase, up to complement.
- **Status** conjectured (derived only in part; matched to the observed passes after the fact); the half-plane count is counted · **Adoption** n/a · **Lean** —
- **Example.** 8 × 8 has 2,566 half-planes (complements, empty and full included). Member 11's pattern is within 4 of a half-plane; member 38's recurs on weaves of period 32 at angle 0.
- **Evidence.** `docs/contributing/results/2026-12-05-key-false-passes.md` §2 item 5, "Patterns against half-planes".
- **Preconditions.** the harness's synthetic and periodic generators; matched after the fact. **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-058 The fair-coin term covers no single family member
- **Statement.** A fixed family is a set of fixed points of an affine space, not uniform keys, so F-031 covers no member and covers the family's average only as a heuristic.
- **Status** proved (the proof's premise fails); the family's totals measured near the expectation · **Adoption** adopted wording in `docs/reference/specification.md` §16 and `docs/reference/formats.md` · **Lean** —
- **Example.** All 256 members: 72 and 42 image events against 60.9 per set.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.2; `docs/contributing/results/2026-12-05-key-false-passes.md`.
- **Preconditions.** a fixed family, not uniform keys. **Revisit if:** n/a.
- **Adoption reason.** adopted as wording of the guarantee.
- **Corrected.** `docs/contributing/results/2026-12-04-tile-shapes.md` H said the argument applies to the family "as a population"; that sentence is superseded by this entry (the record keeps its wording of its date).

### F-059 Key-specific false passes carry over to new images
- **Statement.** Pairs and members selected on tuning images pass far above the fair-coin rate on new images of the same generators, and events spread over keys more unevenly than a key-independent rate allows.
- **Status** measured (1,920 new 512 × 512 images, all 256 members, `M` with 8 orientations, 8,192 hypotheses per read; level `H` and real images as evaluation not done) · **Adoption** n/a (rules: F-099) · **Lean** —
- **Example.** Selected pairs on 18 synthetic and 8 periodic images against 1.7 · 10⁻¹⁰; member 11: 17 image events against 0.24; dispersion P ≤ 10⁻⁵ on both sets.
- **Evidence.** `docs/contributing/results/2026-12-05-key-false-passes.md`, "Evaluation".
- **Preconditions.** 1,920 new 512 × 512 synthetic and periodic images, all 256 members, `M` with 8 orientations; `H` and real images not evaluated. **Revisit if:** `H` or real images are evaluated.
- **Adoption reason.** n/a (the rules it motivates are F-099).

## 5. Format count and shape

### F-060 Orientation hypotheses per tile shape
- **Statement.** A square has 8 turns and mirrors that keep its shape (each a permutation of sums already taken); a rectangle has 4 that keep it and 4 that transpose it (a second pass), so it halves the hypotheses only if a key-free estimate tells its long axis.
- **Status** proved (counts) · **Adoption** pending (no level searches orientations) · **Lean** —
- **Example.** 8 orientations: `L` 512 hypotheses, 1.2 · 10⁻⁷; `M` 8,192, 1.2 · 10⁻⁴. Time at `M`: square +23 %, rectangle 2.1 times.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` A "Derived".
- **Preconditions.** square: 8 shape-keeping orientations; rectangle: 4, halved only with a key-free axis estimate. **Revisit if:** a reliable key-free axis or orientation estimate exists (a pilot, F-143).
- **Adoption reason.** pending: no level searches orientations (F-122).

### F-061 A key-free axis estimate is not reliable enough
- **Statement.** Estimating a rectangle's long axis from two autocorrelation lags chose wrong often enough to lose reads.
- **Status** measured (20 real images, 520 marked trials per shape and level; synthetic and periodic) · **Adoption** not adopted · **Lean** —
- **Example.** Wrong in 4–16 % of marked trials, up to 30 reads lost; on periodic textures right in 309 and 384 of 640.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` A, D.
- **Preconditions.** the two-lag autocorrelation estimate at `L` and `M`, 20 real images plus synthetic and periodic. **Revisit if:** `H`'s lattice estimate is extended to rectangles (axis from the reduced basis, derived only).
- **Adoption reason.** not adopted: wrong in 4–16 % of marked trials, up to 30 reads lost.

### F-062 Certain collisions across shapes, and how they scale
- **Statement.** For a shape set `S` without a transposed pair and a family of `n_seed` members, no ID is read alike on every image across shapes; a format's certain collisions come only from the other seeds of its shape, about `ν · ((n_seed − 1) · M_s + n_seed · M_T · [sᵀ ∈ S, sᵀ ≠ s])`, and do not grow with `|S|`.
- **Status** counted (all 2³² IDs, all 256 × 256 member pairs, 5 shapes, 512 maps); the mean `ν` is measured from the counts · **Adoption** exclusion from issue decided 2026-12-05 (not yet built) · **Lean** —
- **Example.** `ν` 1.9–2.0. Per format as embedded: about 30,100 (7.0 · 10⁻⁶) for 256, 512 and 768 formats; over all turns 258,232, 193,000 and 149,223.
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md` "The general form", §1.
- **Preconditions.** a safe shape set, 256 members, 512 maps, exact over 2³² IDs. **Revisit if:** n/a.
- **Adoption reason.** decided 2026-12-05 (not yet built): certain-collision IDs are excluded from issue (F-153); the exact list per format is not yet produced.

### F-063 Transposed shapes collide like squares under a quarter turn
- **Statement.** A shape and its transpose read each other's marks as permutations under the turns that swap the axes; a shape one chip wide on a side also reads a mirror as a shift. Two `1 × n` and `n × 1` formats with the same seed read every ID of each other.
- **Status** counted; measured on images (10 triples per pair, 20 images) · **Adoption** not adopted (safe sets keep one of each transposed pair) · **Lean** —
- **Example.** 404–628 IDs per member pair; on images 175 of 200 (16 × 4 ← 4 × 16), 199 of 200 (32 × 2 ← 2 × 32).
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md` §5; `docs/contributing/results/2026-12-04-tile-shapes.md` B.
- **Preconditions.** transposed shapes under axis-swapping turns. **Revisit if:** n/a.
- **Adoption reason.** not adopted: safe sets keep one shape of each transposed pair.
- **Corrected.** The prediction "never read under the other turns" failed for 32 × 2 ← 2 × 32 (199 detections under the mirrored turn): a mirror of a 2-wide tile is a shift (derived after the run).

### F-064 How many formats: `F = |S| · n_seed`
- **Statement.** With a safe shape set (one of each transposed pair) and a family of `n_seed`, `F = |S| · n_seed` formats are kept apart as well as one shape's family; `F` is the number that can be assigned, not a promise of no false detection, and the shapes need not read equally well.
- **Status** proved (from F-028, F-049) and counted (F-062) · **Adoption** pending (open: 512; 768 out since 2 × 32 is not added as a format, decided 2026-12-05; 1 × 64 confirmed for separation but rejected for use at `M`, `H` on 512-pixel images) · **Lean** —
- **Example.** {8 × 8, 4 × 16, 2 × 32} × 256 = 768; with 1 × 64, 1,024.
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md`; `docs/contributing/results/2026-12-04-tile-shapes.md` B, E; `docs/reference/formats.md`.
- **Preconditions.** a safe shape set; images of 512 pixels for the 1 × 64 verdict. **Revisit if:** `H` gets a native rectangular lattice estimate, 2 × 32 is limited to `L`, or images are larger (for 1 × 64, F-138).
- **Adoption reason.** pending: 768 is supported for separation, not for robustness (2 × 32 reads less on photographs at `M` and loses `H`'s distortions); 512 is the largest set with both supported. On 2026-12-05 it was decided not to add 2 × 32 as a format (F-067), so 768 is out; 512 is still open.

### F-065 Statistical cross-format misreads stay at the fair-coin rate
- **Statement.** Readers of other formats and shapes passed on unmarked images and other formats' marks at or below the fair-coin expectation; no format's own reader read a wrong ID.
- **Status** measured (`M` with 8 orientations, 200 new images, all 256 members per shape, 1,536,000 reads) · **Adoption** pending · **Lean** —
- **Example.** Unmarked 15/19/26 events against 12.7/25.4/38.1 (256/512/768); other formats' marks 9/43/78 against 12.7/50.7/114.1; own readers 0 wrong in 1,200.
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md` §2.
- **Preconditions.** `M` with 8 orientations, 200 new generated images, all 256 members per shape. **Revisit if:** n/a.
- **Adoption reason.** pending (with F-064).

### F-066 Rectangles of 64 positions read like the square where a tile fits
- **Statement.** At the same capacity, the reading tolerance under resizes is set by the chip, not the tile, so anisotropic resizes treat all shapes alike; a strip needs a tile whose short side lies across it; PSNR is the same per level.
- **Status** proved (tolerance argument); measured (20 real, 20 synthetic, 20 periodic images, 40 trials per cell) · **Adoption** pending · **Lean** —
- **Example.** `M`, real, untransformed: 8 × 8 35, 4 × 16 34, 16 × 4 33, 2 × 32 28 of 40; 48-pixel vertical strip: 4 × 16 17, 8 × 8 0. PSNR within 0.004 dB; SSIM within 0.002 (1 × 64 higher); no visual test.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` A, D, G.
- **Preconditions.** the square `8c × 8c` prefilter window; 20 real, 20 synthetic, 20 periodic images; 40 trials per cell. **Revisit if:** n/a.
- **Adoption reason.** pending (with F-064); the whole-tile window was worse (F-137).

### F-067 2 × 32 against 8 × 8
- **Statement.** On generated images 2 × 32 reads like 8 × 8 at `M`; on photographs it reads less, and at `H` its losses are losses of the lattice estimate in the stretched plane, not of the read.
- **Status** measured (200 new images, 400 paired trials per cell; 22 real photographs, 44 trials, descriptive) · **Adoption** not adopted as a format (decided 2026-12-05) · **Lean** —
- **Example.** `M`, generated: within ±5 points in the deciding conditions; photographs: 11–39 points lower. `H`: lower by > 5 points in 7 of 10 conditions; with the true map 338–375 of 400.
- **Evidence.** `docs/contributing/results/2026-12-05-format-count.md` §4.
- **Preconditions.** 200 new generated images (400 trials per cell) and 22 real photographs (44 trials, descriptive); `H` through the stretch. **Revisit if:** 2 × 32 used only at `L`, where it read like 8 × 8 except horizontal strips (a native rectangular estimate at `H` was measured afterwards: F-154).
- **Adoption reason.** not adopted (decided 2026-12-05): with the direct estimate (F-154) the losses at `H` on generated images are gone, but on 22 photographs 2 × 32 still reads 18–36 points less than 8 × 8, because of the read, not the estimate.

### F-068 The 2 × 32 false detections were not a property of the shape
- **Statement.** Averaged over keys no reader shape can exceed the fair-coin value (F-031); on all 256 members, 2 × 32 had fewer events than expected on every set, and the excess found was for 8 × 8 through recurring (key, ID) pairs.
- **Status** proved (average); measured (1,440 new and 22 real images, 256 members) · **Adoption** n/a · **Lean** —
- **Example.** 2 × 32 at `M`: 37, 21, 1 against 60.9, 30.4, 1.4. 8 × 8 synthetic: 45 against 30.4 (P = 0.008), 37 when each repeated pair counts once (P = 0.14).
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` H.
- **Preconditions.** average over keys; 256 members. **Revisit if:** n/a.
- **Adoption reason.** n/a.
- **Withdrawn.** The hypothesis that 2 × 32 searches more effective hypotheses (H1 for 2 × 32) was not supported.

## 6. Reading and synchronization

### F-069 Subtracting the tile mean keeps every sign; a 4-neighbour filter does not
- **Statement.** On a pattern of the tile's period, a 4-neighbour high-pass gives `4 s_k − Σ neighbours`, which is 0 where the neighbours share `s_k`'s sign; subtracting the tile mean shifts all positions by `A · mean(s)` with `|mean(s)| < 1` unless all signs are equal. A prefilter window of one tile holds every position `c²` times and also adds one constant.
- **Status** proved · **Adoption** adopted (tile mean; `wiener` in every level) · **Lean** —
- **Example.** 8 × 8 tile, `wiener` window `8c × 8c`.
- **Evidence.** `docs/reference/specification.md` §6, §12.
- **Preconditions.** a pattern with the tile's period; window of one tile. **Revisit if:** n/a.
- **Adoption reason.** adopted: `wiener` in every level (F-082).

### F-070 Pooling tiles before deciding is the better reading
- **Statement.** If each tile's residual is signal plus i.i.d. Gaussian noise, the mean over tiles is sufficient and `z_k` is the normalized log-likelihood ratio; voting between IDs decoded tile by tile reads less. The decoder's choice of the pattern with smallest `Σ |z_k|` is the most likely within radius `t`, and for `t ≤ ⌊(d − 1)/2⌋` at most one pattern matches.
- **Status** proved under the Gaussian model · **Adoption** adopted (current detector) · **Lean** —
- **Example.** 144 tiles at 270 × 600: one tile's weakest bit wrong in about 21–27 % of tiles at `Z_min` 7–9.5.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §1; `docs/reference/specification.md` §14 step 3.
- **Preconditions.** per-tile residual = signal + i.i.d. Gaussian noise. **Revisit if:** n/a.
- **Adoption reason.** adopted (current detector).

### F-071 Where a reading rule can and cannot help
- **Statement.** A rule that changes how a hypothesis is read cannot recover a trial with no aligned hypothesis.
- **Status** proved (logic); counts measured from the level runs · **Adoption** n/a · **Lean** —
- **Example.** Left for a reading rule: `M` real 64 of 600, `H` real 13, `M` synthetic 1, `H` synthetic 0.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §2.2.
- **Preconditions.** the 15 standard conditions of the level runs. **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-072 Exact luma channel in integers
- **Statement.** With integer BT.601 weights that sum to 1000, adding `a` to R, G and B moves the luma by exactly `a` and, apart from clamping, leaves Cb and Cr unchanged; changing three channels costs about 4.8 dB of PSNR at the same amplitude.
- **Status** proved; the PSNR difference measured (4.8 dB) · **Adoption** adopted (`M`, `H`) · **Lean** —
- **Example.** `(299 R + 587 G + 114 B + 500) / 1000`.
- **Evidence.** `docs/reference/specification.md` §10.
- **Preconditions.** integer BT.601 weights summing to 1000; clamping aside. **Revisit if:** n/a.
- **Adoption reason.** adopted (`M`, `H`): luma keeps JPEG 4:2:0 reads where blue loses them (F-129), at 4.8 dB of PSNR.

### F-073 The original strength is `A = 1` in 8-bit files
- **Statement.** `round(B + 255 · 0.005 · s) = B + s` for integer `B`, since 1.275 rounds to 1.
- **Status** proved · **Adoption** adopted (`L`) · **Lean** —
- **Example.** —
- **Evidence.** `docs/reference/specification.md` §5.
- **Preconditions.** 8-bit files, amplitude 0.005 of full scale. **Revisit if:** n/a.
- **Adoption reason.** adopted (`L`).

### F-074 Geometric tolerance is half a chip
- **Statement.** A wrong scale factor `ε` moves the tile grid by up to `ε · W / 2` pixels and a rotation by `θ` moves a point at distance `r` by about `r θ`; a chip is lost once this reaches about `c / 2`, so the tolerance is set by the chip and the image size, not by the tile shape.
- **Status** proved (first order); measured consistent · **Adoption** adopted (motivates `H`'s synchronization and the scale grid) · **Lean** —
- **Example.** 512 pixels: about 0.08° at `c = 1`, 0.3° at `c = 4`; `L` reads almost nothing after a 0.5 % change of one side.
- **Evidence.** `docs/reference/specification.md` §11, §15; `docs/contributing/results/2026-12-04-tile-shapes.md` A.
- **Preconditions.** first-order geometry; a 512-pixel image for the example. **Revisit if:** n/a.
- **Adoption reason.** adopted: it motivates `H`'s synchronization and the scale grid's step.

### F-075 A periodic tile is its own template
- **Statement.** Under a linear map `M` the tile lattice `8c · Z²` becomes `8c · M Z²` and the autocorrelation peaks at its points; the power spectrum is the Fourier transform of the autocorrelation, so its peaks and the harmonic coverage carry the same information, not separate evidence.
- **Status** proved · **Adoption** adopted (`H`) · **Lean** —
- **Example.** —
- **Evidence.** `docs/reference/specification.md` §15 "Estimate", "Candidates considered", "Harmonic order".
- **Preconditions.** a periodic tile. **Revisit if:** n/a.
- **Adoption reason.** adopted (`H`).

### F-076 Content with the tile's period cannot be read
- **Statement.** A texture whose period is the tile's (or a divisor along the axes) folds into the tile means, and no estimate separates it from the mark; a periodic texture's own lattice outweighs the mark's in the autocorrelation.
- **Status** proved (folding); measured (48 periodic textures) · **Adoption** adopted (a limit of the current format) · **Lean** —
- **Example.** Mark's share at the tile lags 0.01–0.02 against the texture's peak 0.94–0.99; textures of period 32 read 0 of 66 even with the map.
- **Evidence.** `docs/contributing/results/2026-12-01-sync-periodic.md`; `docs/reference/specification.md` §15 "Periodic content".
- **Preconditions.** a texture whose period is the tile's (32 pixels at `c = 4`) or a divisor along the axes; 48 periodic textures. **Revisit if:** the mark gains a component that content cannot fold into (a pilot, F-143).
- **Adoption reason.** adopted as a known limit of the current format.

### F-077 Sublattices score like the tile; superlattices about half
- **Statement.** Every sublattice of the tile's lattice has all its points on peaks and scores like it; a superlattice of the right lattice scores about half or less, since half its points fall between peaks. So keeping the densest of the lattices that explain the same peaks does not move a right estimate to a wrong denser one.
- **Status** proved (argument) · **Adoption** adopted (`H`, densest-lattice rule) · **Lean** —
- **Example.** Ambiguity appears at scale 0.5.
- **Evidence.** `docs/reference/specification.md` §15 "Downscales".
- **Preconditions.** sublattices and superlattices of the tile's lattice. **Revisit if:** n/a.
- **Adoption reason.** adopted (`H`, densest-lattice rule, F-113).

### F-078 Synchronization gains, measured
- **Statement.** The lattice estimate with whitening, a score floor, a homography from windows, a wider scale range, peak voting and the harmonic order reads rotations, aspect changes, keystones and downscales without the original size, with no read lost against the previous `H` except one later recovered.
- **Status** measured (40 real, 100 synthetic, 48 periodic images; 1,080 × 2,400 sets) · **Adoption** adopted (`H`) · **Lean** —
- **Example.** Rotations ±1–10°: 31–37 of 40 real; keystones: 1,248 → 1,594 of 1,600 synthetic; 75 % and 50 % downscales: 921 of 1,000 synthetic, 360 of 400 real; voting with harmonic order: 27 gained, 0 lost of 15,820.
- **Evidence.** `docs/contributing/results/2026-12-01-sync.md`, `-perspective.md`, `-sync-periodic.md`; `docs/contributing/results/2026-12-02-scale-default.md`, `-scale-default-periodic.md`; `docs/contributing/results/2026-12-03-lattice-scoring.md`.
- **Preconditions.** the 512 × 512 and 1080 × 2400 sets as measured up to 2026-12-03. **Revisit if:** n/a.
- **Adoption reason.** adopted: each step was taken into `H` only after losing no previously-read trial; F-108 to F-118 give each step and the variants that were left out.

### F-079 The scale search
- **Statement.** Searching scale factors multiplies the hypotheses by `|S|`; the grid's step must keep the factor error well below `c / W`.
- **Status** proved (drift); measured (reads, cost) · **Adoption** not adopted in any level (decided 2026-12-01); an option · **Lean** —
- **Example.** `M`, 70 factors: downscales 100 and 99 of 100 synthetic, 36 and 33 of 40 real, 1.1 · 10⁻³ per image, about 80 times the time; a 2 % grid halves `c = 4` at 50 %.
- **Evidence.** `docs/contributing/results/2026-12-01-scale-levels.md`; `docs/contributing/results/2026-11-30-synthetic-scale.md`; `docs/reference/specification.md` §11.
- **Preconditions.** level `M` (no synchronization), step 0.01 (70 factors), images of about 512 pixels. **Revisit if:** a use's `ε` is at least about 1.1 · 10⁻³, the time (about 80 times) is acceptable, and images are near 512 pixels.
- **Adoption reason.** not adopted in any level (2026-12-01): bound 70 times and time about 80 times on every image; a fixed step fails at phone sizes; an option.

### F-080 Rectangular lattices through a stretch
- **Statement.** Resampling by `S = diag(8 / w, 8 / h)` makes a `w × h` lattice square; the square estimate's maps `M'` map back as `S⁻¹ M' S`, with the hypotheses and bound of the square. A rotation becomes a shear with entry `ρ sin θ`, `ρ` the aspect ratio, and an estimation error in one entry grows by `ρ²`; a stretched plane needs at least 65 rows for the estimate.
- **Status** proved; measured (three image sets) · **Adoption** pending (with the shapes) · **Lean** —
- **Example.** As estimated, rotations fail above about 7° (4 × 16), 1.8° (2 × 32), 0.45° (1 × 64); choosing the basis in the tile's frame recovers 4 × 16 (−10°: 26–29 of 40 real and periodic). 2 × 32 at a 50 % downscale of 512 pixels: 64 rows, never synchronized; 1 × 64 cannot be synchronized on 512-pixel images.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` C; `docs/contributing/results/2026-12-05-format-count.md` §4.
- **Preconditions.** the stretch `S = diag(8/w, 8/h)` before the library's square estimate; 512-pixel images. **Revisit if:** a native rectangular estimate is built.
- **Adoption reason.** pending (with the shapes, F-064).

### F-081 The stretch is a change of basis
- **Statement.** A general affine estimator of a periodic lattice already covers rectangular lattices, so stretch-estimate-map-back may be read as a change of basis.
- **Status** conjectured · **Adoption** n/a · **Lean** —
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-05-prior-art-survey.md` §3.
- **Preconditions.** none stated (a conjecture). **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-082 Chip size, channel and prefilter
- **Statement.** Larger chips and luma survive JPEG and restored resizes but read less untransformed; no chip size reads a resize without restoring the size (a geometric cause); the `wiener` prefilter reads more than none or `highpass`.
- **Status** measured (100 synthetic, 40 real images) · **Adoption** adopted (`c = 4`, luma for `M`, `H`; `wiener` in all levels) · **Lean** —
- **Example.** `A = 4`, luma, JPEG 75 4:2:0: 0 % (`c = 1`), 72 % (`c = 2`), 91 % (`c = 4`) synthetic; `wiener` at `L`: 39 of 40 real against 15 without.
- **Evidence.** `docs/contributing/results/2026-11-30-synthetic-chip-size.md`; `docs/contributing/results/2026-11-30-real-images.md`; `docs/contributing/results/2026-11-30-detector-prefilter.md`.
- **Preconditions.** the 2026-11-30 runs (plain packet, `A` = 1, 2, 4); 100 synthetic, 40 real images at 512 × 512. **Revisit if:** n/a.
- **Adoption reason.** adopted into the levels (`c = 4` and luma for `M`, `H`; `wiener` everywhere).

### F-083 Texture carries the pattern through JPEG
- **Statement.** A pattern below half a quantization step survives on textured areas, where the rounding behaves like noise, and is lost on smooth ones.
- **Status** conjectured (supported by per-kind counts, not checked directly) · **Adoption** n/a · **Lean** —
- **Example.** Synthetic `c = 1` luma, JPEG 95 4:2:0, `A = 4`: 25 of 25 grainy images, 4–8 of 25 others.
- **Evidence.** `docs/contributing/results/2026-11-30-real-images.md`, "Why real images differ".
- **Preconditions.** synthetic `c = 1` luma, JPEG 95 4:2:0, `A = 4`. **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-084 Content-adaptive amplitude does not pay with `wiener`
- **Statement.** At equal SSIM per image, masks by local variance, edges or luminance read within a few trials of the uniform embedding under `wiener`; with `highpass` the strong masks gain, so the detector's inverse-variance weighting cancels the gain.
- **Status** measured (synthetic, periodic, 7 real images) · **Adoption** not adopted (removed 2026-12-04) · **Lean** —
- **Example.** 4,117, 4,107, 4,109 against 4,111 detections; real `M` with `highpass`: 59 and 60 against 43.
- **Evidence.** `docs/contributing/results/2026-12-04-adaptive-masks.md`.
- **Preconditions.** equal SSIM image by image; the levels' `wiener` detector; only 7 of the 40 real images; SSIM the only visibility measure. **Revisit if:** the detector stops weighting by the inverse local variance (F-128), or a viewing test is run.
- **Adoption reason.** not adopted (options removed 2026-12-04): with `wiener` no mask is ahead of the uniform embedding.

### F-085 Texture masking tuned to SSIM
- **Statement.** For noise of variance `a²` in a window of variance `σ²`, the SSIM contrast-structure term is about `(2σ² + C2) / (2σ² + a² + C2)`; an equal loss in every window needs `a ∝ √(σ² + C2/2)`.
- **Status** proved (approximation) · **Adoption** not adopted (experiment; reads less with the levels' detector) · **Lean** —
- **Example.** `C2 = (0.03 · 255)²` gives `V0 ≈ 29`.
- **Evidence.** `docs/reference/specification.md` §13.
- **Preconditions.** the SSIM approximation for a window of variance `σ²`. **Revisit if:** as F-084.
- **Adoption reason.** not adopted: reads less with the levels' detector (F-127).

### F-086 A colour-weighted channel was falsified
- **Statement.** Spreading the pattern over R, G, B by the region's colour does not raise the reading margin over blue, and is not ahead of luma.
- **Status** measured (synthetic, periodic, real; criteria fixed before the runs) · **Adoption** not adopted (removed 2026-12-04) · **Lean** —
- **Example.** Median `Z_min` ratio to blue 0.25, 0.83, 0.79; against luma 5,613 vs 5,604 (`M`), 2,918 vs 2,957 (`H`).
- **Evidence.** `docs/contributing/results/2026-12-04-colour-weights.md`.
- **Preconditions.** falsification criteria fixed before the runs; SSIM, which does not model colour. **Revisit if:** a colour-aware visibility measure or a viewing test is wanted.
- **Adoption reason.** not adopted (removed 2026-12-04): falsified by its margin criterion and not ahead of luma.

### F-087 Log-polar candidates add almost nothing to `H`
- **Statement.** Candidates from the log-polar spectrum find rotation and scale accurately but `H` already finds those maps; the remaining failures (45°, out-of-range scale, sublattices, spoiled bits) are not of that kind.
- **Status** measured (7,140 marked trials) · **Adoption** not adopted (removed 2026-12-04) · **Lean** —
- **Example.** 5,717 against 5,708 reads: 8 gained, 1 lost; +5–7 % time.
- **Evidence.** `docs/contributing/results/2026-12-04-logpolar-candidates.md`.
- **Preconditions.** `H`'s budget (4,096 hypotheses); 7,140 marked trials; only 8 of 40 real images, none a textile. **Revisit if:** opt-in options for the accuracy end are allowed to come back (F-150), or textile photographs show a gain.
- **Adoption reason.** not adopted (removed 2026-12-04): +9 net reads of 7,140 (outside the 45° ties: 8 gained, 1 lost) for +4–7 % time (+5–7 % in paired single-thread runs, +4 % over all runs); it does not address what `H` misses (45°, scale above 1.25, sublattices, spoiled bits).

### F-088 Choosing between two passing IDs, and a `Z_min` floor
- **Statement.** Picking the larger `Z_min` would have resolved the recorded `unknown` trials at `M`; a floor on `Z_min` removes weak passes but also reads.
- **Status** measured (recomputed from records) · **Adoption** not adopted · **Lean** —
- **Example.** Embedded `Z_min` 7–9.5 against 0.035–0.070; about 1 read in 10⁵ trials. Floor 0.1: 2 `unknown` and 1 false positive resolved, 7 reads lost.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §2.2; `docs/contributing/results/2026-12-04-second-passes.md`.
- **Preconditions.** recomputed from the trial records at `M` (270 × 600, 150,000 trials). **Revisit if:** n/a.
- **Adoption reason.** not adopted: the floor 0.1 lost 7 reads; choosing the larger `Z_min` would gain about 1 read in 10⁵ trials and turn a refusal into a possible wrong ID.

### F-089 Capacity does not depend on the image size
- **Statement.** Every size carries the same ID in the same tile; size only adds chips per bit, hence margin.
- **Status** proved (layout); measured (smallest readable sizes, phone sizes) · **Adoption** adopted (describes the levels) · **Lean** —
- **Example.** Smallest 9:20 size reading ≥ 90 % untransformed, real: 135 × 300 (`L`), 360 × 800 (`M`), 230 × 512 (`H`).
- **Evidence.** `docs/contributing/results/2026-12-01-capacity.md`.
- **Preconditions.** 9:20 sizes; real images upscaled to the large sizes. **Revisit if:** n/a.
- **Adoption reason.** adopted as a description.

## 7. Issuing rules

### F-090 The risk of an ID, computed from the key and the ID
- **Statement.** At a phase off the chip grid, with weak bits as fair coins and strong bits read as the model word `W`, the expected number of other IDs passing at radius 1 is `2^(−ρ) ([s(W) ∈ V] (1 + m) + #{j strong : s(W) ⊕ col_j ∈ V})` (minus the ID's own term), `m` the weak positions, `V` the span of their columns, `ρ` its rank; an ID's risk sums this over the phases.
- **Status** proved under that model (test against brute force on 600 cases) · **Adoption** pending (issuing rule) · **Lean** —
- **Example.** `M`: 1,023 phases; fair-coin value `1023 · 65 · 2⁻³² = 1.55 · 10⁻⁵`.
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §1 "The model".
- **Preconditions.** weak bits as fair coins, strong bits as the model word; identity map only. **Revisit if:** n/a.
- **Adoption reason.** pending (issuing rule `θ`).

### F-091 Risk distribution and the cost of a threshold `θ`
- **Statement.** The share of IDs an issuer gives up at threshold `θ` (or a whole-word phase), and the mean risk of the rest.
- **Status** measured (sample of 10⁶ IDs, Wilson 95 %) · **Adoption** pending · **Lean** —
- **Example.** Mean risk 0.500 of the fair-coin value. `θ = 10⁻³`: 1.66 · 10⁻⁴ (1.43–1.93); `10⁻⁴`: 4.77 · 10⁻³ (4.64–4.91); `10⁻⁵`: 8.97 · 10⁻². 0.1 % of IDs carry 25 % of the risk.
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §1 "Cost".
- **Preconditions.** a sample of 10⁶ IDs. **Revisit if:** all 2³² IDs are computed (about 65 to 100 core-days).
- **Adoption reason.** pending (with `θ`).
- **Corrected.** `docs/contributing/results/2026-12-04-second-passes.md` gave 0.44 of the fair-coin value from an older model that did not subtract the tile mean; 0.500 replaces it.

### F-092 Level `L`'s exact exclusion
- **Statement.** At `c = 1`, `t = 0` every phase is a whole-chip shift and the criterion is exactly "a shifted tile is another packet"; such IDs read `unknown` when embedded.
- **Status** counted (all 2³² IDs, member 0); measured (102 images, 306 trials, all `unknown`) · **Adoption** pending · **Lean** —
- **Example.** 102 IDs (2.4 · 10⁻⁸); none within 1 bit (parity, F-006). They form 51 pairs whose marks are shifts of each other (F-157).
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §1.
- **Preconditions.** `c = 1`, `t = 0`, member 0, exact over 2³². **Revisit if:** n/a.
- **Adoption reason.** pending as an `L`-specific rule; the decision of 2026-12-05 to exclude certain-collision IDs from issue (F-153) was made for the first-stage design and does not name these 102 IDs explicitly (scope to confirm).

### F-093 Flagged IDs cause the key-decided second passes
- **Statement.** IDs above the threshold give second passes on images; the image-decided ones remain at any `θ`.
- **Status** measured (300 flagged and 300 unflagged IDs on the same 300 images; natural runs of 180,000 marked trials) · **Adoption** pending · **Lean** —
- **Example.** Flagged 28, unflagged 0 `unknown` trials; every natural second pass from an ID of risk ≥ 10⁻⁴, except two image-decided events (risk 1.9 · 10⁻⁵, 4.3 · 10⁻⁶).
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §1 "Measured on images".
- **Preconditions.** level `M`, synthetic 270 × 600, chosen IDs. **Revisit if:** n/a.
- **Adoption reason.** pending (with `θ`).

### F-094 The risk model's calibration `κ`
- **Statement.** `κ` in `r_key(x) ≤ κ · risk(x)` depends on the level, size, image kind and risk bin; only an upper bound may enter a budget.
- **Status** measured · **Adoption** the decision list of 2026-12-05 (point 5: the one-sided upper bound where measured, `κ = 1` elsewhere) · **Lean** —
- **Example.** Band `[10⁻⁴, 10⁻³)` at `M`, 270 × 600: 1 event against 10.1 (`κ̂ = 0.47`); `[10⁻³, 10⁻²)`: 4 against 9.6; lowest bin at `H`: 17 against 5.3 (underestimate).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.3; `docs/contributing/results/2026-12-05-theta-relax.md`.
- **Preconditions.** one band at `M`, 270 × 600; underestimated at `H`. **Revisit if:** more bins, levels or sizes are measured.
- **Adoption reason.** decision of 2026-12-05 (point 5): the one-sided upper bound where measured, `κ = 1` elsewhere.

### F-095 `θ` from `ε`
- **Statement.** Worst case per issued ID: `θ = ε_key / κ`. Average over issued IDs: the largest `θ` with `κ · m(θ) ≤ ε_key`, `m(θ)` the mean risk below `θ` (both monotone, found by bisection).
- **Status** proved (derivation); inputs measured · **Adoption** the decision list of 2026-12-05 (point 4: the average, with the upper bound of `κ`); not implemented · **Lean** —
- **Example.** With `κ = 1`, `ε_key = 10⁻⁶` needs `m(θ) ≤ 1.0 · 10⁻⁶`; no `θ` in the sampled table reaches it (`θ = 10⁻⁵` leaves 3.7 · 10⁻⁶).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.3.
- **Preconditions.** `κ` and the sampled risk distribution. **Revisit if:** the risk below 10⁻⁵ is sampled.
- **Adoption reason.** decision of 2026-12-05 (point 4): the average over issued IDs; the worst case gives up at least 9 % of IDs at `M`. Not implemented.

### F-096 Withdrawn: "on average, `θ` is not needed"
- **Statement (withdrawn).** The point estimate `κ ≈ 0.1` from one event would suggest that the average over issued IDs meets the budget without `θ`.
- **Status** withdrawn: a single event does not support it; even `κ̂ = 0.47` for every ID gives 3.6 · 10⁻⁶ > 10⁻⁶ · **Adoption** n/a · **Lean** —
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.3.
- **Preconditions.** n/a. **Revisit if:** n/a.
- **Adoption reason.** n/a (withdrawn).

### F-097 Ignoring smooth packets, and never issuing them
- **Statement.** If the detector ignores a pass whose pattern `b ⊕ g` has smoothness ≥ `T` and the issuer never issues those IDs, no read of an issued ID is lost, the hypotheses and `B` are unchanged, and the p-value is never smaller. The detector half alone loses the reads of IDs at or above `T`.
- **Status** proved; measured (unmarked passes removed; reads lost by the detector half alone) · **Adoption** pending (`T = 88`) · **Lean** —
- **Example.** Smoothness counts are exact over 2³²: ≥ 88: 177,487 (4.13 · 10⁻⁵); ≥ 84: 2,113,121; ≥ 98: 122. At `M`, 750,000 unmarked trials: 10 passing → 1; proxy `t = 2`: 50 → 22.
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §2; `docs/contributing/results/2026-12-04-smooth-packets.md` §1–5.
- **Preconditions.** the rule selects packets by the key, so `B` is taken with `a = 1`; the reduction is measured at `M` on synthetic 270 × 600 images only; no reduction shown at `H` or on real images. **Revisit if:** n/a.
- **Adoption reason.** pending (`T = 88`): it needs a new detection-policy version, stops reading issued IDs of smoothness ≥ 88 (4.1 · 10⁻⁵), and a patent re-check before adoption.
- **Note.** `docs/contributing/results/2026-12-04-smooth-packets.md` §2 gives 177,589 for `L`, which is 177,487 plus `L`'s 102 IDs (disjoint sets); §5 used it for `T` alone at `M`, which does not change the test (`docs/contributing/results/2026-12-05-error-budget.md` §2).

### F-098 Relaxing `θ` from 10⁻⁴ to 10⁻³
- **Statement.** The IDs that `θ = 10⁻³` adds (risk in `[10⁻⁴, 10⁻³)`, about 4.6 · 10⁻³ of all IDs) give second passes below the margin `U = 10⁻³` per read trial when trials are the unit, but not shown when images are the unit.
- **Status** measured (`M`, synthetic 270 × 600 only; 300 and 2,900 images, paired) · **Adoption** pending · **Lean** —
- **Example.** By trial: 0 in 3,889 (≤ 7.7 · 10⁻⁴), 1 in 37,631 (≤ 1.26 · 10⁻⁴), "support". By image: 1 of 2,900 gives ≤ 1.9 · 10⁻³ per read trial, above `U`. Natural runs: 2 in 1,258 (inconclusive).
- **Evidence.** `docs/contributing/results/2026-12-05-theta-relax.md`.
- **Preconditions.** `M`, synthetic 270 × 600; independence between an image's conditions assumed by trial. **Revisit if:** enough images for `U` by image (at least 2,996) are run.
- **Adoption reason.** pending: inconclusive with the image as the unit.
- **Corrected.** The verdict "support" rests on independence between an image's conditions, which the records show does not hold (`docs/contributing/results/2026-12-05-error-budget.md` §3.5); by image it is inconclusive.

### F-099 Screening family members against recurring content words
- **Statement.** Excluding (member, ID) pairs whose pattern is near a content word seen on several tuning images (W), near a half-plane (P), or whole members with an excess (M) costs almost no IDs and removes exactly the recurring pairs known; single passes remain.
- **Status** measured (rules fixed on tuning images; 1,920 evaluation images; marked reads on 240 images, 2,880 trials) · **Adoption** pending (the decision list of 2026-12-05, point 8, prefers screening by measurement) · **Lean** —
- **Example.** W (`K = 5`, `R = 2`) excludes 7 pairs, P (`D₀ = 3`) 3, M member 11; they removed 17–19 of 72 synthetic and 2–9 of 42 periodic image events; `T` removed 51 and 15; no marked read lost.
- **Evidence.** `docs/contributing/results/2026-12-05-key-false-passes.md`.
- **Preconditions.** dictionary and selections fixed on tuning images of the same generator kinds; real images and `H` not evaluated. **Revisit if:** real photographs or `H` are evaluated.
- **Adoption reason.** pending: screening by measurement is preferred (point 8); rules W, P, M cover only kinds seen in tuning.

### F-100 Excluding at issue and rejecting at detection protect against different events
- **Statement.** Exclusion at issue prevents a marked image of an issued ID from being read as another ID, but not passes on unmarked images (the detector still accepts all packets); rejection at detection removes passes of the rejected words, whatever their cause, and costs the reads of issued IDs in the set unless they are also excluded.
- **Status** proved · **Adoption** n/a · **Lean** —
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-05-shift-codes.md` §4.
- **Preconditions.** n/a. **Revisit if:** n/a.
- **Adoption reason.** n/a.

## 8. Measurement methods and evidence

### F-101 The p-value is valid under the fair-coin model
- **Statement.** With `H` decodable hypotheses: on a pass `p = Σ N_t · 2^(−r)`; otherwise that plus `H · P(B(r, 1/2) ≤ w_min)`. By the union bound it holds however the hypotheses depend on each other; it does not use `Z_min`.
- **Status** proved under the fair-coin model · **Adoption** not adopted as a decision rule (library and harness option `--p-value`; decisions unchanged) · **Lean** planned: general
- **Example.** A pass at `M` reports 1.55 · 10⁻⁵.
- **Evidence.** `docs/reference/specification.md` §6 "p-value".
- **Preconditions.** fair-coin model; union bound over decodable hypotheses. **Revisit if:** n/a.
- **Adoption reason.** not adopted as a decision rule: an option (`--p-value`); decisions unchanged.

### F-102 Zero-event trials and the `3 / n` rule
- **Statement.** With `k = 0` events in `n` independent trials the one-sided upper bound is `1 − δ^(1/n) ≤ ln(1/δ) / n`; to show `p ≤ U` needs `n ≥ ln(1/δ) / U`, and about `χ²_{2(k+1), 1−δ} / (2U)` with `k` events.
- **Status** proved for independent Bernoulli trials · **Adoption** the decision list of 2026-12-05 (point 7: 95 %, split equally) · **Lean** planned: general
- **Example.** 95 %: `2.996 / n`; 4.74 / `U` with one event; `ε = 10⁻⁶` needs 3.0 · 10⁶ trials without an event.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.5.
- **Preconditions.** independent Bernoulli trials. **Revisit if:** n/a.
- **Adoption reason.** decision of 2026-12-05 (point 7): 95 %, split equally.

### F-103 The image is a valid unit when conditions are dependent
- **Statement.** The indicator of an event in one condition is at most the indicator of an event in any condition of the image, so a bound per image bounds the rate per trial without independence between conditions; per read trial divide by the read rate.
- **Status** proved · **Adoption** the decision list of 2026-12-05 (point 6: count by image) · **Lean** planned: general
- **Example.** Up to 15 times more trials; `U = 10⁻³` per read trial by image needs at least 2,996 images (3,464 at a read rate of 0.865).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.5.
- **Preconditions.** clusters (images) of dependent conditions. **Revisit if:** n/a.
- **Adoption reason.** decision of 2026-12-05 (point 6): records show conditions of one image are not independent.

### F-104 The margin of a relaxation follows from `ε`
- **Statement.** A relaxation that issues an extra share `s` of IDs and may add `ε_Δ` to the budget needs the added IDs' rate at most `U = ε_Δ / s`.
- **Status** proved · **Adoption** n/a · **Lean** —
- **Example.** `s = 4.6 · 10⁻³`: `U = 10⁻³` corresponds to `ε_Δ = 4.6 · 10⁻⁶`; `ε_Δ = 10⁻⁶` gives `U = 2.2 · 10⁻⁴`.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.5.
- **Preconditions.** a relaxation adding a share `s` of IDs. **Revisit if:** n/a.
- **Adoption reason.** n/a.

### F-105 Splitting the budget to minimize the trials
- **Statement.** If measured term `i` applies to a share `s_i` of trials and must be shown at most `U_i` with no event, minimizing `Σ n_i` under `Σ s_i U_i ≤ ε` gives `U_i ∝ 1 / √s_i` and `Σ n_i = ln(1/δ') (Σ_i √s_i)² / ε`; several claims at `1 − δ_i` hold together at `1 − Σ δ_i`.
- **Status** proved (Lagrange; union bound) · **Adoption** the decision list of 2026-12-05 (point 2) · **Lean** planned: general
- **Example.** —
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §3.5.
- **Preconditions.** zero-event evidence per term; union over claims. **Revisit if:** n/a.
- **Adoption reason.** decision of 2026-12-05 (point 2): computed, not chosen.

### F-106 A preference between speed and accuracy never relaxes the proven terms
- **Statement.** With the proven `ε` terms as hard constraints and the other axes weighted or ranked, every output of the optimizer lies in the feasible set, whatever the weights; for one option with relative read gain `g` and time factor `f`, a weight `w` per doubling of time takes it iff `g / log₂ f > w`.
- **Status** proved · **Adoption** the decision list of 2026-12-05 (point 11: a numeric model with an open set of axes, not named presets); not built · **Lean** planned: general
- **Example.** Homography from windows: `g / log₂ f` 0.15–0.17 (synthetic keystones), 0.06–0.07 (real).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §5, §6.
- **Preconditions.** proven `ε` terms as hard constraints; gains and times from single records. **Revisit if:** the optimizer is built (after points 1–6).
- **Adoption reason.** decision of 2026-12-05 (point 11): a numeric model with an open set of axes, not named presets; not built.

## 9. Synchronization and lattice studies

Studies of level `H`'s lattice estimate and of the scale and orientation searches. Unless stated, the comparison is with level `H` as it was just before the change, trial by trial, and a change was taken into `H` only if it lost no previously-read trial.

| ID | In short | Status | Adoption | Revisit if |
|---|---|---|---|---|
| F-108 | Lattice synchronization from the autocorrelation | measured | adopted (`H`) | n/a |
| F-109 | Whitening and a score floor for periodic content | measured | adopted (`H`) | n/a |
| F-110 | Other countermeasures for periodic content | measured, partly not run | not adopted | n/a |
| F-111 | Homography from 3 × 3 windows | measured | adopted (`H`) | n/a |
| F-112 | Skipping a homography near a searched map | measured | not adopted | exposure on periodic content matters more than 9 reads |
| F-113 | Scale range 0.45–1.25 with four rules | measured | adopted (`H`) | n/a |
| F-114 | Variants of the wider range that lost reads | measured | not adopted | n/a |
| F-115 | One place kept for the default range | measured | adopted (`H`) | n/a |
| F-116 | Peak voting with the harmonic order | measured | adopted (`H`) | n/a |
| F-117 | Harmonic order alone | measured | not adopted alone | n/a |
| F-118 | Peak voting inside the windows | measured | not adopted | opt-in options may lose reads |
| F-119 | A third estimated map, `K = 3` | measured bound only | not built | `ε ≥ 7.7 · 10⁻⁵` |
| F-120 | Scale search under `H`, 3 factors | measured | option, superseded | n/a |
| F-121 | Two-stage scale reader at `H` and `M` | measured | not adopted (option) | `ε ≥ 1.9 · 10⁻⁴` at `H` |
| F-122 | Orientation search, 8 turns and mirrors | measured, counted | not in any level | turned images expected |
| F-123 | What `H` still misses under rotation and scale | measured | pending | budget for a 45° place |
| F-159 | A second reading of reduced images with an 8 × 8 window | measured | adopted (`H`) | photographs not used to choose it lose a read |

### F-108 Lattice synchronization from the autocorrelation
- **Statement.** Estimating the 2 × 2 linear map from the autocorrelation peaks of the `wiener`-filtered plane and searching the plane resampled under at most `K = 2` estimated maps reads rotations and aspect changes that no hypothesis read before, without false positives in the runs; it fails on textile (periodic) images.
- **Status** measured (40 real, 100 synthetic images; 960 real and 2,400 synthetic unmarked trials per configuration) · **Adoption** adopted (level `H`, 2026-12-01)
- **Example.** Real, `A = 4`: rotations of ±1° to ±10° 31–37 of 40 (without: 0–4); aspect 1.1: 37 of 40; synthetic 100 of 100 in every rotation and aspect cell; 1.9 and 2.4 maps per unmarked trial (exposure at most 3 times). Keystone 4 %: 28 of 40 (affine only).
- **Evidence.** `docs/contributing/results/2026-12-01-sync.md`, "Result in short".
- **Preconditions.** `c = 4`, luma, `wiener`, 512 × 512; rotations below 45° and no mirror (the basis choice assumes it); scale range 0.8–1.25 at the time. **Revisit if:** n/a (superseded in detail by F-109 to F-116).
- **Adoption reason.** adopted: reads rotations and aspect changes; maps are key-free, so the bound grows only by the number of maps (F-042); no read lost on the controls.

### F-109 Whitening and a score floor for periodic content
- **Statement.** On periodic images the image's own autocorrelation peaks were 30 to 60 times the tile's; replacing each spectrum bin by its ratio to the surrounding ring (minus 3, clamped to [0, 20]) and dropping maps scoring below 0.015 finds the tile's map far more often and lowers the maps searched per unmarked trial.
- **Status** measured (48 periodic textures, 1,056 distorted trials; 40 real images) · **Adoption** adopted (level `H`, 2026-12-01)
- **Example.** Periodic: map found 154 → 966, read 168 → 754 of 1,056; real textiles: found 42 → 63, read 31 → 53 of 90; all real geometric 852 → 873 of 960; synthetic 2,387 → 2,386 of 2,400 (one fewer).
- **Evidence.** `docs/contributing/results/2026-12-01-sync-periodic.md`, "Result in short", "Countermeasures tried".
- **Preconditions.** Level `H` of 2026-12-01; the floor chosen on the real and periodic runs and checked on synthetic images. **Revisit if:** n/a.
- **Adoption reason.** adopted: large gain on periodic content, fewer maps searched per unmarked trial (lower expected exposure), no added hypotheses; one synthetic read lost was accepted at the time (before the rule "no read lost" was applied strictly).

### F-110 Other countermeasures for periodic content
- **Statement.** More candidates (`K > 2`), a keyed ranking of candidates, a narrower scale range and two other whitening variants do not beat F-109.
- **Status** measured (box-mean whitening, other whitening parameters, the rank of the true map); conjectured (keyed ranking and narrower range were not run) · **Adoption** not adopted
- **Example.** The true map was among all refined maps in at most 167 of 1,056 trials (154 kept); box-mean whitening 1 found / 69 read; ring whitening minus 2, clamp 50: 961 / 748 against 966 / 754.
- **Evidence.** `docs/contributing/results/2026-12-01-sync-periodic.md`, "Countermeasures tried".
- **Preconditions.** Level `H` before whitening; periodic set of 48 textures. **Revisit if:** n/a.
- **Adoption reason.** not adopted: more candidates could not help (the true map was missing); a keyed ranking makes every map it looks at a searched hypothesis (F-042), so it is a larger `K` at the same exposure.

### F-111 Homography from 3 × 3 windows
- **Statement.** Fitting a homography to lattice estimates from a 3 × 3 grid of windows and searching under it as one more map reads perspective the affine estimate misses, loses no read, and costs one map (4,096 instead of 3,072 hypotheses) and 3 to 3.6 times the time.
- **Status** measured (100 synthetic, 48 periodic, 40 real images; 10,340 unmarked trials) · **Adoption** adopted (level `H`, 2026-12-01)
- **Example.** Keystones 2–12 %: 1,248 → 1,594 of 1,600 synthetic, 314 → 502 of 768 periodic, 479 → 535 of 640 real; bound 4.6 → 6.2 · 10⁻⁵; median about 1.0 s against 0.28 s per 512-pixel trial (4 in parallel).
- **Evidence.** `docs/contributing/results/2026-12-01-perspective.md`, summary and "Level `H` includes the windows".
- **Preconditions.** Level `H` is the level chosen for robustness, not speed. **Revisit if:** a use needs `H` at a much lower time (5.4 of the error-budget note lists `H` without windows at about 0.28 s).
- **Adoption reason.** adopted: reads more and loses nothing; bound +1/3; time accepted for `H`. In the speed–accuracy rate of F-106 it passes `w = 0.1` on synthetic and periodic keystones and fails it on real ones (0.06–0.07).

### F-112 Skipping a homography near a searched map
- **Statement.** Skipping the homography when it lies within a quarter chip of the identity or an estimated map at the image corners lowers the maps per unmarked periodic trial but loses reads where only the homography read.
- **Status** measured (periodic standard and geometric sets) · **Adoption** not adopted (2026-12-01)
- **Example.** Maps per unmarked periodic trial 3.018 → 2.674 (standard), 2.898 → 2.720 (geometric); 9 fewer periodic geometric reads (852 against 861) and 1 fewer standard.
- **Evidence.** `docs/contributing/results/2026-12-01-perspective.md`, "Considered and not adopted".
- **Preconditions.** Periodic textures, `H` of 2026-12-01. **Revisit if:** expected exposure on periodic content is to be lowered at a small cost in reads.
- **Adoption reason.** not adopted: lost reads; saves 6–11 % of expected exposure on periodic images and nothing on the 4,096-hypothesis bound.

### F-113 Scale range 0.45–1.25 with four rules
- **Statement.** Widening the lattice estimate's scale range from 0.8 to 0.45, with four rules (keep the densest lattice explaining the same peaks; one lattice takes one place; choose peaks apart above and below 0.8; fit the homography from the old range first), reads unknown-size downscales by default at the same hypotheses and bound.
- **Status** measured (all condition sets of `H`, 11,855 previously-read trials) · **Adoption** adopted (level `H`, 2026-12-02)
- **Example.** Downscales with and without JPEG 75: 921 of 1,000 synthetic, 360 of 400 real, 186 of 200 and 384 of 400 at 1080 × 2400, against 200, 80, 40 and 80 before; 1 previously-read trial lost, 2,203 gained; median 915 → 1,035 ms per untransformed 512 × 512 trial (one thread).
- **Evidence.** `docs/contributing/results/2026-12-02-scale-default.md`, "The candidates", "Decision".
- **Preconditions.** Level `H` (has synchronization); `L`'s chips do not survive resampling and `M` has no synchronization. **Revisit if:** n/a.
- **Adoption reason.** adopted: reads the downscales the scale search read, without extra factors, so the bound and the guarantee of the level are unchanged; the one loss was recovered by F-115. Since 2026-12-31 the fourth rule has an exception for images that look reduced (`docs/contributing/results/2026-12-31-downscaled-perspective.md`).

### F-114 Variants of the wider range that lost reads
- **Statement.** Three variants of F-113 lost previously-read trials: dropping nearby estimates of one basis, choosing peaks without separating the ranges, and taking the windows' reference from the wide range.
- **Status** measured · **Adoption** not adopted (the third variant adopted under two conditions, 2026-12-31)
- **Example.** Dropping nearby estimates lost 3 real keystone reads; without separated peaks both ±3° rotations of one real image and a textile keystone were lost; a wide-range window reference lost a dark image's 4 % keystone.
- **Evidence.** `docs/contributing/results/2026-12-02-scale-default.md`, "The candidates", (b) rules 2–4.
- **Preconditions.** Level `H` of 2026-12-02. **Revisit if:** n/a.
- **Adoption reason.** not adopted: each lost reads that the rule of F-113 keeps. The third variant was adopted on 2026-12-31 under two conditions only, that the image looks reduced and that the fit is at a scale below 0.8 (`docs/contributing/results/2026-12-31-downscaled-perspective.md`).

### F-115 One place kept for the default range
- **Statement.** When every chosen map lies outside the range 0.8–1.25, giving one of the `K` places to the best map of that range brings back the read the wider range lost, loses none, and keeps the hypotheses and the bound.
- **Status** measured (15,820 marked and 13,860 unmarked trials) · **Adoption** adopted (level `H`, 2026-12-02)
- **Example.** 14,057 → 14,059 reads: 0 lost, 2 gained; every unmarked decision the same.
- **Evidence.** `docs/contributing/results/2026-12-02-scale-default-periodic.md`.
- **Preconditions.** Level `H` with a range below 0.8. **Revisit if:** n/a. A third place (`K = 3`) was considered and not tried (F-119).
- **Adoption reason.** adopted: recovers the loss at no cost in hypotheses.

### F-116 Peak voting with the harmonic order
- **Statement.** Adding lattices that most autocorrelation peaks vote for, and ordering the maps that pass the floors by how many of the tile's harmonics carry power, with voting kept out of the windows, reads more periodic and textile images and loses nothing.
- **Status** measured (15,820 marked and 13,860 unmarked trials; tuning on separate images) · **Adoption** adopted (level `H`, 2026-12-03)
- **Example.** 14,059 → 14,086 reads, 0 lost, 27 gained; maps per unmarked trial 2.02 → 2.06; time −2 % to +3 %.
- **Evidence.** `docs/contributing/results/2026-12-03-lattice-scoring.md`, "Decision".
- **Preconditions.** Level `H` of 2026-12-02; the harmonic measure only orders maps and is never added to the score (the spectrum and the autocorrelation carry the same information, F-075). **Revisit if:** n/a.
- **Adoption reason.** adopted: no read lost, same bound, exposure +2 %; the two mechanisms need each other (F-117, F-118).

### F-117 Harmonic order alone
- **Statement.** The harmonic order without voting has almost nothing to reorder: the tile's map is usually missing from the candidates, not misranked.
- **Status** measured · **Adoption** not adopted alone (taken only with voting, F-116)
- **Example.** 14,060 reads (+1, 0 lost); where the true map was refined its coverage exceeded the best other map's in 947 of 954 tuning trials.
- **Evidence.** `docs/contributing/results/2026-12-03-lattice-scoring.md`, "Choosing on separate images", "Each mechanism".
- **Preconditions.** As F-116. **Revisit if:** n/a.
- **Adoption reason.** not adopted alone: +1 read; useful only to put content lattices brought in by voting behind the tile's.

### F-118 Peak voting inside the windows
- **Statement.** Voting also in the 9 windows of the homography reads more keystones but loses reads where the homography fit is no longer accepted.
- **Status** measured · **Adoption** not adopted (2026-12-03)
- **Example.** Voting alone, also in the windows: 14,099 reads, 44 gained, 4 lost (13 more net than the adopted 14,086); 979 against 939 ms (+4 %, synthetic, one thread); in one lost trial the hypotheses fell to 3,072.
- **Evidence.** `docs/contributing/results/2026-12-03-lattice-scoring.md`; `docs/contributing/results/2026-12-05-error-budget.md` §5.1.
- **Preconditions.** The rule that a level loses no previously-read trial. **Revisit if:** opt-in options for the accuracy end may lose reads when the net gain and the losses are reported (F-149), or window maps can be made to agree without losing a fit.
- **Adoption reason.** not adopted: lost 4 reads; not for its time.

### F-119 A third estimated map, `K = 3`
- **Statement.** Keeping three estimated maps adds `64c²` hypotheses; on the periodic diagnosis before whitening it could have added at most 13 trials.
- **Status** measured (upper bound from the rank of the true map); the read gain itself not measured · **Adoption** not built
- **Example.** 5,120 hypotheses at `H`; 7.7 · 10⁻⁵ at `t = 1`, 1.2 · 10⁻⁶ at `t = 0`; true map among all refined maps in 167 of 1,056 periodic trials against 154 kept.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §5.1; `docs/contributing/results/2026-12-01-sync-periodic.md`.
- **Preconditions.** The bound of 13 was taken before whitening; after F-109 and F-116 the gain is not known. **Revisit if:** a use accepts 7.7 · 10⁻⁵ per image and a measurement shows a gain.
- **Adoption reason.** not built: no measured gain; exceeds `ε = 10⁻⁶` at `t = 0` (1.2 · 10⁻⁶).

### F-120 Scale search under `H`, 3 factors
- **Statement.** Running `H`'s whole search at 3 scale factors (1, 0.64, 0.4096; the synchronization covers the rest) reads 75 % and 50 % downscales without the original size, at 3 times the hypotheses and about 7 times the time.
- **Status** measured (100 synthetic, 40 real images; 840 unmarked trials of `H` and `L`) · **Adoption** option, not in a level (2026-12-01); superseded for `H` by F-113
- **Example.** Synthetic 99 and 100 of 100, real 39 and 39 of 40; bound 1.9 · 10⁻⁴ (step 0.2: 3.1 · 10⁻⁴); 6.7 s against 0.96 s per untransformed 512 × 512 trial (4 in parallel).
- **Evidence.** `docs/contributing/results/2026-12-01-scale-levels.md`, "Read rates", "Cost", "Decision".
- **Preconditions.** `H` of 2026-12-01 (scale range 0.8–1.25). **Revisit if:** n/a (the wider range reads the same downscales without the factors).
- **Adoption reason.** not adopted into the level: raises the bound and the time of every image; F-113 does the same at no cost in hypotheses.

### F-121 Two-stage scale reader at `H` and `M`
- **Statement.** Running the level, then the scale search only when nothing passed, reads about as many downscales as the full search but makes every unread image (unmarked ones included) pay both stages' bounds and time.
- **Status** measured (downscale sets at 512 × 512 and 1080 × 2400; 1,000 unmarked synthetic trials at `M`) · **Adoption** not adopted in a level (2026-12-02); an option (`--scale-fallback`); allowed opt-in with the summed bound (point 15)
- **Example.** `H`: real downscales 371 against 360 of 400, synthetic 920 against 921 of 1,000; 1.9 · 10⁻⁴ per unread image; unmarked trials 3,522 against 194 ms (one thread, 18 times), 11,488 against 2,342 ms at 1080 × 2400; one marked `unknown`. `M`: 99–100 % synthetic and 33–36 of 40 real without JPEG, almost none after JPEG; 1.1 · 10⁻³; 3 of 1,000 unmarked trials detected; about 2.0 s per unread trial.
- **Evidence.** `docs/contributing/results/2026-12-02-scale-default.md`, "Cost", "Decision"; `docs/contributing/results/2026-12-05-error-budget.md` §5.1, §5.4.
- **Preconditions.** `H` with the wide range of F-113 as first stage. **Revisit if:** a use accepts `ε ≥ 1.9 · 10⁻⁴` for unread images and time on unread images (the "evidence at 10⁻³" example of §5.4 takes it).
- **Adoption reason.** not adopted: +11 of 400 real reads at `H` for 3 times the bound on every unread image and 18 times their time (`g / log₂ f` 0.007); `M`'s version too costly in false positives.

### F-122 Orientation search, 8 turns and mirrors
- **Statement.** Searching the 8 turns and mirrors of the square tile reads turned and mirrored images as often as untransformed ones; each orientation is a permutation of sums already taken, so it multiplies the hypotheses by 8 but adds little time.
- **Status** measured (20 real images, 40 trials per cell, `L` and `M`, research tool only); counted (hypotheses) · **Adoption** not in any level (no level was asked to read turned images; no library option)
- **Example.** `L` 512 hypotheses, 1.2 · 10⁻⁷, 19.2 against 19 ms (+1 %); `M` 8,192, 1.2 · 10⁻⁴ (`t = 0`: 1.9 · 10⁻⁶), 23.9 against 19.5 ms (+23 %); `H` (not built) 32,768, 5.0 · 10⁻⁴ (`t = 0`: 7.6 · 10⁻⁶). Without it nothing turned is read.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` A; `docs/contributing/results/2026-12-05-error-budget.md` §5.1.
- **Preconditions.** Square tile; one thread, 512 × 512. **Revisit if:** turned or mirrored images are expected. At `L` it fits `ε = 10⁻⁶`; at `M` and `H` it needs `ε ≥ 1.2 · 10⁻⁴` and `5.0 · 10⁻⁴`, or a key-free orientation stage (F-143).
- **Adoption reason.** not adopted: not asked of any level (open point "whether readers should search turns and mirrors at all"); at `M` and `H` it exceeds `ε = 10⁻⁶`.

### F-123 What `H` still misses under rotation and scale
- **Statement.** Under rotations of ±15° to ±30° and scales of 50 to 120 %, `H` already finds the tile's map; what it does not read is a rotation by exactly 45° (the square lattice is ambiguous by 90°), a scale above its range (140 %), a sublattice that outscores the tile under combined rotation and scale, and periodic textures whose bits are spoiled.
- **Status** measured (7,140 marked trials) · **Adoption** pending (no remedy chosen)
- **Example.** Map found in 879 of 880 synthetic large-rotation-and-scale trials, 876 read; 60 % scale turned by −20° lost to an index-4 sublattice.
- **Evidence.** `docs/contributing/results/2026-12-04-logpolar-candidates.md`, summary and "Recommendation".
- **Preconditions.** `H` of 2026-12-03; range 0.45–1.25. **Revisit if:** the budget allows another place or `64c²` more hypotheses for the second basis near 45°, or the range is widened above 1.25 (not tried).
- **Adoption reason.** pending: each remedy is a decision about the budget, not about candidates.

### F-159 A second reading of reduced images with an 8 × 8 window
- **Statement.** Under every map that scales by less than 0.8, reading the same plane again after the prefilter of chip size 1, without correction, and pooling both readings reads more reduced images and adds at most 3,072 hypotheses of one syndrome each. Putting the small window in place of the large one loses reads, since it does not have the property of F-069.
- **Status** measured (100 synthetic, 40 real and 96 periodic images; 10,032 marked and 17,232 unmarked trials) · **Adoption** adopted (level `H`, 2027-01-02)
- **Example.** Reduced and tilted images: 2,660 → 3,405 of 4,914, none lost; bound 6.20 → 6.27 · 10⁻⁵. With one corrected bit in the second reading: 763 instead of 568 more reads on the real and periodic sets, and a bound of 10.85 · 10⁻⁵. In place of the first reading: 121 of 5,464 reads lost.
- **Evidence.** `docs/contributing/results/2027-01-02-second-reading.md`.
- **Preconditions.** `c = 4`, `wiener`, the maps of F-111 and F-113. Chosen on the 40 real images; no other photograph was measured. **Revisit if:** a photograph outside those loses a read, or a use accepts a bound of 10.85 · 10⁻⁵ for the corrected form.
- **Adoption reason.** adopted: it lost no read and raises the bound by 1 %; the corrected form reads more but raises it by 75 %.

## 10. Embedding, reading and channel studies

Studies of what is embedded (chip size, channel, amplitude, masks) and of how a hypothesis is read (prefilter, radius, thresholds). Early studies used the plain packet and the earlier default; their numbers describe that stage.

| ID | In short | Status | Adoption | Revisit if |
|---|---|---|---|---|
| F-124 | First synthetic baseline, plain packet | measured | superseded | n/a |
| F-125 | Real images: large chips do not carry over; `c = 2` luma best for JPEG | measured | not adopted (`c = 4` chosen) | a JPEG-first level on real images |
| F-126 | `wiener` loses small luma chips' JPEG reads | measured | accepted cost | a level with `c = 1` luma |
| F-127 | Texture masking at equal mean SSIM | measured | not adopted | a detector without `wiener` |
| F-128 | Masks read with `highpass` | measured | not adopted (removed) | periodic content, no inverse-variance weighting |
| F-129 | Blue-only at `M` and `H` loses JPEG 4:2:0 | measured | supports luma (adopted) | n/a |
| F-130 | Radius `t = 2` | measured | not adopted | a small first stage, or `ε ≥ 5 · 10⁻⁴` |
| F-131 | A `Z_min` threshold `τ` against correction | measured | not adopted | n/a |
| F-132 | Default changed from the plain packet to `L` | measured | adopted | n/a |
| F-133 | GPU embedding equals the CPU | measured | n/a | n/a |
| F-134 | Combining hypotheses (R5) | conjectured | not built | n/a |

### F-124 First synthetic baseline, plain packet
- **Statement.** With one pixel per chip in blue and the plain packet, the mark reads untransformed and cropped images and nothing after any resize or JPEG.
- **Status** measured (100 synthetic images, 1,500 unmarked and 4,500 marked trials) · **Adoption** superseded by the levels
- **Example.** Untransformed 72 % (`A = 1`), 99 % (`A = 2`), 100 % (`A = 4`); crop to 50 %: 83 % and 98 % at `A = 2`, 4; every resize and JPEG 0 %.
- **Evidence.** `docs/contributing/results/2026-11-30-synthetic.md`.
- **Preconditions.** Plain packet, no prefilter, `c = 1` blue, synthetic images only. **Revisit if:** n/a.
- **Adoption reason.** superseded: it led to the chip-size, channel, prefilter and scale studies (F-082, F-079).

### F-125 Real images: large chips do not carry over; `c = 2` luma best for JPEG
- **Statement.** On 40 real images, without a prefilter, the configurations best on synthetic images lose most: large chips read little even untransformed, and `c = 2` with luma reads JPEG best but not resizes.
- **Status** measured (40 real images, 15,120 marked trials) · **Adoption** not adopted (`M`, `H` use `c = 4` luma with `wiener`)
- **Example.** Luma, `A = 4`, untransformed: 95 % (`c = 2`), 50 % (`c = 4`), 2.5 % (`c = 8`); JPEG 75 4:2:0: 82.5 % at `c = 2`; assisted 75 % resize at `c = 2`: 15 %.
- **Evidence.** `docs/contributing/results/2026-11-30-real-images.md`, "Result in short".
- **Preconditions.** Plain packet and no prefilter (with `wiener`, `c = 4` luma reads 40 of 40 untransformed, F-082); 40 hand-chosen images. **Revisit if:** a level aimed at JPEG on real images without resizes is wanted (`c = 2` with `wiener`: see source).
- **Adoption reason.** not adopted: with `wiener`, `c = 4` luma reads JPEG and restored resizes on real images, and synchronization needs larger chips.

### F-126 `wiener` loses small luma chips' JPEG reads
- **Statement.** The `wiener` prefilter gives textured areas less weight, so it loses part of what single-pixel luma chips kept under JPEG through texture (F-083).
- **Status** measured (40 real images) · **Adoption** accepted cost (`wiener` is in every level; no level uses `c = 1` luma)
- **Example.** Real, `c = 1`, luma, `A = 4`: JPEG 95 reads 34 of 40 with `wiener` (40 without), JPEG 85 1 (12).
- **Evidence.** `docs/contributing/results/2026-11-30-detector-prefilter.md`, "Result in short", "Where the prefilter reads less".
- **Preconditions.** `c = 1` luma, plain packet. **Revisit if:** a level with `c = 1` luma under JPEG is considered.
- **Adoption reason.** accepted: `wiener` raised the default's untransformed reads from 15 to 39 of 40; the loss is in a configuration no level uses.

### F-127 Texture masking at equal mean SSIM
- **Statement.** An amplitude that grows with local texture reads more at equal SSIM without a prefilter and with `highpass`, and less with `wiener`, which relies on the flat areas masking empties; with `c = 4` luma it does not help.
- **Status** measured (40 real, 100 synthetic images) · **Adoption** not adopted
- **Example.** Real, `c = 1` blue, SSIM of uniform `A = 1`, 15 conditions: masked 57 / 94 / 40 detections (none / `highpass` / `wiener`) against uniform 30 / 76 / 113; luma masked with `highpass` 219 against uniform with `wiener` 133; `c = 4` luma 408 against 428; PSNR 4.4 dB lower (blue).
- **Evidence.** `docs/contributing/results/2026-11-30-texture-masking.md`, "Result in short".
- **Preconditions.** Plain packet; whole-level rounding; equal mean SSIM over the set; SSIM only. **Revisit if:** a detector without inverse-variance weighting is used, or JPEG at `c = 1` luma matters (masked with `highpass` read 34 of 40 at JPEG 95 4:2:0 against 10).
- **Adoption reason.** not adopted: under `wiener`, the prefilter every level uses, the uniform embedding reads most.

### F-128 Masks read with `highpass`
- **Statement.** At equal SSIM image by image, strong variance and edge masks read more than the uniform embedding when both are read with `highpass`, but still less than the uniform embedding read with `wiener`, except on periodic textures at `M`.
- **Status** measured (7 real, 100 synthetic, 100 periodic images) · **Adoption** not adopted (options removed 2026-12-04)
- **Example.** Real `M`: 59 and 60 against 43 (`highpass`), against 87 for uniform with `wiener`; periodic `M`: 948 against 936 (+12 of 1,500).
- **Evidence.** `docs/contributing/results/2026-12-04-adaptive-masks.md`, "The detector's prefilter", "Recommendation".
- **Preconditions.** Levels `L`, `M` with the parity packet; SSIM as the only visibility measure; 7 real images. **Revisit if:** content is mostly periodic textures, or the detector stops weighting by the inverse local variance. A mask matched to `wiener` would put amplitude toward flat areas (argued, not measured).
- **Adoption reason.** not adopted: the pair reads less than uniform with `wiener` on real and synthetic images; gains come from single images.

### F-129 Blue-only at `M` and `H` loses JPEG 4:2:0
- **Statement.** At the SSIM budget of the levels' luma embedding, blue-only keeps a larger untransformed margin but loses most reads under JPEG with 4:2:0.
- **Status** measured (synthetic, periodic, real; colour-weights runs) · **Adoption** supports the levels' luma (adopted)
- **Example.** JPEG 4:2:0: blue-only 248 against luma 780 (`M`), 180 against 384 (`H`).
- **Evidence.** `docs/contributing/results/2026-12-04-colour-weights.md`, "Result in short", "Recommendation".
- **Preconditions.** `c = 4`, the levels' detector. **Revisit if:** n/a.
- **Adoption reason.** confirms luma for `M` and `H` (F-072).

### F-130 Radius `t = 2`
- **Statement.** Correcting 2 bits reads more where cells are near the edge, but multiplies the pass rate per hypothesis by 2,081 against no correction; under a wide search it gives false positives and wrong IDs at about the fair-coin rate.
- **Status** measured (real `c = 4` luma `wiener`, 45 cells; scale search 300 unmarked trials) · **Adoption** not adopted (in no level)
- **Example.** Real: 1,335 against 1,275 (`t = 1`), 1 marked `unknown`; scale search: 7 of 300 unmarked trials detected and 5 wrong IDs (fair-coin estimate 10.4); `M` at `t = 2`: 5.0 · 10⁻⁴ per image.
- **Evidence.** `docs/contributing/results/2026-12-01-ecc-sync.md`; `docs/contributing/results/2026-12-05-error-budget.md` §5.1; `docs/contributing/results/2026-12-05-prestage-detection.md` §3.3.
- **Preconditions.** Search of `M` (1,024 hypotheses) or larger. **Revisit if:** a key-free first stage leaves few hypotheses (at one hypothesis 4.8 · 10⁻⁷ per image, F-143), or a use accepts `ε ≥ 5 · 10⁻⁴`.
- **Adoption reason.** not adopted: +60 of 1,800 real cells for 32 times `t = 1`'s exposure; not usable with the scale search.

### F-131 A `Z_min` threshold `τ` against correction
- **Statement.** Every unmarked pass with 3 corrected bits had `Z_min` below 0.12, so a fixed `τ = 0.5` would remove them, but it also removes most of correction's gain.
- **Status** measured · **Adoption** not adopted (the default `τ = 0` stays)
- **Example.** Real `c = 4`, parity with up to 2 bits: 1,172 reads at `τ = 0.5` against 1,161 for the plain check without correction.
- **Evidence.** `docs/contributing/results/2026-12-01-ecc-sync.md`, "Result in short".
- **Preconditions.** Real images, `c = 4`. **Revisit if:** n/a.
- **Adoption reason.** not adopted: it does not make correction free (see also F-088).

### F-132 Default changed from the plain packet to `L`
- **Statement.** Level `L` costs what the earlier default cost (same amplitude, chips, channel, hypotheses and bound; PSNR within 0.01 dB) and reads far more untransformed real images, with packets 8 bits apart instead of 4.
- **Status** measured · **Adoption** adopted (2026-12-01)
- **Example.** 39 of 40 untransformed real images against 15; the earlier default is reproduced byte for byte with `--legacy`.
- **Evidence.** `docs/contributing/results/2026-12-01-levels.md`, "Default".
- **Preconditions.** Images marked with the plain packet are not read by the new default. **Revisit if:** n/a.
- **Adoption reason.** adopted: same cost, more reads, larger distance; a detector that also accepts the plain packet would double `L`'s bound.

### F-133 GPU embedding equals the CPU
- **Statement.** The embedding shaders give the same bytes as the CPU embedding on the tested driver, and the comparison detects deliberately broken shaders.
- **Status** measured (2,460 cases, 107,648,240 bytes, 0 mismatched; masked shader 2,424 cases, 85,030,176 bytes) · **Adoption** n/a
- **Example.** One FNV-1a 64 hash for all GPU and all CPU outputs; two broken copies fail on 1,667 and 1,076 cases.
- **Evidence.** `docs/contributing/results/2026-11-30-gpu-embedding-lavapipe.md`; `docs/contributing/results/2026-11-30-texture-masking.md`; `docs/contributing/results/2026-12-06-generated-embedding-lavapipe.md` (the uniform embedding through generated functions: four sets, 0 mismatched).
- **Preconditions.** lavapipe (a software Vulkan driver), the fixed case set; the detector is not ported. **Revisit if:** another driver or hardware is used.
- **Adoption reason.** n/a (a check, not an option).

### F-134 Combining hypotheses (R5)
- **Statement.** Summing the evidence of hypotheses that read the same pixels adds little independent evidence, and adding off-phase hypotheses under one packet is wrong (they read the model word, not the packet).
- **Status** conjectured (qualitative derivation; no record measures the gain) · **Adoption** not built
- **Example.** 6 to 9 passing hypotheses per trial in the recorded events, all neighbouring sub-chip offsets and maps.
- **Evidence.** `docs/contributing/results/2026-12-05-likelihood-reading.md` §2.2.
- **Preconditions.** Correlated neighbouring hypotheses. **Revisit if:** n/a.
- **Adoption reason.** not built: expected gain small.

## 11. Performance trade-offs

Options that read more marks than a level does by default, and what they cost. Times compare within a row, not across rows (different records, loads and thread counts). `B` is per image at `t = 1`. Source: `docs/contributing/results/2026-12-05-error-budget.md` §5.1 unless stated.

| Option | Gain in reads | Cost | `B` | State | Entry |
|---|---|---|---|---|---|
| Scale search at `M`, 70 factors | 75 %, 50 % downscales: 100 and 99 of 100 synthetic, 36 and 33 of 40 real | about 80 times the time; fails at 1080 × 2400 | 1.1 · 10⁻³ | option | F-079 |
| Two-stage scale reader at `M` | downscales without JPEG | about 2.0 s per unread trial | 1.1 · 10⁻³ per unread image | option | F-121 |
| Two-stage scale reader at `H` | +11 of 400 real downscales | 18 times on unread images | 1.9 · 10⁻⁴ per unread image | option | F-121 |
| Orientation search (square) | turned and mirrored images | +1 % (`L`), +23 % (`M`) | ×8: `L` 1.2 · 10⁻⁷, `M` 1.2 · 10⁻⁴ | research tool | F-122 |
| Homography from windows | keystones: +346, +188, +56 | 3–3.6 times | 4.6 → 6.2 · 10⁻⁵ | in `H` | F-111 |
| Log-polar candidates | +9 net of 7,140 | +4–7 % | unchanged | removed | F-087 |
| Peak voting in the windows | 13 more net, 4 lost | +4 % | unchanged | not an option | F-118 |
| Pooled detector (`--any-level`) | reads every level as its own detector | 218–238 → 243–275 ms (`H` before windows) | 6.3 · 10⁻⁵ for every image | option | F-040 |
| Radius `t = 1` instead of 0 | 1,275 against 1,204 real cells | time not measured | `N_t` 1 → 65 | in `M`, `H` | F-012, F-036 |
| Radius `t = 2` | +60 real cells | time not measured | `M` 5.0 · 10⁻⁴ | in no level | F-130 |
| `K = 3` | at most 13 trials (before whitening) | not measured | 7.7 · 10⁻⁵ | not built | F-119 |
| A stronger level at embedding | for example `H` reads rotations and downscales | quality and time | 64, 1,024, 7,168 hypotheses | chosen per use | F-135 |

Options that lower errors or `unknown` at a cost in IDs or reads are in section 12 (F-097, F-099, F-088, F-037). Options refuted or dominated on reads: F-084, F-127, F-086, F-061, F-011, and the `highpass` prefilter (F-128).

### F-135 A stronger level at embedding: quality and time
- **Statement.** The level is chosen when the image is issued; a stronger level reads more conditions at a lower image quality and a longer detection time, and a preference at detection cannot change it.
- **Status** measured (records named) · **Adoption** adopted (levels `L`, `M`, `H`); which level a use takes is chosen per use
- **Example.** PSNR about 53, 42 and 36 dB; time per trial at 512 × 512: `L` one pass 19 ms (one thread), `M` about 0.06 s (4 in parallel), `H` 0.92–1.0 s (2.8–3.2 s at 1080 × 2400); `L` never reads after JPEG or a resize, `M` reads JPEG 50 on most real images, `H` reads rotations, keystones and downscales.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §5.1, §5.3; `docs/reference/specification.md` §16.
- **Preconditions.** Times from different records and loads; detection times of `L` and `M` above 512 × 512 not measured. **Revisit if:** n/a.
- **Adoption reason.** adopted: the levels are the product's quality steps; the trade-off is left to the issuer's use.

### F-136 Under a strict `ε`, accuracy comes from the embedding
- **Statement.** At `ε = 10⁻⁶` the proven term leaves no room for wider searches at `H`: the orientation search, the two-stage reader and `K = 3` each exceed it even at `t = 0`, while options that add no hypothesis (log-polar candidates) would fit; accuracy then comes from the embedding (`H`) and from the evidence trials.
- **Status** proved (derived from counted hypotheses) · **Adoption** pending (an example of the optimizer's inputs; not built)
- **Example.** `H` at `t = 0` with windows 9.5 · 10⁻⁷; orientation search 7.6 · 10⁻⁶, two-stage 2.9 · 10⁻⁶, `K = 3` 1.2 · 10⁻⁶; pooled detector at `t = 0` 9.7 · 10⁻⁷.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §5.4.
- **Preconditions.** `ε = 10⁻⁶`, one format, `a = 1`; read rates at `t = 0` not measured. **Revisit if:** a key-free first stage lowers the hypotheses kept (F-107, F-142, F-143).
- **Adoption reason.** pending: part of the optimizer, which waits for decisions 1–6.

## 12. Formats, shapes and issuing studies

Studies of tile shapes, the number of formats, and second passes on marked images, beyond the mathematical entries of sections 2, 4, 5 and 7.

| ID | In short | Status | Adoption | Revisit if |
|---|---|---|---|---|
| F-137 | Whole-tile prefilter window for long tiles | measured | not adopted | n/a |
| F-138 | 1 × 64 separates but reads too little | counted, measured | rejected for `M`, `H` on 512-pixel images | larger images |
| F-139 | Second passes at `M` at the fair-coin rate | measured | n/a | n/a |
| F-140 | No excess at `H`, at phone size, on real images | measured | n/a | larger runs |
| F-154 | A direct estimate of a rectangular tile lattice at `H` | proved (change of basis); measured | decided 2026-12-05 (not yet built) | a format with a non-square tile |

### F-137 Whole-tile prefilter window for long tiles
- **Statement.** For a rectangular tile, a prefilter window holding whole tiles (`max(w, 8) c × max(h, 8) c`) reads less at `M` the longer the tile than the square `8c × 8c` window.
- **Status** measured (20 real images, 40 trials per cell) · **Adoption** not adopted (the square window is used for long tiles in the research tool)
- **Example.** `M` untransformed 35, 30, 32, 11 (8 × 8, 4 × 16, 16 × 4, 2 × 32) against 35, 34, 33, 28 with the square window; crop 75 % × 50 %: 29, 13, 21, 3.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` A.
- **Preconditions.** Real images at 512 × 512; `c = 4`. **Revisit if:** n/a.
- **Adoption reason.** not adopted: a tall window leaves more of the content's slow changes in the residual.

### F-138 1 × 64 separates but reads too little
- **Statement.** A 1 × 64 tile adds no certain cross-format misread (it is neither equal nor transposed to the other safe shapes), but on 512-pixel images it reads far less at `M`, loses every crop that halves its two tile rows, and cannot be synchronized at `H`.
- **Status** counted (separation); measured (reads, 36,720 cross reads at `L` and `M`, 4,080 at `H`, no detection) · **Adoption** rejected for use at `M` and `H` on 512-pixel images; the 1,024-format set is not recommended
- **Example.** `M` real untransformed 20 of 40 against 35 for 8 × 8; crops at `M` 0 of 40; at `L` it reads the 99.5 % and 75 % resizes in x (32 of 40) that no other shape reads.
- **Evidence.** `docs/contributing/results/2026-12-04-tile-shapes.md` E, C.
- **Preconditions.** 512-pixel images (two tile rows at `c = 4`). **Revisit if:** images are much larger (more tile rows; not measured).
- **Adoption reason.** rejected for use: too weak at `M` and `H` on this size; separation is confirmed.

### F-139 Second passes at `M` at the fair-coin rate
- **Statement.** On 10,000 new synthetic images, second passing IDs on marked images and false positives on unmarked ones occurred at the fair-coin rate, concentrated on sub-chip phases with weak positions; the first false positive at `M` in these records appeared at the rate the bound states.
- **Status** measured (150,000 marked and 150,000 unmarked trials at 270 × 600) · **Adoption** n/a (no cause of an excess found, so no fix added)
- **Example.** Second passes: 2 trials (one image) against 2.32 expected; proxy `t = 2`: 7 against 29.8; unmarked: 1 of 150,000 (a crop, `p` = 1.55 · 10⁻⁵) against 2.32.
- **Evidence.** `docs/contributing/results/2026-12-04-second-passes.md`.
- **Preconditions.** Level `M`, synthetic 270 × 600, IDs as usual. **Revisit if:** n/a.
- **Adoption reason.** n/a: the mechanism is explained (F-090); `unknown` is the designed answer to two passing IDs.

### F-140 No excess at `H`, at phone size, on real images
- **Statement.** With IDs drawn as usual, second passes and false positives at `H`, at 1080 × 2400 and on the 22 real images were too rare to measure and none rose above the fair-coin value; the flagged IDs gave them at every level, size and set.
- **Status** measured · **Adoption** n/a
- **Example.** `H` 270 × 600: 0 second passes in 15,000 marked trials (fair-coin 0.50); `M` 1080 × 2400: 0 in 1,500; 22 real at `M` and `H`: 0 in 330 per run. `M` 512 × 512: 3 trials (one image, an ID of risk ≥ 10⁻⁴) in 30,000 (fair-coin 0.46).
- **Evidence.** `docs/contributing/results/2026-12-04-risky-ids.md` §3.
- **Preconditions.** Expected counts under one event per run. **Revisit if:** larger runs at `H` or on real images are made.
- **Adoption reason.** n/a.

### F-154 A direct estimate of a rectangular tile lattice at `H`
- **Statement.** Estimating the lattice of a `w × h` tile on the plane as it is, instead of on a plane stretched to make the tile square and taking the map back, removes the stretch's error growth by `ρ = max(w, h) / min(w, h)` (the change of basis multiplies an off-diagonal error by up to `ρ`) and its narrower window, at the same hypothesis budget (at most 4,096 per read at `c = 4`). The code's stretch was checked to be exactly the change of basis; the stretch's losses at `H` were losses of the estimate.
- **Status** proved (the change of basis and the error growth, derived; not machine-checked); measured (200 new generated images, 400 paired trials per cell, 16 conditions; 22 photographs, 44 trials, descriptive): 2 × 32 under six rotations from ±5° to ±20° read 2,136 of 2,400 directly against 12 through the stretch (2,125 gained, 1 lost, +88.5 points), 17 of 1,993 stretch reads lost over all conditions (0.85 %); 4 × 16 +4.2 points under the rotations (102 gained, 0 lost); no unmarked detection or `unknown` in 13,320 reads, no wrong ID · **Adoption** decided on 2026-12-05 to become part of the library for non-square tiles (not yet built; research tool `rakkan-tiles rect` only)
- **Example.** 2 × 32 with the direct estimate is within −6.0 to +7.5 points of 8 × 8 in every condition on the generated images; the median map error is of 8 × 8's size (at most 0.0022) against up to 0.21 through the stretch.
- **Evidence.** `docs/contributing/results/2026-12-05-rect-lattice.md` §1–4, "Note added on 2026-12-05", "Decisions (2026-12-05)".
- **Preconditions.** Level `H`, `c = 4`, 512 × 512 images, rotations up to ±20°; the homography from windows is still the stretched plane's. Under the planned margin of +5 points the 4 × 16 gain was not established; under the significance criterion of 2026-12-05 it was (image-level sign test, 31 better and 0 worse, `p = 9.3 · 10⁻¹⁰`). **Revisit if:** a format with a non-square tile is adopted, or the estimate's cost in time matters (section 4 of the source).
- **Adoption reason.** decided 2026-12-05: the stretch loses most rotations of 2 × 32 and the direct estimate reads them at 8 × 8's rate at the same hypothesis count.

## 13. Design notes not yet measured

Proposals derived from the records without reading an image. Their bounds are derived; their reads and miss rates are not measured, except those of F-141 and F-142, measured afterwards in `docs/contributing/results/2026-12-05-prestage-experiments.md`.

| ID | In short | Status | Adoption | Revisit if |
|---|---|---|---|---|
| F-141 | `H`'s lattice stage made decisive | derived; measured | not adopted (5.6 % of periodic reads lost) | a stage that keeps the periodic reads |
| F-142 | The chip grid estimated from the image | derived; measured | not adopted (open at `H`) | the offset is found reliably |
| F-143 | A synchronization pilot apart from the ID | derived, model | decided 2026-12-05 (not yet built) | attacks on a public pilot |
| F-144 | A format field under its own key | derived | pending (under evaluation) | the "no header" decision is revisited |
| F-145 | A tile shape chosen by the image's aspect | derived | not recommended | n/a |
| F-146 | The crop offset from the tile phase | derived | not measured | a short experiment |
| F-147 | An aspect or size field in the packet | derived | pending | crop detection becomes a goal |
| F-148 | Rectangular symbols in 2-D barcode standards | recorded, conjectured | n/a | n/a |
| F-156 | A fixed pixel count for the shorter side | derived; measured (generated images and photographs, `M`; photographs, `H`) | not adopted (harness option); pending: margin not yet set | the margin |

### F-141 `H`'s lattice stage made decisive
- **Statement.** Searching only the top-ranked map (or the identity and the top map) instead of the identity, two maps and the homography divides `H`'s hypotheses by 2 to 4 and changes nothing at `L` and `M`; its misses cost reads only (the stage is key-free).
- **Status** proved (derived); measured (experiment X1, `docs/contributing/results/2026-12-05-prestage-experiments.md`: the share of today's reads lost is 0–2.3 % on synthetic and real images and 5.6 % on periodic textures, 22 of 392 reads that came only from the second map or the homography; keeping the identity besides the top map saved 3 reads in all; no wrong ID or `unknown`) · **Adoption** not adopted in a level (the harness measures it; no level changed)
- **Example.** `H`: 1,024 or 2,048 hypotheses, 1.55 or 3.1 · 10⁻⁵ against 6.2 · 10⁻⁵.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §3.1; `docs/contributing/results/2026-12-05-prestage-experiments.md`.
- **Preconditions.** The selection lemma (F-107). **Revisit if:** periodic content matters less for a use, or a stage keeps the reads of the second map (the records show the second place does save reads: F-114, F-115, F-116).
- **Adoption reason.** not adopted: by the decision guide fixed before the runs it is not "promising" on every set (5.6 % of periodic reads lost), and the large factors (phase, formats) are untouched.

### F-142 The chip grid estimated from the image
- **Statement.** At `c > 1` the mark changes sign only at chip edges, whatever the key, so a key-free edge statistic can estimate the sub-chip offset and cut the phase search by up to `c²`.
- **Status** proved (bound, derived); measured (experiment X2, `docs/contributing/results/2026-12-05-prestage-experiments.md`): at `M` one offset per axis loses 9.6–34 % of periodic and 3.6–28 % of real reads, two offsets 5.0–7.8 % and 3.2–8.5 % (synthetic 0–1.4 %); the JPEG 8 × 8 grid pulls the estimate (94–98 % of the wrong estimates after a shift sit at its offset); at `H` two offsets per axis lose 0–0.43 % on synthetic and real sets and 2.3 % on periodic textures, one offset up to 5.4 %; no wrong ID or `unknown` · **Adoption** not adopted in a level (harness option `--chip-grid`, off by default)
- **Example.** `M`: 1,024 → 64 hypotheses, 9.7 · 10⁻⁷ (below 10⁻⁶) at one offset per axis, 256 and 3.9 · 10⁻⁶ at two; `H`: 256, 3.9 · 10⁻⁶.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §3.2, §6 X2; `docs/contributing/results/2026-12-05-prestage-experiments.md`.
- **Preconditions.** `c > 1`; no fallback to the full search. **Revisit if:** an estimate that is not pulled by the JPEG block grid is found (for `M`), or a factor of 4 in `B` at `H` is judged worth 2.3 % of periodic reads.
- **Adoption reason.** not adopted: at `M` it loses too many reads; at `H` (two offsets per axis) it falls in the decision guide's "in between" band, and whether a factor of 4 in `B` is worth it is an open decision.

### F-143 A synchronization pilot apart from the ID
- **Statement.** A pilot tile with public chips, or chips from a key independent of every ID key, could fix phase, orientation and map before the ID stage, so that the bound no longer grows with phases, orientations or formats; it costs signal power, and a public pilot can be estimated and removed.
- **Status** proved (bound, by F-107); model (strength, Gaussian); not measured · **Adoption** decided 2026-12-05 (not yet built): a component independent of the ID's key (public pattern or second key) may be added to the mark; its power share is to be set by constrained optimization in the model, not by hand (F-153)
- **Example.** One hypothesis kept: 1.5 · 10⁻⁸ at `t = 1`, 4.8 · 10⁻⁷ at `t = 2`; power share `ρ = 0.1` costs the ID 0.46 dB, and the pilot's correlation is about 2.7 times a bit's `z`.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §3.3, §4.
- **Preconditions.** No fallback (a fallback restores the full bound for unread images; the decided default is no fallback); counted certain-collision IDs of turned readers excluded from issue (decided), or they become wrong IDs. Note: a public component is easier for an attacker to find, remove or forge (a removal makes the mark unreadable; a copy can steer the detector to a wrong candidate); a second secret key resists this but needs key distribution. **Revisit if:** attacks on a public pilot prove cheap, or a detector-only stage is found that loses few reads (F-141 and F-142 measured two that do not on every set).
- **Adoption reason.** decided 2026-12-05 (not yet built): a key-free component is accepted; which kind (public or second key) and `ρ` remain to be fixed, `ρ` by optimization (F-153).

### F-144 A format field under its own key
- **Statement.** A format and orientation field decoded with the ID's key decides nothing earlier than the packet (no gain, as the "no header" decision says); one with public or pilot-key chips lets a detector search one format's hypotheses however many formats exist.
- **Status** proved (derived) · **Adoption** pending: the specification's "no header" decision is to be revisited if an improvement is likely (under evaluation, 2026-12-05; `docs/contributing/results/2026-12-05-header-review.md`)
- **Example.** `M`, 768 formats: 1.2 · 10⁻² → 1.55 · 10⁻⁵ per image; an 18-position field in a larger tile costs the ID 1.08 dB.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §3.4; `docs/contributing/results/2026-12-05-rect-symbols.md`.
- **Preconditions.** The field must be the most robust part of the mark; a public field reveals the format. **Revisit if:** many formats must be searched by one detector (F-039).
- **Adoption reason.** pending (under evaluation since 2026-12-05): the reason "a header adds its own hypotheses" holds only for a field under the ID's key; the other costs (chips or visibility, robustness) remain.

### F-145 A tile shape chosen by the image's aspect
- **Statement.** If the embedder chooses the shape or lattice from the aspect ratio, a reader that does not know the original aspect must search the candidates (the bound grows by their number), narrow them from the current aspect (losing the crops the idea is about), or estimate them (losing reads when wrong); with 64 positions only three safe shapes exist, and portrait/landscape needs a transposed pair.
- **Status** proved (derived from the bound and recorded counts) · **Adoption** not recommended (a hypothesis, examined as a design note)
- **Example.** At `ε = 10⁻⁶`: at most 67 candidates at `L`, 4 at `M` and 1 at `H` with `t = 0`, none at `M` and `H` with `t = 1`; formats separable by shape fall from 768 to 256.
- **Evidence.** `docs/contributing/results/2026-12-05-aspect-patterns.md` §2, §3.
- **Preconditions.** 64-position tiles; the safe shapes' aspects (1, 4, 16) are far from images' (1 to about 2.4). **Revisit if:** n/a.
- **Adoption reason.** not recommended: bits in the packet dominate the shape for crop detection (F-147) and the shape is needed to separate formats.

### F-146 The crop offset from the tile phase
- **Statement.** Because the tile is aligned with the original's top-left corner, the passing hypothesis's phase gives a crop's offset modulo the tile period, with no added bit or hypothesis; beyond the period every tile is identical, so it locates nothing more.
- **Status** proved (derived from the embedding rule); not measured (off-by-one, half-chip phases, `H`'s maps) · **Adoption** not measured (a short experiment X1 was proposed)
- **Example.** Offset known modulo 8 pixels at `L`, 32 at `M` and `H`.
- **Evidence.** `docs/contributing/results/2026-12-05-aspect-patterns.md` §4.1.
- **Preconditions.** No resize after the crop. **Revisit if:** crop detection becomes a goal (experiment X1: a few core-minutes per level).
- **Adoption reason.** not measured: costs nothing, so it waits only for interest.

### F-147 An aspect or size field in the packet
- **Statement.** An aspect field of `b` bits under the CRC flags every crop that moves the aspect by more than one bin and none that keeps it; the original size flags every crop at `L` (which reads almost nothing after a resize) and at `H` only crops larger than its scale error; the bits cost ID space, the bound or signal.
- **Status** proved (derived); not measured · **Adoption** pending (whether crop detection is a goal)
- **Example.** 4 bits (16 bins): IDs 2³² → 2²⁸, or `B × 16` from the check bits, or −0.26 dB in a 68-position tile; 26 bits for the exact size: −1.48 dB in a 90-position tile, not usable from the ID.
- **Evidence.** `docs/contributing/results/2026-12-05-aspect-patterns.md` §4.2–4.5.
- **Preconditions.** A new code would be needed for a larger tile. **Revisit if:** crop detection becomes a goal and chooses where the bits come from.
- **Adoption reason.** pending: services crop and resize routinely, so a changed aspect is not evidence of misuse by itself.

### F-148 Rectangular symbols in 2-D barcode standards
- **Statement.** rMQR carries its version in a BCH-protected field and Data Matrix measures its size from the border; both fix orientation with asymmetric finder patterns; their sizes differ in area and stand for capacity, not namespaces. Being rectangular may help reject mirror images.
- **Status** recorded from secondary sources (the standards were not read); the mirror remark conjectured · **Adoption** n/a
- **Example.** rMQR protects 6 bits with an 18-bit BCH code, placed twice.
- **Evidence.** `docs/contributing/results/2026-12-05-rect-symbols.md`.
- **Preconditions.** Secondary sources only. **Revisit if:** the standards' texts are read.
- **Adoption reason.** n/a (comparison).

### F-156 A fixed pixel count for the shorter side
- **Statement.** Embedding on a canvas whose shorter side is `P` pixels (the change resized to the image) and reading after resizing the image to that side gives the reader the scale of every uniform resize and the phase of every uncropped image (one hypothesis), and loses every cut of the fixed side larger than about `c / 2` canvas pixels, centred crops included; a crop of the longer side alone (a centred square from a landscape image) keeps the scale. Leaving the JPEG block edges out of the chip-grid statistic (`j`) removes the JPEG grid's pull on the offset estimate, but not the loss of reads on periodic textures.
- **Status** proved (the canvas coordinates and the hypothesis classes, derived); measured at `M` on 100 synthetic and 100 periodic images and 22 photographs at 768 × 576 and 512 × 512, and at `H` on the photographs at 768 × 576: resizes read as is 0 → 146–200 of 200 (34–35 of 44 photographs), downscales 0 → 543–641 of 800 (117–120 of 176), centred crops 132–200 → 0 of 200 (28–32 → 0 of 44), all significant by image; at 768 × 576 the photographs lose 26 of 198 untouched and 28 of 166 shifted trials (six images); one hypothesis per image loses at most 0.68 % of the uncropped reads on synthetic images and photographs and 0.64–6.71 % on periodic ones; at `H` one phase per map (`C ≤ 4`) loses no uncropped read of the photographs; `j` loses up to 31.6 % (one offset per axis) and 8.8 % (two) of some set's reads; no unmarked pass with `--fixed-px` in 15,202 trials · **Adoption** not adopted (harness option `--fixed-px`, off by default); the plan's 1 % criterion is not met, and under the significance criterion of 2026-12-05 the non-inferiority verdicts are pending: margin not yet set
- **Example.** `M`, `P = 512`: `C` from 1,024 to 1 for uniform resizes without a crop (`1.5 · 10⁻⁸` per image at `t = 1`), at the price of the centred crops.
- **Evidence.** `docs/contributing/results/2026-12-05-fixed-pixels.md` §2–4.
- **Preconditions.** Levels `M` and `H`, `c = 4`, `P = 512`, the shorter side fixed (decided on 2026-12-05), landscape images of 768 × 576 and squares of 512 × 512; `H` on 22 photographs only. **Revisit if:** the non-inferiority margin is set, the losses on six photographs at 768 × 576 are explained, or uniform downscales matter more than centred crops for a use.
- **Adoption reason.** not adopted: periodic textures lose up to 6.71 % with one hypothesis, above the planned 1 %, and centred crops are lost at every level; the margin is an open decision.

## 14. Error budget and policy decisions

Decisions of the list of 2026-12-05 (`docs/contributing/results/2026-12-05-error-budget.md`, "Decision list") that bound which options may be adopted. Points 1–8 and 11 are recorded with F-035, F-036, F-038, F-094, F-095, F-102, F-103, F-105 and F-106.

| ID | In short | Status | Adoption | Revisit if |
|---|---|---|---|---|
| F-149 | "No read lost" binds the levels, not opt-in options | decided | adopted (policy) | n/a |
| F-150 | Removed options return only after the budget decisions | decided | adopted (policy) | points 1–6 implemented |
| F-151 | `ε` per use set by the project; reference conditions per use | decided | adopted (policy) | n/a |
| F-152 | A patent re-check before a method change | decided | adopted (policy) | n/a |
| F-153 | A first stage before the ID: decisions of 2026-12-05 | decided; experiments measured | decided (not yet built) | attacks on a public component |
| F-155 | Acceptance by statistical significance | decided | adopted (policy) | n/a |

### F-149 "No read lost" binds the levels, not opt-in options
- **Statement.** A change enters a level only if it loses no previously-read trial; an opt-in option chosen by a preference may lose reads if the net gain and the losses are reported.
- **Status** decided (2026-12-05, point 13) · **Adoption** adopted (policy)
- **Example.** Peak voting in the windows: 13 more net reads, 4 lost (F-118).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md`, "Decision list", point 13.
- **Preconditions.** Applies to levels and to options separately. **Revisit if:** n/a.
- **Adoption reason.** adopted: the user then chooses knowingly.

### F-150 Removed options return only after the budget decisions
- **Statement.** Options removed for little gain (log-polar candidates, voting in the windows) do not come back for the accuracy end now; only after decisions 1–6 are in place, since they need code and new measurement.
- **Status** decided (2026-12-05, point 14) · **Adoption** adopted (policy)
- **Example.** F-087, F-118.
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md`, "Decision list", point 14.
- **Preconditions.** Decisions 1–6. **Revisit if:** decisions 1–6 are implemented and an accuracy-first use exists.
- **Adoption reason.** adopted: code and measurement wait for the budget rules.

### F-151 `ε` per use set by the project; reference conditions per use
- **Statement.** The project sets the `ε` of each use (a user may choose a stricter one, not a looser one), and each use has a fixed, recorded set of reference conditions on which reads are counted; an option's gain depends on those conditions as much as on the preference.
- **Status** decided (2026-12-05, points 12 and 16) · **Adoption** adopted (policy); values not yet set
- **Example.** The windows pass `w = 0.1` on synthetic and periodic keystones and fail it on real ones (F-111).
- **Evidence.** `docs/contributing/results/2026-12-05-error-budget.md` §5.2, "Decision list", points 12, 16.
- **Preconditions.** Bulk scanning also needs a small `ε` (at 10⁻⁶, 10⁹ unmarked reads allow 10³ false positives in expectation). **Revisit if:** n/a.
- **Adoption reason.** adopted: it makes the choices of section 11 decidable per use.

### F-152 A patent re-check before a method change
- **Statement.** An earlier patent check covered the method as it stood on 2026-12-02; before any later technique (issuing or detection rules, shape-separated formats, rectangular lattice estimation, shift-invariant codes, a pilot or a field) becomes part of the method, a patent re-check is required. The prior-art survey makes no judgement on patentability or infringement.
- **Status** decided (recorded in the results) · **Adoption** adopted (policy)
- **Example.** F-097, F-099, F-064, F-080, F-022, F-143.
- **Evidence.** `docs/contributing/results/2026-12-05-prior-art-survey.md`, "Note added after a review"; `docs/contributing/results/2026-12-04-tile-shapes.md`, "Prior art and patents".
- **Preconditions.** Applies to every pending method change. **Revisit if:** n/a.
- **Adoption reason.** adopted: a precondition of every pending entry that changes the method.

### F-153 A first stage before the ID: decisions of 2026-12-05
- **Statement.** For a stage that decides synchronization, format and orientation before the ID (F-107): (1) a mark component independent of the ID's key (a public pattern or a second key) may be added; (2) by default, nothing found by the first stage means `not_detected` (no fallback to the full search), and the user may stop the search by a budget of time, trials or hypotheses (in the manner of an abort signal), the budget tied to the error-budget axes and to the count of hypotheses tried; (3) the share of signal power for the component is a variable of the mathematical model, chosen by constrained optimization, not by a person; (4) IDs that a wrong candidate reads as another ID for certain (counted certain collisions) are excluded from issue; (5) the two detector-only experiments (which rank `H`'s passing map has; the chip-grid estimate) are run; (6) the "no header" decision is revisited if an improvement is likely.
- **Status** decided (2026-12-05); (5) measured (F-141, F-142), (6) under evaluation · **Adoption** (1) and (4) decided 2026-12-05 (not yet built); (2) decided as the default (not yet built); (3) decided as the method (not yet run); (5) done, neither stage adopted; (6) pending
- **Example.** With one hypothesis kept the bound is 1.5 · 10⁻⁸ at `t = 1` and 4.8 · 10⁻⁷ at `t = 2` (F-143); with a budget-stopped search the bound counts only the hypotheses actually tried.
- **Evidence.** `docs/contributing/results/2026-12-05-prestage-detection.md` §2–6 (the design); the decisions are recorded in its section "Decisions (2026-12-05)".
- **Preconditions.** The selection lemma's premises (key-independent selection, no fallback). A public component can be found by an attacker and removed or forged more easily; this weighs against (1) with a public pattern and for a second key. **Revisit if:** an attack on a public component proves cheap; the "no header" evaluation of (6) concludes.
- **Adoption reason.** decided: under a strict `ε` the proven term leaves no room for wider searches (F-136), and only a key-free first stage lowers it; excluding certain collisions keeps the stage's errors from becoming wrong IDs (F-107).

### F-155 Acceptance by statistical significance
- **Statement.** A change is accepted on a statistically significant difference instead of a fixed margin in points, for every comparison. A report whose plan fixed a margin before this decision keeps its plan and states the verdict under both criteria.
- **Status** decided (2026-12-05) · **Adoption** adopted (policy)
- **Example.** 4 × 16 with the direct estimate (F-154): +4.2 points under rotations, below the planned +5, but significant in an image-level sign test (31 images better, 0 worse, `p = 9.3 · 10⁻¹⁰`).
- **Evidence.** `docs/contributing/results/2026-12-05-rect-lattice.md`, "Note added on 2026-12-05".
- **Preconditions.** Applies to comparisons after 2026-12-05; a criterion that bounds a loss (for example "at most 1 % of reads lost") becomes a non-inferiority test whose margin is set separately. **Revisit if:** n/a.
- **Adoption reason.** adopted: decided on 2026-12-05.
