# Results

Each report records one measurement with the commands, versions and digests that reproduce it. A report is a record of what was measured on its date: it is not updated when the code changes, and its numbers describe the detector as it was then. What rakkan does now is in the [specification](../../reference/specification.md) and the [formats](../../reference/formats.md); this list says which report a statement there rests on.

Raw output is not committed; the commands in each report regenerate it. Commit hashes in the reports (for example "PoC source: commit `25e91af`") refer to the development history before this repository was started. That history is not part of this repository, so the hashes cannot be checked out here; the digests of the outputs and of `Cargo.lock` are what identify a run. Paths in the reports (`docs/poc-algorithm.md`, `results/…`, `crates/rakkan-gpu/…`) are those of their date: the specification is now [`docs/reference/specification.md`](../../reference/specification.md), with the same section numbers, and the reports are in this folder.

## The reports

| Report | What it measured |
|---|---|
| [First run on synthetic images](2026-11-30-synthetic.md) | The plain packet at amplitudes 1, 2 and 4 on 100 synthetic images under crops, resizes and JPEG. |
| [Chip size and channel](2026-11-30-synthetic-chip-size.md) | Larger chips and the luma channel against JPEG and resizing (spec section 10). |
| [Scale search](2026-11-30-synthetic-scale.md) | Reading a resized image without its original size by trying scale factors (spec section 11). |
| [Real images](2026-11-30-real-images.md) | The same conditions on the 40 public-domain and CC0 wallpapers of `datasets/wallpaper-pd-cc0`. |
| [Detector prefilter](2026-11-30-detector-prefilter.md) | The `highpass` and `wiener` prefilters before detection (spec section 12): read rates and false positives. |
| [Texture masking and SSIM](2026-11-30-texture-masking.md) | An amplitude that grows with local texture, and SSIM as a second visibility measure (spec section 13). |
| [GPU embedding on lavapipe](2026-11-30-gpu-embedding-lavapipe.md) | The WESL embedding shader against the CPU reference, byte for byte, on a CPU Vulkan driver. |
| [Error correction](2026-12-01-ecc-sync.md) | The parity code and correction radii (spec section 14): read rate bought with false-positive exposure, and what synchronization would need. |
| [Synchronization by the tile lattice](2026-12-01-sync.md) | Rotation and aspect changes read through the lattice estimate (spec section 15). |
| [Robustness levels](2026-12-01-levels.md) | Levels `L`, `M` and `H` with their guarantees, reading without a header, and the reference digests of the default. |
| [Synchronization on periodic images](2026-12-01-sync-periodic.md) | Whitening and a score floor for textures whose own lattice outranks the tile's. |
| [A p-value with every decision](2026-12-01-p-value.md) | The p-value of spec section 6, checked against 13,500 unmarked trials. |
| [Capacity by image size](2026-12-01-capacity.md) | The same ID at sizes from 18 × 40 to 1440 × 3200, including phone wallpaper sizes. |
| [Perspective](2026-12-01-perspective.md) | A homography from a 3 × 3 grid of windows, added to level `H`. |
| [Scale search under the levels](2026-12-01-scale-levels.md) | The scale search with each level's prefilter, decoder and synchronization, and its cost. |
| [Downscales by default](2026-12-02-scale-default.md) | Level `H` reads 75 % and 50 % downscales without the original size, at the same bound. |

## Reproducing a report with the current harness

`rakkan-eval` keeps the options of every report, but its defaults and level `H` have changed since some of them:

- **The default.** Every report dated 2026-11-30, and [error correction](2026-12-01-ecc-sync.md), [synchronization](2026-12-01-sync.md), [robustness levels](2026-12-01-levels.md) and [periodic images](2026-12-01-sync-periodic.md), were run when the default was the plain packet without a prefilter at amplitudes 1, 2 and 4, not level `L`. Add `--legacy` to each of their command lines without `--level`; lines with `--level` reproduce as they are, apart from level `H` below.
- **Level `H` without the homography.** The `H` numbers of [robustness levels](2026-12-01-levels.md), [periodic images](2026-12-01-sync-periodic.md), [p-value](2026-12-01-p-value.md) and [capacity](2026-12-01-capacity.md) were measured before `H` included the homography from windows (3,072 hypotheses and a fair-coin bound of 4.6 · 10⁻⁵ per image, not 4,096 and 6.2 · 10⁻⁵). That `H` is the explicit flags `--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015`.
- **Level `H` with the narrow scale range.** Reports before [downscales by default](2026-12-02-scale-default.md) ran `H` with the synchronization's scale range from 0.8, not 0.45. In the standard set of [robustness levels](2026-12-01-levels.md), `H` now reads `resize-75` and `resize-50` as is (real 40 and 35 of 40, synthetic 100 and 100 of 100); every other cell is unchanged, the geometric, flip and `--any-level` runs give the same decisions trial by trial, and `H`'s `summary.md` differs, since its decoder line counts the homography.
- **`rakkan-gpu`.** It compares four sets of shaders, in this order: the default packet code (parity), the default level against `rakkan_embed::embed`, the masked embedding, and the plain packet code against `embed_with`. Reports that list fewer sets, or another order, give the same hash for each set they list.

## Adding a report

Name it `YYYY-MM-DD-<subject>.md`, lead with the answer in bold, then the question, the method, the commands with the versions and digests that reproduce them, and what the run does not show. Add a row to the list above. If the report changes a default or a level, update the specification and the formats in the same change, and say here which earlier reports it makes stale and how to reproduce them.
