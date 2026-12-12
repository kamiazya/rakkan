# Results

Each report records one measurement with the commands, versions and digests that reproduce it. A report is a record of what was measured on its date: it is not updated when the code changes, and its numbers describe the detector as it was then. What rakkan does now is in the [specification](../../reference/specification.md) and the [formats](../../reference/formats.md); this list says which report a statement there rests on.

Raw output is not committed; the commands in each report regenerate it. The exception is [CPU time of the generated embedding, re-measured](2026-12-12-embedding-cpu-time.md), which keeps every raw time, since timings cannot be regenerated exactly. Commit hashes in the reports (for example "PoC source: commit `25e91af`") refer to the development history before this repository was started. That history is not part of this repository, so the hashes cannot be checked out here; the digests of the outputs and of `Cargo.lock` are what identify a run. Paths in the reports (`docs/poc-algorithm.md`, `docs/formats.md`, `docs/findings.md`, `results/…`, `crates/rakkan-gpu/…`) are those of their date: the specification is now [`docs/reference/specification.md`](../../reference/specification.md), with the same section numbers, the formats [`docs/reference/formats.md`](../../reference/formats.md), the findings [`docs/contributing/findings.md`](../findings.md), and the reports are in this folder.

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
| [One place for the default scale range](2026-12-02-scale-default-periodic.md) | Level `H` keeps one of its `K` places for the best map of the range 0.8–1.25; the one read the wider range had lost comes back. |
| [Peak voting and the harmonic order](2026-12-03-lattice-scoring.md) | Level `H`'s lattice estimate on periodic content: lattices voted for by many peaks, and maps ordered by the tile's harmonics. |
| [Formats that differ only in their seed](2026-12-03-format-seeds.md) | Whether a reader of one seed accepts marks of another: the GF(2) algebra of the seed, exact counts and detector runs. |
| [Keeping formats apart by construction](2026-12-04-format-separation.md) | A family of 256 seeds at coset distance 8 or more, and what no seed choice removes (shifted tiles, turns and mirrors). |
| [Content-adaptive amplitude masks](2026-12-04-adaptive-masks.md) | Masks by local variance, edge strength and luminance at equal SSIM; removed after the measurement. |
| [Colour-weighted embedding](2026-12-04-colour-weights.md) | The pattern spread over R, G and B by the region's colour, and colour-correction conditions; removed after the measurement. |
| [Log-polar candidates](2026-12-04-logpolar-candidates.md) | Rotation-and-scale candidates from the log-polar spectrum for level `H`; removed after the measurement. |
| [A second passing ID at level `M`](2026-12-04-second-passes.md) | Why some marked trials of the capacity runs were `unknown`: phases half a chip away. |
| [Risky IDs and smooth false positives](2026-12-04-risky-ids.md) | Which IDs a key and an ID make prone to misreads, computed before issue, and why smooth unmarked images pass. |
| [Ignoring smooth packets](2026-12-04-smooth-packets.md) | A detector rule and an issuing rule against smooth false passes, as options, measured on images. |
| [Tiles of other shapes](2026-12-04-tile-shapes.md) | 4 × 16 and 2 × 32 tiles for orientation and for keeping formats apart; the fair-coin bound as an average over keys. |
| [Relaxing the risk threshold](2026-12-05-theta-relax.md) | Issuing IDs with risk up to `θ = 10⁻³` instead of `10⁻⁴`, measured at level `M`. |
| [One error budget](2026-12-05-error-budget.md) | A design note: the risk threshold, the evidence margin and the searches a level may afford, derived from one tolerated error `ε`. |
| [False passes that depend on the key](2026-12-05-key-false-passes.md) | Recurring (key, ID) false passes on structured content: tests on new images, the mechanism, and screening. |
| [Prior-art survey](2026-12-05-prior-art-survey.md) | Public literature on three studied techniques, before a patent re-check. |
| [Shifted tiles read as another ID](2026-12-05-shift-codes.md) | A distance condition, exact counts over all IDs and maps, and codes invariant under shifts. |
| [Shift-invariant formats](2026-12-05-shift-invariant-formats.md) | A research note: the design space of formats whose shifted reads do not depend on the ID. |
| [How many formats](2026-12-05-format-count.md) | 256, 512 or 768 formats from a seed family and a set of tile shapes. |
| [Rectangular symbols](2026-12-05-rect-symbols.md) | rMQR and Data Matrix rectangles compared with shape-separated formats. |
| [Patterns chosen by the aspect ratio](2026-12-05-aspect-patterns.md) | A design note: a tile chosen by the image's aspect, and crop detection. |
| [Reading the most likely ID](2026-12-05-likelihood-reading.md) | A design note: what the detector already pools, what a likelihood reader could gain, and its cost in false positives. |
| [A stage that decides first](2026-12-05-prestage-detection.md) | A design note: synchronization, format and orientation decided before the ID, and the bound of a key-free first stage. |
| [Reviewing "no header"](2026-12-05-header-review.md) | A design note: what a header would gain and cost under the bound of a key-free first stage. |
| [Key-free first stages measured](2026-12-05-prestage-experiments.md) | How many reads a decisive lattice stage at `H` and a chip grid estimated from the image would lose. |
| [A rectangular lattice estimate for level `H`](2026-12-05-rect-lattice.md) | The lattice of 4 × 16 and 2 × 32 tiles estimated on the image as it is against the stretched plane, with rotations up to ±20°, at the same hypothesis budget. |
| [Fixing the pixel count of one side](2026-12-05-fixed-pixels.md) | Embedding on a canvas whose shorter side is fixed and reading after a resize to it, at levels `M` and `H`; JPEG block edges left out of the chip-grid statistic. |
| [The unmarked pass on synthetic image 15](2026-12-05-level-m-image-15.md) | Why level `M` read an ID on one unmarked image under 50 % downscales (one smooth content word, the smooth-packet mechanism), and the unmarked rate on 16,900 more images under the same conditions. |
| [Generated embedding on lavapipe](2026-12-06-generated-embedding-lavapipe.md) | The uniform embedding through functions generated by Evident (a word function on the GPU, a pixel function on the CPU): GPU against CPU byte for byte, the CPU against its former output, and its CPU time. |
| [CPU time of the generated embedding, re-measured](2026-12-12-embedding-cpu-time.md) | The former and the generated CPU embedding at levels `L`, `M` and `H` with 3 and 4 channels, with a committed benchmark, every raw time, and the share of embedding plus detection. |
| [Numbering the issuable IDs](2026-12-12-id-mapping.md) | Reversible maps from logical IDs to the IDs an issuer may issue: rejection from a stream, tables, rank/unrank and cycle walking, with exhaustive round-trip tests and their costs at the excluded-set sizes of the issuing rules. |
| [How many IDs the structural criteria remove](2026-12-12-structural-counts.md) | Exact counts over all 2³² IDs of the IDs that a whole-chip shift reads as another ID and of those with smoothness at least 88, for the three current formats and members 0, 11 and 38: each count, their overlap (none), and the partner pairs, preregistered with negative controls. |

