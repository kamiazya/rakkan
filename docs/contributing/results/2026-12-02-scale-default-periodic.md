# One place for the default scale range (2026-12-02)

**Level `H` now keeps one of its `K = 2` estimated maps for the best map of the scale range it had before 2026-12-02 (0.8–1.25), whenever the maps it chose all lie outside that range. The one read that the wider range had lost comes back, no other read is lost, and the hypotheses and the bound stay at 4,096 and 6.2 · 10⁻⁵ per image.** Compared trial by trial with the level `H` of `2026-12-02-scale-default.md` over every condition set that report measured (the 15 standard conditions, geometric, perspective, flips, periodic textures, downscales, and the phone size 1080 × 2400), the new `H` read 14,059 of 15,820 marked trials against 14,057: 0 lost, 2 gained (the periodic keystone lost before, and one periodic rotation). Every one of the 13,860 unmarked trials got the same decision, none was detected, and no marked trial gave a wrong ID or `unknown`. The default level `L` and its outputs are unchanged, byte for byte.

**Question.** `2026-12-02-scale-default.md` widened the scale range of `H`'s synchronization to 0.45–1.25 and lost one of 11,855 previously-read trials: periodic texture 8 (a plain weave of period 34 turned by 13.8°) under a 4 % keystone from the left followed by JPEG 75. Its weave has a lattice at scale 0.76; it scored 0.065 against the tile's 0.063, and two estimates of it, about 0.003 apart, took both places. Does a minimal rule that reserves a place for the old range bring it back without losing anything else, and at what cost to the hypotheses?

The images, IDs, transformations and detector code apart from the rule below are those of `2026-12-02-scale-default.md`. Raw output is not committed; the commands below regenerate it.

## The rule

Spec section 15, "One place for the default range" (`rakkan_detect::sync::estimate`, step 4 in `select`). It applies only when the range goes below `CORE_MIN_SCALE` (0.8), so only to level `H`.

1. Choose up to `K` maps as before (sorted by score, floors `max(min_score, 0.75 · best)`, without the identity and repeats).
2. If none of them has both reduced basis lengths and `√det M` within `[0.8, 1.25]`, take the maps of `found` (after the densest-lattice rule) that lie within that range, in the same order, and apply the same floors to them alone: `max(min_score, 0.75 · s₀)` with `s₀` the best score among them, the identity included. The first that passes and is not the identity takes the last place, or a free place if fewer than `K` were chosen.

So the map that the old range would have searched first is searched whenever the new range would otherwise push it out. At most `K` maps are kept either way, the maps still do not look at the key or the ID, and the homography from windows is unchanged, so the bound of `H` (at most `(2 + K) · 64c² = 4,096` hypotheses, 6.2 · 10⁻⁵ per image under the fair-coin model) is unchanged.

The free-place case matters: on periodic texture 40 rotated by 5° with JPEG 75, the only map chosen was the JPEG block grid at scale 0.75 (axis-aligned, score 0.257), and the tile's map (0.174) was below the full range's floor of 0.193; with the rule it takes the free place and the image is read (`Z_min` 0.66). The level before 2026-12-02 did not read it either (`2026-12-02-scale-default.md`, 861 of 1,152 periodic geometric trials before and after); why the tile's map reads here was not examined.

Considered and not tried: a third place (`K = 3`) for the old range, which would raise the bound to 5,120 hypotheses; dropping lattices near 8-pixel multiples (the JPEG grid), which the measurements below did not need.

## Nothing read before was lost (trial by trial)

"Before" is level `H` of `2026-12-02-scale-default.md` (a build of the commit before this change, from the development history before this repository), "after" the level of this report; both runs of each set were made on this machine. Reads: detected with the right ID at `τ = 0`. "Maps" is the mean number of maps searched per unmarked trial, the identity and the homography included (decodable hypotheses / 1,024). "Other maps" counts the trials, marked and unmarked, whose estimated maps differ.

