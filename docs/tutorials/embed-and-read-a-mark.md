# Embed a mark and read it back

In this tutorial you embed a 32-bit ID into an image, read it back, and check that an image without the mark is not read. It takes a few minutes and needs only Rust.

You will use the default level, `L`. It is meant to be invisible (it changes the blue channel by one 8-bit step) and in most images it survives lossless storage and crops, not JPEG or resizing. [Choose a level](../how-to-guides/choose-a-level.md) when you need more.

## 1. Add the crates

The crates are not published to a registry yet. Clone this repository next to your project, and add them by path:

```toml
[dependencies]
rakkan-format = { path = "../rakkan/crates/rakkan-format" }
rakkan-embed = { path = "../rakkan/crates/rakkan-embed" }
rakkan-detect = { path = "../rakkan/crates/rakkan-detect" }
```

`rakkan-embed` writes the mark, `rakkan-detect` reads it, and `rakkan-format` holds what both must agree on, such as the key.

## 2. Make a key

The key is derived from a namespace. The namespace is a label, not a secret: anyone who knows it can embed and read the same marks, and every format of this preview uses `rakkan-poc` (see [what a mark can and cannot show](../explanation/what-a-mark-shows.md)).

```rust,ignore
let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");
```

## 3. Have an image

rakkan works on interleaved 8-bit pixels: `width * height` pixels of `channels` bytes each, R, G and B first (3 for RGB, 4 for RGBA). Any image decoder gives you this. Here the image is generated, a gray field with a little noise, so that the example needs no file:

```rust,ignore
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
```

The noise matters in step 6. In a perfectly flat image without a mark nothing can be decoded, and the detector answers `Decision::Unknown` instead of `NotDetected`.

## 4. Embed the ID

```rust,ignore
let original = pixels.clone();
rakkan_embed::embed(&key, 42, &mut pixels, width, height, channels);
```

`embed` changes the pixels in place. Compare `original` with `pixels` and you will find that only the blue bytes changed, each by at most 1.

## 5. Read it back

```rust,ignore
let found = rakkan_detect::detect(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
println!("p-value: {:e}", found.p_value());
```

`detect` returns everything the search found, and `decide` turns it into one of three answers: `Detected(id)`, `NotDetected` or `Unknown`. The argument is a threshold on the strength of the weakest bit; `0.0` relies on the check bits alone.

The p-value is an upper bound on the chance that an image without this mark gives a result at least as strong. It assumes that an unmarked image's bits behave like fair coins, so treat it as an estimate, not a guarantee ([what a mark can and cannot show](../explanation/what-a-mark-shows.md)).

## 6. Check an image without the mark

```rust,ignore
let unmarked = rakkan_detect::detect(&key, &original, width, height, channels);
assert_eq!(unmarked.decide(0.0), Decision::NotDetected);
```

`NotDetected` means only that no mark with this key was found. It does not show that the image was never marked: a mark can be removed or damaged beyond reading.

## The whole program

```rust
use rakkan_detect::Decision;
use rakkan_format::Key;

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

let original = pixels.clone();
rakkan_embed::embed(&key, 42, &mut pixels, width, height, channels);
let changed = original.iter().zip(&pixels).enumerate().filter(|(_, (a, b))| a != b);
assert!(changed.clone().all(|(i, (a, b))| i % 3 == 2 && a.abs_diff(*b) <= 1));

let found = rakkan_detect::detect(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
assert!(found.p_value() < 1e-6);

let unmarked = rakkan_detect::detect(&key, &original, width, height, channels);
assert_eq!(unmarked.decide(0.0), Decision::NotDetected);
```

To keep the mark, save the image without loss (PNG, for example). At level `L`, JPEG removes it.

## Next

- [Choose a level](../how-to-guides/choose-a-level.md) for images that will be compressed, rotated or resized.
- [What a mark can and cannot show](../explanation/what-a-mark-shows.md) before you rely on a detection.
