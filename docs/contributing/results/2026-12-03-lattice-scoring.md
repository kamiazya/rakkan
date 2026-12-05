# Peak voting and a harmonic order for the lattice estimate (2026-12-03)

**Level `H` now also refines the lattices that most autocorrelation peaks vote for, and orders the maps that pass its score floors by how many of the tile's harmonics carry power. Over every condition set the level was measured on, compared trial by trial with the level of `2026-12-02-scale-default-periodic.md`, it read 14,086 of 15,820 marked trials against 14,059: 0 lost, 27 gained (13 periodic and 11 real under the geometric conditions). The hypotheses and the fair-coin bound are unchanged (at most 4,096 and 6.2 · 10⁻⁵ per image), every one of the 13,860 unmarked trials got the same decision, none was detected, and detection time changed by −2 % to +3 %.** Each mechanism was also measured alone: the harmonic order alone gained 1 read and lost none; the voting alone, which then also ran in the windows of the homography, gained 44 and lost 4. The voting is adopted only together with the harmonic order and outside the windows, the combination that lost nothing. The default level `L` and its outputs are unchanged, byte for byte.

**Question.** The lattice candidates of section 15 come from the 8 highest autocorrelation peaks of the annulus and are ranked by `lattice_score`, the mean autocorrelation at their lattice points; on periodic backgrounds the image's own lattice wins (`2026-12-01-sync-periodic.md`). Two older, published techniques evaluate lattice candidates differently: by whether energy is present at the harmonics of the lattice (the points of the reciprocal lattice), not only at its fundamental, and by collecting peaks through voting (a histogram or Hough accumulator). Does either, added to the current score and refinement, read more without losing reads, hypotheses or false-positive margin?

The autocorrelation is the Fourier transform of the power spectrum, so a score on the spectrum and the autocorrelation score are two views of the same information. Neither mechanism below is added to the score or counted as separate evidence: the harmonic measure only reorders maps the score already accepts, and the voting only adds candidates, which are then scored as before.

## The mechanisms

Spec section 15, "Periodic content: peak voting and the harmonic order" (`rakkan_detect::sync`).

- **(a) Harmonic order** (`Sync::harmonic`, `harmonic_coverage`). For a map `M`, the 112 points `f = M⁻ᵀ n / 8c` of the reciprocal lattice with `0 < |n|∞ < 8` (inside the first zero of the chip, one of each `±n`) are looked up in the whitened power spectrum of the estimate (nearest bin); the coverage is the share of them with a positive weight, that is a ratio to the ring above the whitening's floor of 3. The tile puts power into all of its harmonics, a texture into a few lines. The maps that pass the floors of step 7 (0.75 of the best score and 0.015) are ordered by coverage before the `K = 2` places are filled; the floors, the place kept for the range 0.8–1.25 and the windows are unchanged.
- **(b) Peak voting** (`Sync::vote`, `vote_bases`). Every non-collinear pair of the 32 highest annulus peaks spans a lattice (reduced and oriented as in step 4); each of the 256 highest positive local maxima of the autocorrelation (lengths from the bottom of the annulus to `L − 2`) votes for it if it lies within `1 + |n|∞ / 4` pixels of a lattice point. With at least 3 votes, lattices are ranked by their share of votes over their lattice points, and the 8 best that the pairs of step 4 did not already give are refined, range-checked and scored like the others. Heights are not used, so a lattice of many moderate peaks can win over one of a few high ones.

Both are off in `Sync::default()`. Neither looks at the key or the ID, and at most `K` maps are kept.

## Choosing on separate images

The parameters above (32 vectors, 256 points, 8 voted lattices, the vote tolerance, the band `|n|∞ < 8`, a positive weight) were set before any run and not changed. They were checked on images not used for evaluation: 48 periodic textures and 30 synthetic images with image seed `0x7e57` (the evaluation sets use `0x5eed5`), at level `H`, geometric conditions.

| Variant (tuning images) | Periodic 48, reads of 1,152 | Lost | Gained | Synthetic 30, reads of 720 | Lost |
|---|---|---|---|---|---|
| `H` | 915 | — | — | 719 | — |
| (a) harmonic order | 915 | 0 | 0 | 719 | 0 |
| (b) voting (also in the windows) | 934 | 1 | 20 | 719 | 0 |
| (a) + (b), voting also in the windows | 935 | 0 | 20 | 719 | 0 |
| (a) + (b), voting outside the windows (adopted) | 934 | 0 | 19 | — | — |

