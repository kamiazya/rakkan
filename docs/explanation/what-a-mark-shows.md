# What a mark can and cannot show

A detected mark shows that the image carries the pattern that a given key and ID produce, with a stated chance of a false detection. It does not show more than that:

- **Not ownership, authorship or legal status.** Anyone who holds the key can embed any ID, and the ID means only what the party that assigned it says it means.
- **Not that the image is unmodified.** The mark is designed to survive some processing, so its presence says nothing about edits made afterwards.
- **Not tamper-proof.** The mark is weak by design (at the default level it changes the blue channel by one 8-bit step). Resizing without the original size, strong blurring or noise, regeneration by a model, or anyone who knows the key can remove it or make it unreadable. An image without a readable mark may still have been marked.
- **Not certain.** The chance of a false detection is an estimate under a model in which an unmarked image's bits behave like fair coins: at most 1.5 · 10⁻⁸ per image at the default level `L`, 1.5 · 10⁻⁵ at `M` and 6.2 · 10⁻⁵ at `H` ([specification](../reference/specification.md), section 16). It is not a bound on real images.

## What the p-value means

Every detection comes with a p-value: an upper bound on the chance that an image without this mark gives a result at least as strong. It counts every hypothesis the detector tried (phases, scale factors and estimated geometries), so a detector that searches harder pays for it with a larger bound. Like the false-detection chance above, it holds under the fair-coin model, not for real images in general. The [p-value report](../contributing/results/2026-12-01-p-value.md) checks it against 13,500 unmarked trials.

## What has been measured

The measurements are on a small set:

- At the default level `L`, 39 of 40 untransformed real images were read ([robustness levels report](../contributing/results/2026-12-01-levels.md)). The 40 images are public-domain and CC0 wallpapers chosen by hand ([datasets/wallpaper-pd-cc0](../../datasets/wallpaper-pd-cc0/README.md)), not a random sample.
- No unmarked image was detected in any of the 17,640 unmarked trials of the level runs. With no event observed, `n` trials bound the rate only at about `3 / n` per configuration, far above the estimate.
- `L` does not survive JPEG or resizing. `M` reads JPEG down to quality 50 on most of the images; `H` adds rotations, aspect changes and keystones. `H` also reads images downscaled to 75 % and 50 % without knowing the original size ([downscales report](../contributing/results/2026-12-02-scale-default.md)); `M` reads them only with the optional [scale search](../how-to-guides/read-downscaled-images.md), and `L` not at all ([scale search report](../contributing/results/2026-12-01-scale-levels.md)).

To pick a level from these numbers, see [choose a level](../how-to-guides/choose-a-level.md). Every report is listed in [results](../contributing/results/README.md).