## Reproducing a report with the current harness

`rakkan-eval` keeps the options of every report, but its defaults and level `H` have changed since some of them:

- **The default.** Every report dated 2026-11-30, and [error correction](2026-12-01-ecc-sync.md), [synchronization](2026-12-01-sync.md), [robustness levels](2026-12-01-levels.md) and [periodic images](2026-12-01-sync-periodic.md), were run when the default was the plain packet without a prefilter at amplitudes 1, 2 and 4, not level `L`. Add `--legacy` to each of their command lines without `--level`; lines with `--level` reproduce as they are, apart from level `H` below.
- **Level `H` without the homography.** The `H` numbers of [robustness levels](2026-12-01-levels.md), [periodic images](2026-12-01-sync-periodic.md), [p-value](2026-12-01-p-value.md) and [capacity](2026-12-01-capacity.md) were measured before `H` included the homography from windows (3,072 hypotheses and a fair-coin bound of 4.6 · 10⁻⁵ per image, not 4,096 and 6.2 · 10⁻⁵). That `H` is the explicit flags `--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015`.
- **Level `H` with the narrow scale range.** Reports before [downscales by default](2026-12-02-scale-default.md) ran `H` with the synchronization's scale range from 0.8, not 0.45. In the standard set of [robustness levels](2026-12-01-levels.md), `H` now reads `resize-75` and `resize-50` as is (real 40 and 35 of 40, synthetic 100 and 100 of 100); every other cell is unchanged, the geometric, flip and `--any-level` runs give the same decisions trial by trial, and `H`'s `summary.md` differs, since its decoder line counts the homography.
- **Level `H` with one place for the default range, peak voting and the harmonic order.** Reports before [one place for the default scale range](2026-12-02-scale-default-periodic.md) ran `H` without the place it keeps for the range 0.8–1.25; reports before [peak voting and the harmonic order](2026-12-03-lattice-scoring.md) ran it without `--sync-vote --sync-harmonic`. With the first, over every set of [downscales by default](2026-12-02-scale-default.md), no read was lost and 2 were gained (14,057 → 14,059 of 15,820), including the one periodic read that report lost. With the second, the standard and flip sets of [robustness levels](2026-12-01-levels.md) give the same decisions trial by trial, and its geometric set reads 888 of 960 real images (877 before) and 2,399 of 2,400 synthetic (unchanged); `--any-level` was not rerun. Hypotheses and the bound are unchanged by either.
- **Second passes in the capacity runs.** The two false passes on marked images in [capacity](2026-12-01-capacity.md) are explained in [a second passing ID at level `M`](2026-12-04-second-passes.md): phases half a chip away read a word fixed by the key, the ID and the phase, so such passes cluster on some IDs; on 10,000 further synthetic images their rate was at the fair-coin value (2 passes against 2.3 expected).
- **Removed options.** The masks of [content-adaptive amplitude](2026-12-04-adaptive-masks.md), the colour channel of [colour-weighted embedding](2026-12-04-colour-weights.md) and the candidates of [log-polar](2026-12-04-logpolar-candidates.md) were removed after their measurements; their commands need a commit of the development history before this repository, which is not published, so they cannot be rerun here.
- **Checks named in the reports.** `results/default-synthetic-100.sha256` is now [`crates/rakkan-eval/default-output.sha256`](../../../crates/rakkan-eval/default-output.sha256), with the same three digests. `bash check.sh` was a local runner of the development history: `quick` ran the tests without the four slowest ones, and `full` added clippy, every test and the comparison with those digests. Here `cargo test --workspace --locked` runs the tests and CI compares the digests. A build of an earlier commit next to the working tree is `crates/rakkan-eval/eval-diff.sh` ([working on rakkan](../README.md)).
- **`rakkan-gpu`.** It compares four sets of shaders, in this order: the default packet code (parity), the default level against `rakkan_embed::embed`, the masked embedding, and the plain packet code against `embed_with`. Reports that list fewer sets, or another order, give the same hash for each set they list.

## Adding a report

Name it `YYYY-MM-DD-<subject>.md`, lead with the answer in bold, then the question, the method, the commands with the versions and digests that reproduce them, and what the run does not show. Add a row to the list above. If the report changes a default or a level, update the specification and the formats in the same change, and say here which earlier reports it makes stale and how to reproduce them.