| Set | Images | Marked trials | Reads before → after | Lost | Gained | Unmarked trials, same decision | Maps per unmarked trial | Other maps |
|---|---|---|---|---|---|---|---|---|
| Standard (15 conditions) | synthetic 100 | 1,500 | 1,500 → 1,500 | 0 | 0 | 1,500 of 1,500 | 1.89 → 1.93 | 368 |
| | real 40 | 600 | 582 → 582 | 0 | 0 | 600 of 600 | 1.71 → 1.71 | 116 |
| | periodic 48 | 720 | 593 → 593 | 0 | 0 | 720 of 720 | 3.05 → 3.29 | 386 |
| | phone synthetic 20 | 300 | 300 → 300 | 0 | 0 | 300 of 300 | 1.58 → 1.62 | 67 |
| | phone real 40 | 600 | 600 → 600 | 0 | 0 | 600 of 600 | 1.19 → 1.19 | 87 |
| Geometric (24) | synthetic 100 | 2,400 | 2,399 → 2,399 | 0 | 0 | 2,400 of 2,400 | 1.61 → 1.65 | 268 |
| | real 40 | 960 | 877 → 877 | 0 | 0 | 960 of 960 | 1.29 → 1.30 | 39 |
| | periodic 48 | 1,152 | 861 → 862 | 0 | 1 | 1,152 of 1,152 | 2.98 → 3.22 | 486 |
| Perspective (16) | synthetic 100 | 1,600 | 1,594 → 1,594 | 0 | 0 | 1,600 of 1,600 | 1.57 → 1.59 | 117 |
| | real 40 | 640 | 535 → 535 | 0 | 0 | 640 of 640 | 1.30 → 1.30 | 22 |
| | periodic 48 | 768 | 505 → 506 | 0 | 1 | 768 of 768 | 2.72 → 2.85 | 202 |
| Flips (15) | synthetic 100 | 1,500 | 1,125 → 1,125 | 0 | 0 | 100 of 100 | 1.55 → 1.57 | 39 |
| | real 40 | 600 | 376 → 376 | 0 | 0 | 40 of 40 | 1.27 → 1.27 | 4 |
| Downscales (10) | synthetic 100 | 1,000 | 921 → 921 | 0 | 0 | 1,000 of 1,000 | 2.41 → 2.45 | 931 |
| | real 40 | 400 | 360 → 360 | 0 | 0 | 400 of 400 | 2.31 → 2.33 | 353 |
| | periodic 48 | 480 | 359 → 359 | 0 | 0 | 480 of 480 | 3.10 → 3.30 | 546 |
| | phone synthetic 20 | 200 | 186 → 186 | 0 | 0 | 200 of 200 | 1.73 → 1.77 | 182 |
| | phone real 40 | 400 | 384 → 384 | 0 | 0 | 400 of 400 | 1.20 → 1.20 | 293 |
| **All** | | 15,820 | 14,057 → 14,059 | **0** | 2 | 13,860 of 13,860 | 1.95 → 2.02 | |

Every "before" count, and its mean maps per unmarked trial, equals the "after" figure of `2026-12-02-scale-default.md`.

- **The lost trial is read again**: periodic texture 8, `keystone-left-4+jpeg-75-420`. Before, the two places held the weave's lattice (scores 0.0652 and 0.0646); after, the weave's best estimate and the tile's map (`[0.998, −0.001, 0.001, 0.979]`, score 0.0630), which reads the right ID with `Z_min` 0.29 and p-value 4.6 · 10⁻⁵, as the level before 2026-12-02 did.
- **The other gain**: periodic texture 40, `rotate-5+jpeg-75-420`, in the free place (above).
- **Where the maps change.** Most of the "other maps" trials are downscales and periodic textures, whose best maps lie below 0.8 and where the rule adds or swaps in a map of the old range. On the downscales that map is a lattice of the content or the JPEG grid, never the one that read: no downscale read changed.

## False positives

No unmarked trial was detected before or after (13,860 each). The rule raises the mean number of maps searched per unmarked trial from 1.95 to 2.02 (most on periodic textures, up to +0.24), within the at most 4 maps the bound counts. Syndrome weights of the unmarked hypotheses against `B(32, 1/2)`, all sets pooled (observed / expected number of hypotheses with weight at most `w`):

