# Level H on images that are reduced and tilted (2026-12-31)

**Level `H` now takes the reference of its homography from the full scale range when the image looks reduced. On images that were reduced to 75, 60 or 50 % and then given a keystone, it read 1,388 of 3,114 marked trials, against 641 before: 1.5 times as many on real images of 512 pixels, 2.0 times at 800 pixels and 3.1 times on periodic textures. In these sets and in the perspective, geometric and downscale sets, no trial that was read before was lost, no unmarked image was detected (11,914 trials) and no wrong ID was read. A search for failures did find losses: 7 of 600 synthetic images made for it, none of them reduced, were read before and are not read now.** The hypotheses stay at 4,096 per image and the bound at 6.2 · 10⁻⁵. These are counts on the images below, not a guarantee. Images reduced to 50 %, tilted and then saved as JPEG 75 are still mostly unread (5 of 120 real ones).

**Question.** [Issue 182](https://github.com/kamiazya/rakkan/issues/182) found that level `H` reads reduced images and tilted images, but far fewer that are both. Can the reference come from the full range without losing what is read today?

## Cause and rule

The homography is fitted to a 3 × 3 grid of windows, near a reference map of the whole plane. The reference came from the default range (scales from 0.8) whenever that range yielded a map. On a reduced image it does yield one: a sublattice of the tile's lattice, √2 times or twice as large. The windows then often agreed on no homography, or on a wrong one.

The rule (specification, section 15, "Homography from the default range, unless the image is reduced"):

1. If the best map of the default range is a proper sublattice of the full range's best map, by the densest-lattice rule already in use, try the full range first, as reference and for the windows.
2. Take that homography only if it is accepted and its scale `√det A` is below 0.8.
3. Otherwise fit in the default range, as before.

There is no new constant, and still at most one homography is searched. The rule does not look at the key or the ID. If the full range's fit is not at a scale below 0.8, the result is that of the old rule by construction. Otherwise a read can be lost (see "Reads that are lost").

## Rules that lost reads

| Rule | What it lost |
|---|---|
| Always use the full range | 15 reads of 40 real and 48 periodic images under one change alone |
| Use the full range if the default one is a sublattice, without falling back | 1 read (a periodic texture under a 12 % keystone) |
| The same with the fall back of step 3, without step 2 | None on 96 periodic, 60 synthetic and 77 real images. A search over checks laid on small unreduced planes (512 pixels, chips of 2, no error correction) then found 39 cases where the rule switched: 2 reads lost, 2 gained |

Step 2 was added after the last row. It was then measured with other IDs, other periodic textures and other noise, and the conditions for accepting it were written down before the run: at least 1.2 times the reads on reduced and tilted real images, both at 512 and at 800 pixels, no read lost in the other sets or on the checks, no detection on unmarked images and no wrong ID. All held. The real images are the same ones as in the earlier runs. On the same kind of checks with other noise, all 406 planes, 27 of which tried the full range, gave the same homography as before.

## Results

Reads (the right ID at `τ = 0`), before → after. "Reduced and tilted" are the 18 conditions with a keystone of the table below.

| Images | Reduced and tilted | Perspective | Geometric | Downscales |
|---|---:|---:|---:|---:|
| 40 real, 512 × 512 | 261 → 398 of 720 | 535 → 535 of 640 | 887 → 887 of 960 | 366 → 367 of 400 |
| 96 periodic, 512 × 512 | 206 → 634 of 1,728 | 940 → 940 of 1,536 | 1,633 → 1,633 of 2,304 | 685 → 686 of 960 |
| 37 real, 800 × 800 | 174 → 356 of 666 | 469 → 469 of 592 | not run | 348 → 349 of 370 |

The 40 real images by condition (in brackets, the 37 larger ones):

| Reduced to | Then | Without JPEG | With JPEG 75 |
|---|---|---:|---:|
| 75 % | nothing | 39 → 39 (37 → 37) | 37 → 37 (37 → 37) |
| | keystone 4 % | 32 → 34 (27 → 33) | 29 → 33 (21 → 33) |
| | keystone 8 % | 25 → 32 (14 → 25) | 21 → 29 (11 → 25) |
| | keystone 4 % from the left | 24 → 33 (18 → 34) | 20 → 30 (7 → 33) |
| 60 % | nothing | 37 → 37 (34 → 34) | 34 → 34 (33 → 33) |
| | keystone 4 % | 25 → 29 (23 → 31) | 12 → 24 (9 → 17) |
| | keystone 8 % | 17 → 24 (12 → 19) | 5 → 12 (3 → 6) |
| | keystone 4 % from the left | 17 → 32 (10 → 27) | 7 → 21 (2 → 13) |
| 50 % | nothing | 36 → 37 (34 → 34) | 27 → 27 (27 → 27) |
| | keystone 4 % | 12 → 20 (11 → 22) | 0 → 1 (0 → 1) |
| | keystone 8 % | 9 → 17 (3 → 8) | 0 → 1 (0 → 1) |
| | keystone 4 % from the left | 6 → 23 (3 → 26) | 0 → 3 (0 → 2) |

**False positives.** No detection in 11,914 unmarked trials, before or after. An accepted homography adds 1,024 hypotheses, and it is accepted a little more often: the mean number of maps searched per unmarked trial went from 3.19 to 3.22 over the 24 conditions of the new set on the periodic textures, and stayed the same to three decimals on the real images. The maximum, and with it the bound of level `H`, is unchanged.

**Time.** One thread, 6 synthetic images, two runs each, mean per detection: 113 → 143 ms on the downscale-and-perspective set, 184 → 215 ms on the downscale set, and 470 → 452 ms on the perspective set, where the difference is taken for noise. The full range is now searched on the whole plane of every image, and in the windows where it is tried. The autocorrelation of the plane and of each window is computed once for both ranges.

## Reads that are lost

After the sets above, an independent review searched for images on which the new rule fails. The images are not reduced: the mark at strength 4 under a keystone of about 6 % (`g = (0, 10⁻⁴)`; 0.8 · 10⁻⁴ at 800 pixels), a random texture that repeats every 16 pixels, exactly half the tile, and follows the keystone with the mark, and uniform noise. Four settings, with 50 seeds each: texture of ±8 levels and noise of ±44, ±12 and ±50, ±12 and ±60, ±16 and ±50.

| Side | Images | Right homography replaced by one at half the scale | Read before, not now | Read now, not before |
|---|---:|---:|---:|---:|
| 640 | 200 | 8 | 5 | 0 |
| 720 | 200 | 6 | 2 | 0 |
| 800 | 200 | 0 | 0 | 0 |

On such an image the texture has the lattice of a tile at half the size, so it looks like a reduced image, and the windows agree on that scale. The settings were chosen to make the rule fail, so these counts say nothing about how often it happens on other images. The search was not part of the conditions written down before the run. The rule was not changed after it: each further condition would again have to be tested on new images.

Searching both homographies would avoid these losses, at the price of a fifth map: up to 5,120 hypotheses per image instead of 4,096, and a bound of level `H` higher by the same factor. This was not built or measured.

## Images and conditions

- Real: the 40 images of `datasets/wallpaper-pd-cc0`, prepared by `fetch.sh` at 512 × 512. The larger ones are the same downloads prepared with `rakkan-prepare IN OUT.png 800`, without the three whose shorter side is below 800 pixels (19, 26 and 27).
- Periodic: 96 textures of `--periodic 96 --image-seed f00d5`.
- IDs from `--eval-seed 20270404`.
- `--downscales --perspective` is new in the harness: downscales to 75, 60 and 50 % by the Triangle filter without the original size, each alone and followed by three keystones, each also followed by JPEG 75 (4:2:0).

## Reproduce

"After" is the version that adds this report. "Before" is the same build with the old rule in `estimate_homography` (that of `2964f307`, whose harness does not have the combined conditions). Raw output is not in the repository.

```sh
cargo build --release -p rakkan-eval
for images in "--images datasets/wallpaper-pd-cc0/png" "--images LARGER" "--periodic 96 --image-seed f00d5"; do
  for set in "--downscales --perspective" --perspective --geometric --downscales; do
    ./target/release/rakkan-eval $images --eval-seed 20270404 --level H $set --out runs/out
  done
done
```

Three tests of `rakkan-detect` cover the rule. `a_reduced_image_is_fitted_to_the_denser_lattice` fails if the full range is never tried, `a_lattice_of_the_content_is_not_taken_for_a_reduced_image` if it is tried for every image (without the condition of step 1, one read of the 96 periodic textures under perspective was lost), and `a_full_range_fit_does_not_replace_that_of_an_image_at_its_size` if step 2 or 3 is left out. They do not fix the exact limits: with 0.99 in place of 0.8 in step 2, they still pass. The output of `rakkan-eval --synthetic 100` that CI compares (the default level, not `H`) is unchanged.

## What this does not show

- Photographs taken of a screen or a print: the distortions are computed.
- Keystones above 8 % on reduced images, and reductions below 50 %.
- Real images above 800 pixels.
- How often a read is lost on real images outside the 40 measured here. The synthetic images above show that reads can be lost; none was lost on the real ones.

This report makes the counts for reduced and tilted images in issue 182 stale. The earlier reports measured reductions and perspective apart, and were not run again.
