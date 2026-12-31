# rakkan-embed

Embedding of the rakkan PoC watermark: the CPU reference (`embed`, `embed_level`,
`embed_uniform`, `embed_with`), and the program `rakkan-gpu`, which runs the same embedding as
a WESL compute shader (`shaders/embed.wesl`) and compares it byte for byte with the CPU
reference. `embed_uniform` gives the whole image one gain in 256ths of a level, on the CPU only.

The module `internals` is not part of the public API and may change at any time. It holds
`embed_coded`, which `embed`, `embed_level` and `embed_with` call, and the experiments. The
experimental `embed_masked` scales the amplitude with the local variance of the image
(texture masking, `docs/reference/specification.md`, section 13); `rakkan-gpu` compares it with
`shaders/embed_masked.wesl` in the same way. `embed_amplitudes` embeds with one amplitude
per pixel (texture masking with any packet code), and `embed_channels` with a weight per
pixel and colour channel at a gain in 256ths of a level. These two run on the CPU only.

The key, the packet and the pattern come from `rakkan-format`. Detection is in
`rakkan-detect`, which does not depend on this crate.

## Usage

- Library, the default: `rakkan_embed::embed(&key, id, &mut pixels, width, height, channels)`
  embeds at robustness level `L` (`docs/reference/specification.md`, section 16): the parity packet in
  the blue channel at amplitude 1, one pixel per chip. `rakkan_detect::detect(&key, &pixels,
  width, height, channels)` reads it. Other levels: `embed_level(&key, id, level, ...)`.
- Library, the plain packet (spec sections 3 to 6):
  `rakkan_embed::embed_with(&key, id, amplitude, pattern, &mut pixels, width, height, channels)`,
  read by `rakkan_detect::detect_with` without a prefilter.
- GPU comparison: `bash crates/rakkan-embed/run.sh` from the workspace root. It compares the
  default packet code (parity), the default level against `embed`, the masked embedding, the
  plain packet code, every amplitude on every byte value, and the values of the generated CRC,
  then checks that eight broken copies of the shaders fail. It builds `rakkan-gpu` with the feature `gpu`, which adds wgpu, wesl
  and pollster and needs Rust 1.97.1 or later. Requirements are listed at the top of `run.sh`.
- The library depends on none of these. It was checked to build with Rust 1.85.0; CI tests only
  the version in `rust-toolchain.toml`. Below Rust 1.88 it needs `sha2` 0.11.0
  (`cargo update sha2 --precise 0.11.0`), which a Cargo older than 1.88 selects by itself when it
  first resolves a new project of edition 2024.

## License

AGPL-3.0-only, like the other crates; see the top-level `README.md` and `LICENSE`.
