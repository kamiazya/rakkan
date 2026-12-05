# A second passing ID on marked images at level `M` (2026-12-04)

**The second passing IDs that made six marked trials `unknown` in the capacity runs are explained, and they are not more frequent than the fair-coin model predicts. At a phase half a chip away from the embedding (2 pixels at `c = 4`) in one or both axes, each block the detector reads averages two or four neighbouring chips; where their signs cancel (16 to 32 of the 64 positions), only the tile-mean term is left, a weak bit fixed by the key and the ID, and the other positions read a strong word fixed by the key, the ID and the phase. Such a hypothesis is not 64 fair coins: whether another packet lies within one bit of its strong positions is decided by the key, the ID and the phase alone, and when it does, the hypothesis passes with that ID whenever the image content and the compression put the weak bits on it, the same way under every condition. Both events of the capacity runs were reproduced and are of this kind (synthetic image 89 at phase (6, 2), with 33 strong and 31 weak positions; the textile 18-texture at (18, 15), with 48 and 16). On 10,000 new synthetic images at 270 × 600 (150,000 marked trials, 154 million decodable hypotheses), one more image gave a second passing ID (2 trials, against 2.3 expected under the fair-coin model), at the phase that the model computed from its ID alone ranks first; no trial gave a wrong ID. With up to 2 corrected bits, as a proxy with 32 times the rate, marked images gave 7 other-ID passes against 29.8 expected. The model puts the average below the fair-coin value (0.44 of it), but concentrated on few IDs: 10 % of the IDs carry half of the expected events. No cause of an excess was found, so no fix was added. In the same run, one unmarked trial of 150,000 was detected (a crop, `p` = 1.55 · 10⁻⁵), against 2.3 expected: the first false positive at `M` recorded in these reports, at the rate the bound states.** A rule that ignores passing hypotheses with `Z_min` below a floor, recomputed from the trial records, would have turned both `unknown` trials and the false positive into right decisions or `not_detected` at a floor of 0.1, but lost 7 previously-read trials; it is not recommended. Nothing in the code or the specification changed.

**Question.** In the capacity runs (`2026-12-01-capacity.md`), level `M` (`t = 1`) made 6 marked trials `unknown` because a second hypothesis passed with another ID besides the embedded one: the real textile 18-texture at 1170 × 2532 after JPEG 85 and 50, and synthetic image 89 at 270 × 600 after JPEG 50, each with both chroma subsamplings. No wrong ID was output, and 2 events against 0.31–0.61 expected was not shown to be an excess, but the mechanism was not known. Which hypothesis passes, why, and is the rate above the fair-coin model?

## The events, reproduced

Both were reproduced with the same conditions, phase, second ID and corrected-bit count as reported: synthetic image 89 by the harness command of the capacity report, and 18-texture from its download (verified against `manifest.tsv`) prepared and fitted as in that report, with the ID of its index in the 40-image set. The read bits and `z_k` of each phase were computed by an analysis outside the workspace (a copy of the harness with the phase decoding of `rakkan-detect`); on image 89 it gave the same passing hypotheses as the harness, and 18-texture was reproduced with it alone.

| | Synthetic 89, 270 × 600 | 18-texture, 1170 × 2532 |
|---|---|---|
| Conditions | JPEG 50, 4:2:0 and 4:4:4 | JPEG 85 and 50, 4:2:0 and 4:4:4 |
| Embedded ID; its best `Z_min` | 4130819043; 9.52 (6 passing hypotheses) | 4045663754; 8.54 (JPEG 85), 7.21 (JPEG 50) |
| Second ID; phase; `Z_min` | 2587188578; (6, 2); 0.066 | 1699369381; (18, 15); 0.070 and 0.035 |
| Sub-chip offset; tile phase in chips | (2, 2); (1, 0) | (2, 3); (4, 3) |
| Strong / weak positions (below) | 33 / 31 | 48 / 16 |
| Median `|z|` at strong / weak positions | 12.8 / 1.22 | 7.07–7.42 / 0.84–1.11 |
| Read bits against the model word, strong positions | all 33 agree | all 48 agree |
| Second packet against the model word | agrees on all strong; differs at 8 weak | differs at 1 strong (bit 52) and 7 weak |
| Bit flipped by the decoder; its `|z|` | 47 (weak); 1.24 | 52 (strong); 9.1–9.3 |
| Hamming distance: read word to the embedded packet; second packet to it | 31; 32 | 37; 36 |

The read word is not near the embedded packet; the second packet is not a misread of it.

## The mechanism

