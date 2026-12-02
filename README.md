# rakkan

An invisible watermark that carries a 32-bit ID in an image, with a detector that reads it back after crops, JPEG compression and, at the stronger levels, rotation and perspective, and that rarely finds a mark where there is none.

**Status: research preview.** The format, the API and the defaults may change in any release, and marks made by one preview are not promised to be readable by the next (see [docs/formats.md](docs/formats.md)). rakkan is a working name.

## What a mark can and cannot show

A detected mark shows that the image carries the pattern that a given key and ID produce, with a stated chance of a false detection. It does not show more than that:

- **Not ownership, authorship or legal status.** Anyone who holds the key can embed any ID, and the ID means only what the party that assigned it says it means.
- **Not that the image is unmodified.** The mark is designed to survive some processing, so its presence says nothing about edits made afterwards.
- **Not tamper-proof.** The mark is weak by design (at the default level it changes the blue channel by one 8-bit step). Resizing without the original size, strong blurring or noise, regeneration by a model, or anyone who knows the key can remove it or make it unreadable. An image without a readable mark may still have been marked.
- **Not certain.** The chance of a false detection is an estimate under a model in which an unmarked image's bits behave like fair coins: at most 1.5 · 10⁻⁸ per image at the default level `L`, 1.5 · 10⁻⁵ at `M` and 6.2 · 10⁻⁵ at `H` ([docs/poc-algorithm.md](docs/poc-algorithm.md), section 16). It is not a bound on real images.

What has been measured, on a small set:

- At the default level `L`, 39 of 40 untransformed real images were read ([results/2026-12-01-levels.md](results/2026-12-01-levels.md)). The 40 images are public-domain and CC0 wallpapers chosen by hand ([datasets/wallpaper-pd-cc0](datasets/wallpaper-pd-cc0/README.md)), not a random sample.
- No unmarked image was detected in any of the 17,640 unmarked trials of the level runs. With no event observed, `n` trials bound the rate only at about `3 / n` per configuration, far above the estimate.
- `L` does not survive JPEG or resizing. `M` reads JPEG down to quality 50 on most of the images; `H` adds rotations, aspect changes and keystones. `H` also reads images downscaled to 75 % and 50 % without knowing the original size ([results/2026-12-02-scale-default.md](results/2026-12-02-scale-default.md)); `L` and `M` read them only with the optional scale search.

## Crates

| Crate | Contents |
|---|---|
| `crates/rakkan-format` | Key, seed, packet, CRC, the packet codes, and the pattern's signs and positions |
| `crates/rakkan-detect` | Detection: prefilters, phase search, error correction, scale search and lattice synchronization. It does not depend on `rakkan-embed`. |
| `crates/rakkan-embed` | Embedding on the CPU, and a WESL compute shader compared byte for byte with it (feature `gpu`) |

None is published to a registry yet. The integer computations of the pattern (the PRNG and the CRC) come from code generated with proofs by [Evident](https://github.com/kamiazya/takakazu); [PROVENANCE.md](PROVENANCE.md) lists what is generated and what is hand-written.

## Usage

```rust
use rakkan_detect::Decision;
use rakkan_format::Key;

// The key comes from a namespace (SHA-256, then xorshift32 chips).
let key = Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed");

// A 128 × 128 RGB image with a little noise. Detection needs some texture: in a perfectly
// flat image every tile looks the same, and the result is `Decision::Unknown`.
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

Other levels: `rakkan_embed::embed_level` and `rakkan_detect::LevelDetector`. A detector that does not know the level: `rakkan_detect::detect_any_level`.

## Documents

- [docs/poc-algorithm.md](docs/poc-algorithm.md): the specification of the embedding, the detection and the evaluation.
- [docs/formats.md](docs/formats.md): formats, embedding profiles and detection policies, and what a preview promises.
- [results/](results/): measurements, each with the commands and digests that reproduce it.

## Contributing

Code pull requests are not accepted for now. Bug reports, questions and suggestions in issues are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), and report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

rakkan is licensed under [AGPL-3.0-only](LICENSE). Parts of it may be offered under more permissive terms later; any such change will be stated in this file and will not take back rights already granted. The terms of each file are recorded in [REUSE.toml](REUSE.toml).

Third-party material keeps its own terms: the images of `datasets/wallpaper-pd-cc0` (not in this repository; see its README), the code generated by Evident, which is used under the [takakazu Output Exception](https://github.com/kamiazya/takakazu/blob/main/OUTPUT-EXCEPTION.md), and the dependencies listed in `Cargo.lock`.

`rakkan-eval` encodes JPEG with [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder), which is partly under the IJG license. As that license asks: this software is based in part on the work of the Independent JPEG Group.