A diagnosis of the tuning periodic run (`--sync-diagnose`, which now also records the coverage of the true map and of the best other map) explains why (a) alone does little: of the 1,056 distorted trials, the true map (within 0.005) was chosen in 950 and read in 806; in 102 it was never refined, in 3 it was refined but below the relative floor, and in 1 above the floors but not chosen. A reordering can act only on the last kind. Where the true map was refined, its coverage exceeded the best other map's in 947 of 954 trials, so the coverage separates the tile once the tile is a candidate; (b) is what makes it one. The one tuning trial (b) lost (texture 41, a weave of period 24, rotated by 5° with JPEG 75) is the reverse case: the voting added two lattices of the weave that scored 0.076 and 0.067 against the tile's 0.066 and took both places; with (a) the tile's map comes first.

## Each mechanism against the current `H` (trial by trial)

"Before" is level `H` of `2026-12-02-scale-default-periodic.md` (a build of the commit before this change, from the development history before this repository); its counts and mean maps equal the "after" figures of that report on every set. The sets are those of that report: the 15 standard conditions, geometric (24), perspective (16), flips (15) and downscales (10), on 100 synthetic, 40 real and 48 periodic images at 512 × 512, and the standard and downscale sets at the phone size 1080 × 2400 (20 synthetic, 40 real from the native-resolution squares). Reads: detected with the right ID at `τ = 0`.

| Variant | Reads of 15,820 | Lost | Gained | Maps per unmarked trial | Map found (of 7,520 geometric and perspective trials) | Unmarked detected | Same unmarked decision |
|---|---|---|---|---|---|---|---|
| `H` (before) | 14,059 | — | — | 2.02 | 4,969 | 0 | — |
| (a) harmonic order | 14,060 | 0 | 1 | 2.02 | 4,966 | 0 | 13,860 of 13,860 |
| (b) voting, also in the windows | 14,099 | 4 | 44 | 2.06 | 5,005 | 0 | 13,860 of 13,860 |
| (a) + (b), voting outside the windows (adopted) | 14,086 | **0** | 27 | 2.06 | 5,004 | 0 | 13,860 of 13,860 |

- **(a)** gained periodic texture 34 (checks of period 16) after a 50 % downscale and JPEG 75. Elsewhere it changed the order, and in some trials the choice, of the maps searched, without changing another decision.
- **(b)** gained 14 periodic geometric trials (11 of texture 8, the weave of period 34 at 13.8°), 11 periodic keystones, 13 real geometric (16-texture, 18-texture, 19-texture, 01-landscape, 22-dark) and 6 real keystones. It lost 4 real trials: 22-dark after a 4 % keystone with JPEG 75 (in the geometric and the perspective set), 27-night after an 8 % keystone from the left with JPEG 75, and 16-texture after a Lanczos3 downscale to 75 % with JPEG 75. The first three are losses of the homography from windows (for 22-dark the fit was no longer accepted: 3,072 hypotheses instead of 4,096); with the voting kept out of the windows they are read again (a run of (b) outside the windows, without (a), on the real geometric, perspective and downscale sets: 0 lost there except 16-texture's downscale). The last is a content lattice that outscored the tile; (a) brings it back.
- **The adopted combination** keeps (b)'s gains of the whole-plane estimate and drops the 19 keystone reads (12 periodic, 7 real) that came from voting in the windows, together with its 3 window losses. Its gains: periodic geometric 13 (texture 8 in 11 conditions, texture 14 rotated by ±10° with JPEG 75), periodic perspective 1, periodic downscale 1, real geometric 11 (16-texture in 6 conditions, 18-texture's aspect change with and without JPEG, 01-landscape rotated by ±3° with JPEG, 19-texture's 4 % keystone), real perspective 1 (19-texture's 4 % keystone).

The rule that keeps the voting out of the windows was found on the evaluation images (the losses of 22-dark and 27-night); it was then checked on the tuning textures (934 of 1,152, 0 lost), and the three losses are not counted as gains. The windows are the estimate of `2026-12-02-scale-default.md`, unchanged.

### The adopted combination, by set

