# A second reading of reduced images at level H

**Level `H` now reads an image that it finds to be reduced a second time, with a prefilter window of 8 × 8 pixels instead of 32 × 32 and without correcting a bit.** On images reduced to 75, 60 or 50 % and then tilted, the reads went from 2,660 to 3,405 of 4,914. In 10,032 marked trials, no trial that was read before was lost. There was no detection and no wrong ID in 17,232 unmarked trials, before or after. The fair-coin bound per image went from 6.20 · 10⁻⁵ to 6.27 · 10⁻⁵.

**No photograph outside the 40 used to choose this design was measured.** New ones were to be collected first, but the site they were to come from refused the requests. The only images here that played no part in choosing it are 100 synthetic ones.

## Question

[The report on reduced and tilted images](2026-12-31-downscaled-perspective.md) found the right homography for many images that were still not read. The prefilter divides the image by its local contrast in a window of one whole tile (32 × 32 pixels at chip size 4). Does a smaller window read more of these images, without losing any and without raising the bound much?

## Change

Under every searched map that scales by less than 0.8, the resampled plane is now read twice: as before, and once more after the prefilter of chip size 1, whose window is 8 × 8 pixels, accepting only an exact packet. Both readings are pooled ([specification](../../reference/specification.md), section 15). The estimate of the lattice, the maps, the mark and the format do not change.

Three choices were made on trial versions, before the run below:

- **Added, not put in place of the first reading.** With the 8 × 8 window in place of the large one, 121 of 5,464 reads were lost on the same kinds of images. The large window holds every position of the tile equally often, so subtracting its mean never turns a sign around; the small one does not have this property.
- **No correction in the second reading.** With one corrected bit as in the first reading, the three sets of real and periodic images below gained 763 reads on reduced and tilted images instead of 568, and under 50 %, a keystone and JPEG 75 together 133 instead of 54. The bound would have been 10.85 · 10⁻⁵ instead of 6.27 · 10⁻⁵.
- **8 × 8 pixels and the limit 0.8.** The window was chosen on the 40 real images at 512 × 512. The limit is the lower end of the scale range that the detector had before it looked for reduced images.

## Conditions

The comparison, its images and the rules below were written down before the run. The change was not to be made if a trial read before was lost, if false or wrong detections increased, if the new build differed in any decision or ID from the trial version, or if neither set of images that had not been used before gained a read on reduced and tilted images. None of these happened. The second of those two sets is not published, and is left out of every number in this report; it lost no read.

## Results

Reads (the right ID at `τ = 0`), before → after. "Reduced and tilted" are the 18 conditions with a keystone of `--downscales --perspective`, "hardest" the three of them at 50 % with JPEG 75, and "reduced" the 6 without a keystone.

| Images | Reduced and tilted | Hardest | Reduced |
|---|---:|---:|---:|
| 100 synthetic, 512 × 512, not used before | 1,312 → 1,489 of 1,800 | 1 → 29 of 300 | 539 → 540 of 600 |
| 40 real, 512 × 512 | 395 → 500 of 720 | 1 → 10 of 120 | 207 → 214 of 240 |
| The same photographs at 800 × 800, 37 of them | 309 → 448 of 666 | 0 → 21 of 111 | 197 → 205 of 222 |
| 96 periodic, 512 × 512 | 644 → 968 of 1,728 | 4 → 28 of 288 | 410 → 462 of 576 |

Images reduced to 50 %, tilted and saved as JPEG at quality 75 are still mostly not read.

The 40 real images by condition (in brackets, the 37 at 800 × 800):

| Reduced to | Then | Without JPEG | With JPEG 75 |
|---|---|---:|---:|
| 75 % | nothing | 40 → 40 (37 → 37) | 38 → 38 (36 → 36) |
| | keystone 4 % | 36 → 37 (31 → 34) | 33 → 35 (32 → 34) |
| | keystone 8 % | 29 → 36 (25 → 32) | 25 → 30 (21 → 29) |
| | keystone 4 % from the left | 36 → 39 (33 → 34) | 33 → 35 (31 → 33) |
| 60 % | nothing | 37 → 37 (34 → 34) | 33 → 35 (34 → 35) |
| | keystone 4 % | 29 → 36 (27 → 31) | 21 → 30 (13 → 21) |
| | keystone 8 % | 23 → 34 (18 → 26) | 18 → 23 (3 → 11) |
| | keystone 4 % from the left | 32 → 34 (23 → 31) | 17 → 27 (6 → 19) |
| 50 % | nothing | 36 → 37 (32 → 33) | 23 → 27 (24 → 30) |
| | keystone 4 % | 22 → 31 (21 → 29) | 1 → 6 (0 → 7) |
| | keystone 8 % | 18 → 32 (6 → 30) | 0 → 1 (0 → 5) |
| | keystone 4 % from the left | 22 → 31 (19 → 33) | 0 → 3 (0 → 9) |

