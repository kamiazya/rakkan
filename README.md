# rakkan

An invisible watermark that carries a 32-bit ID in an image, with a detector that reads it back and that rarely finds a mark where there is none.

What a mark survives depends on the level it is embedded at. **The default, `L`, does not survive JPEG or resizing**: at every JPEG quality measured, from 95 down to 50, the ID was lost in every test image.

| Level | After these, most of the test images were still read | Visibility |
|---|---|---|
| `L` (default) | lossless storage (PNG, for example), crops | least visible |
| `M` | also JPEG down to quality 50, but not resizing, unless the original size is restored | more visible |
| `H` | also rotations up to ±10°, mild perspective, and downscales to 75 % and 50 % (less reliable if the 50 % downscale is then saved as JPEG) | most visible |

A stronger level also has a higher estimated chance of a false detection. [Choose a level](docs/how-to-guides/choose-a-level.md) before you embed; it has the numbers and the limits.

**Status: research preview.** The format, the API and the defaults may change in any release, and marks made by one preview are not promised to be readable by the next (see [docs/reference/formats.md](docs/reference/formats.md)). How often the detector returns `unknown` or a false detection is still being investigated; for some unassigned keys and kinds of content, false detections are already known to exceed the estimate. Using rakkan is not recommended until a release that is not marked as a preview. rakkan is a working name.

A detected mark shows that the image carries the pattern of a key and an ID, with an estimated chance of a false detection. It does not show ownership, that the image is unmodified, or that it was never marked; read [what a mark can and cannot show](docs/explanation/what-a-mark-shows.md) before you rely on one.

## Crates

| Crate | Contents |
|---|---|
| `crates/rakkan-kernels` | The integer kernels (xorshift32, the chip words, the CRC, the tile pattern), first generated with proofs by Evident from Lean models and now maintained by hand, as Rust modules and as a WESL package |
| `crates/rakkan-format` | Key, seed, packet, CRC, the packet codes, and the pattern's signs and positions |
| `crates/rakkan-detect` | Detection: prefilters, phase search, error correction, scale search and lattice synchronization. It does not depend on `rakkan-embed`. |
| `crates/rakkan-embed` | Embedding on the CPU, and a WESL compute shader compared byte for byte with it (feature `gpu`) |

None is published to a registry yet. The library crates were checked to build with Rust 1.85.0, which CI does not test (below 1.88 they need [`sha2` 0.11.0](crates/rakkan-embed/README.md)); the feature `gpu` needs Rust 1.97.1 or later. `rakkan-kernels` is the internal computation base of the other crates, not a supported public API: its items are `pub` so that the workspace can use them, not as a promise to other users, and may change in any release. The API that rakkan offers is that of `rakkan-format`, `rakkan-embed` and `rakkan-detect`, under the preview status above.

Some integer computations of the pattern (the PRNG, the chip words, the CRC and the tile pattern of the default embedding) come from code that [Evident](https://github.com/kamiazya/takakazu) generated with proofs from Lean models, and that is now maintained by hand; [PROVENANCE.md](PROVENANCE.md) says which files came from Evident, which were always hand-written, and what the proofs covered.

## Usage

Add the crates from a checkout of this repository, with the path to it:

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

## Documentation

Start with the [tutorial](docs/tutorials/embed-and-read-a-mark.md), then [choose a level](docs/how-to-guides/choose-a-level.md). Everything else, from the [specification](docs/reference/specification.md) to the [measurements](docs/contributing/results/README.md), is listed in [docs/](docs/README.md).

## Contributing

Code pull requests are not accepted for now. Bug reports, questions and suggestions in issues are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

rakkan is licensed under [AGPL-3.0-only](LICENSE). Parts of it may be offered under more permissive terms later; any such change will be stated in this file and will not take back rights already granted. The terms of each file are recorded in [REUSE.toml](REUSE.toml).

Third-party material keeps its own terms: the images of `datasets/wallpaper-pd-cc0` (not in this repository; see its README), the code generated by Evident in `crates/rakkan-kernels`, which is used under the [takakazu Output Exception](https://github.com/kamiazya/takakazu/blob/fee578cefa04ec2d875954e787448a3b29d0167f/OUTPUT-EXCEPTION.md) and distributed here under AGPL-3.0-only, and the dependencies listed in `Cargo.lock`.

`rakkan-eval` encodes JPEG with [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder), which is partly under the IJG license. As that license asks: this software is based in part on the work of the Independent JPEG Group.