| Set | Images | Marked | Reads before → after | Lost | Gained | Map found before → after | Unmarked, same decision | Detected unmarked | Maps per unmarked trial | Other maps |
|---|---|---|---|---|---|---|---|---|---|---|
| Standard (15) | synthetic 100 | 1,500 | 1,500 → 1,500 | 0 | 0 | — | 1,500 of 1,500 | 0 | 1.93 → 1.98 | 611 |
|  | real 40 | 600 | 582 → 582 | 0 | 0 | — | 600 of 600 | 0 | 1.71 → 1.75 | 248 |
|  | periodic 48 | 720 | 593 → 593 | 0 | 0 | — | 720 of 720 | 0 | 3.29 → 3.31 | 395 |
|  | phone synthetic 20 | 300 | 300 → 300 | 0 | 0 | — | 300 of 300 | 0 | 1.62 → 1.67 | 78 |
|  | phone real 40 | 600 | 600 → 600 | 0 | 0 | — | 600 of 600 | 0 | 1.19 → 1.20 | 72 |
| Geometric (24) | synthetic 100 | 2,400 | 2,399 → 2,399 | 0 | 0 | 2,135 → 2,135 | 2,400 of 2,400 | 0 | 1.65 → 1.69 | 671 |
|  | real 40 | 960 | 877 → 888 | 0 | 11 | 787 → 801 | 960 | 0 | 1.30 → 1.35 | 172 |
|  | periodic 48 | 1,152 | 862 → 875 | 0 | 13 | 1,063 → 1,079 | 1,152 of 1,152 | 0 | 3.22 → 3.27 | 640 |
| Perspective (16) | synthetic 100 | 1,600 | 1,594 → 1,594 | 0 | 0 | 518 → 519 | 1,600 of 1,600 | 0 | 1.59 → 1.64 | 755 |
|  | real 40 | 640 | 535 → 536 | 0 | 1 | 109 → 108 | 640 | 0 | 1.30 → 1.34 | 208 |
|  | periodic 48 | 768 | 506 → 507 | 0 | 1 | 357 → 362 | 768 | 0 | 2.85 → 2.91 | 589 |
| Flips (15) | synthetic 100 | 1,500 | 1,125 → 1,125 | 0 | 0 | — | 100 of 100 | 0 | 1.57 → 1.55 | 126 |
|  | real 40 | 600 | 376 → 376 | 0 | 0 | — | 40 of 40 | 0 | 1.27 → 1.27 | 36 |
| Downscales (10) | synthetic 100 | 1,000 | 921 → 921 | 0 | 0 | — | 1,000 of 1,000 | 0 | 2.45 → 2.50 | 839 |
|  | real 40 | 400 | 360 → 360 | 0 | 0 | — | 400 of 400 | 0 | 2.33 → 2.40 | 396 |
|  | periodic 48 | 480 | 359 → 360 | 0 | 1 | — | 480 of 480 | 0 | 3.30 → 3.31 | 367 |
|  | phone synthetic 20 | 200 | 186 → 186 | 0 | 0 | — | 200 of 200 | 0 | 1.77 → 1.81 | 111 |
|  | phone real 40 | 400 | 384 → 384 | 0 | 0 | — | 400 of 400 | 0 | 1.20 → 1.22 | 137 |
| **All** | | 15,820 | 14,059 → 14,086 | **0** | 27 | | 13,860 of 13,860 | 0 | 2.02 → 2.06 | |

"Map found": an estimated map within 0.005 of the applied map in every entry (geometric and perspective sets, which record the map). The median error of the nearest map over those trials did not grow (periodic perspective 0.0069 → 0.0060, the others equal to 4 decimals). "Other maps": trials, marked and unmarked, whose estimated maps or their order differ.

## Hypotheses and false positives

The bound of `H` is unchanged: at most `(2 + K) · 64c²` = 4,096 hypotheses and 6.2 · 10⁻⁵ per image under the fair-coin model, since `K` and the windows are unchanged. The expected exposure follows the mean maps searched per unmarked trial, which rose by 2 % (2.02 → 2.06; most on synthetic and real images, where the voting adds a map of noise above the floors in some trials).

Syndrome weights of the unmarked hypotheses against `B(32, 1/2)`, all sets pooled (observed / expected number with weight at most `w`):

