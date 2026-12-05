# False passes that depend on the key: tests, mechanism and screening (2026-12-05)

**On 1,920 new images (image seed `0x5eed65`), read at `M` with the 8 × 8 tile by all 256 family members, the false passes selected on the earlier images recurred: the three (member, ID) pairs that had passed on several tuning images passed on 18 of 960 synthetic and 8 of 960 periodic evaluation images (fair-coin expectation 1.7 · 10⁻¹⁰), member 11 alone had 17 image events on the synthetic set against 0.24 expected, and the events were spread over the keys far more unevenly than a key-independent rate allows (dispersion test P ≤ 10⁻⁵ on both sets). So the fair-coin rate holds for the family on average but not for single keys, and which key is affected carries over to new images of the same generators. Derived: a key acts only through its 32-bit syndrome `s(g)`, an image only through the syndromes of its content words, and a pair recurs when a content word recurs across images (smooth images: near half-planes of the tile; periodic textures at the tile's period: the texture itself); which members are hit is then a matter of where their syndromes fall. Three screening rules fixed on the tuning images exclude 7 pairs (word dictionary W), 3 pairs (half-planes P) or 1 member (M) of the whole family, and removed 17–19 of 72 synthetic and 2–9 of 42 periodic evaluation image events; the smoothness rule T of the earlier report (4.1 · 10⁻⁵ of the IDs) removed 51 and 15. No rule left more events than the fair-coin expectation, and none lost a marked read of an issued ID (240 synthetic evaluation images, 480 trials per member and search). Interim report: level `H`, the real images as evaluation data, and some checks are not done (see "Not finished"). Nothing in the library, the formats or the default changed.**

## Question

`2026-12-04-tile-shapes.md`, section H, read 1,462 unmarked images with all 256 members of the seed family and found that false passes recur for a key: the same member and ID passed on 2 to 7 images of a kind, and the current tile shape 8 × 8 had more events than the fair-coin expectation on the synthetic set at `M` (45 against 30.4). The fair-coin bound is derived as an average over keys and does not hold for every key. Three questions:

1. **Test.** On new images, do the members and IDs selected on the earlier images pass more often than the fair-coin model allows, and are the false passes spread over the keys more unevenly than the model allows?
2. **Mechanism.** Why do a given key and a given ID pass on structured images?
3. **Screening.** Can members or (member, ID) pairs be excluded before they are assigned, with the exclusion fixed on tuning images only, and what does it cost and remove on evaluation images?

## Plan, fixed before the evaluation runs

Written before any evaluation image was generated or read. The tuning data had been looked at (section H and the selection below); nothing else.

### Data

- **Reader.** The 8 × 8 tile of every current format, level `M` (`c = 4`, luma, parity code, `t = 1`, `wiener` prefilter, square window), with the search over the 8 turns and mirrors of the tile (8,192 hypotheses per read, as in section H; level `M` itself searches only the tile as embedded, 1,024). All 256 family members read every image under two conditions, none and JPEG 75 (4:2:0), with `rakkan-tiles fp` (hypotheses taken once per image and condition, read with each member's chips).
- **Tuning (selection and the choice of every parameter).** The images and reads of section H: image seed `0x5eed64`, 480 synthetic and 960 periodic images, and the 22 real images, 512 × 512; their `fp` records at `M` (the 8 × 8 rows) and the content words of their hypotheses (key-free).
- **Evaluation (only to check the choices).** New images from the harness's generators with image seed `0x5eed65`: 960 synthetic and 960 periodic, 512 × 512, read in the same way. The generators' parameters are drawn anew per image from the seed (colours, noise fields, shapes, angles, sharpness, grain); the periodic set repeats the same periods and kinds, and every fourth periodic image of a kind has angle 0, so its geometry equals that of a tuning image up to colours, sharpness, weave ratio and grain. Those angle-0 images are reported separately as well (descriptive). The real images were all used in tuning and are not evaluated.
- **Unit.** An image: a member has an *image event* on an image if any of its reads of that image (either condition) has a passing hypothesis. Its fair-coin expectation is at most the sum of the two reads' `fair_coin_passes` (union bound), the same for every member.

### Selections on the tuning data

- **Pairs S:** the (member, ID) pairs that passed on at least 2 distinct tuning images (all tuning sets pooled).
- **Members M\*:** the members whose number of tuning image events (pooled) has a Poisson upper tail below `0.01 / 256` at the fair-coin expectation per member.

### Tests on the evaluation data (8 × 8, `M`)

For each evaluation set (synthetic, periodic):

- **T1 (pairs).** The number of images on which some pair of S passes. Null: content words are fair coins, so one given (member, ID) passes a hypothesis with probability at most `65 · 2⁻⁶⁴`; the expectation is `|S| · Σ hypotheses · 65 · 2⁻⁶⁴` over the set's reads. One-sided Poisson tail.
- **T2 (members).** The image events of the members of M\* against `|M*|` times the fair-coin expectation per member. Null: every key passes at most at the fair-coin rate. One-sided Poisson tail.
- **T3 (spread over keys, no selection).** The dispersion `D = Σ_m (x_m − x̄)² / x̄` of the image events `x_m` of the 256 members, against its distribution when the same total is spread uniformly over the members (10⁵ draws, fixed generator). Null: the rate does not depend on the key.

**Rules after screening (T4).** For each rule of section 3 and each set: the image events that remain against the fair-coin expectation of all 256 members (the expectation is not reduced by the rule, so this is conservative), one-sided Poisson tail. Rejecting means that the rule leaves an excess.

**Multiple comparisons.** 3 tests (T1–T3) and 4 rules (T4) on 2 sets: 14 tests, Bonferroni, each rejected at `P < 0.05 / 14 = 0.0036`. Everything else (the other shapes are not read; the orientation-0 subset that level `M` itself searches; the angle-0 split; the mechanism's checks on evaluation data) is descriptive and untested.

**Falsification.** The claim that false passes depend on the key in a way that carries over to new images is refuted on these images if neither T1 nor T2 rejects on either set and T3 rejects on neither. A screening rule fails if T4 rejects for it, or if it removes no more evaluation events than its share of the IDs would by chance.

### Screening rules, fixed on tuning data only

Each rule excludes (member, ID) pairs or whole members. An issuer never assigns an excluded pair or member, and the detector ignores a passing hypothesis whose (member, ID) is excluded, after decoding, like the CRC; this adds no hypothesis and does not change the fair-coin bound (`2026-12-04-smooth-packets.md`, section 1). The *pattern* of a pair is `packet(ID) ⊕ g`, `g` the member's chips: the sign word a mark of that ID shows in the reader's tile.

- **Rule W (word dictionary).** Content words of the tuning images (8 × 8 hypotheses at `M`, both conditions, the 8 orientations) that occur on at least `K` tuning images. Exclude a pair if its pattern is within Hamming distance `R` of such a word. `K ∈ {2, 3, 5}` and `R ∈ {1, 2}` are chosen with the dictionary of the even-numbered tuning images, checked on the image events of the odd-numbered ones: the most odd-half events removed; ties go to the larger `K`, then the smaller `R`. The final dictionary is then built from all tuning images.
- **Rule P (half-planes).** Derived in section 2: exclude a pair if its pattern is within distance `D₀` of a half-plane of the tile (positions on one side of a straight line through the 8 × 8 grid). `D₀ ∈ {0, …, 4}`: the largest whose exact cost is at most 10⁻⁶ of the IDs per member (mean over the 256 members), and of those the smallest that removes as many tuning image events.
- **Rule M (members).** Exclude the members of M\*.
- **Rule T (smoothness).** Exclude a pair whose pattern has smoothness 88 or more (`smoothness_in` the 8 × 8 tile), the threshold chosen in `2026-12-04-smooth-packets.md`; not tuned here.

Reported per rule on the evaluation sets: the image events and passes removed and remaining, T4, the IDs lost per member (exact for W and P; for T exactly 4.13 · 10⁻⁵ from the earlier report) and the members lost (M), and the effect on marked reads.

## 2. Mechanism (derived; written while the runs were going)

Notation: `s(x)` is the 32-bit syndrome of the parity code (`s(x) = 0` exactly for packets), `s_lin(x) = s(x) ⊕ s(0)` its linear part, `col_k = s_lin(e_k)`. On an unmarked image, hypothesis `h` has the key-free content word `w_h` (the signs of its 64 position means, `Hyp::neg`); with chip mask `g` the decoder reads `w_h ⊕ g` and, at `t = 1`, passes if a packet lies within distance 1.

**Derived (exact, from linearity).**

1. Since `s(a ⊕ b) = s(a) ⊕ s_lin(b)`, hypothesis `h` passes for mask `g` exactly when `s_lin(w_h) ⊕ s(g) ∈ E = {0, col_0, …, col_63}` (65 values; distinct, because the code has minimum distance 6). So **a key acts only through its 32-bit key syndrome `κ = s(g)`, and an image only through the content syndromes `σ_h = s_lin(w_h)`**. The ID read is that of the packet `w_h ⊕ g ⊕ e`.
2. Hence a member's rate on a kind of image is the probability, over images of that kind, that some `σ_h` lies in the 65-point set `κ ⊕ E`. Over uniform `κ` this averages to at most `Σ_h 65 · 2⁻³²` (the fair-coin bound of section H). For one `κ` it is the probability mass of content syndromes in its own 65 points: **it exceeds the fair-coin value exactly when the content syndromes are not spread uniformly, and the excess sits at the keys whose `κ` is within `E` of a syndrome that has mass.**
3. **A pair (member, ID) that passes on two images** needs two content words within distance 1 of the same pattern `packet(ID) ⊕ g`, so within distance 2 of each other. Under fair-coin content words that has probability about `2⁻⁶⁴` per pair of hypotheses; recurrence therefore means that **content words themselves recur across images** (atoms of the content distribution), and a member that is hit by an atom passes on every image that shows it, always with the same ID.
4. **The family.** Chips are a GF(2)-linear function of the seed (xorshift32 is linear) and the family is `rakkan-poc ⊕ span(d_0 … d_7)`, so the 256 key syndromes form an affine space of dimension at most 8. A given recurring word hits some member with probability about `256 · 65 · 2⁻³² ≈ 3.9 · 10⁻⁶`. So the number of recurring (member, ID) pairs expected from `W` recurring content words is about `3.9 · 10⁻⁶ · W`; which members are hit is decided by where their syndromes fall, not by any property of the member that could be seen without the images. (Compared with the tuning words under "Rules fixed on the tuning data".)
5. **Which words recur (derived only in part).** The position means are averages over all tiles of the prefiltered plane. (a) If the content's residual has a component that is close to affine across a tile with a common direction (for example the band along the image border where the `wiener` window is cut: for a ramp of slope `a` the residual there is about `a (x − 16) / 2`), the mean-subtracted position means are an affine function of `(u, v)` and the word is a **half-plane of the tile** (positions on one side of a line), whatever the colours. There are few half-planes (counted exactly by `rakkan-tiles keys`), so smooth images of different seeds share them. (b) If the content is periodic with the tile period (periodic textures of period 32 pixels at angle 0, `c = 4`), the position means are the texture itself at that phase, so all images of that kind and period share their words up to colours (a swap of the two colours complements the word). The words of section H's recurring pairs fit this: member 11's and 176's patterns have smoothness 104–106 (a straight cut through the tile has 112), member 38's recurs on weaves of period 32 at angle 0. That these particular passes are of type (a) or (b) is a description of the tuning data after the fact; the evaluation's distance-to-half-plane table below is descriptive, not a planned test.

**Consequences.** Screening cannot be done from the key alone: whether a member is risky depends on the image distribution's atoms. Rule W lists atoms seen on tuning images; rule P lists the derived atoms of (a); rule M drops members after the fact; rule T (smoothness) covers (a) broadly at a much higher cost in IDs.

## Results

### Selections on the tuning data (done)

The tuning images were regenerated (`--image-seed 5eed64`) and are byte-identical to those of section H (SHA-256 of all 1,440 PNGs); `fp` restricted to 8 × 8 (new optional argument) reproduced section H's 8 × 8 rows of the real images line for line. From section H's 8 × 8 records at `M` (1,462 images pooled; 95 image events against a fair-coin expectation of 92.8, 0.362 per member):

- **S** (pairs on ≥ 2 tuning images): (11, `0xb0ee12f2`) on 10 images (synthetic, periodic and the real image `06-sky`), (176, `0xb01a90cd`) on 3, (38, `0x4c819adf`) on 4.
- **M\*** (Poisson tail < 0.01 / 256): member 11 only (10 image events, P = 7.7 · 10⁻¹²). Next: member 38 with 4, 176 with 3.
- Image events per tuning set (none of these is a test; the data chose the rules): synthetic 42 against 30.4 (Poisson tail 0.027; section H counted 45 reads), periodic 51 against 60.9, real 2 against 1.4. Pooled, 95 against 92.8: the excess is local to the synthetic set and to a few members.

### Rules fixed on the tuning data (done; `rakkan-tiles keys`, tuning only)

- **Rule W.** Content words: 17,334,367 distinct on the 1,462 tuning images, 298,557 on at least 2 (even half: 8,137,347 and 137,734 on 731 images). Choice on the halves (48 odd-half image events): K = 2 or 3 with R = 1 or 2, and K = 5 with R = 2, each removed 6; K = 5, R = 1 removed 0. By the tie rule: **K = 5, R = 2**. With all tuning images: 41,966 words, **7 pairs excluded in the whole family** (members 11, 17, 19, 38, 86, 141, 250, one ID each; at most 1 ID per member, none for members 0 and 1), among them the pairs of members 11 and 38 in S.
- **Rule P.** 2,566 half-planes of the 8 × 8 tile (exact enumeration, complements, the empty and the full tile included). Exact cost and tuning events removed by `D₀`: 0, 1, 2: no ID, 0 events; 3: 3 pairs in the family (members 11, 17, 218), 10 events; 4: 0.3 IDs per member (6.6 · 10⁻¹¹ of the IDs), 10 events. All are below the cost limit, so **D₀ = 3** (the smallest that removes the most).
- **Rule M.** Member 11.
- **Check of the derivation's count (item 4 of section 2).** 298,557 recurring tuning words predict about 298,557 · 3.9 · 10⁻⁶ ≈ 1.2 recurring (member, ID) pairs; 3 were observed (S). The order of magnitude agrees; a Poisson count of 1.2 reaches 3 with probability about 0.12. This compares with words recurring exactly; words within distance 2 of each other were not counted.
- **Patterns against half-planes (tuning, descriptive).** Random 64-bit words: none of 10,000 within distance 12 of a half-plane. Pairs recurring within a set: member 11's pattern is within distance 4 of a half-plane (it is excluded by P at D₀ = 3), member 176's within 12, member 38's farther than 12. Other passing pairs: on the synthetic set 3 of 32 within 8 and 5 within 12; on the periodic set 1 of 45 within 10; on the real set the one within 4 is again member 11's. So (a) of section 2 describes member 11's word and not member 38's (weave, type (b)).
- **Tuning image events left under each rule** (not a test): synthetic 42 → W 35, P 35, M 35, T 13; periodic 51 → W 44, P 49, M 49, T 42; real 2 → 1, 1, 1, 0. Rule T, at its cost of 4.13 · 10⁻⁵ of the IDs per member, removes far more than the three cheap rules, because most single passes on the synthetic images are smooth (section H; `2026-12-04-smooth-packets.md`).

### Evaluation (done; `0x5eed65`, 960 synthetic and 960 periodic images, 8 × 8 at `M`)

Image events of all 256 members against the fair-coin expectation (60.9 per set, 0.238 per member), under each rule:

| Set | No rule | W | P | M | T | Fair-coin expectation |
|---|---|---|---|---|---|---|
| Synthetic | 72 | 53 | 55 | 55 | 21 | 60.9 |
| Periodic | 42 | 33 | 40 | 40 | 27 | 60.9 |
| Periodic, angle 0 (242 images; descriptive) | 10 | 4 | 10 | 10 | 4 | 15.4 |
| Periodic, other angles (718; descriptive) | 32 | 29 | 30 | 30 | 23 | 45.6 |

Planned tests (Bonferroni, reject at `P < 0.0036`):

| Test | Synthetic | Periodic |
|---|---|---|
| T1: images with a pass of a pair of S (expectation 1.7 · 10⁻¹⁰) | 18, P ≈ 10⁻¹⁹² (**rejected**) | 8, P ≈ 10⁻⁸³ (**rejected**) |
| T2: image events of M\* = {11} (expectation 0.238) | 17, P = 5.7 · 10⁻²⁶ (**rejected**) | 2, P = 0.024 (not rejected) |
| T3: dispersion over the 256 members | 1,194 over 72 events, P ≤ 1.0 · 10⁻⁵ (**rejected**; the smallest value 10⁵ draws can give) | 482 over 42 events, P ≤ 1.0 · 10⁻⁵ (**rejected**) |
| T4: events left above the expectation, rules W / P / M / T | 53 / 55 / 55 / 21: P = 0.86 / 0.79 / 0.79 / 1.0 (none rejected) | 33 / 40 / 40 / 27: P ≥ 0.998 (none rejected) |

- **The falsification condition is not met**: T1 and T3 reject on both sets, T2 on the synthetic set. Key-specific false passes carry over to new images of the same generators.
- **Which pairs recurred.** Synthetic: (11, `0xb0ee12f2`) on 17 images (in S), (141, `0x4d45269a`) on 2 (not in S, but in rule W's list from the tuning dictionary). Periodic: (38, `0x4c819adf`) on 6 images, all at angle 0 (in S), (11, `0xb0ee12f2`) on 2. Without a rule the synthetic set had 72 events against 60.9 (P = 0.09; not a planned test).
- **Orientation 0 only** (the search of level `M` itself, expectation 7.6 per set): 10 and 13 events without a rule; W 6 and 7, T 0 and 7 (descriptive).
- **Mechanism, evaluation data (descriptive; post-hoc in the sense that the half-plane distance was not a planned test).** Of the recurring pairs, member 11's pattern is again within distance 4 of a half-plane and member 38's is not (type (b), weave of period 32 at angle 0); of the other passing pairs, 1 of 53 (synthetic) and 0 of 34 (periodic) are within 8. Random words: none of 10,000 within 12.
- **What the rules cost and remove.** W, P and M cost almost nothing in IDs (at most one ID per member; M costs one member of 256) and remove exactly the recurring pairs they know: W removed member 11's 17 synthetic events, member 141's 2, and on the periodic set member 38's 6 (all at angle 0), member 11's 2 and one more; P and M only member 11's. Single passes, which are most of the events, are left in place, and the total under each rule stays below the fair-coin expectation. T removes most single passes on the synthetic set (smooth images) at 4.1 · 10⁻⁵ of the IDs per member, and also 6 of the 10 angle-0 periodic events (member 38's pattern has smoothness 90, at or above 88).

### Marked reads (done; 240 synthetic evaluation images, members 0, 11, 38)

`rakkan-tiles marked`: each member marks every image with the next ID of its own stream not excluded by W, P or T (none of the streams' IDs was excluded), under none and JPEG 75, read by the same member with the 8-orientation search and with the tile as embedded: 480 trials per member and search. Without a rule all 2,880 trials read the right ID (no `unknown`, no wrong ID). With W, P or T: identical decisions, nothing lost. With M, member 11's marks are not read, by construction (the member is excluded, so no such marks would be issued). Derived: an issued pair is never excluded, so the rules can only remove second passes of excluded pairs; IDs already issued before a rule lose their reads only if excluded, which for W and P is at most one ID per member and none for members 0 and 1.

## Hypotheses and false positives

The rules remove passes after decoding and add no hypothesis: 8,192 hypotheses per read with the 8-orientation search (1,024 for level `M` itself), `N_t = 65`, fair-coin passes 1.24 · 10⁻⁴ per read. The fair-coin bound stays an average over keys; T4 compares with the expectation of all 256 members even when M removes one.

## Before and after the runs

- **Fixed before the evaluation runs:** the plan above (data, unit, selections, T1–T4, the Bonferroni level, the falsification condition, the four rules and their choice criteria), and the selections S and M\* (computed from section H's records).
- **Decided on tuning data, before any evaluation image was read:** K = 5, R = 2 (W), D₀ = 3 (P), M = {11}, and the excluded lists (`excluded.txt`).
- **After the runs:** the descriptive splits' reading, the half-plane distances of the evaluation passes, the marked-read subset (240 of the 960 synthetic images, chosen as the first 240 for time), and the comparison of the derived count of recurring pairs with S.
- **Changed during the work, without looking at evaluation data:** the evaluation `fp` of the periodic set was run as a second copy (`fp-eval-periodic-b`) on 2 more threads to meet the time limit; the first copy was stopped unfinished and not read.

## Not finished, and how to resume

- **Level `H`**: not run. Resume with `rakkan-tiles fp DIR OUT H 2 8x8` on new periodic images (e.g. `--image-seed 5eed66`) and the same `keys` analysis (it reads 8 × 8 rows of any level).
- **Real images as evaluation data**: all 22 were used in tuning; none evaluated.
- **The derived count of item 4** compared only exact word recurrences on the tuning data; words within distance 2 of each other and the evaluation dictionary were not counted.
- **Marked reads** on the periodic evaluation images and on all 960 synthetic ones: not run (`rakkan-tiles marked runs/keys/eval-periodic … 0,11,38 2`).
- **Checks**: `bash check.sh quick`, `cargo test --release --locked` and `rakkan-eval --synthetic 100` against `results/default-synthetic-100.sha256` were not run in this interim; the library crates were not changed (only `crates/rakkan-eval/src/bin/rakkan-tiles.rs`). No new test was added for `half_planes`, `near_ids` or the parser.
- **Patents** were not checked; screening keys or IDs against image content is a general technique, and a check is needed before adoption.

## Open decisions

1. Whether family members should be screened before assignment, and by which rule. W, P and M cost almost nothing but only remove pairs already seen on tuning images of the same kinds; they do not cover kinds of content not in the dictionary (real photographs were not evaluated). T covers smooth content broadly at 4.1 · 10⁻⁵ of the IDs and needs the detector change of `2026-12-04-smooth-packets.md`.
2. Whether a member that has shown a recurring pair (11 here) should be retired from the family's next numbers. The next unused number is 1, so member 11 is not yet assigned.
3. Whether the fair-coin bound should be stated per key at all: it cannot be, by the derivation; only the average over keys is guaranteed.

## Default level `L` unchanged

Only the research binary changed: `rakkan-tiles fp` takes an optional SHAPES argument (default: the five shapes as before), and the subcommands `words`, `keys` and `marked` were added. The library crates, the levels, the formats and `rakkan-eval` are unchanged.

## Run

```
cargo build --release --locked -p rakkan-eval --bins
E=target/release/rakkan-eval; T=target/release/rakkan-tiles; R=runs/keys
$E --periodic 960 --image-seed 5eed64 --write-sources --out $R/tune-periodic     # = section H's images
$E --synthetic 480 --image-seed 5eed64 --write-sources --out $R/tune-synthetic
$T fp $R/tune-synthetic $R/fp-tune-synthetic M 2 8x8
$T fp $R/tune-periodic $R/fp-tune-periodic M 2 8x8
$T fp datasets/wallpaper-pd-cc0/png $R/fp-tune-real M 2 8x8
# even-numbered images (sorted order) of each tuning set, as symbolic links in $R/even-{synthetic,periodic,real}
$T words $R/words-even.txt 2 $R/even-synthetic $R/even-periodic $R/even-real
$T words $R/words-all.txt 2 $R/tune-synthetic $R/tune-periodic datasets/wallpaper-pd-cc0/png
$T keys $R/keys-tune $R/words-even.txt $R/words-all.txt $R/fp-tune-synthetic,$R/fp-tune-periodic,$R/fp-tune-real - 1
$E --synthetic 960 --image-seed 5eed65 --write-sources --out $R/eval-synthetic
$E --periodic 960 --image-seed 5eed65 --write-sources --out $R/eval-periodic
$T fp $R/eval-synthetic $R/fp-eval-synthetic M 2 8x8
$T fp $R/eval-periodic $R/fp-eval-periodic-b M 2 8x8
$T keys $R/keys-eval $R/words-even.txt $R/words-all.txt $R/fp-tune-synthetic,$R/fp-tune-periodic,$R/fp-tune-real $R/fp-eval-synthetic,$R/fp-eval-periodic-b 2
# first 240 evaluation synthetic images as links in $R/marked-src
$T marked $R/marked-src $R/marked $R/keys-tune/excluded.txt 0,11,38 2
```

Times on the shared 4-core machine, 2 threads each: `fp` 8 × 8 only 5–10 minutes per 960 images, `words` 36–73 s, `keys` about 1 minute, `marked` 38 s. Rust 1.97.1. The raw output is not committed.
