# rakkan

An invisible watermark for images: put a number (a 32-bit ID) into the pixels, and read it back later from the image alone.

Use it to recognise a copy of an image that you marked: give each image, or each copy, its own number, and keep your own list of what the numbers mean. The mark is in the pixels: removing only the metadata of the file does not remove it, but saving the image again as JPEG can (see below). rakkan is a Rust library that works on decoded 8-bit RGB or RGBA pixels.

What a mark survives depends on the level it is embedded at. **The default, `L`, does not survive JPEG or resizing**: at every JPEG quality measured, from 95 down to 50, the ID was lost in every test image.

| Level | After these, most of the test images were still read | Visibility |
|---|---|---|
| `L` (default) | lossless storage (PNG, for example), crops | least visible |
| `M` | also JPEG down to quality 50, but not resizing, unless the original size is restored | more visible |
| `H` | also rotations up to ±10°, mild perspective, and downscales to 75 % and 50 % (less reliable if the 50 % downscale is then saved as JPEG) | most visible |

A stronger level also has a higher estimated chance of a false detection. [Choose a level](docs/how-to-guides/choose-a-level.md) before you embed; it has the numbers and the limits.

**Status: research preview.** The format, the API and the defaults may change in any release, and marks made by one preview are not promised to be readable by the next (see [docs/reference/formats.md](docs/reference/formats.md)). How often the detector returns `unknown` or a false detection is still being investigated; for some unassigned keys and kinds of content, false detections are already known to exceed the estimate. Using rakkan is not recommended until a release that is not marked as a preview. rakkan is a working name.

A detected mark shows that the image carries the pattern of a key and an ID, with an estimated chance of a false detection. It does not show who owns or made the image, that the image is authentic or unmodified, or that you marked it: a mark can be moved to another image, even without the key. An image in which no mark is found may still have been marked. Read [what a mark can and cannot show](docs/explanation/what-a-mark-shows.md) before you rely on one.

Marks are not secret: in this preview every format uses the same public key, so anyone can read, embed or remove them. Do not put personal data in an ID.

## Usage

The crates are not published to a registry yet. Clone this repository next to your project, and add them by path:

```toml
[dependencies]
rakkan-format = { path = "../rakkan/crates/rakkan-format" }
rakkan-embed = { path = "../rakkan/crates/rakkan-embed" }
rakkan-detect = { path = "../rakkan/crates/rakkan-detect" }
```

This program embeds an ID at the default level and reads it back:

```rust
use rakkan_detect::Decision;
use rakkan_format::Key;

// The key comes from a namespace (SHA-256, then xorshift32 chips).
let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");

// A 128 × 128 RGB image with a little noise. Without a mark, a perfectly flat image has
// nothing to decode, and the result is `Decision::Unknown` instead of `NotDetected`.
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

// Embed ID 42 at the default level L into interleaved 8-bit pixels, then read it back.
rakkan_embed::embed(&key, 42, &mut pixels, width, height, channels);
let found = rakkan_detect::detect(&key, &pixels, width, height, channels);
assert_eq!(found.decide(0.0), Decision::Detected(42));
```

CI runs this example as a doctest of `rakkan-embed`.

If the image will be saved as JPEG, embed and read at `M` instead, as in [this example](docs/how-to-guides/choose-a-level.md#embed-and-read-at-a-level), and [read the saved file back](docs/how-to-guides/choose-a-level.md#read-back-the-file-you-deliver) before you deliver it. If no ID comes back, see [when the mark is not read](docs/how-to-guides/choose-a-level.md#when-the-mark-is-not-read).

## Crates

| Crate | What it is for |
|---|---|
| `rakkan-embed` | Writes a mark, on the CPU. The feature `gpu` adds a program that compares a WESL compute shader with it byte for byte |
| `rakkan-detect` | Reads a mark. It does not depend on `rakkan-embed` |
| `rakkan-format` | What both sides must agree on: the key, the packet and the pattern |

They are in `crates/`, with `rakkan-kernels`, the integer computations that they share. `rakkan-kernels` is internal: its items are `pub` so that the other crates can use them, and may change in any release. In `rakkan-embed`, `rakkan-detect` and `rakkan-format`, the module `internals` and the items hidden from the documentation are outside the public API in the same way: they are there for the other crates, the evaluation tools and the tests, and may change at any time.

The library crates were checked to build with Rust 1.85.0, which CI does not test (below 1.88 they need [`sha2` 0.11.0](crates/rakkan-embed/README.md)); the feature `gpu` needs Rust 1.97.1 or later.

## Documentation

Start with the [tutorial](docs/tutorials/embed-and-read-a-mark.md), then [choose a level](docs/how-to-guides/choose-a-level.md). To check what rakkan computes, see [check the calculations yourself](docs/how-to-guides/check-the-calculations.md). Everything else, from the [specification](docs/reference/specification.md) to the [measurements](docs/contributing/results/README.md), is listed in [docs/](docs/README.md). Changes that affect code using rakkan are in the [changelog](CHANGELOG.md).

## Contributing

Code pull requests are not accepted for now. Bug reports, questions and suggestions in issues are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

rakkan is licensed under [AGPL-3.0-only](LICENSE). Parts of it may be offered under more permissive terms later; any such change will be stated in this file and will not take back rights already granted. The terms of each file are recorded in [REUSE.toml](REUSE.toml).

The directory [`test-vectors/`](test-vectors/README.md) is the exception: its inputs and expected values, and the README that explains them, are under [CC0-1.0](LICENSES/CC0-1.0.txt), so that you can copy them into the tests of another implementation, whatever its license. The programs that made them and the tests here that read them stay under AGPL-3.0-only.

Some of the integer computations were first generated by [Evident](https://github.com/kamiazya/takakazu) and are now maintained by hand; [PROVENANCE.md](PROVENANCE.md) records which files, and what was proved about the generated version.

Third-party material keeps its own terms: the images of `datasets/wallpaper-pd-cc0` (not in this repository; see its README), the code generated by Evident in `crates/rakkan-kernels`, which is used under the [takakazu Output Exception](https://github.com/kamiazya/takakazu/blob/fee578cefa04ec2d875954e787448a3b29d0167f/OUTPUT-EXCEPTION.md) and distributed here under AGPL-3.0-only, and the dependencies listed in `Cargo.lock`.

`rakkan-eval` encodes JPEG with [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder), which is partly under the IJG license. As that license asks: this software is based in part on the work of the Independent JPEG Group.