| Build | Decodable hypotheses | `w ≤ 3` | `w ≤ 4` | `w ≤ 6` | Smallest p (unmarked) | Expected passes (fair coins) |
|---|---|---|---|---|---|---|
| `H` before | 28,667,450 | 28 / 36.6 | 227 / 276.7 | 6,493 / 7,669.3 | 1.4 · 10⁻⁴ | 0.43 |
| (a) | 28,668,474 | 28 / 36.6 | 219 / 276.7 | 6,422 / 7,669.6 | 1.4 · 10⁻⁴ | 0.43 |
| (b) | 29,194,042 | 36 / 37.3 | 232 / 281.7 | 6,540 / 7,810.2 | 1.4 · 10⁻⁴ | 0.44 |
| (a) + (b), adopted | 29,256,506 | 36 / 37.4 | 228 / 282.3 | 6,613 / 7,826.9 | 1.4 · 10⁻⁴ | 0.44 |

Observed counts stay at or below the model's expectation. No unmarked trial was detected in any run, no marked trial gave a wrong ID or `unknown`, and the 4 unmarked `unknown` decisions of the earlier runs (2 synthetic, 2 phone synthetic) are the same trials in every build. 0 events bound the rate only at about `3 / n` per configuration; none of this measures a rate near the bound.

## Cost

Single thread, one run at a time, wall time of the whole run and median detection time per trial:

| Run (level `H`) | `H` before | (a) | (b) | (a) + (b), adopted |
|---|---|---|---|---|
| synthetic 10, standard (300 trials) | 223 s, 919 ms | 225 s, 916 ms | 238 s, 979 ms | 229 s, 939 ms |
| periodic 12, geometric (576 trials) | 571 s, 987 ms | 569 s, 980 ms | 586 s, 1,015 ms | 566 s, 981 ms |
| phone synthetic 2, standard (60 trials) | 159 s, 2,839 ms | 169 s, 3,022 ms | 167 s, 2,913 ms | 158 s, 2,795 ms |

The coverage costs 112 look-ups per map that passes the floors; the voting one scan of the autocorrelation for local maxima, at most 496 pairs × 256 points, and up to 8 more refinements, but only on the whole plane, not in the 9 windows. The differences are within the run-to-run spread of these timings (a few percent).

## Decision

**Level `H` includes both, the voting outside the windows, from this report** (`LevelDetector::new(Level::H)` sets `harmonic: true, vote: true`; `--level H` now stands for `--sync-harmonic --sync-vote` too). Reasons:

1. **No read is lost** over 15,820 marked trials of every condition set `H` was measured on, and 27 are gained, mostly periodic textures and textile photographs under rotations and aspect changes, which is the failure the question names.
2. **The guarantee does not change**: the same at most 4,096 hypotheses and 6.2 · 10⁻⁵ per image; the maps still do not look at the key or the ID; exposure +2 %; no unmarked detection; syndrome weights as the model expects.
3. **The two need each other.** The harmonic order alone has almost nothing to reorder (the tile's map is missing, not misranked), and the voting alone brings in content lattices that can outscore the tile (one real loss, one tuning loss), which the harmonic order puts behind it.
4. **The autocorrelation and the spectrum are not counted twice**: the coverage only orders maps the score accepted, and is never added to the score or to the p-value.

Not adopted: the voting in the windows of the homography. It read 19 more keystones but lost 3; finding window maps that agree without losing a fit is left open.

## Default level `L` unchanged

With the final binary, `rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619`, `images.jsonl` `664c039f1654d8fe1f1e5fca3a5b6f764257809c2302ad9ca2027388c12d9446`, and `--images datasets/wallpaper-pd-cc0/png` gives `b46d409cb008c7ff19d4872c36c4b5fd2e6763c6c1a7f37e618365405b5310dd`, `d16c4c55c759bd70436d454f953dba7c9d17af31cac7ecdd1c9a21aa4a8c56e3`, `df58abd5a5218af254d433e23b7291d585c5312c584a4b46199eddc8c465ad0f`, as in `2026-12-01-levels.md`. `L` has no synchronization. The final binary's `--level H` gave the same trials as the adopted combination's runs (apart from detection times) on the periodic geometric and the real perspective sets.

## Tests

`cargo test --release --locked`, all 98 pass. New or changed:

- `harmonic_coverage_counts_the_harmonics_with_power` (sync): on a spectrum built by hand, the tile's map covers all of its harmonics, a texture's lattice few of its own, and a map 4 % off the tile's almost none.
- `vote_bases_prefers_the_lattice_most_peaks_lie_on` (sync): the lattice of many low peaks outvotes one of a few high ones; each lattice is listed once; too few votes give nothing.
- `a_wider_range_keeps_the_homography_of_the_narrow_one` (sync) now also checks that the windows and the fit are the same with the voting and the harmonic order on. Fails if the windows use the voting (checked).
- `level_h_votes_for_the_tile_and_orders_maps_by_its_harmonics` (harness): on the two tuning textures above, level `H` reads texture 8 rotated by 3° and texture 41 rotated by 5° with JPEG 75; without the voting the first is not read, without the harmonic order the second. Fails if either is removed from the level (checked, each separately).
- `level_h_synchronization_is_the_measured_one` and `level_flags_spell_out_the_level` spell out the two new settings and flags.
- `level_h_reads_unknown_downscales_without_a_scale_search` (roundtrip): its check that the densest-lattice rule is needed now turns off the voting and the harmonic order as well, since either of them also reaches the halved tile's lattice on its 4 images (a sublattice covers only part of the tile's harmonics).