**What a phase half a chip away reads.** At `c = 4`, phase `(dx, dy)` splits into a sub-chip offset `(dx mod 4, dy mod 4)` and a tile phase in chips. With a sub-chip offset `q` in one axis, each 4-pixel block covers `4 − q` pixels of one chip and `q` of the next, so position `k` of the read tile is the weighted sum of the signs `s_j` of up to four chips. The `wiener` prefilter (whose window is one tile) and the tile mean (section 6) subtract the same amount from every position, `A · S / 64` with `S = Σ s_j` over the tile, so the residual of position `k` is, in units of `A / 64` and up to the prefilter's division by the local variance,

```
v_k = (−1)^(g_k) · (4 · Σ_j w_j s_j − S),       Σ_j w_j = 16,
```

and the read bit is the sign of `v_k`. Where the weighted chips cancel (`Σ w_j s_j = 0`), only `−S` is left: a margin of `|S|` (2 for image 89, against at least 30 at the strong positions), the same sign pattern `g_k ⊕ [S > 0]` at every such position, fixed by the key and the ID. These are the **weak** positions; content noise and compression flip them easily. The others are **strong**: their bits are a word fixed by the key, the ID and the phase, read with the margin of an aligned hypothesis or a fraction of it.

| Sub-chip offset | Chips per block | Weak positions, on average over IDs |
|---|---|---|
| (2, 2) | 4, equal weights | 24 (where the four signs sum to 0: 3/8 of them) |
| (2, 0), (0, 2) | 2, equal | 32 (1/2) |
| (2, 1), (2, 3), (1, 2), (3, 2) | 4, weights 6, 6, 2, 2 | 16 (1/4) |
| the other 9 | 1, or 4 with one dominant | 0 (but some strong positions have small margins: 9, 3, 3, 1 with the 9 opposed gives 2) |

