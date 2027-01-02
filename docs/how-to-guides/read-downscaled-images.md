# Read images that were downscaled

When an image is resized and you do not know its original size, the mark's tiles no longer line up with the detector's grid. How to read it depends on the level.

## Embed at `H`

Level `H` reads downscales to 75 % and 50 % without the original size: its synchronization estimates the scale along with rotation and perspective, and an image that it finds to be reduced is read a second time with a smaller filter window ([report](../contributing/results/2027-01-02-second-reading.md)). In the [downscales report](../contributing/results/2026-12-02-scale-default.md) it read 921 of 1,000 synthetic and 360 of 400 real trials of such downscales, with and without JPEG afterwards.

```rust
use rakkan_detect::{Decision, LevelDetector};
use rakkan_format::{Key, Level};

/// Bilinear downscaling of an interleaved image, so that the example needs no image library.
fn downscale(
    pixels: &[u8],
    (width, height): (usize, usize),
    (w, h): (usize, usize),
    channels: usize,
) -> Vec<u8> {
    // The two input positions around output position `i`, and the weight of the second.
    let around = |i: usize, input: usize, output: usize| {
        let t = (i as f64 + 0.5) * input as f64 / output as f64 - 0.5;
        (t as usize, (t as usize + 1).min(input - 1), t.fract())
    };
    let mut out = Vec::with_capacity(w * h * channels);
    for y in 0..h {
        let (y0, y1, fy) = around(y, height, h);
        for x in 0..w {
            let (x0, x1, fx) = around(x, width, w);
            for c in 0..channels {
                let at = |x: usize, y: usize| pixels[(y * width + x) * channels + c] as f64;
                let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
                let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
                out.push((top * (1.0 - fy) + bottom * fy).round() as u8);
            }
        }
    }
    out
}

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

// Downscale to 75 %.
let (w, h) = (width * 3 / 4, height * 3 / 4);
let small = downscale(&pixels, (width, height), (w, h), channels);

let found = LevelDetector::new(Level::H).detect(&key, &small, w, h, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
```

`H` is the most visible level. Below about 45 % of the original size it does not read.

## Images already marked at `M`: search the scale

A detector at `M` can try a list of scale factors and run its whole search at each. Give it the factors with `scale_grid(step, min)`, which goes from 1 down to `min` in steps of `1 − step`:

```rust,ignore
use rakkan_detect::{scale_grid, LevelDetector};
use rakkan_format::Level;

let detector = LevelDetector::new(Level::M).with_scales(scale_grid(0.01, 0.5));
let found = detector.detect(&key, &pixels, width, height, channels);
```

`M` needs the fine step 0.01 (70 factors), because without synchronization the factor must be nearly exact. That multiplies both the detection time and the false-detection bound by 70, to about 1.1 · 10⁻³ per image, and it did not read a 75 % downscale of phone-sized images (1080 × 2400) in the [scale search report](../contributing/results/2026-12-01-scale-levels.md). Use it for images you cannot re-mark, not as a habit.

## Level `L`

`L` does not survive resampling, with or without a scale search: its chips are one pixel wide, and resampling mixes them. Embed at `H` if your images will be resized.
