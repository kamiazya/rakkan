# Choose a level

A level fixes how strongly the mark is embedded and how hard the detector searches. A stronger level survives more processing, is more visible, and gives a higher chance of a false detection. Pick the weakest level that survives what will happen to your images.

| Level | Survives (measured on 40 real images) | Does not survive | Visibility (PSNR) | False detections per image, estimated |
|---|---|---|---|---|
| `L` (default) | lossless storage, crops | any JPEG, any resize | about 53 dB | 1.5 · 10⁻⁸ |
| `M` | JPEG down to quality 50, crops | rotation, aspect change, perspective; a resize, unless you [search the scale](read-downscaled-images.md) | about 42 dB | 1.5 · 10⁻⁵ |
| `H` | JPEG, crops, rotations up to ±10°, aspect changes, perspective, downscales to 75 % and 50 % | stronger downscales, blurring, regeneration by a model | about 36 dB | 6.2 · 10⁻⁵ |

The counts behind this table are in the [robustness levels report](../contributing/results/2026-12-01-levels.md) and, for downscales, the [downscales report](../contributing/results/2026-12-02-scale-default.md). "Survives" means most of the images were read, not all; the reports give the numbers per condition. The false-detection column is an estimate under a model in which an unmarked image's bits behave like fair coins ([specification](../reference/specification.md), section 16).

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
let (found, _maps) = detector.detect(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
assert_eq!(detector.hypotheses(), 1024);
assert!(detector.fair_coin_bound() < 2e-5);
```

`rakkan_embed::embed` and `rakkan_detect::detect` are the same as `embed_level` and `LevelDetector` at `Level::L`. A level can also be named at run time with `Level::from_name("H")`.

## If you do not know the level at reading time

A detector told the wrong level does not read the mark. If images of several levels reach the same reader, [read without knowing the level](read-without-knowing-the-level.md).

## Check the cost on your own images

The measurements are on 40 hand-picked wallpapers and 100 synthetic images, not on your images. To measure a level on a folder of PNG files, run the evaluation harness:

```sh
cargo build --release --locked -p rakkan-eval
./target/release/rakkan-eval --images path/to/pngs --level M --out runs/my-images-m
```

It writes `summary.md` with the read rate per condition, the PSNR and the unmarked trials.
