# Read images that were downscaled

When an image is resized and you do not know its original size, the mark's tiles no longer line up with the detector's grid. How to read it depends on the level.

## Embed at `H`

Level `H` reads downscales to 75 % and 50 % without the original size and without extra cost: its synchronization estimates the scale along with rotation and perspective. In the [downscales report](../contributing/results/2026-12-02-scale-default.md) it read 921 of 1,000 synthetic and 360 of 400 real trials of such downscales, with and without JPEG afterwards.

```rust
use rakkan_detect::{resample, Decision, LevelDetector};
use rakkan_format::{Key, Level};

let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");
let (width, height, channels) = (512, 512, 3);
let mut state = 1u32;
let mut pixels: Vec<u8> = (0..width * height * channels)
    .map(|i| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let x = (i / channels) % width;
        (60 + x / 4 + (state % 9) as usize) as u8
    })
    .collect();
rakkan_embed::embed_level(&key, 42, Level::H, &mut pixels, width, height, channels);

// Downscale to 75 %, one channel at a time, and interleave again.
let (w, h) = (width * 3 / 4, height * 3 / 4);
let planes: Vec<Vec<u8>> = (0..channels)
    .map(|c| {
        let plane: Vec<u8> = pixels.iter().skip(c).step_by(channels).copied().collect();
        resample(&plane, width, height, w, h)
    })
    .collect();
let small: Vec<u8> = (0..w * h).flat_map(|i| planes.iter().map(move |p| p[i])).collect();

let (found, _maps) = LevelDetector::new(Level::H).detect(&key, &small, w, h, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
```

`H` is the most visible level (about 36 dB PSNR). Below about 45 % of the original size it does not read.

## Images already marked at `M`: search the scale

A detector at `M` can try a list of scale factors and run its whole search at each. Give it the factors with `scale_grid(step, min)`, which goes from 1 down to `min` in steps of `1 − step`:

```rust,ignore
use rakkan_detect::{scale_grid, LevelDetector};
use rakkan_format::Level;

let detector = LevelDetector::new(Level::M).with_scales(scale_grid(0.01, 0.5));
let (found, _maps) = detector.detect(&key, &pixels, width, height, channels);
```

`M` needs the fine step 0.01 (70 factors), because without synchronization the factor must be nearly exact. That multiplies both the detection time and the false-detection bound by 70, to about 1.1 · 10⁻³ per image, and it did not read a 75 % downscale of phone-sized images (1080 × 2400) in the [scale search report](../contributing/results/2026-12-01-scale-levels.md). Use it for images you cannot re-mark, not as a habit.

## Level `L`

`L` does not survive resampling, with or without a scale search: its chips are one pixel wide, and resampling mixes them. Embed at `H` if your images will be resized.
