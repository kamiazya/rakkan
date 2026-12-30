# Public API

What the three library crates offer to other code, and why each item is public. It is what a release would have to keep; rakkan has no release yet, and [a preview promises nothing](formats.md). Signatures, panics and memory are in the API documentation: `cargo doc --workspace --no-deps --open`.

Outside the public API, and free to change at any time:

- the modules `rakkan_format::internals`, `rakkan_embed::internals` and `rakkan_detect::internals`, which serve the other crates, the evaluation tools and the tests of this repository;
- fields and methods that are `pub` but hidden from the documentation (`#[doc(hidden)]`), such as `Passing::dx`;
- the crates `rakkan-kernels` and `rakkan-eval`.

## To mark an image and read it

| Item | Why it is public |
|---|---|
| `rakkan_format::Key`: `from_namespace`, `from_seed`, `seed` | Both sides need the same key. The fields are private, because the chips must follow from the seed |
| `rakkan_format::ZeroSeed` | The one way `Key::from_namespace` can fail |
| `rakkan_format::Level`: `L`, `M`, `H`, `ALL`, `name`, `from_name` | The choice between visibility and what a mark survives, and its name in settings and reports |
| `rakkan_embed::embed`, `embed_level` | Embed at the default level, or at a given one |
| `rakkan_detect::detect`, `LevelDetector` (`new`, `detect`), `detect_any_level` | Read the default level, a given level, or an unknown one |
| `rakkan_detect::Detection` (`decide`, `best`, `p_value`, `passing`, `decodable`), `Decision`, `Passing` (`id`, `z_min`, `corrected`) | The result. It keeps what the decision is made from, so that the decision can be repeated with another threshold |

## To adjust or judge the search

| Item | Why it is public |
|---|---|
| `rakkan_embed::embed_uniform`, `rakkan_format::InputError` | One strength for the whole image, in steps finer than a level. It reports arguments that it cannot use instead of panicking |
| `Level::amplitude` | The strength of a level, as a starting point for `embed_uniform` |
| `LevelDetector::with_scales`, `rakkan_detect::scale_grid` | Read an image that was resized by an unknown factor at a level that does not find the scale itself |
| `LevelDetector::hypotheses`, `fair_coin_bound`, `rakkan_detect::any_level_detectors` | Estimate how often a search reports a mark that is not there, before running it |

## The plain packet

| Item | Why it is public |
|---|---|
| `rakkan_embed::embed_with`, `rakkan_detect::detect_with`, `rakkan_format::blue_plane` (also `rakkan_detect::blue_plane`) | Write and read the original packet without the parity code, which [no level uses](formats.md#formats) |
| `rakkan_format::Pattern`, `Channel`, `Code`, `TILE`, `Level::pattern`, `Level::code`, `Key::poc` | The arguments of these functions, and the layout of a level |

Whether this group stays public is not decided. New code should use a level.

## What can grow

`Level`, `Code`, `Channel`, `InputError`, `ZeroSeed`, `Detection` and `Passing` are `#[non_exhaustive]`: a later version may add variants or fields, so a `match` on one of the enums needs a `_` arm. `Decision` is not: a reader should handle all three results, and the compiler checks that.