**Why a second ID passes.** Under the fair-coin model the 64 bits of a hypothesis are fresh coins, so it passes with `65 · 2⁻³²`. Here the strong part is fixed: if another packet agrees with it, or differs at one strong position, the hypothesis passes with that ID whenever the weak bits land within the rest of the one-bit budget, with probability `2⁻ᵐ` to `(m + 1) · 2⁻ᵐ` per trial for `m` weak positions if they were fair coins (`2⁻¹⁶ = 1.5 · 10⁻⁵` for 18-texture's phase, a thousand times the fair-coin value per hypothesis). Whether such a packet exists is a property of the key, the ID and the phase: if the strong words behaved like random words, a pair with 33 strong positions would have on average 0.5 packets agreeing with all of them and 16.5 more differing at one, and a pair with 48 strong positions `2⁻¹⁶` and `48 · 2⁻¹⁶`. The weak bits are not fair coins either: they lean towards the model word (with the ID of image 89 embedded in 11 other synthetic images, the weak bits at (6, 2) differed from the second packet at 3 to 11 positions after JPEG 50 (15.5 expected for coins), often the same ones), and the image's own content decides most of them, the same way in every condition. That is why each event appeared under several conditions of one image: both subsamplings (whose luma, which `M` reads, is nearly the same) and, for the textile, two qualities.

**The model against the measurements.** The model computes, from the key and an ID alone, the strong word and the weak positions of every phase, finds the packets within one bit of the strong part by solving the affine code's equations over GF(2), and gives the probability of an other-ID pass per trial if the weak bits were fair coins. It is a model, not a measurement: it ignores noise on the strong bits, the lean of the weak bits and the soft decision.

- For 18-texture's ID, the model's most likely phase is (18, 15), the observed one, at `2⁻¹⁶` per trial; the ID ranks 8th of the 100 IDs of the synthetic capacity run's seed. For the new event below, the model's most likely phase is the observed (6, 25), at `1.2 · 10⁻⁴`, and the ID ranks 7th of its 2,000. For image 89 the model does not single out (6, 2) (`2.3 · 10⁻⁸`): there the content and JPEG put 30 of 31 weak bits on the second packet.
- Averaged over the 10,000 IDs of the new run, the model's expected other-passes per trial are 0.44 times the fair-coin value (`65 · 2⁻³²` per hypothesis): the strong words are no closer to other packets than coins would be, and the classes without weak positions pass only when the strong word itself is within one bit of a packet. Per class with weak positions, over 4,000 random IDs, the ratio was 0.6 to 1.5, with sampling noise from the heavy tail.
- The expectation is concentrated: 1 % of the IDs carry 28 % of it and 10 % carry 52 %; 478 of 10,000 IDs (4.8 %) have a phase at which a trial passes with another ID with probability at least `10⁻⁵`, the fair-coin bound of a whole image, and 57 at least `10⁻⁴`.

## The larger run

**Method.** 10,000 synthetic images not used above, in five runs of 2,000 with image seeds `0x5eed11` to `0x5eed15` and evaluation seeds `0x20261201` to `0x20261205` (so new images and new IDs), fitted to 270 × 600, `--level M --p-value`, the 15 standard conditions: 150,000 marked and 150,000 unmarked trials, 7.6 times the marked `M` hypotheses of the whole capacity sweep and 100 times those of its 270 × 600 synthetic run. Then, as a proxy with a larger rate, the first two runs (4,000 images, the same images and IDs) with `M`'s flags and `--correct 2` (`N_t = 2,081`, 32 times the fair-coin rate per hypothesis), which is not a level.

| Run | Marked trials | Decodable hypotheses (marked) | Other-ID passes: hypotheses (trials, images) | Expected, fair coins | Marked `unknown` | Wrong ID |
|---|---|---|---|---|---|---|
| `M` (`t = 1`) | 150,000 | 153,598,535 | 2 (2, 1) | 2.32 | 2 | 0 |
| proxy, `t = 2` | 60,000 | 61,439,657 | 7 (7, 4) | 29.8 | 6 | 1 |

- **`M`.** The one image (image 963 of seed `0x5eed14`) gave the second ID after JPEG 75 with both subsamplings, at phase (6, 25) (sub-chip offset (2, 1), 16 weak positions on average), with 1 corrected bit and `Z_min` 0.069, while the embedded ID passed at 9 hypotheses with best `Z_min` 9.30. A Poisson count of 2 or more has probability 0.67 at 2.32. With the 2 events of the capacity runs, all 3 events at `M` (8 trials) came at sub-chip offsets with weak positions; under fair coins each would with probability 7/16, so all three with 0.08.
- **Proxy.** 7 other-ID passes against 29.8: a quarter of the fair-coin value, below it as the model's average is. 6 came from 3 images at offsets (3, 2), (2, 0) and (3, 1), each under both subsamplings of one JPEG quality. The 7th, the wrong ID, came from a resize to 75 % without restoring the size, which no level reads: for the detector that image carried no readable mark, so the pass is a false positive of the kind the unmarked trials count, at `t = 2`.

**Previously-read trials.** No code changed, so no trial was lost; the reads of `M` on the new images were 129,789 of 150,000 (the resizes without the original size, 20,000 trials, read none, as in every earlier report).

## Hypotheses and false positives

The hypothesis count and the bound are unchanged: `M` searches at most 1,024 hypotheses with `N_t = 65`, 1.55 · 10⁻⁵ per image under the fair-coin model.

- **Unmarked, `M`: one false positive in 150,000 trials.** Image 725 of seed `0x5eed15`, cropped to 75 %, was detected with ID 3990249066 at phase (2, 22), 1 corrected bit, `Z_min` 0.027, `p` = 1.55 · 10⁻⁵; the fair-coin expectation over the 153,516,062 unmarked hypotheses is 2.32 passes, so one is at the stated rate. The harness's rule for `τ` (just above the largest `Z_min` of an unmarked pass) gives `τ` = 0.027 on that run. No earlier report records one at `M`; they had at most 18,900 unmarked trials per level and set, which bound the rate only at about `3 / n`.
- **Syndrome weights of the unmarked hypotheses** against `B(32, 1/2)`, observed / expected with weight at most `w`: `M` run, `w ≤ 1` 1 / 1.18, `w ≤ 2` 13 / 18.9, `w ≤ 3` 157 / 196, `w ≤ 4` 1,351 / 1,482, `w ≤ 6` 37,607 / 41,070; proxy run, `w ≤ 2` 5 / 7.6, `w ≤ 4` 519 / 593. Unmarked trials with `p ≤ α`: 12 at `α = 10⁻³` against 150, 1 at `10⁻⁴` against 15.
- **Unmarked, proxy:** 24 passes in 22 trials of 18 images against 29.8 expected.
- **Marked images** are where this mechanism applies: an unmarked image has no embedded pattern, so its off-phase hypotheses have no strong part. On marked images the passes of another ID were at or below the fair-coin value in both runs; the model says that this holds on average over IDs and not for each ID.

## A rule that ignores weak passes (recomputed, not implemented)

Every pass of another ID seen here had a small `Z_min` (0.035 to 0.070 at `M`; up to 1.17 in the proxy), because its weak bits are read near zero, while the embedded ID's best `Z_min` was 7 or more. A rule that ignores passing hypotheses with `Z_min` below a floor, then applies the decision of section 6, can only remove passes: it searches no more hypotheses, and the probability that an unmarked image is detected stays below the probability that some hypothesis passes, so the fair-coin bound is unchanged. Because the trial records hold every passing hypothesis with its `Z_min`, the rule was recomputed from them exactly (the floors were not tuned on these images; they are a sweep):

| Floor | Right ID | `unknown` (marked) | Wrong ID | `not_detected` (marked) | Unmarked detected |
|---|---|---|---|---|---|
| 0 (current) | 129,789 | 2 | 0 | 20,209 | 1 |
| 0.05 | 129,784 | 2 | 0 | 20,214 | 0 |
| 0.1 | 129,784 | 0 | 0 | 20,216 | 0 |
| 0.2 | 129,769 | 0 | 0 | 20,231 | 0 |
| 0.5 | 129,723 | 0 | 0 | 20,277 | 0 |

At 0.1 the rule turned the 2 `unknown` trials into the right ID and the false positive into `not_detected`, but lost 7 trials that read the right ID before (their only passes had `Z_min` below 0.1), so it read 5 fewer. On the 100 images of the capacity run's synthetic seed it fixed the 2 `unknown` trials without a loss at 0.1 and lost 1 at 0.2. It is the threshold `τ` of section 6 applied to each hypothesis instead of the best one, and it trades reads for `unknown` results that were never wrong. **Not recommended**, and not implemented: the mechanism found is not an excess, and an `unknown` result is the designed answer to two passing IDs.

## Open decisions

- Whether the concentration matters. The fair-coin bound holds on average over IDs, but for about 5 % of IDs a marked image has a per-trial chance of at least `10⁻⁵` of reading as `unknown` through this mechanism, and about 0.6 % at least `10⁻⁴`, repeated across conditions of the same image. Because the strong word depends only on the key, the ID and the phase, an issuer could compute it for each ID before issuing it and skip the worst IDs, as `2026-12-04-format-separation.md` does for IDs across formats; that is an issuing policy, not part of the detector, and was not built.
- Whether to pursue the `Z_min` floor (above) or another rule between passing IDs; this report found no reason to.

## Default level `L` unchanged

No file of the code or the specification changed. `rakkan-eval --synthetic 100` wrote the three files recorded in `default-synthetic-100.sha256` (`sha256sum -c`: all OK). Level `L` has no weak positions in this sense: with `c = 1` there is no sub-chip offset, so every phase reads a whole-chip shift.

## Run

```
cargo build --release --locked
E=target/release/rakkan-eval
# The capacity run's event on synthetic image 89 (default seeds):
$E --synthetic 100 --fit 270x600 --level M --p-value --out runs/sp/syn-270x600-M
# 18-texture as in the capacity report: the central square of the download, fitted to 1170 x 2532
target/release/rakkan-prepare datasets/wallpaper-pd-cc0/downloads/18-texture.jpg runs/real-native/18-texture.png 1280
# The larger run (i = 1 to 5):
$E --synthetic 2000 --fit 270x600 --level M --p-value --image-seed 0x5eed1$i --eval-seed 0x2026120$i --out runs/sp/big-$i
# The proxy (i = 1, 2):
$E --synthetic 2000 --fit 270x600 --amplitudes 2 --chip 4 --channel luma --prefilter wiener --code parity \
   --correct 2 --p-value --image-seed 0x5eed1$i --eval-seed 0x2026120$i --out runs/sp/t2-$i
$E --synthetic 100 --out runs/sp/def100     # the default
```

- The counts of other-ID passes, their phases and the floor rule were computed from `trials.jsonl` (`passing_hypotheses`, `embedded_id`, `result_tau0`); the `unknown`, wrong-ID and false-positive counts are also in each run's `summary.md`.
- The per-position analysis (read bits, `z_k`, the model word) and the model over IDs were computed by an analysis program outside the workspace; it is not part of this change, so those numbers cannot be reproduced from the tree alone. The model is fully specified above.
- `datasets/wallpaper-pd-cc0/fetch.sh` ran once: Commons answered HTTP 429 repeatedly and the script stopped at a failed download (and reported that one other download differs from the manifest); 22 of the 40 images were present afterwards, 18-texture among them, with the recorded digests. The other real images were not used.
- Wall time: 246–252 s per run of 2,000 images (4 threads, shared machine). Rust 1.97.1, `Cargo.lock` unchanged.

## What was not measured

- Real images beyond reproducing 18-texture; the larger run is synthetic only, at one size (270 × 600) and one level (`M`). Level `H` shares `M`'s phases and adds maps; it was not run.
- A rate at the per-ID level: the three events at `M` are too few to test the model's per-ID probabilities; the agreement is that two of the three came at the model's top phase for their ID.
- Whether JPEG matters beyond adding noise: all three events at `M` came after JPEG, but JPEG is 8 of the 13 conditions that read, in four pairs of nearly the same luma.
- The lean of the weak bits towards the model word was seen on one ID and 12 images, not measured in general.
- The floor rule on other sizes, sets and levels, and any rule other than the floor.