**Other conditions**, on the 40 real images at 512 × 512: 577 → 580 of 600 in the standard set, 885 → 885 of 960 in the geometric set and 1,520 → 1,543 of 1,920 in the rotation-and-scale set.

**False positives.** No detection and no wrong ID in 17,232 unmarked trials: one for each of the 10,032 marked ones, and 7,200 on 300 further periodic textures. This does not check the bound: even at the bound, about one detection would be expected in that many trials. On the 300 textures, the mean number of hypotheses per trial went from 3,314 to 4,020; the largest number in any trial was 7,168, the most the level allows.

**The bound** is `(4,096 · 65 + 3,072 · 1) · 2⁻³² = 6.27 · 10⁻⁵`. It is an estimate for read bits that are independent fair coins, averaged over keys. It is neither a rate measured on images nor a statement about one key ([specification](../../reference/specification.md), section 16).

**Time.** Mean per detection, four images at a time, with other programs running on the same machine: between 8 % less and 23 % more, depending on the set (for example 161 → 186 ms for the reduced and tilted real images at 512 × 512). The second reading can only add work, so the 8 % shows the size of the noise. A careful measurement was not made.

## Images that were lost by an earlier change

The [report on reduced and tilted images](2026-12-31-downscaled-perspective.md) found seven synthetic images that an earlier change had stopped reading, in a search over 600 images made to break it. None is reduced, but the detector takes each for an image at half its size. All 600 were read again before and after this change: 502 are read by both, 98 by neither, and no wrong ID was read.

**The seven are still not read.** The second reading runs on them, under the same wrong fit. `known_lost_reads_under_a_texture_of_half_the_tile` in `rakkan-detect` records this present result, so that a later change that reads one of them shows up.

## Reproduce

"After" is the version that adds this report, "before" its parent `a57709cf`. The level without the second reading can also be run with the current harness: the flags of level `H` (specification, section 16, "Harness") without `--sync-reread`. Raw output is not in the repository.

```sh
cargo build --release -p rakkan-eval
run() { ./target/release/rakkan-eval "$@" --level H --out runs/out; }
both="--downscales --perspective"
real="--images datasets/wallpaper-pd-cc0/png"
run --synthetic 100 --image-seed 0d44f1 --eval-seed 20270106 $both
run $real --eval-seed 20270106
run $real --eval-seed 20270106 --geometric
run $real --eval-seed 20270106 --rotscale
run $real --eval-seed 20270105 $both
run --images LARGER --eval-seed 20270105 $both
run --periodic 96 --image-seed 0b22df --eval-seed 20270105 $both
run --periodic 300 --image-seed 0c33e0 --eval-seed 20270105 --amplitudes none $both
```

The real images are those of `datasets/wallpaper-pd-cc0`. `LARGER` holds the same downloads prepared with `rakkan-prepare IN OUT.png 800`, without 19, 26 and 27, whose shorter side is below 800 pixels.

`level_h_reads_scaled_down_images_a_second_time` in `rakkan-eval` fails if the second reading is left out, corrects a bit, runs on an image that was not reduced below 0.8, or drops a pass of the first one. The output of `rakkan-eval --synthetic 100` that CI compares (the default level) is unchanged.

## What this does not show

- Photographs outside the 40 used to choose the window and to decide on the correction. The 800 × 800 images are the same photographs, and the periodic ones were also used for the second decision.
- That no read can be lost. If the second reading passes with another ID, the answer becomes `unknown`. This did not happen here.
- Why the smaller window reads more. Its effect was measured, not explained.
- Photographs taken of a screen or a print: the distortions are computed. Keystones above 8 % and reductions below 50 % were not measured.
- The false-detection rate on images, for the key in use or any other.

This report makes the counts for reduced images in the earlier reports stale. They were not run again.
