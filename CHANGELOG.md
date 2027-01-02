# Changelog

Changes that code using rakkan has to know about: the public API, the supported Rust version and the features. A change of the marks or of the default output is listed in [docs/reference/formats.md](docs/reference/formats.md). There is no release yet.

## Unreleased

Changes since 2026-12-27. The public API is being reduced to [what a caller needs](docs/reference/public-api.md) before the first release. The marks do not change: images marked before are read as before.

### Changed

- The test vectors are in one directory, [`test-vectors/`](test-vectors/README.md), under CC0-1.0 instead of AGPL-3.0-only, so that other implementations can copy them. Their contents did not change ([#153](https://github.com/kamiazya/rakkan/issues/153)).
- `Key` has no public fields. Read the seed with `key.seed()`. The chip words have no replacement ([#139](https://github.com/kamiazya/rakkan/pull/139)).
- `Level`, `Code`, `Channel`, `Detection`, `Passing` and `ZeroSeed` are `#[non_exhaustive]`: a `match` on one of the enums needs a `_` arm ([#139](https://github.com/kamiazya/rakkan/pull/139)).
- `Level::ALL` is a slice: write `for &level in Level::ALL` ([#139](https://github.com/kamiazya/rakkan/pull/139)).
- `LevelDetector::detect` and `detect_any_level` return the `Detection` alone, without the estimated maps ([#138](https://github.com/kamiazya/rakkan/pull/138)).

- At level `H`, `LevelDetector::hypotheses` returns 7,168 instead of 4,096, and `fair_coin_bound` 6.27 · 10⁻⁵ instead of 6.20 · 10⁻⁵. An image that the detector finds to be scaled down to less than 0.8 times its size is [read a second time](docs/contributing/results/2027-01-02-second-reading.md), without correcting a bit, and both functions count that reading. `fair_coin_bound` is no longer `hypotheses` times one number of accepted error patterns at `H`. Both are multiplied by the number of scales with `with_scales`, as before; `Detection::decodable` can reach the new number. The bound is still an estimate for read bits that are independent fair coins, averaged over keys: not a rate measured on images, and not a statement about one key. The other levels do not change.

### Added

- `ZeroSeed` implements `Display` and `Error`, so that `?` passes it on ([#139](https://github.com/kamiazya/rakkan/pull/139)).
- `embed_uniform` embeds with one fractional strength for the whole image ([#116](https://github.com/kamiazya/rakkan/pull/116)).

### Removed

The finished operations stay. Their separate steps and settings have no public replacement, except where a pull request below names one; each lists its items.

- `resample`: resize with your own image library ([#139](https://github.com/kamiazya/rakkan/pull/139)).
- The decoder, the prefilters, the synchronization settings and the scale search below `LevelDetector`. `LevelDetector` reads the levels, and `with_scales` adds a scale search; the plain packet can no longer be read with a prefilter or a scale search ([#138](https://github.com/kamiazya/rakkan/pull/138)).
- The steps of the packet and the pattern, and the experimental embeddings. `embed_level` and `embed_uniform` stay; a strength that varies over the image has no replacement ([#137](https://github.com/kamiazya/rakkan/pull/137)).
- The steps of the synchronization. `LevelDetector::new(Level::H)` synchronizes with its own settings; others cannot be chosen ([#136](https://github.com/kamiazya/rakkan/pull/136)).
- 15 items that nothing used outside the crate that defined them, among them `packet` and `detect_scaled_coded` ([#135](https://github.com/kamiazya/rakkan/pull/135)).
- Fields and methods that only the tools and tests of this repository use, such as `Passing::dx` and `Channel::plane`. They still compile, but are hidden from the documentation and may change at any time ([#137](https://github.com/kamiazya/rakkan/pull/137), [#138](https://github.com/kamiazya/rakkan/pull/138)).
- `rakkan-kernels` as a public crate: it was already documented as internal ([#136](https://github.com/kamiazya/rakkan/pull/136)).