| Build | Decodable hypotheses | `w ≤ 3` | `w ≤ 4` | `w ≤ 6` | Smallest p |
|---|---|---|---|---|---|
| before | 27,718,907 | 28 / 35.4 | 213 / 267.5 | 6,251 / 7,415.5 | 1.4 · 10⁻⁴ |
| after | 28,667,450 | 28 / 36.6 | 227 / 276.7 | 6,493 / 7,669.3 | 1.4 · 10⁻⁴ |

Observed counts stay below the model's expectation. None of this is a measurement of a rate near the bound.

## Default level `L` unchanged

`rakkan-eval --synthetic 100` gives `summary.md` `e0908deb34a8b7529b720367d60e37d4b0b754052415ac19cc4ad33dafabfcab`, `trials.jsonl` `f278a6b3b13f19a88cdfccd0663c0e434a24e44fb0fd39fc7ee2e580961b8619`, `images.jsonl` `664c039f1654d8fe1f1e5fca3a5b6f764257809c2302ad9ca2027388c12d9446`, and `--images datasets/wallpaper-pd-cc0/png` gives `b46d409c…10dd`, `d16c4c55…56e3`, `df58abd5…ad0f`, all as in `2026-12-01-levels.md` (checked with the final binary). `L` has no synchronization, so the rule cannot reach it.

## Tests

`cargo test --release --locked`, all pass. New:

- `a_wider_range_keeps_a_place_for_the_narrow_range` (sync): the selection of step 4 on given maps. The weave's two estimates at scale 0.76 and the tile's map at 1 give the weave and the tile; a tile map below the full range's floor but above `min_score` takes a free place; below `min_score` it does not; a map of the old range already chosen, or the default range, changes nothing; the identity is not reserved, and the old range's own relative floor applies. Fails without the rule (checked: the first case gives the weave's two estimates).

`estimate` now calls `select`, and the range checks of `lattices` call `in_scale_range`; both are the same arithmetic as before (the before and after runs agree on every trial whose maps did not change).

## Run

```
cargo build --release --locked
git archive "$BEFORE_COMMIT" | tar -x -C BEFORE && (cd BEFORE && cargo build --release --locked)   # the commit before the change; not in this repository
for E in BEFORE/target/release/rakkan-eval ./target/release/rakkan-eval; do
  for s in "syn:--synthetic 100" "real:--images datasets/wallpaper-pd-cc0/png" "per:--periodic 48" \
           "phs:--synthetic 20 --fit 1080x2400" "phr:--images runs/real-native --fit 1080x2400"; do
    for c in "" --geometric --perspective --flips --downscales; do   # the sets of the table only
      $E ${s#*:} --level H $c --p-value --out runs/...
    done
  done
done
$E --synthetic 100; $E --images datasets/wallpaper-pd-cc0/png                                   # the default
```

- `runs/real-native` holds the native-resolution squares of `2026-12-01-capacity.md`, rebuilt as in `2026-12-02-scale-default.md` (`rakkan-prepare` of each download at the side `min(W, H)`). The dataset was fetched with `DELAY=30 datasets/wallpaper-pd-cc0/fetch.sh` (Commons answered 429 several times; the script was rerun until it finished) and all 40 downloads and PNGs matched the SHA-256 of `manifest.tsv`.
- Rust 1.97.1, `Cargo.lock` unchanged, no new dependency; `rakkan-detect` depends only on `rakkan-format`. 4 threads, Intel Xeon, one run at a time.

## What was not verified

- `--any-level` (the pooled detector of `L` and `H`): it runs the same `H` search, but was not rerun.
- Detection time: the rule adds no estimate, but a map it adds in a free place costs one more resample and phase search on those trials (2–8 % more maps per unmarked trial on the sets above, up to 8 % on periodic textures).
- Periodic content with a period below 0.8 times the tile's that also outscores the tile within the old range, or more than one such texture; and the other items of `2026-12-02-scale-default.md`'s list.
