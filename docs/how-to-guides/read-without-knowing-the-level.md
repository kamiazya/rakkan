# Read without knowing the level

The mark has no header, so a detector cannot learn the level from the image. When images of different levels reach the same reader, run the searches of all levels at once:

```rust
use rakkan_detect::Decision;
use rakkan_format::{Key, Level};

let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");
let (width, height, channels) = (128, 128, 3);
let mut state = 1u32;
let mut pixels: Vec<u8> = (0..width * height * channels)
    .map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        100 + (state % 7) as u8
    })
    .collect();

// Marked at L; the reader does not know that.
rakkan_embed::embed_level(&key, 42, Level::L, &mut pixels, width, height, channels);

let (found, _maps) = rakkan_detect::detect_any_level(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
```

The result is a `Detection` like any other, so `decide` and `p_value` work unchanged.

## What it costs

`detect_any_level` runs the search of `L` and the search of `H` (which contains every hypothesis of `M`) and pools them. Every image therefore pays the bound of both: about 1.5 · 10⁻⁸ + 6.2 · 10⁻⁵ false detections per image, estimated, even an image that was marked at `L` and would cost 1.5 · 10⁻⁸ alone. It also takes about as long as detection at `H`.

If you know the level, use `LevelDetector::new(level)` instead ([choose a level](choose-a-level.md)). To see which searches are pooled, call `rakkan_detect::any_level_detectors()`; their `fair_coin_bound()` values add up to the pooled bound.

Why there is no header: [specification](../reference/specification.md), section 16, "Reading without knowing the level".
