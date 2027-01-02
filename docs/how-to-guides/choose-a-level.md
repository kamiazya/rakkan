# Choose a level

A level fixes how strongly the mark is embedded and how hard the detector searches. A stronger level survives more processing, is more visible, and gives a higher chance of a false detection. Pick the weakest level that survives what will happen to your images.

| Level | Survives (measured on 40 real images) | Does not survive | Change of the image (PSNR) | False detections per image, estimated |
|---|---|---|---|---|
| `L` (default) | lossless storage, crops | any JPEG, any resize | at least 52.9 dB | 1.5 · 10⁻⁸ |
| `M` | JPEG down to quality 50, crops | rotation, aspect change, perspective; a resize, unless you [search the scale](read-downscaled-images.md) | at least 42.1 dB | 1.5 · 10⁻⁵ |
| `H` | JPEG, crops, rotations up to ±10°, aspect changes, perspective, downscales to 75 % and 50 % | stronger downscales, blurring, regeneration by a model | at least 36.0 dB | 6.3 · 10⁻⁵ |

The counts behind this table are in the [robustness levels report](../contributing/results/2026-12-01-levels.md) and, for downscales, the [downscales report](../contributing/results/2026-12-02-scale-default.md). "Survives" means most of the images were read, not all: after a crop to 50 % of each side, for example, `L` was read in 37 of the 40 images, `M` in 25 and `H` in 29. The images were 512 × 512 pixels. Smaller ones lost more: at 230 × 512, the same crop left 27, 12 and 24 of 40. Larger ones [lost less](#check-the-size-of-the-image). The reports give the numbers per condition. Apart from JPEG after another change, few combinations were measured, and surviving each change does not mean surviving two together: of 40 real images that measured 512 × 512 pixels before the change, `H` read 37 that were reduced to 60 %, 34 that were also tilted (the top edge 8 % shorter than the bottom one), and 23 that were then saved as JPEG at quality 75 as well ([report](../contributing/results/2027-01-02-second-reading.md); the detector was tuned on the same 40 images). The PSNR (over R, G and B) holds for every image in which one ID is embedded once, before it is saved or processed further, because the mark moves each value by at most 1, 2 or 4 of its 8-bit steps, at `L` only the blue one. It does not say whether somebody sees the mark, which also depends on the image and the screen. The false-detection column is an estimate under a model in which an unmarked image's bits behave like fair coins ([specification](../reference/specification.md), section 16).

## Embed and read at a level

Use the same level on both sides:

```rust
use rakkan_detect::{Decision, LevelDetector};
use rakkan_format::{Key, Level};

let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");
let (width, height, channels) = (256, 256, 3);
let mut state = 1u32;
let mut pixels: Vec<u8> = (0..width * height * channels)
    .map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        100 + (state % 7) as u8
    })
    .collect();

rakkan_embed::embed_level(&key, 42, Level::M, &mut pixels, width, height, channels);

let detector = LevelDetector::new(Level::M);
let found = detector.detect(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
assert_eq!(detector.hypotheses(), 1024);
assert!(detector.fair_coin_bound() < 2e-5);
```

`rakkan_embed::embed` and `rakkan_detect::detect` are the same as `embed_level` and `LevelDetector` at `Level::L`. A level can also be named at run time with `Level::from_name("H")`.

## Check the size of the image

`embed` does not report an image that is too small to be read back. In the [image size report](../contributing/results/2026-12-01-capacity.md), these were the smallest sizes at which at least 36 of the 40 real images were read:

| Level | Not processed | After JPEG, quality 95 to 75 | After JPEG, quality 50 | After a crop to 50 % of each side |
|---|---|---|---|---|
| `L` | 135 × 300 | not at any size | not at any size | 540 × 1200 |
| `M` | 360 × 800 | 360 × 800 | 540 × 1200 | 720 × 1600 |
| `H` | 230 × 512 | 230 × 512 | 230 × 512 | 540 × 1200 |

The crop column gives the size before the crop. The report tried a fixed list of sizes, all close to 9:20, with the wallpapers scaled to fit, so take these as a guide and not as a limit that holds for your images. From 540 × 1200 up, some or all of the wallpapers were enlarged, which makes them smoother; photographs taken at those sizes may read less well.

## Do not enlarge the image

The detectors of `L` and `M` expect the image at its original size. `H` estimates the scale, up to 1.25 times the original size ([specification](../reference/specification.md), section 15). In the [rotation and scale report](../contributing/results/2026-12-04-logpolar-candidates.md), it read all 40 synthetic images enlarged to 120 %, and none of 96 images (synthetic, periodic and real) enlarged to 140 %. Sizes in between were not measured there.

## Read back the file you deliver

A mark that reads from the pixels in memory can still be lost when the image is saved. Before you deliver an image:

1. Embed, then save it in the format, quality and size that you will deliver.
2. Decode that saved file again. Do not reuse the pixels you embedded into.
3. Run the detector of the same level on the decoded pixels, and check that the answer is `Detected` with your ID.

If it is not, see [when the mark is not read](#when-the-mark-is-not-read), and start again from the unmarked original. This checks one file, once: a service that compresses or resizes the image again can still remove the mark.

Two things that `embed` does not report show up here:

- **The image already has a mark of the same key and level, with another ID.** The two marks cancel each other in part, and as a rule neither can be read. In the test `a_second_id_at_the_same_level_destroys_both_marks`, 40 of 40 such synthetic images (256 × 256, 20 at `L` and 20 at `M`, with random keys and IDs) gave `NotDetected`. If the patterns of the two IDs are close, one of the IDs can still be read, so do not count on this to remove a mark. Keep the unmarked original, and embed each ID in a copy of it.
- **Some IDs give a weaker mark than others.** With each key, the pattern of some IDs brightens many more pixels than it darkens, or the reverse. The detector subtracts the average brightness, and part of such a pattern goes with it. An extreme example, with the key `rakkan-poc` at `L`, is ID 489070331, which brightens 9 of every 64 pixels and darkens the other 55. In the test `an_uneven_id_gives_a_weaker_mark`, it was read in none of 10 images of strong synthetic noise (up to 20 levels up or down, 512 × 512), and ID 42, which brightens 39 of 64, in all 10. In weak noise (up to 3 levels) both were read in all 10. If an ID is not read and the image has no mark yet, try another ID or a stronger level.

## When the mark is not read

`decide` gives `NotDetected` when the detector could read bits but found no mark with this key, and `Unknown` when it cannot give one answer ([specification](../reference/specification.md), section 6). Neither shows that the image was never marked.

| Answer | What to suspect | What to do |
|---|---|---|
| `NotDetected` | The image was marked at `L`, then saved as JPEG or resized | The mark is lost. Embed again in the original: at `M` if the image will only be saved as JPEG, at `H` if it will be downscaled |
| `NotDetected` | The reader uses another level or key | Use those of the embedding, or [read without knowing the level](read-without-knowing-the-level.md) |
| `NotDetected` | The width and height passed to the reader are swapped or wrong, or, at `L`, the channels are in another order (BGR, for example) | Pass the width, the height and the number of channels of the decoded image, with the channels in the order red, green, blue, then alpha if there is one. If the buffer length does not match them, the reader panics instead |
| `NotDetected` | The image was marked at `M` and downscaled | Resize it back to the original size if you know it, or [search the scale](read-downscaled-images.md), at 70 times the false-detection bound |
| `NotDetected` | The image was marked twice with the same key and level, with different IDs | Expect both marks to be lost. Embed one ID in the unmarked original |
| `NotDetected` | The image is too small | Compare it with the size table above. Embed again in a larger original; a stronger level can need a larger image, not a smaller one |
| `NotDetected` | The image was processed beyond what its level survives | Embed again in the original, at a stronger level |
| `NotDetected` | The ID gives a [weak mark](#read-back-the-file-you-deliver), and the image has strong detail | Embed another ID in the unmarked original, or use a stronger level |
| `NotDetected` | There was no mark | Nothing. The detector cannot tell this from a lost mark |
| `Unknown`, `found.decodable` is 0 | Nothing could be decoded: the image is flat and has no mark left, or it is too small to hold the pattern | If it is too small, use a larger image; a stronger level does not help, because the tile of `M` and `H` is larger (32 pixels, against 8 at `L`). If a flat image lost its mark, embed again in the original, at a stronger level |
| `Unknown`, `found.passing` holds different IDs | Two IDs passed the check | Do not pick one. If the image you have just embedded already gives this, use another ID in the unmarked original: [a few IDs always do at `L`](../contributing/results/2026-12-04-risky-ids.md) |
| `Unknown`, `found.passing` holds one ID | The mark is weaker than the threshold given to `decide` | Treat it as not read |

Do not try more levels, keys or scales until one of them answers: every search adds to the chance of a false detection. The two searches linked above count this in their bound; trying by hand does not.

## If you do not know the level at reading time

A detector told the wrong level does not read the mark. If images of several levels reach the same reader, [read without knowing the level](read-without-knowing-the-level.md).

## Check the cost on your own images

The measurements are on 40 hand-picked wallpapers and 100 synthetic images, not on your images. To measure a level on a folder of PNG files, run the evaluation harness:

```sh
cargo build --release --locked -p rakkan-eval
./target/release/rakkan-eval --images path/to/pngs --level M --out runs/my-images-m
```

It writes `summary.md` with the read rate per condition, the PSNR and the unmarked trials.