## Run

```
cargo build --release --locked
git archive "$BEFORE_COMMIT" | tar -x -C BEFORE && (cd BEFORE && cargo build --release --locked)   # the commit before the change; not in this repository
for v in "before:BEFORE/…/rakkan-eval:" "harm:E:--sync-harmonic" "vote:E1:--sync-vote" "vh2:E:--sync-vote --sync-harmonic"; do
  for s in "syn:--synthetic 100" "per:--periodic 48" "phs:--synthetic 20 --fit 1080x2400" \
           "real:--images datasets/wallpaper-pd-cc0/png" "phr:--images runs/real-native --fit 1080x2400"; do
    for c in "" --geometric --perspective --flips --downscales; do   # the sets of the table only
      $BIN ${s#*:} --level H $c --p-value $FLAGS --out runs/$v/...
    done
  done
done
$E --periodic 48 --image-seed 7e57 --level H --geometric --p-value [--sync-harmonic] [--sync-vote] --out runs/tune1/...  # and --synthetic 30
$E --periodic 48 --image-seed 7e57 --level H --geometric --sync-harmonic --sync-diagnose --out runs/tune1/per-harm-diag
$E --synthetic 100; $E --images datasets/wallpaper-pd-cc0/png                                   # the default
```

- `E` is the build of this report with the level as before and the flags given (before the level took them on); `E1` (the voting alone) a build in which the windows still used the voting, the only difference. `--sync-harmonic` and `--sync-vote` are now refused with `--level H`, which sets them, so with the final binary the adopted runs are `--level H` alone. The timing runs are the same binaries with `--threads 1` on `--synthetic 10`, `--periodic 12 --geometric` and `--synthetic 2 --fit 1080x2400`.
- `runs/real-native` holds the native-resolution squares (`rakkan-prepare` of each download at the side `min(W, H)`), rebuilt as in `2026-12-02-scale-default.md`. The dataset was fetched with `DELAY=30 datasets/wallpaper-pd-cc0/fetch.sh` (Commons answered 429 many times; `curl` retried and the script finished in one pass), and all 40 downloads and PNGs matched the SHA-256 of `manifest.tsv`; they were checked again after each restart of the machine.
- Rust 1.97.1, `Cargo.lock` unchanged (`81f0a3a2…6225`), no new dependency; `rakkan-detect` depends only on `rakkan-format`. 4 threads, Intel Xeon. The machine restarted twice during the runs; every interrupted set was rerun from the start.

## What was not verified

- `--any-level` (the pooled detector), which runs the same `H` search, was not rerun.
- The voting in the windows of the homography, in a form that keeps every fit; its 19 extra keystone reads are not taken.
- Other parameters of the two mechanisms (number of vectors, points and voted lattices, the tolerance, the coverage band and threshold); they were set once and not tuned.
- Why the remaining periodic trials fail where the tile's map is searched (the texture's residue in the tile means), and real periodic images beyond the textiles of the set.
- Chip sizes other than 4, `K` other than 2, and the scale search with the new options.
