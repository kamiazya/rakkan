# Changelog

Changes that code using rakkan has to know about: the public API, the supported Rust version and the features. A change of the marks or of the default output is listed in [docs/reference/formats.md](docs/reference/formats.md). There is no release yet.

## Unreleased

The public API is being reduced to [what a caller needs](docs/reference/public-api.md) before the first release. The marks do not change: images marked before are read as before.

### Changed

- `Key` has no public fields. Read the seed with `key.seed()`. The chip words have no replacement (#139).
- `Level`, `Code`, `Channel`, `Detection`, `Passing` and `ZeroSeed` are `#[non_exhaustive]`: a `match` on one of the enums needs a `_` arm (#139).
- `Level::ALL` is a slice: write `for &level in Level::ALL` (#139).
- `LevelDetector::detect` and `detect_any_level` return the `Detection` alone, without the estimated maps (#138).

### Added

- `ZeroSeed` implements `Display` and `Error`, so that `?` passes it on (#139).
- `embed_uniform` embeds with one fractional strength for the whole image (#116).

### Removed

Each pull request lists its items, with a replacement where there is one.

- `resample`: resize with your own image library (#139).
- The decoder, the prefilters, the synchronization settings and the scale search below `LevelDetector`: use `LevelDetector`, with `with_scales` for a scale search (#138).
- The steps of the packet and the pattern, and the experimental embeddings: use `embed_level` or `embed_uniform` (#137).
- The steps of the synchronization: use `LevelDetector::new(Level::H)` (#136).
- 15 items that nothing used, among them `packet` and `detect_scaled_coded` (#135).
- `rakkan-kernels` as a public crate: it was already documented as internal (#136).
