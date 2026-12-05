# Reviewing "no header": what a header would gain and cost (2026-12-05)

**Summary. A design note, not a measurement: no image was read and nothing in the code, the formats, the specification or the default changed. The specification decided "no header" (`docs/poc-algorithm.md`, section 16, "Reading without knowing the level"). Reviewed against three designs, the present one, a header decoded with the ID's key, and a header whose chips are public or come from a second key independent of every ID key, the conclusion is: (1) a header under the ID's key gains nothing that a longer packet code would not give, since every hypothesis at which it is read still counts in the fair-coin bound `B`; keeping "no header" against it is right. (2) A header independent of the ID keys can improve the proven bound, but only for a detector that is not told what the header tells it. By the selection lemma (`2026-12-05-prestage-detection.md`, section 2) the factors it decides drop out of `B`: for a detector that searches `F` formats and `O` orientations, `B` falls by `F · O` (example at level `M`, 768 formats and 8 orientations: 9.5 · 10⁻² → 1.55 · 10⁻⁵ per image), and if the same component also fixes the phase, by the phase count as well (to 1.5 · 10⁻⁸ at `t = 1`, so that `t = 2` fits `ε = 10⁻⁶`). For a detector told its format and orientation, such as the default `L`, it gains nothing, and between the two present embeddings it gains little (4,160 → 4,096 hypotheses for unmarked images). (3) Its costs: a share of the signal power or of the tile's positions (0.44–0.68 dB on the ID under a Gaussian model, not measured), a mark that must be found before anything is read (under the decision of 2026-12-05 there is no fallback, so the header's misses are lost reads), a component that anyone, or any holder of marked images of the second key, can estimate, and new formats (the present formats and already issued IDs are not affected, but a detector that also reads them keeps their bound). So a review is worth making, under three conditions: that detection without being told the format or orientation is a goal (the general mechanism the project leans toward), that the read loss at equal image quality is measured and accepted, and that it happens before the backward-reading promise of v1. Two reasons of the specification do not hold for an independent header (its search adds exposure; it must be as robust as the strongest level); two do (it costs chips or power; QR's reasons do not apply). The specification is not changed by this note.**

## Question

It was decided on 2026-12-05 that the specification's "no header" decision is to be reviewed if a review may improve it (`2026-12-05-prestage-detection.md`, "Decisions", point 6). Compared: the present design, a header read with the ID's key, and a header read without it (public chips, or chips from a second key). For each: capacity (ID bits, check bits, tile area), the false-positive bound (the reduction of the candidates by the selection lemma, and the header's own errors), the read rate (the header must be the strongest part; the split of power), and compatibility (the existing formats and the default output, the IDs already issued). Is there a prospect of improvement, and what can only be measured?

## How to read this note

Tags as in `2026-12-05-error-budget.md`: **Recorded** (with its source), **Derived** (a short argument here; nothing machine-checked), **Model** (under a stated noise model), **Proposal**, **Not checked**. Everything is written with the variables free; the values of today's levels are examples. Arithmetic was done by hand: `2⁻³² = 2.33 · 10⁻¹⁰`.

## Variables

| Symbol | Meaning | Today (example) |
|---|---|---|
| `n_p` | positions per tile carrying the packet | 64 |
| `k_id`, `r` | ID bits and redundancy bits of the packet (`n_p = k_id + r`) | 32, 32 (16 CRC + 16 parity) |
| `d`, `t`, `N_t` | the packet code's distance, the radius, the syndromes accepted per packet | 8; 0 or 1; 1 or 65 |
| `a` | share of packets accepted | 1 |
| `H` | hypotheses of one format and one orientation (scale × maps × phases) | `L` 64, `M` 1,024, `H` 4,096 |
| `F`, `O`, `Λ` | formats, orientations and embeddings (levels with distinct layouts) searched by a detector that is not told them | 1, 1, 1 when told; up to 768, 8, 2 |
| `h_b`, `n_h`, `d_h` | header information bits, coded bits and code distance | none |
| `ρ_h`, `ρ_id` | power shares of a superposed header and of the ID | 0, 1 |
| `C` | candidates passed to the ID stage | `H · F · O · Λ` (everything) |
| `π_h` | the header's miss rate on marked images | — |

The fair-coin bound per image is `B = C · N_t · a · 2⁻³²` (`2026-12-05-error-budget.md`, 3.2; with `C` from the selection lemma when a key-independent stage chooses the candidates), and `2⁻³²` is `2^(−r)` with today's `r = 32`.

## 1. The three designs

- **(0) No header (today).** A detector that is told the format, the orientation and the level searches `H`; one that is not searches every combination, `C = H · F · O · Λ` (`detect_any_level` pools `Λ = 2`; the formats and orientations are searched only by research tools).
- **(I) A header under the ID's key** ((b1) of the prestage note, 3.4). Its chips are XORed with the ID's key, or it sits in the packet. The detector reads it at each hypothesis with each format's key, so every hypothesis is still decoded with a key and counts.
- **(P) A header independent of the ID keys** ((b2) of the prestage note). Its chips are public or come from a second key independent of every ID key. It names `h_b ≥ ⌈log₂(F · Λ)⌉` bits (format and level), and its pattern, read under each orientation, decides the orientation too if the pattern has none of the tile's symmetries. Optionally the same component also synchronizes (the pilot of the prestage note, 3.3), or a pattern taken from a codebook of `F` patterns does both at once (`2026-12-05-error-budget.md`, 7.2).

## 2. Capacity

**Derived.**

- **ID and check bits.** No design changes `k_id` or `r` by itself. (I) adds `n_h` bits under the key; if the detector requires them to match the format it is reading, they act as `n_h − log₂ V_h` extra check bits (`V_h` the words the header decoder accepts), which is what a packet code with `r + n_h` redundancy bits in a larger tile would do as well. (P) adds no check: its bits are public or under another key.
- **A trade the bound allows under (P).** At a fixed `B`, `C · V_t · 2^(−r)` is constant, so dividing `C` by `F · O` allows `r` to shrink by `log₂(F · O)` bits, which could become ID bits: 12.6 bits for `F · O = 768 · 8`, 9.6 for 768 formats alone. This also lowers the code's distance and changes guarantee 1 and `N_t`; no such code was designed, so this is a direction, not a result.
- **Tile area or power.** A header in its own positions makes the tile `n_p + n_h` positions: the ID keeps its power per pixel but loses chips per bit, `z_id × √(n_p / (n_p + n_h))` (−1.08 dB for `n_h = 18`; `2026-12-05-aspect-patterns.md`, 4.4), and the tile grows, which raises the smallest readable image or crop and changes the period every synchronization uses. A superposed header keeps the tile and costs `z_id × √ρ_id` (7.2 of the error-budget note). The two are the same cost in the Gaussian model at `ρ_h = n_h / (n_p + n_h)`, but they differ in what else they change (the tile, or nothing but the power).

| | (0) today | (I) ID-key header | (P) independent header |
|---|---|---|---|
| ID bits | `k_id` | `k_id` | `k_id`, or up to `k_id + log₂(F · O)` with a new code at equal `B` (not designed) |
| Check bits | `r` | `r + n_h − log₂ V_h` if matched | `r` |
| Tile, power | `n_p`, full power | `n_p + n_h`, or `ρ_h` | `n_p + n_h`, or `ρ_h` |

## 3. The false-positive bound

**Derived (the selection lemma; `2026-12-05-prestage-detection.md`, section 2).**

- **(0)** `B = H · F · O · Λ · N_t · a · 2⁻³²`. Example at `M`, `t = 1`: told the format 1.55 · 10⁻⁵; 768 formats 1.2 · 10⁻² (`2026-12-05-format-count.md`); with 8 orientations 9.5 · 10⁻².
- **(I)** The same `C`. If the header is required to match, each hypothesis passes with probability lower by `V_h · 2^(−n_h)`, the effect of `n_h` more check bits (section 2): a smaller `a`, not a smaller search. This is the case the specification's reason "it would not remove the search" describes, and that reason holds for it.
- **(P)** The header stage looks at the image and at material independent of the ID keys, so the ID stage keeps `C = H` per format and orientation it is handed: `B = H · N_t · a · 2⁻³²`, the bound of a detector told the format, whatever `F` and `O` are (9.5 · 10⁻² → 1.55 · 10⁻⁵ in the example). With a synchronizing component that fixes the phase and map, `C` falls to the few candidates kept, down to 1: 1.5 · 10⁻⁸ at `t = 1`, 4.8 · 10⁻⁷ at `t = 2` (fits `ε = 10⁻⁶`). Its preconditions: the header's chips are independent of the ID keys (the present seeds derive all chips of a format from one 32-bit seed, so a header "from the same key" does not qualify), and no fallback to the full search when no header is found (the decision of 2026-12-05; a user's wider budget is an explicit choice with its own bound, `2026-12-05-error-budget.md`, 7.1).
- **Where (P) gains little.** A detector told its format and orientation (every level today): nothing. Pooling the two present embeddings: on unmarked images the lemma's bound is the largest candidate set the header could hand on, `H`'s 4,096 against the pooled 4,160 (a factor 1.016); a marked `L` image is then judged with `L`'s search only, but that is a marked-image gain, not a lower `B`.

**The header's own errors (Derived).** On unmarked images they do not enter `B`: with no true candidate, any choice of at most `C` gives the same bound. On marked images, a misread header names a wrong format, level or orientation. Then a wrong ID needs either a certain collision between the true and the named reader (counted exactly; not issued under the decision of 2026-12-05) or a fair-coin pass under an independent key, at most `C · N_t · a · 2⁻³²`. So with the certain collisions excluded, `P(wrong ID | marked) ≤ C · N_t · a · 2⁻³² + r_C(x)` for any header error rate (prestage note, section 4): the header's misread rate is a read-rate quantity, not an `ε` quantity.

## 4. The read rate

**Derived and Model.**

- **Every read needs the header.** Without fallback, `R ≤ (1 − π_h) · R_id`. So the header must be read whenever the ID could be.
- **How strong (Model, `2026-12-05-error-budget.md`, 7.2).** Under the Gaussian model with components subtracted once found, the header never limits a read the ID allows when `ρ_h / ρ_id ≥ (n_h / 64) · (z_h* / z_t)²` for a separate field, or `((√(2 ln M_s) + m) / (8 z_t))²` for a pattern correlated over all 64 positions against `M_s` alternatives. Examples (`z_t = 2`, `m = 1`): a synchronizing pattern over 1,024 phases × 8 orientations needs `ρ = 0.097` (−0.44 dB on the ID); one that also names one of 768 formats, `ρ = 0.145` (−0.68 dB). A separate field of 18 coded bits as strong per bit as the packet would need `ρ_h / ρ_id = 0.28`; a field code correcting a larger fraction of its bits needs less, but none was designed.
- **"It must be the most robust part" holds per embedding, not across them (Derived; a correction to one reason of the specification).** The specification argues that a header must survive whatever the strongest level survives, so it would put `H`'s visible cost on an `L` image. That holds for (I), whose reads count. For (P) the header's search adds nothing to `B`, so a detector can look for headers in every embedding's layout (chip size, channel), and each embedding's header need only be as robust as its own ID. The cost is time (one header search per layout), not exposure.
- **What it may give back.** A smaller `C` admits a larger radius within `ε` (section 3), and radius 2 read 1,335 against 1,275 of 1,800 real-image cells at radius 1 (`2026-12-01-ecc-sync.md`), under a search that today makes radius 2 exceed `ε`. Whether this gain exceeds the power share's loss is not known; it is the central measured question.

## 5. Compatibility

**Derived from `docs/formats.md`.**

- **Existing formats and the default.** A header changes what a detector must know, so a header-carrying layout is a new format (or several). The present three formats, level `L` and the default output stay byte for byte as they are; nothing requires the default `L` to gain a header, and (P) gives it nothing when its detector is told the format.
- **IDs already issued.** Their images carry no header. A detector that requires a header does not read them (no fallback); a detector that reads both kinds pays the old formats' bound in addition for every image, `B = B_header-formats + B_old`, so the gain appears only for detectors that drop the old formats. In the preview nothing is promised about reading earlier marks (`docs/formats.md`, "Preview guarantees"); after v1, backward reading would make the old bound permanent for every v1 detector. So the review is cheap now and expensive after v1.
- **Format numbers.** Formats are told apart by seed (decided on 2026-12-02); a header naming the format is a second mechanism, and its value must agree with the registry number. Seeds stay needed: the header protects the choice of reader, the seed separates the IDs of the readers.
- **Exposure.** A public header discloses that an image is marked and in which format; a header from a second key needs that key at every detector. The note on estimation, forgery and disclosure applies unchanged (`2026-12-05-prestage-detection.md`, "Decisions", point 1).

## 6. The specification's reasons, reviewed

| Reason in section 16 | (I) ID-key header | (P) independent header |
|---|---|---|
| It would cost chips or visibility | holds | holds (section 2; size under the model in 4) |
| It would have to be the most robust part | holds | holds per embedding only (section 4) |
| It would not remove the search | holds | does not hold: it removes the formats, orientations and, with synchronization, phases from `B` (section 3) |
| QR needs one for reasons rakkan does not have | holds | holds as stated; the reason for (P) is a different one, the bound of a detector that is not told the format |

## 7. What can be said, and what must be measured

**From the derivations (no measurement):** the bounds of section 3 and their preconditions; that the header's errors do not enter `B` and enter wrong IDs only through counted certain collisions; that (I) is equivalent to a longer check field; the compatibility consequences; which reasons of the specification hold.

**Only a measurement can tell:** the read rate of an ID at a share `ρ_id < 1` at equal image quality, and of a header against its share, on synthetic, periodic and real images with JPEG, crops and the geometric conditions; whether subtracting a found header restores the ID's margin; how much a larger radius gives back; the header search's time over all layouts; how well a public or second-key header is estimated and removed. The field code's distance can be computed exactly once a code is chosen; none was.

## Open decisions

1. **Whether detection without being told the format or orientation is a goal of the mechanism.** If not, (P) gains nothing and "no header" stands.
2. **Public chips or a second key** for the header (both allowed by the decision of 2026-12-05), given the exposure note.
3. **Whether to measure the central question** (reads at a power share against today's at equal quality, with a header found first): the experiment X3 of the prestage note extended by a field or a format codebook, a day of code and, as estimated there, about ten core-minutes for two shares plus whatever the field adds; not run.
4. **Whether to amend the specification's reasons** (section 6) now, as a correction of the record, independently of adopting a header.

## Hypotheses and false positives

No reader was built and nothing was searched. The hypothesis counts are those of section 3: (0) `H · F · O · Λ`; (I) the same; (P) `H` per format and orientation handed on, or the candidates kept by a synchronizing component, by the selection lemma under its preconditions.

## What was not done

- No image was read, no code was written, and no field code was designed; every number not derived here is from the record named next to it.
- Older published techniques for headers, templates and pilots were not surveyed for this note; no technique is named.
- The removal and forgery of a public or second-key header were argued, not measured.

## Default level `L` unchanged

Only this file was added. Nothing in the crates, the formats, the specification or the default changed; `rakkan-eval --synthetic 100` still writes the digests of `results/default-synthetic-100.sha256`.
