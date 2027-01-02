# Specification: embedding, detection and evaluation

This document specifies the first proof of concept (PoC) of rakkan's active watermark. The PoC answers two questions: can an embedded 32-bit ID still be read after resizing, cropping and JPEG compression, and how often is a watermark falsely detected in images that have none?

The algorithm starts from a design for a WESL watermark library, summarised here where it applies: spread spectrum in the blue channel, a 64-bit packet made of a 16-bit fixed value, a 32-bit ID and a 16-bit CRC, an 8×8 tile with a phase search for crops, and a seed derived from a namespace with SHA-256. That design does not fix every detail, so each rule below is marked:

- **Design**: as stated in that design.
- **PoC choice**: chosen for this PoC, because the design is silent or because it is changed on purpose. Every PoC choice may be revised after measurement.

Everything here is for a CPU reference implementation. GPU execution, purchase keys, provenance records, passive identification, synchronization beyond the phase search, error-correcting codes and multi-layer embedding are out of scope of this first PoC; later sections add some of them as experiments (section 14 adds an error-correcting code, section 15 a synchronization against linear distortions by the tile lattice, and section 16 gathers the settings into named robustness levels with their guarantees).

**Default: level `L` of section 16.** The default embedding and detection (`rakkan_embed::embed`, `rakkan_detect::detect`, and `rakkan-eval` without options) embed the parity packet of section 14 at `A = 1` in the blue channel with `c = 1`, and detect after the `wiener` prefilter of section 12 without correction. Sections 3 to 6 describe the plain packet without a prefilter, which no level uses; it is available as an explicit option (`rakkan_embed::embed_with` with `Pattern::default()`, `rakkan_detect::detect_with` with `c = 1`, and the harness option `--legacy`). Where sections 10 to 16 say that output is unchanged without an option, they mean the output of this plain packet, which `--legacy` reproduces.

**Findings.** The guarantees below and the conclusions of `docs/contributing/results/` are catalogued, with their status (proved, counted, measured, conjectured) and adoption, in [`docs/contributing/findings.md`](../contributing/findings.md).

## 1. Parameters

| Name | Value | Source |
|---|---|---|
| Namespace | `rakkan-poc` (ASCII, used as given) | PoC choice |
| Seed | first 4 bytes of SHA-256(namespace), big-endian `u32` | PoC choice (the design takes 64 bits) |
| PRNG | xorshift32 with shifts (13, 17, 5) | PoC choice (the design uses a PCG hash) |
| Magic | `0x524B` | PoC choice (the design fixes 16 bits, not the value) |
| CRC | CRC-16/CCITT-FALSE | PoC choice (the design says only "CRC-16") |
| Channel | blue, in 8-bit sRGB values | Design |
| Amplitude `A` | 1, 2 and 4 levels (of 255); `A = 1` is the design's 0.005 after 8-bit rounding | PoC choice (the design gives strength ≈ 0.005) |
| Tile | 8 × 8 pixels, one chip per payload bit per tile | Tile size and phase count: design. One chip per bit: PoC reading of the design |
| Phase search | all 64 offsets `(dx, dy)` in `[0, 8)²` | Design |
| Residual filter | subtract the tile mean | PoC choice (the design uses a 4-neighbour high-pass filter) |
| Threshold `τ` | measured; first run uses `τ = 0` | PoC choice |

## 2. Seed

**Design.** The namespace string is normalized and hashed with SHA-256; the first 64 bits are the seed.

**PoC choice.** The namespace is used as given (no normalization), encoded as UTF-8. The seed is the first 4 bytes of SHA-256 of that encoding, read as a big-endian `u32`. xorshift32 needs a nonzero state, so a namespace whose seed is 0 is rejected (an error, not a fallback). Only 32 of the design's 64 bits are used, because the PRNG state is 32 bits.

For `rakkan-poc`, the seed is `0xd5976a94`.

## 3. Payload

**Design.** 64 bits: a 16-bit fixed value (magic), a 32-bit customer or licence ID, and a 16-bit CRC. Magic and CRC together give 32 check bits. The ID is not encrypted: anyone who holds the key can read it, so it must not carry personal data (`docs/explanation/what-a-mark-shows.md`).

**PoC choice.**

- The packet is the 64-bit word `P = magic << 48 | id << 16 | crc`.
- `crc` is CRC-16/CCITT-FALSE (also catalogued as CRC-16/IBM-3740) over the 6 bytes `magic || id`, both big-endian:
  - polynomial `0x1021`;
  - initial value `0xFFFF`;
  - input not reflected, output not reflected;
  - final xor `0x0000`;
  - check value: CRC of the ASCII bytes `123456789` is `0x29B1`.

  A non-reflected variant is chosen so that no bit reversal is needed; this keeps the CRC to shifts and XOR, for which code could be generated with proofs (section 7).
- Payload bit `k`, for `k = 0..63`, is bit `63 − k` of `P` (most significant bit first). Bits 0–15 are the magic, 16–47 the ID, 48–63 the CRC.

Test vectors (magic `0x524B`), computed with an independent reference script when this document was written:

| ID | CRC |
|---|---|
| `0x00000000` | `0x0853` |
| `0x00000001` | `0x1872` |
| `0x12345678` | `0xBC7F` |
| `0xFFFFFFFF` | `0x919C` |

## 4. Chip pattern

**Design.** A deterministic ±1 pattern generated from the seed (by a PCG hash) is spread thinly over the whole image. The image is divided into tiles, and the decoder searches the 8 × 8 = 64 phase offsets inside a tile to handle crops.

**PoC choice.** The tile is 8 × 8 pixels and carries each of the 64 payload bits once. The pattern repeats in every tile, so a crop only shifts the phase, and the 64-offset search recovers it.

- **Position.** Bit `k` sits at tile position `(k mod 8, k div 8)`: pixel `(x, y)` carries bit `k = (x mod 8) + 8 · (y mod 8)`.
- **Chip bits.** Let `x₀ = seed` and `xᵢ₊₁ = step(xᵢ)`, where `step` is one xorshift32 step: `x ^= x << 13; x ^= x >> 17; x ^= x << 5` on `u32`. The chip bit is `g_k = x_{k+1} >> 31`, the most significant bit of the `(k+1)`-th output.
- **Packing.** The 64 chip bits are kept as two `u32` words, `G0` (chips 0–31) and `G1` (chips 32–63), with chip `j` of a word at bit `31 − j`. `G1` is computed from `x₃₂`, the state after 32 steps.
- **Sign.** The sign embedded at position `k` is `s_k = (−1)^(b_k ⊕ g_k)`, where `b_k` is payload bit `k`. As a ±1 pattern over pixels, bit `k` contributes `(−1)^(g_k)` at its position in every tile and 0 elsewhere; the data bit flips it.

For `rakkan-poc`: `G0 = 0x5b8ee2c9`, `G1 = 0x41648457`, `x₃₂ = 0xb66351fb`.

Using xorshift32 instead of the PCG hash of the design is a deliberate change: xorshift32 needs only shifts and XOR, for which code could be generated for Rust and WGSL with proofs (section 7), while the PCG hash needs multiplication and addition. With one chip per bit per tile, the PRNG acts as a 64-bit key that scrambles the payload; detection gains its strength from the number of tiles, not from a long chip sequence.

## 5. Embedding

**Design.** The signal is added to the blue channel with strength ≈ 0.005, after tone mapping and sRGB conversion, as a stateless pure function.

**PoC choice.** The input is an 8-bit sRGB image (PNG; alpha is kept unchanged). For every pixel:

```
k  = (x mod 8) + 8 · (y mod 8)
B' = clamp(B + A · s_k, 0, 255)
```

R, G and alpha are unchanged. `A` is an integer number of levels. In the design's floating-point form, `round(B + 255 · 0.005 · s)` on an integer `B` equals `B + s` (since 1.275 rounds to 1), so `A = 1` is the strength of the design as it reaches an 8-bit file. The PoC also measures `A = 2` and `A = 4` to see the trade-off between detection and image quality. Clamping at 0 and 255 loses the signal in saturated blue pixels; this is not compensated.

**At a level**, `A` and the chip size `c` are those of the table in section 16, and three things differ: `s_k` comes from the parity packet (section 14); a chip covers `c × c` pixels, so `k = (⌊x / c⌋ mod 8) + 8 · (⌊y / c⌋ mod 8)` (section 10); and `M` and `H` add `A · s_k` to R, G and B, each clamped, where `L` adds it to blue only. Any channel after the first three is unchanged.

The result is written as PNG.

## 6. Detection

**Design.** A 4-neighbour high-pass filter removes the background, 64 correlation scores are accumulated, and the 64 tile phases are searched in parallel. Magic and CRC give 32 check bits against false positives.

**PoC choice: residual filter.** The PoC subtracts the tile mean instead of using the 4-neighbour high-pass filter. Applied to a pattern with period 8, the 4-neighbour filter gives `4 s_k − (sum of the four neighbours' signs)` at position `k`; when the four neighbours carry the same sign as `s_k`, the signal at `k` is exactly 0. Subtracting the tile mean shifts all 64 positions by the same constant `A · mean(s)`, and because `|mean(s)| < 1` unless all 64 signs are equal, every sign is preserved.

For each phase hypothesis `(dx, dy)` in `[0, 8)²`:

1. **Tiles.** Use the complete 8 × 8 tiles whose top-left pixels are `(dx + 8i, dy + 8j)`. Pixel `(x, y)` of the tile is at tile position `((x − dx) mod 8, (y − dy) mod 8)`. Pixels outside complete tiles are skipped. If there are fewer than 2 complete tiles, the hypothesis is undecodable.
2. **Residuals.** For tile `t` and position `k`, `r_{t,k} = B_{t,k} − mean of the 64 blue values of tile t`, in floating point.
3. **Correlation per bit.** `c_k = (−1)^(g_k) · mean_t r_{t,k}`. Its noise estimate is `σ_k = sd_t(r_{t,k}) / √n`, where `n` is the number of tiles and `sd` uses `n − 1`. `z_k = c_k / σ_k`.
4. **Bits.** `b̂_k = 0` if `z_k > 0`, `1` if `z_k < 0`. If any `σ_k = 0` or any `c_k = 0`, the hypothesis is undecodable (this happens, for example, on a flat image).
5. **Check.** The hypothesis passes if decoded bits 0–15 equal the magic and decoded bits 48–63 equal the CRC of the decoded magic and ID.
6. **Strength.** `Z_min = min_k |z_k|`, the margin of the weakest bit in noise units.

**Decision.** One result per image:

| Result | Rule |
|---|---|
| `detected(id)` | At least one hypothesis passes, all passing hypotheses give the same ID, and the largest `Z_min` among them is at least `τ`. |
| `unknown` | Every hypothesis is undecodable; or passing hypotheses give different IDs; or hypotheses pass but the largest `Z_min` is below `τ`. |
| `not_detected` | No hypothesis passes, and at least one was decodable. |

`unknown` is a normal result. `not_detected` means only that no watermark with this key was found; it does not show that the image has no watermark, or that the engine was not used.

**Threshold.** `τ` is a parameter to be measured, not a fixed constant. The first run uses `τ = 0`, so the decision rests on magic and CRC alone. The harness records `Z_min` and the decision inputs for every trial, so the decision can be recomputed for any `τ` without running detection again. `τ` is then chosen from the measured `Z_min` distributions of marked and unmarked trials, and the report states the rule used to choose it. Its purpose is to keep weak, possibly accidental CRC passes out of `detected` if decoded bits on unmarked images turn out not to behave like independent fair coins (for example, because of JPEG block artefacts at period 8).

**Expected false-positive rate.** If decoded bits on an unmarked image were independent and uniform, one hypothesis would pass with probability 2⁻³², and an image (64 hypotheses) with about 64 · 2⁻³² ≈ 1.5 · 10⁻⁸. This is an assumption, not a measurement. A rate this small cannot be measured with a PoC-sized image set; section 8 measures a proxy at 2⁻¹⁶.

**p-value.** `Detection::p_value` returns, with every decision, an upper bound on the probability that an image without this key's mark gives a result at least as extreme. It is an option of the library and the harness (`--p-value`); the decision, `τ` and the default output are unchanged.

- **Statistic.** At each decodable hypothesis, the syndrome weight `w` is the number of the 32 check bits (head and CRC) that disagree with those recomputed from the read ID bits, before any correction (section 14). If the read bits are independent fair coins, the check bits are independent of the ID bits, so the syndrome is uniform over 32 bits and `w ~ B(32, 1/2)` exactly. A hypothesis passes with probability `N_t · 2⁻³²`, with `N_t` the syndromes its decoder accepts (1 without correction).
- **Rule.** With `H` decodable hypotheses (summed over chips, scales, maps and pooled levels): if one passes, `p = Σ N_t · 2⁻³²` over the hypotheses, the expected number of false passes; if none passes, `p = Σ N_t · 2⁻³² + H · P(B(32, 1/2) ≤ w_min)`, with `w_min` the smallest syndrome weight; capped at 1, and 1 when nothing is decodable. The sum over hypotheses is a union bound, so it holds however the hypotheses depend on each other (neighbouring phases overlap); the only assumption is the fair-coin model at each hypothesis. A detection without a key's mark is therefore at most as extreme as `p` with probability at most `p`, under that model.
- **What it does not use.** `Z_min`, so it says nothing about how strongly a passing hypothesis was read, and does not need the `z_k` to be Gaussian. For a pass it equals the level's fair-coin bound (section 16) with the actual number of decodable hypotheses.
- **Calibration.** The fair-coin model is checked where it can be: the harness compares the syndrome weights of all unmarked hypotheses with `B(32, 1/2)` for `w` up to 12 (where events are frequent enough to count) and the unmarked trials' p-values with their nominal rates. A ratio above 1 at small `w` shows the model is too lenient there, and the p-value at a pass (`w = 0`) cannot be shown lenient or not by these counts; `docs/contributing/results/2026-12-01-p-value.md` reports what was found.

## 7. Generated and hand-written code

The integer computations in the table below were first generated by Evident, a code generator with proofs (the [takakazu](https://github.com/kamiazya/takakazu) repository), so that the CPU and the GPU implementation would agree bit for bit with a proven model. They are now maintained by hand: the proofs cover only the last generated version, and the version here is checked by tests. Everything else was written by hand from the start.

### What was generated

| Computation | Generated function in `rakkan-kernels` |
|---|---|
| xorshift32 step | `random::xorshift32::xorshift32_step` |
| Chip words `G0`, `G1` and the state `x₃₂` | `random::chip_word::xorshift32_chip_word` and `xorshift32_state32` |
| CRC-16/CCITT-FALSE of `magic ‖ id` | `checksum::crc16_ccitt_false::crc16_ccitt_false_magic_id` |
| The embedding of section 5 for one pixel (CPU): its tile position `k = (⌊x / c⌋ mod 8) + 8 · (⌊y / c⌋ mod 8)`, the pattern bit at `k`, and `clamp(v ± A, 0, 255)` on the channels a mask selects | `image::tile_pattern::tile_pattern_masked_pixel` |
| The same for one `u32` word of the packed image (GPU): each byte's offset, pixel, channel and `(x, y)`, then as above | `image::tile_pattern::tile_pattern_masked_word` |

Evident generated each of them in Rust and in WGSL (WESL) from a Lean model and proved the generated code equal to the model (the WGSL versions that no shader imports, of the xorshift32 step and of the pixel function, have since been removed); the models were copied into `lean/`, which has since been removed, so the proofs are no longer checked here, and the generated files are in `crates/rakkan-kernels`, listed in `crates/rakkan-kernels/from-evident.txt` and now maintained by hand (the crate's other files are listed in `crates/rakkan-kernels/hand-written.txt`). What is proven for each and the pinned commit are in `PROVENANCE.md`. The test vectors in sections 3 and 4 are their oracle.

The tile pattern takes the 64 signs of section 4 as two words, `P0 = ¬(G0 ⊕ ⌊p / 2³²⌋)` and `P1 = ¬(G1 ⊕ (p mod 2³²))` for the packet `p`, packed like the chips: bit `k` of the pattern is set exactly where `s_k = +1`. They are computed once per image on the host (`rakkan_format::internals::pattern_words`). The channel mask is `0b100` for blue and `0b111` for luma, so alpha and any further channel never move. The CPU embedding (`rakkan_embed::internals::embed_coded`, which `rakkan_embed::embed` and `embed_level` call) calls the pixel function for every pixel, passing its first `min(channels, 4)` bytes as the lanes of a little-endian word and writing back only those; the GPU shader `embed.wesl` calls the word function for every word of the image. A proven theorem links the two models byte for byte; that the CPU loop visits every pixel once with its coordinates is an assumption about the host, tested but not proven (see `PROVENANCE.md`). `embed_coded` accepts images whose width and height are below `2³²`.

### What stays hand-written

- SHA-256 seed derivation (an ordinary crate). It runs once per key, on the host; a GPU would receive the seed as a uniform.
- The packet assembly, the parity of section 14, and the pattern words `P0`, `P1` (from the generated chip words and CRC).
- The loop of the CPU embedding over rows and pixels, and the GPU shader's bindings and word index.
- The pixel-to-position mapping, the chip lookup and the signs as used by the detection and by the masked and experimental embeddings (sections 10 and 13), with their add and clamp.
- PNG input and output.
- All floating-point detection: residuals, means, standard deviations, `z_k`, the phase search and the decision.
- Image transformations, JPEG encoding and the evaluation harness and metrics.

## 8. Evaluation protocol

### Image set

- At least 100 images, each at least 512 × 512 pixels, 8-bit sRGB, stored as PNG before use.
- Acceptable: photographs and rendered images whose licence allows use for this evaluation (for example public domain, CC0 or CC BY), and images generated by the author's own software.
- For every image, record its source, author, licence and the SHA-256 digest of the PNG used. Images are committed only if their licence allows redistribution; otherwise the record lists where to obtain them and the digest to check.
- The same images, without embedding, are the unmarked set.
- Other sizes (harness option `--fit WxH`): each image is scaled with Lanczos3 to the smallest size covering `W × H` and its centre taken before embedding; synthetic images are generated with side `max(W, H)` and only cropped. Without the option the images are used at their own size. `docs/contributing/results/2026-12-01-capacity.md` measures sizes from 18 × 40 to 1440 × 3200.

### Trials

- **Marked.** For each image and each amplitude `A ∈ {1, 2, 4}`, embed one ID. IDs are the outputs of xorshift32 started from a recorded evaluation seed, one per image.
- **Unmarked.** Each original image, under the same transformations.
- Detection always uses the key of `rakkan-poc`.

### Transformations

Each transformation is applied to the PNG output of embedding (or to the original for unmarked trials), and the result is rounded to 8 bits.

| Condition | Parameters |
|---|---|
| None | Lossless PNG round trip. |
| Crop | Keep the central 75 % and 50 % of width and height. The offset is `floor((W − w) / 2)`, `floor((H − h) / 2)`; its value mod 8 is recorded. |
| Resize, as is | Scale by 0.75 and 0.5 with one fixed resampling filter (recorded). Detected at the new size. |
| Resize, restored | The same images, scaled back to the original size by the harness before detection. This is labelled as assisted: it uses the known original size, which a real detector does not have. It separates the loss from resampling from the loss of alignment. |
| JPEG | Quality 95, 85, 75 and 50. The encoder, its version and its chroma subsampling are recorded. |

Combinations of transformations are not measured in this PoC.

### Metrics

Per amplitude and condition, with the number of trials:

- **Detection rate**: marked trials that give `detected` with the embedded ID.
- **Wrong-ID rate**: marked trials that give `detected` with another ID.
- **False-positive rate**: unmarked trials that give `detected` with any ID. When none is observed, report 0 out of `n` together with the 95 % upper bound `3 / n`.
- **Unknown rate**: trials that give `unknown`, marked and unmarked separately.
- **Magic-only rate** on unmarked trials: hypotheses whose 16 magic bits match. If decoded bits behave like fair coins this is about 2⁻¹⁶ per hypothesis; a much higher rate means the 2⁻³² estimate in section 6 does not hold.
- **PSNR** between the original and the marked PNG, over the R, G and B channels of all pixels (alpha ignored), per image and amplitude.

Rates are reported at `τ = 0` and at the chosen `τ`.

### Records for reproducibility

- Commit of the PoC. (Earlier reports also name the Evident revision that generated the integer computations.)
- For results from before the generated code was maintained by hand: which computations used it.
- Image digests, sources and licences.
- Namespace, seed, magic, CRC variant, amplitudes, evaluation seed and the IDs.
- Transformation parameters: crop rectangles, scale factors and filter, JPEG quality, encoder name and version, chroma subsampling.
- Detector parameters: phase search range, `τ` values and the rule used to choose `τ`.
- One row per trial (JSON Lines): image digest, amplitude, condition, marked or unmarked, result, decoded ID, best phase, `Z_min`, the number of passing hypotheses, and the number of magic-only matches.
- Environment: OS, CPU, `rustc` version and the lock file of dependencies.
- Failed and aborted runs, with their cause.

## 9. Deviations from the design, in one place

- xorshift32 instead of the PCG hash, and a 32-bit seed instead of 64 bits.
- Subtracting the tile mean instead of the 4-neighbour high-pass filter.
- Integer amplitude in 8-bit levels, with two stronger settings besides the strength of the design.
- No normalization of the namespace string.

Expected weaknesses, kept as they are so that the PoC measures them: the signal sits in the blue channel, which JPEG mostly carries in subsampled chroma, and its period of 8 coincides with the JPEG block grid. A resize without restoration breaks the period-8 alignment, which the phase search does not recover.

## 10. Chip size and channel (experiment)

**PoC choice.** Two parameters were added to test whether the pattern is lost under resizing and JPEG because its spatial frequency is too high. Their defaults give the layout above. With the defaults, the embedding, the detection and the harness output are unchanged byte for byte.

- **Chip size `c`** (default 1). Each chip covers a `c × c` pixel block, so the tile is `8c × 8c` pixels. Pixel `(x, y)` carries bit `k = (⌊x / c⌋ mod 8) + 8 · (⌊y / c⌋ mod 8)`. The detector replaces each chip block by its mean. The residual at position `k` of a tile is that block mean minus the tile mean, taken over `64c²` pixels. Steps 3 to 6 of section 6 are unchanged.
- **Phase search for `c > 1`.** All `(8c)²` offsets in `[0, 8c)²` are searched, with no subsampling. An offset `(dx, dy)` is split into a sub-chip offset `(dx mod c, dy mod c)` and a tile phase counted in chips, `(⌊dx / c⌋, ⌊dy / c⌋)`. For each of the `c²` sub-chip offsets, the plane is summed into `c × c` blocks once, and the 64 tile phases are searched on that grid. With `64c²` hypotheses per image, the false-positive estimate of section 6 becomes about `64c² · 2⁻³²`, which for `c = 8` is about `10⁻⁶`.
- **Channel** (default `blue`). With `luma`, the same signed amplitude `A · s_k` is added to R, G and B, and each is clamped to `[0, 255]`. The detector reads integer BT.601 luma, `(299 R + 587 G + 114 B + 500) / 1000`. The weights sum to 1000, so adding `a` to all three channels moves this luma by exactly `a` and, apart from clamping, leaves BT.601 Cb and Cr unchanged. This was chosen over converting to YCbCr and back because it is exact in integers and adds no rounding step. Because three channels change instead of one, at the same `A` the PSNR over R, G and B is about 4.8 dB lower than with blue.

The harness takes `--chip C` and `--channel blue|luma`.

### Embedding channel at a gain (experiment, in no level)

**PoC choice.** An option of the harness for comparisons at an equal visual budget. Without it, the embedding, the detection and the harness output are unchanged byte for byte.

- **Embedding** (`rakkan_embed::internals::embed_channels`). Channel `c` of pixel `(x, y)` gets `a_c · s_k` with `a_c = ⌊(g · W_c + d(x, y)) / 65536⌋`, added and clamped to `[0, 255]`, where `g` is the gain in 256ths of a level, `W = (0, 0, 256)` for blue and `(256, 256, 256)` for luma, and `d(x, y)` is a fixed 16-bit threshold that depends only on the coordinates (`rakkan_embed::internals::dither`: with `u32` arithmetic that wraps, `h = (x · 0x9E3779B1) xor (y · 0x85EBCA77)`, `h ^= h >> 15`, `h *= 0x2C1B3C6D`, `h ^= h >> 12`, `h *= 0x297A2D39`, `h ^= h >> 15`, and `d = h >> 16`). `g · W_c / 65536` is the wanted amplitude in levels; the threshold rounds its fraction up in that share of the pixels. With `g = 256 · A` the function gives the blue or the luma embedding at `A`. `rakkan_embed::embed_uniform` gives the same bytes for these two weights without a weight per pixel.
- **Harness.** `--embed-channel blue|luma` embeds by `embed_channels` and reads the matching plane, while `--channel` (or the level's channel) stays the reference of `--equal ssim|zmin`, which then chooses the gain per image as in section 13 (0 to 15.94 levels in 256ths). `--colour-shifts` runs the colour-correction conditions instead of the standard ones: none, JPEG 75 (4:2:0 and 4:4:4), JPEG 50 (4:2:0), gamma 0.8 and 1.25 (`255 · (v / 255)^γ` per channel), white balance with R × 1.08 and B × 0.92 and the reverse, and saturation 1.25 and 0.8 about BT.601 luma, each rounded to 8 bits and each also followed by JPEG 75 with 4:2:0.
- **Removed.** A channel weighted by the region's mean colour (`--embed-channel colour`) was measured in `docs/contributing/results/2026-12-04-colour-weights.md` and removed after the measurement.

## 11. Scale search (experiment)

**PoC choice.** An option of the detector, for images resized by a factor the detector does not know. Without the option, detection is unchanged byte for byte.

- **Candidates.** The detector is given a list of scale factors `s`. For each `s`, the plane is resampled to `round(W / s) × round(H / s)`, the size the image had if it was scaled by `s`, and the full phase search of section 10 runs there. A factor that leaves the size unchanged uses the plane as it is.
- **Resampling.** Bilinear, with pixel centres aligned: output pixel `x` samples the input at `(x + 0.5) · W / W' − 0.5`, clamped to the image, and the result is rounded to 8 bits.
- **Decision.** Counts and passing hypotheses are pooled over all factors, and the decision rule of section 6 applies unchanged to all `|S| · 64c²` hypotheses. Each passing hypothesis records its factor. The false-positive estimate becomes about `|S| · 64c² · 2⁻³²`.
- **Under a level** (`rakkan_detect::LevelDetector::with_scales`, which calls `rakkan_detect::internals::detect_scaled_with`). The whole search of the level runs at every factor, on the resampled plane: the prefilter (computed after resampling, at the level's chip size), the decoder and, for level `H`, the synchronization of section 15 (lattice estimate, estimated maps and homography). Counts and passing hypotheses are pooled over the factors, and each pass records its factor and its map. The p-value (section 6) sums `N_t · 2⁻³²` over every decodable hypothesis of every factor, as it does over the maps of section 15, and the level's fair-coin bound is multiplied by `|S|`: at most `|S| · (1 + K + h) · 64c² · N_t · 2⁻³²` per image, and for level `H` another `|S| · (K + h) · 64c² · 2⁻³²` for the second reading of section 15. Because the synchronization recovers a residual scale within its range, a level with it needs only a coarse grid (step 0.2: 1, 0.8, 0.64, 0.512, 0.4096, with the range `[0.8, 1.25]` of `docs/contributing/results/2026-12-01-scale-levels.md`); a level without it needs the fine grid above. The factor 1 runs the level's search on the plane as it is, so with `S = {1}` the detection equals the level's. Measured in `docs/contributing/results/2026-12-01-scale-levels.md`; no level includes the scale search by default (section 16). Level `H` reads downscales to 75 % and 50 % without it, through the wider range of its synchronization (section 15).
- **Two stages** (harness `--scale-fallback STEP`; measured, not adopted, `docs/contributing/results/2026-12-02-scale-default.md`). The level's search runs as it is; only if no hypothesis passes, the same search runs again under the factors of the grid below 1, and the counts of both stages are pooled. The reported p-value is that of the stages that ran: a pass in the first stage reports the first stage's sum `Σ N_t · 2⁻³²`, and otherwise the sum over both stages (plus the tail of section 6 if nothing passes). It is a valid p-value for the ordering "a first-stage pass is more extreme than a second-stage pass, which is more extreme than no pass": an unmarked image passes in the first stage with probability at most the first sum, and at all with probability at most the sum of both. The bound per image is therefore the first stage's for an image read in the first stage, and the sum of both for every image that is not, which includes every unmarked image.
- **Window** (harness `--scale-window PX`, measured for level `M` at phone size). Each factor `s` searches only the central `round(PX · s)` pixels per side, about `PX` after resampling, so the grid's step must hold against `c / PX` rather than `c / W` whatever the image size, at the cost of the tiles outside the window.
- **Harness.** `--scale-search STEP` uses the factors `(1 − STEP)^i` from 1 down to the first at or below 0.5 (`rakkan_detect::scale_grid`), and runs only the conditions none, resize 75 % and resize 50 % (as is). With `STEP = 0.01` there are 70 factors. With `--level`, the level's search runs at every factor; without it, the earlier behaviour is kept (no prefilter unless `--prefilter` is given). The trial records then also give the factor of the best hypothesis and the detection time.

A scale search was chosen over estimating the period from the autocorrelation of the residual because it reuses the phase search and the decision rule unchanged, and its cost in false-positive exposure is a known count of hypotheses. A wrong factor `ε` shifts the tile grid by up to `ε · W / 2` pixels from the best-aligned point, so the step must keep `ε` well below `c / W`; the grid is therefore finer than the chip size strictly needs at `c = 8` and about at the limit for `c = 4` on a 512-pixel image.

## 12. Detector prefilter (experiment)

**PoC choice.** An option of the detector only; the embedding is unchanged. Without the option (`none`), detection is unchanged byte for byte. The prefilter replaces the plane by real values before step 1 of section 6, for every chip size; the chip blocks, residuals, phase search and decision then run as before on those values.

- **Window.** For pixel `(x, y)` and chip size `c`, the window is `[x − 4c, x + 4c) × [y − 4c, y + 4c)`, cut at the image border. A full window holds every tile position exactly `c²` times, so it adds the same constant to the pattern everywhere, and every sign is preserved as in section 6.
- **`highpass`.** The value minus the window mean. The tile mean of section 6 removes one constant per tile; the sliding mean also removes a gradient or other slow change inside a tile, which is the same in every tile of a smooth area and therefore adds up over tiles instead of averaging out.
- **`wiener`.** The `highpass` value divided by `max(v, 1)`, where `v` is the variance of the plane over the same window: the mean of the squares minus the square of the mean, a division by the number of pixels. This is the Wiener estimate of a pattern of variance 1 in content of variance `v − 1`, up to a constant factor; since only signs and ratios are used, the constant does not matter. In effect it weights each pixel by the inverse of the local content variance, so flat areas, where the pattern is clearest, count more than textured ones. The floor of 1 keeps flat or clipped areas from dividing by 0.
- **Harness.** `--prefilter none|highpass|wiener`. With `--scale-search` it is applied after resampling at every factor (without `--level` or `--prefilter`, the scale search uses no prefilter).

Values are computed in `f64` from exact integer window sums, so the result is deterministic on a given platform. Whether it is bit-identical across platforms is not checked; a GPU detector would need its own check.

## 13. Texture masking and SSIM (experiment)

**PoC choice.** An option of the embedding, for experiments only (`rakkan_embed::internals::embed_masked`; no level uses it and the public API does not offer it); the detector is unchanged and does not know which embedding was used. Without the option, the embedding and the harness output are unchanged byte for byte.

- **Window variance.** For pixel `(x, y)`, `v = ⌊(N · Σp² − (Σp)²) / N²⌋` over the `7 × 7` window centred on it (`N = 49`), where `p` is the plane the detector reads (blue, or the integer BT.601 luma of section 10) of the original image. Coordinates outside the image are clamped to the nearest edge, so every window has 49 values. All sums fit in `u32`, and `v ≤ 16,256`.
- **Amplitude.** `a = min(max, ⌊G · √((v + V0) / V0) / 16⌋)`, computed exactly as the largest integer `k ≤ max` with `256 · k² · V0 ≤ G² · (v + V0)`. `G` (1 to 255) is the gain in sixteenths of a level: a flat area gets `⌊G / 16⌋` levels, and an area of variance `V0` gets `√2` times as much before rounding. Every product fits in `u32` for `V0 ≤ 255`. The harness uses `V0 = 29` and `max = 8`.
- **Embedding.** Pixel `(x, y)` gets `a · s_k`, added and clamped as in sections 5 and 10, with the same chip size and channel. `a` is computed from the original plane only, so the order in which pixels are written does not matter.
- **Why this form.** For additive noise of variance `a²` in a window of content variance `σ²`, the contrast-structure term of SSIM is about `(2σ² + C2) / (2σ² + a² + C2)`. The same loss in every window needs `a² ∝ 2σ² + C2`, that is `a ∝ √(σ² + C2 / 2)`; with `C2 = (0.03 · 255)² ≈ 58.5` this gives `V0 ≈ 29`. The rule is therefore tuned to SSIM, and a comparison at equal SSIM favours it by construction; PSNR, which it does not target, is reported next to it. The cap of 8 levels is a choice, not tuned.
- **GPU.** `crates/rakkan-embed/shaders/embed_masked.wesl` computes the same integers. The original image is bound read-only, separate from the output, so every invocation reads unmodified neighbours.
- **SSIM.** The harness flag `--ssim` reports SSIM (Wang, Bovik, Sheikh and Simoncelli, 2004) between the original and the marked PNG: an `11 × 11` Gaussian window with `σ = 1.5`, `K1 = 0.01`, `K2 = 0.03`, `L = 255`, the mean over every window position inside the image (no padding, no downsampling), computed in `f64` for R, G and B separately and averaged, as the PSNR is taken over R, G and B. With the blue channel only B changes, so the two unchanged channels dilute SSIM, as they dilute PSNR. SSIM looks at each channel on its own and does not model colour or the eye's sensitivity to spatial frequency.
- **Harness.** `--masking texture` selects the masked embedding, `--amplitudes LIST` replaces the amplitudes `1, 2, 4` (with masking, the values are gains `G`), and `--ssim` adds SSIM to `images.jsonl` and `summary.md`.

### Gains at an equal budget (harness)

- **Packet code.** `rakkan_embed::internals::embed_amplitudes` embeds with one amplitude per pixel and any packet code; with the amplitudes of texture masking (`texture_amplitudes`) and the plain packet it is `embed_masked`, so `--masking texture` also accepts `--code parity`.
- **`--equal`.** With `--masking texture` or `--embed-channel` (section 10), `--equal ssim` chooses the gain per image and amplitude `A` by bisection: the largest gain (of 0 to 255 sixteenths of a level, in the embedding's own steps: sixteenths for texture masking, 256ths for `--embed-channel`) whose SSIM against the original is at least that of the uniform embedding at `A` of the same image with the same packet; `--equal zmin` the smallest gain whose `Z_min` on the untransformed image, read with the run's detector, reaches the uniform one's (nothing is embedded where the uniform one is not read). The bisection assumes that SSIM falls and `Z_min` rises with the gain; where they do not, it still ends at a gain where the condition holds and fails one step further, but not necessarily the largest or smallest such gain. The chosen gains are written to `images.jsonl` (`gain_by_amplitude`, in levels).
- **Removed.** Three content-adaptive masks (local variance, edge strength and luminance; `--masking variance|edge|luma`) were measured against the uniform embedding at equal SSIM in `docs/contributing/results/2026-12-04-adaptive-masks.md` and removed after the measurement.

## 14. Error correction (experiment)

**PoC choice.** An option of the packet and the detector. Without it, the embedding, the detection and the harness output are unchanged byte for byte. With `--code plain --correct 0` the detection equals the check of section 6; the trial records only gain the fields `corrected` and `best_corrected`, and `summary.md` one parameter line.

**The budget.** A tile has 64 positions, one per payload bit, and all chips of a position carry the same bit. The ID takes 32 bits; the other 32 are redundancy. In the plain packet they only detect errors: 16 magic and 16 CRC bits, so a hypothesis passes only if all 64 bits are right, and one wrong bit loses it. Spending those 32 bits on a code instead does not change the chips per bit. More parity on top of them, a code longer than 64 bits, needs a larger tile: with `n` code bits each bit gets `64 / n` of the chips it gets now, so its `z_k` falls by `√(64 / n)` (by `√2`, 3 dB, at `n = 128`), and the phase search grows with the tile.

**Packet code `parity`.** The 16 head bits (bits 0–15, the magic in the plain packet) become 16 parity bits over the 48 bits `id || crc`. The ID and CRC bits are unchanged.

- `parity(id, crc)` is the remainder of `m(x) · x¹⁶` modulo `g(x) = x¹⁶ + x¹³ + x¹² + x¹¹ + x¹⁰ + x⁸ + x⁶ + x⁵ + x² + 1` (`0x3D65`, the polynomial of CRC-16/DNP), where `m` is the 48 bits `id || crc`, most significant first. As a CRC: polynomial `0x3D65`, initial value 0, not reflected, no final xor.
- The packet is `parity << 48 | id << 16 | crc`. Payload bit `k` is still bit `63 − k`. For ID 42 it is `0x4bb50000002a8d7b`; [how to check the calculations](../how-to-guides/check-the-calculations.md) lists more, and expected values from pixels to an ID.
- **Why this polynomial.** The parity bits alone make a shortened cyclic `[64, 48]` code. An exhaustive search over all 32,768 degree-16 generators with a constant term found none whose code of length 64 has a minimum distance above 6, and 4,467 that reach 6; `0x3D65` is one of these and a catalogued CRC polynomial. With the CRC, the `2³²` packets that pass both checks are at least **8** bits apart. The plain packets are at least 4 apart: the magic is fixed, so two packets differ only in ID and CRC, and CRC-16/CCITT-FALSE has distance 4 at this length. The distances are established by enumerating syndromes (tests `parity_code_has_minimum_distance_six` and `minimum_distances_of_the_packet_codes`); 8 and 4 are also proven in Lean, for a model of the packet and not for the Rust code.

The [Lean model of the packet and its error correction](../../formal/README.md) lists what is proven about the model, what is tested about the Rust code, and what is neither.

Without correction the parity packet has the same 32 check bits as the plain one, so the false-positive estimate of section 6 is the same.

**Decoder (`rakkan_detect::internals::Decoder`; `rakkan_detect::LevelDetector` uses it with the code and radius of its level).** For a code (plain or parity) and a radius `t` (0 to 4):

1. **Syndrome.** For read bits `r`, the syndrome is `r ⊕ packet(id(r))` on the 16 head and 16 CRC bits, a 32-bit word that is 0 exactly when `r` is a packet. Both codes are affine in the ID (`packet(a ⊕ b) = packet(a) ⊕ packet(b) ⊕ packet(0)`), so flipping a set `e` of bits changes the syndrome by a fixed linear function of `e`.
2. **Table.** The decoder lists the syndrome change of every set of at most `t` bits (1, 65, 2,081, 43,745 and 679,121 sets for `t = 0..4`).
3. **Soft decision.** For a hypothesis with bits `r` and per-bit `z_k` (section 6, step 3), it takes the sets whose change cancels the syndrome of `r`, and among them the one with the smallest `Σ_{k ∈ e} |z_k|`. If the `z_k` are Gaussian with equal variance, this is the most likely of those sets. Up to `t = ⌊(d − 1) / 2⌋` flips (1 for plain, 3 for parity) at most one set matches, so the soft decision matters only beyond it. A tie is rejected.
4. **Check.** The hypothesis passes with the corrected packet's ID. Its `Z_min` is taken over the bits that were not flipped, and it records how many bits were flipped. The decision rule of section 6, including `τ`, is unchanged.
5. **Magic-only count.** Hypotheses whose read head bits equal those of the packet of their read ID, before correction. The read CRC bits do not matter; the reports of 2026-12-01 that speak of the ID and CRC bits as read mean this count. For the plain code this is the magic match of section 8; for both codes its fair-coin rate is `2⁻¹⁶`.

**What correction costs in false positives.** If the read bits were independent fair coins, a hypothesis would pass with probability `N_t · 2⁻³²`, where `N_t` is the number of distinct syndromes in the table: the decoder accepts every word within `t` flips of a packet. This holds for any code with `2³²` packets in 64 bits; the code decides only whether those regions overlap, that is, how often a wrong packet is nearer than the right one.

| `t` | `N_t`, plain | `N_t`, parity | Per image, parity, `c = 1` (64 hypotheses) |
|---|---|---|---|
| 0 | 1 | 1 | 1.5 · 10⁻⁸ |
| 1 | 65 | 65 | 9.7 · 10⁻⁷ |
| 2 | 1,937 | 2,081 | 3.1 · 10⁻⁵ |
| 3 | 34,374 | 43,745 | 6.5 · 10⁻⁴ |

The exposure grows with the number of hypotheses: at `t = 2` it is 5.0 · 10⁻⁴ per image with `c = 4` (1,024 hypotheses) and 3.5 · 10⁻² with the scale search of section 11 at `c = 4` (71,680 hypotheses). The fair-coin model is an assumption. On the measured images fewer hypotheses match the magic than fair coins predict (section 8's magic-only counts), which this estimate does not use.

- **GPU.** The host computes the packet of either code, with its parity, once per image and passes the pattern words to `crates/rakkan-embed/shaders/embed.wesl` (section 7); the shader does not compute the parity. `rakkan_embed::internals::embed_coded` is the CPU reference; `rakkan_embed::embed_level` calls it with the settings of a level, and `rakkan_embed::embed_uniform` gives the same bytes at `gain = 256 · A`. The masked shader (section 13) supports only the plain packet; on the CPU, `rakkan_embed::internals::embed_amplitudes` embeds either packet with any amplitude per pixel.
- **Harness.** `--code plain|parity` chooses the packet (embedding and decoder) and `--correct T` the radius; either flag selects the decoder. With `--masking` the default stays the plain packet with the check of section 6; `--code parity` masks the parity packet.

## 15. Synchronization by the tile lattice (experiment)

The phase search (section 6) recovers translations and the scale search (section 11) uniform scaling. Neither recovers rotation, shear, a change of aspect ratio or perspective. These move the tile grid by an amount that grows with the distance from the point where it is aligned. A rotation by `θ` moves a point at distance `r` by about `r · θ`, and the chip at that point is lost once this reaches about half a chip, `c / 2`. On a 512-pixel image (`r` up to about 360 pixels), that is about 0.08° at `c = 1` and 0.3° at `c = 4`.

**PoC choice.** An option of the detector. In the public API it comes with level `H` (`rakkan_detect::LevelDetector::new(Level::H)`). The evaluation tools set it with `rakkan_detect::internals::Sync`, in the hidden field `LevelDetector::sync` or as the argument `sync` of `rakkan_detect::internals::detect_scaled_with`; both call `rakkan_detect::internals::detect_synced`. Without it, detection is unchanged byte for byte. The embedding is unchanged: the periodic tile itself is the template. There is no separate synchronization signal, no sparse sync or data elements, and no differential modulation between embedding locations; every pixel carries its chip of the full tile, and detection is the keyed correlation of section 6.

### Estimate

The map `M` is the 2 × 2 linear map that takes a point of the marked image, relative to its centre, to the distorted image, relative to its centre. Under `M` the tile lattice `8c · Z²` becomes `8c · M Z²`, and the autocorrelation of the pattern peaks at every point of that lattice with the full height of lag 0, apart from the partial overlap of resampled chips.

1. **Plane.** The central `min(W, 512) × min(H, 512)` pixels of the detector's plane (blue or luma), filtered with `wiener` (section 12) at the chip size, whatever prefilter the detection itself uses.
2. **Autocorrelation.** Of that window after subtracting its mean, by a hand-written radix-2 FFT (`rakkan_detect::internals::fft`; forward, power, inverse) with zero padding to at least `(w + L) × (h + L)`, so that there is no wrap-around. Each lag is divided by its number of products, `(w − |dx|)(h − |dy|)`, and by lag 0. Lags up to `L = max(⌊min(w, h) / 3⌋, ⌈1.5 · 1.25 · 8c⌉ + 2)` per axis (170 for a 512-pixel window).
3. **Peaks.** The 8 highest lags above all 8 neighbours whose length is within `[s_min, s_max] · 8c` (± 1 pixel), one of each pair `±L`. The scale range `[s_min, s_max]` is `[0.8, 1.25]` by default (`Sync::default()`) and `[0.45, 1.25]` in level `H` (below).
4. **Bases.** Every pair of those peaks that is not nearly collinear (`|a × b| ≥ |a||b| / 2`) spans a lattice. It is Lagrange-reduced, and among the 8 bases `(±a, ±b)`, `(±b, ±a)` of the reduced lattice the one with a positive determinant whose `M / √det M` is nearest the identity (Frobenius norm) is taken. This fixes the 90° and reflection ambiguity of the square tile, assuming the rotation is below 45° and the image is not mirrored.
5. **Sub-pixel refinement.** The peak nearest each lattice point `8c · M n` is found in the 3 × 3 lags around it and refined by a parabola through its neighbours along each axis. `8c · M` is the weighted least-squares fit `(Σ w p nᵀ)(Σ w n nᵀ)⁻¹` over these peaks `p`, with `w` the peak height (at least 0). The fit starts with the lattice points within `1.5 · 8c · √det M` and grows the radius by one period, two iterations per radius, up to `L − 2`, so each step predicts the next peaks to within the 3 × 3 search. A map whose scale `√|det M|` is below `s_min / 4` at the start of an iteration has collapsed and is given up. At 170 pixels a peak error of 0.1 pixel is an angle error of about 0.03°.
6. **Range and score.** A refined map is kept if both reduced basis lengths and `√det M` are within `[s_min, s_max]`. Its score is the mean autocorrelation (bilinear between lags) at its lattice points within `L − 2`.
7. **Candidates.** Maps are sorted by score. Those below 0.75 of the best score are dropped: this removes lattices that contain only part of the best one's points, such as one that shifts every other row by half a period (score about half). Maps within 0.002 (in every entry) of a better one, or of the identity, are dropped, and at most `K` remain.

### Periodic content: whitening and a score floor

**Problem.** The estimate assumes that the tile's lattice makes the highest peaks in the annulus of step 3. When the image itself is periodic with a period inside that annulus (textiles, woven and checked patterns), its own peaks are far higher: on the periodic textures of `docs/contributing/results/2026-12-01-sync-periodic.md`, the mark (`A = 4`, `c = 4`) adds about 0.01–0.02 to the normalized autocorrelation at the tile's lags, while the texture's own highest peak in the annulus is 0.94–0.99. The peaks of step 3 and the scores of step 6 then describe the texture's lattice, and the tile's map is not among the candidates.

**PoC choice** (options of `Sync`, used by level `H`; off in `Sync::default()`, which stays as above):

- **Whitening** (`Sync::whiten`). In step 2, before the inverse transform, each bin of the power spectrum is divided by the mean power of the ring around it (the 13 × 13 bins centred on it without its central 3 × 3, indices wrapping around), and the bin's weight becomes that ratio minus 3, clamped to `[0, 20]`. A periodic texture puts its power into a few lines far above their neighbourhood, the tile into many lines (its `(8c)²` harmonics, apart from the zeros of the chip) moderately above it; after clamping every line weighs at most 20 and the background, near ratio 1, weighs 0, so the lattice with more lines, the tile's, makes the higher peaks. The overlap normalization and the division by lag 0 are kept.
- **Score floor** (`Sync::min_score` = 0.015). In step 7, a map is also dropped if its score is below 0.015. After whitening, the maps that noise yields on an image without a lattice in range score about 0.01, and true tile lattices scored at least 0.094 on the synthetic images and 0.017 on the real ones (the floor was chosen on the real and periodic runs, and checked on the synthetic ones).

The estimate still does not look at the key or the ID, so the false-positive model below is unchanged; the floor lowers `n` on images without a lattice. A periodic texture still yields its own lattice as a candidate when it is the stronger one, and a texture whose period is the tile's (or one of its divisors, aligned with the axes) folds into the tile means and cannot be read even without distortion: no estimate can separate them.

Considered and not adopted (measured in the results file): keeping more candidates (`K > 2`), since the true map was among all refined maps, before the floor and the limit `K`, in only 167 of 1,056 trials where 154 were kept; ranking candidates by a keyed partial decode, since every map whose bits are looked at counts as searched hypotheses, which is the same as a larger `K`; narrowing the scale range, which would lose the distortions the range exists for and still leaves textures with periods near `8c`.

### Downscales: a wider scale range and the densest lattice

**Problem.** With `[0.8, 1.25]` the estimate cannot reach an image downscaled to 75 % or 50 % without its original size, so level `H` with that range reads none (`docs/contributing/results/2026-12-01-capacity.md`), and the scale search of section 11 that reads them multiplies the hypotheses by its factors. Widening the range adds no hypotheses (at most `K` maps are kept either way), but at 0.5 a new ambiguity appears: every sublattice of the tile's lattice (half the points, or a quarter) that is still in range has every one of its points on a peak, so it scores like the tile's lattice, and the 8 highest peaks of a crowded annulus may all lie on such sublattices, so that the tile's own basis is never formed.

**PoC choice** (options of `Sync`, used by level `H`; off in `Sync::default()`):

- **Scale range** (`Sync::min_scale` = 0.45). It covers 0.5 with a margin for the refinement's error (a refined halving can come out at `√det M` just below 0.5).
- **Peaks chosen apart** (whenever `s_min < 0.8`, `CORE_MIN_SCALE`). Step 3 keeps the 8 highest peaks with length within `[0.8, s_max] · 8c` (± 1 pixel), exactly those of the default range, and separately the 8 highest below `0.8 · 8c − 1`; step 4 pairs all of them. Every map refined with the default range is therefore still refined (a superset), and the content's short lags, which are often higher than the tile's peaks, cannot take their places. Without this, 3 reads of 2 real images are lost (rotations by ±3° of one, keystone 4 % with JPEG 75 of the other; `docs/contributing/results/2026-12-02-scale-default.md`).
- **Densest lattice** (`Sync::dense`). After step 5, the three index-2 superlattices of every refined map (its basis with `b₁ / 2`, with `b₂ / 2`, or with `(b₁ + b₂) / 2` in place of `b₁`), and of each of those that is new and in range once more, are refined and scored like the others. Then a map is dropped if its lattice is a sublattice of index 2 or more of another refined map's (`B⁻¹ A` within 0.05 of an integer matrix and `det A / det B ≥ 1.5`) that scores at least `min_relative_score` (0.75) times as much, and a map is also dropped if its lattice is that of an earlier (better or equal) map in another basis (`B⁻¹ A` within 0.05 of an integer matrix of determinant ±1 other than ±I), so that one lattice takes at most one of the `K` places (`rakkan_detect::internals::drop_sublattices`; without it, a woven texture at 45° gave two bases of its lattice that pushed out the tile's map on one periodic image). Two nearby estimates of the same basis (`B⁻¹ A` near ±I, but more than 0.002 apart) are both kept: under strong keystones the second one is often the one that reads (dropping it loses 3 real keystone reads). A superlattice of the right lattice scores about half of it or less, because half of its points fall between the tile's peaks, so the rule does not move a correct estimate to a denser wrong one.
- **Homography from the default range, unless the image is reduced.** The reference map of the windows and the windows' own range are those of the default range (`[0.8, s_max]`, without the densest-lattice rule) whenever that range yields a map for the whole plane, with one exception. The full range is tried first if the best map of the default range is dropped for that of the full range (after the densest-lattice rule) as a proper sublattice, by the rule above; its homography is taken only if it is accepted and its `√det A` is below 0.8, and otherwise the windows are fitted in the default range as before. This is the case of a reduced image, for which the default range yields a sublattice of the tile's lattice, √2 times or twice as large, and then often no homography or a wrong one (`docs/contributing/results/2026-12-31-downscaled-perspective.md`). Content with a lattice at half the tile's size can be taken for a reduced image, and a read can then be lost; that report gives synthetic examples. If the default range yields no map, the reference is the best map of the full range and the windows are searched in the full range, with the densest-lattice rule. The default range is not simply replaced, because a window of a quarter of the area has fewer tile periods, and a lattice of the content at a small scale, as the reference or as one window's map, spoils the fit: always using the full range loses the 4 % keystone, with and without JPEG 75, of one real image. The fitted homography must have `√det A` within the range its windows used.
- **One place for the default range** (`docs/contributing/results/2026-12-02-scale-default-periodic.md`). If none of the `K` maps chosen in step 7 has both reduced basis lengths and `√det M` within the default range `[0.8, s_max]`, the first map of that range (in the order of step 7, after the densest-lattice rule) that is not within 0.002 of the identity and scores at least `max(min_score, min_relative_score · s₀)`, with `s₀` the best score among the maps of that range (the identity included), takes the last place, or a free one if fewer than `K` were chosen. These are the floors of step 7 taken over the default range alone, so the map that range would search first is still searched. Without it, a woven texture with a lattice at scale 0.76 outscored the tile's map (0.065 against 0.063) and, in two estimates more than 0.002 apart, took both places, and a 4 % keystone with JPEG 75 that the default range read was lost. At most `K` maps are kept either way.

The maps do not depend on the key or the ID, and `K` and the number of homographies, at most one, are those of the default range, so the false-positive model below and the bound of level `H` hold as they are. Measured in `docs/contributing/results/2026-12-02-scale-default.md` and `docs/contributing/results/2026-12-02-scale-default-periodic.md`. Peaks of the JPEG block grid at lags 16 and 24 (8-pixel multiples) fall inside the annulus at `c = 4`, where they can make maps of 0.5 and 0.75 that take one of the `K` places; the measurements of that report found no read lost to them.

### Periodic content: peak voting and the harmonic order

**Problem.** After the whitening and the wider range, most of what level `H` still misses on periodic textures is of two kinds (`docs/contributing/results/2026-12-03-lattice-scoring.md`, diagnosed on textures not used for evaluation): the tile's map is never refined, because its basis peaks are not among the 8 highest of the annulus, which the texture's own lattice and its combinations fill (102 of 1,056 distorted trials there), or it is refined and searched but the texture spoils the bits (144). In 4 more the tile's map was refined and ranked below the texture's.

**PoC choice** (options of `Sync`, used by level `H`; off in `Sync::default()`):

- **Peak voting** (`Sync::vote`, `rakkan_detect::internals::vote_bases`). Besides the pairs of step 4, every pair of the 32 highest annulus peaks (one of each `±L`, the whole range) that is not nearly collinear spans a lattice, reduced and oriented as in step 4. Each of the 256 highest local maxima of the autocorrelation with a positive value and a length in `[s_min · 8c − 1, L − 2]` votes for it if it lies within `1 + |n|∞ / 4` pixels of a lattice point `n ≠ 0`. A lattice needs at least 3 votes; lattices are ranked by their share of votes (votes over their lattice points of those lengths, one of each `±n`), then by their votes, each lattice once, and the 8 best that no pair of step 4 already gave are refined (step 5), range-checked and scored (step 6) like the others. The heights of the peaks are not used, so a lattice of many moderate peaks (the tile's) can win over one of a few high ones. It only adds refined maps; the windows of the homography below do not use it: with the voting in the windows, two real images lost a keystone with JPEG 75 (22-dark at 4 % in two condition sets, 27-night at 8 % from the left), the first because the fit was no longer accepted, so the windows do not vote.
- **Harmonic order** (`Sync::harmonic`, `rakkan_detect::internals::harmonic_coverage`). The maps that pass the floors of step 7 are ordered, before the `K` places are filled, by the share of the tile's harmonics that carry power: for the map `M`, the points `f = M⁻ᵀ n / 8c` of the reciprocal lattice with `0 < |n|∞ < 8` (inside the first zero of the chip, one of each `±n`, 112 points) whose nearest bin of the whitened power spectrum of step 2 has a positive weight (a ratio to its ring above the whitening's floor). The tile puts power into all of its `(8c)²` harmonics (apart from the chip's zeros); a texture puts it into a few lines, so its lattice covers few of its own harmonics. Ties keep the order of step 7. The floors themselves (0.75 of the best score, `min_score`), the place kept for the default range and the windows are unchanged. The coverage is computed from the same power spectrum as the score, whose Fourier transform the autocorrelation is, so it is not separate evidence and is never added to the score or to the p-value; it only decides which of the maps the score already accepts take the places. Without it, the voting (outside the windows) lost one real trial, 16-texture after a Lanczos3 downscale to 75 % and JPEG 75, and on a texture used for tuning two lattices of the content outscored the tile and took both places (`docs/contributing/results/2026-12-03-lattice-scoring.md`).

The maps do not depend on the key or the ID and at most `K` are kept, so the false-positive model below and the bound of level `H` hold as they are; with the voting and the harmonic order, the mean number of maps per unmarked trial over the measured sets is 2.06 (2.02 without them).

### Detection

The phase search of section 10 (with the prefilter and the decoder, if any) runs under the identity, on the plane as it is, and under each of the `n ≤ K` estimated maps, on the plane resampled to undo it: output pixel centre `q`, relative to the output centre, samples the plane bilinearly at `M q` relative to the plane centre, and the result is rounded to 8 bits. The output is the largest rectangle of the plane's aspect at scale `1 / √det M` whose corners map inside the plane. Counts and passing hypotheses are pooled over the `1 + n` maps, each passing hypothesis records its map, and the decision rule of section 6 applies unchanged to all `(1 + n) · 64c²` hypotheses. Because the identity is always searched, every hypothesis of the detector without synchronization is still searched, unchanged.

**Perspective** is handled by the affine search only as far as a global affine map approximates it: the estimate is a weighted average over the window, and the residual of a homography grows away from the centre.

**PoC choice: a homography from windows** (`Sync::windows`, harness `--sync-windows N`; off in `Sync::default()`, `N = 3` in level `H`). `rakkan_detect::internals::estimate_homography` estimates the lattice in an `N × N` grid of windows of side `⌊2 · min(W, H) / (N + 1)⌋`, overlapping by half, with steps 1 to 6 above (and the whitening, if any). In each window it keeps, among the refined maps above the score floors of step 7, the one nearest (Frobenius norm) to the best map of the whole plane's estimate (of the range given under "Downscales" above), so a window does not jump to the image's own lattice or to a 90° turn. A window centred at `y_i` (relative to the plane centre) with map `J_i` and score `s_i` constrains the Jacobian of the homography `x ↦ A x / (1 + gᵀ x)` there: `J(y) = (A − y gᵀ) / (1 + gᵀ x)` with `x = (A − y gᵀ)⁻¹ y` the point that lands at `y`. The six parameters minimize `Σ s_i ‖J(y_i) − J_i‖²` (Gauss–Newton from the whole plane's map and `g = 0`, at most 20 steps, numerical derivatives). The translation is left to the phase search, so the homography fixes the centre. The fit is used only with at least 3 windows, a score-weighted RMS residual of at most 0.01 per entry and `√det A` in the scale range. The plane is then resampled under it (`warp_homography`: the largest centred rectangle of the plane's aspect whose corners map inside, found by bisection; a projective map sends it to the convex quadrilateral of its corners, so every sample is inside), and the phase search runs there as one more map, recorded by `A`. Under the fair-coin model this adds `64c²` hypotheses per image whenever a fit is accepted: at most `(2 + K) · 64c²`, 4,096 at `c = 4`, `K = 2`. The fit does not look at the key or the ID. Measured in `docs/contributing/results/2026-12-01-perspective.md`.

**PoC choice: a second reading of reduced images** (`Sync::reread`, harness `--sync-reread`; off in `Sync::default()`, on in level `H`). Under every searched map that scales by less than 0.8 (`√det M`; for a homography, `√det A` at the centre), the same resampled plane is read twice. The first reading is that of the level. The second uses the prefilter as at chip size 1, whose window is 8 × 8 pixels instead of `8c × 8c`, and corrects no bit (`t = 0`); the block sums, the phases and the key are the same. Both readings are pooled, and a pass of either records the map. The identity is read once.

- **Why a smaller window.** A window of one whole tile holds each tile position equally often, so that subtracting its mean does not change the sign of any position. An 8 × 8 window at `c = 4` holds 2 × 2 chips and does not have this property: a position whose neighbours carry the same sign loses most or all of its signal. So the small window cannot replace the large one. It is added because it read more of the images that were reduced; why it does has not been isolated.
- **Hypotheses.** At most `(K + h) · 64c²` more per image, 3,072 for `H`, each accepting one syndrome. An image under which no map scales by less than 0.8 gets none.
- **What can be lost.** Every pass of the first reading stays. An image that was read before is no longer read only if the second reading passes with another ID, which gives `unknown`. This did not happen in the measurements (`docs/contributing/results/2027-01-02-second-reading.md`), which is not a guarantee.

### Effect on false positives

Under the fair-coin model of section 6, the estimate adds exposure only through the number of maps searched, since it does not look at the key or the ID: an image passes with probability about `(1 + n + h) · 64c² · N_t · 2⁻³²`, with `h` 1 if a homography from windows is searched and 0 otherwise, and `N_t` the syndromes of the decoder (section 14; 1 without correction). The second reading adds `64c² · 2⁻³²` for each of these maps that scales by less than 0.8. With `K = 2` this is at most 3 times the exposure without synchronization, 4 times with the windows, and 4.05 times with the second reading at `t = 1`. An image without a lattice in range still yields estimates from its noise peaks, so it pays too: on the unmarked synthetic trials of `docs/contributing/results/2026-12-01-sync.md`, `n` was 0 in 44 % of the trials and the mean of `1 + n` was 1.9. The τ rule of section 6 applies unchanged.

### Determinism

Everything is `f64` and runs sequentially in a fixed order (no threads inside one detection, no `HashMap`, sorting with a total order and fixed tie-breaks), so the same binary gives the same result on the same machine. Across machines, the operations that can differ are `sin_cos` (the FFT's twiddle factors) and `hypot` (the length checks of the bases), which come from the platform's math library and are not correctly rounded; `+`, `−`, `×`, `÷` and `sqrt` are IEEE 754 operations with one correct result, and Rust does not fuse a multiplication and an addition unless the code asks for it. A different last bit in a twiddle factor changes the autocorrelation in its last bits, which can move a refined map by far less than its own error but can, in principle, change a rounding of the resampled plane and therefore a borderline decision. A GPU implementation would need the same check. Detection runs on the CPU only.

### Harness

`--sync K` selects the synchronization with up to `K` estimated maps; `--sync-whiten R,F,C` and `--sync-min-score S` add the whitening and the score floor above (level `H` sets `6,3,20` and `0.015`, and `--sync-windows 3`); `--sync-scales MIN,MAX` sets the scale range and `--sync-dense` the densest lattice (level `H`: `0.45,1.25` and on); `--sync-vote` and `--sync-harmonic` add the peak voting and the harmonic order, and `--sync-reread` the second reading of reduced images (level `H`: all three on); `--downscales` replaces the conditions with none, JPEG 75 (4:2:0) and downscales to 75 % and 50 % without the original size by the harness's Triangle filter and by Lanczos3, each also followed by JPEG 75 (4:2:0); `--downscales --perspective` with downscales to 75, 60 and 50 % by the Triangle filter, each alone and followed by keystones whose top edge is 4 and 8 % shorter and whose left edge is 4 % shorter, each also followed by JPEG 75 (4:2:0); `--sync-diagnose` records, per trial, the autocorrelation peaks next to the true tile lattice and the image's own peaks; `--periodic N` replaces the images with `N` procedural periodic textures (stripes, checks and plain weaves, periods 8 to 64 pixels, many between 26 and 40, turned by up to 20°); `--geometric` replaces the conditions with: none, JPEG 75 (4:2:0), rotations about the centre by ±1°, ±3°, ±5° and ±10° (cropped to the largest centred rectangle of the original's aspect), 1.1 times the width (no crop), keystones whose top edge is 2 % and 4 % shorter (the homography that moves the two top corners inwards and keeps the bottom ones, cropped to the columns inside), each also followed by JPEG 75 with 4:2:0. `--rotscale` replaces the conditions with: none, JPEG 75 (4:2:0), rotations by ±15°, ±20°, ±30° and 45°, isotropic scales to 50, 60, 70, 80, 120 and 140 %, shears of 5 and 10 % (x grows by that share of y), 1.2 times the width, keystones of 4 and 8 %, and the combinations 70 % turned by 20°, 120 % by −30°, 60 % by −20°, 1.1 times the width turned by 15°, and 90 % with a shear of 5 % turned by 10°, each also followed by JPEG 75 with 4:2:0 (48 conditions; the linear ones are cropped to the largest centred rectangle of the original's aspect inside the image of the original, which is larger than the original for an upscale, and a downscale is sampled without a low-pass filter). Distortions are sampled bilinearly. With `--geometric`, `--perspective` or `--rotscale` the trial records also give the map of the distortion at the image centre (`attack_map`), the estimated maps and their scores, the map of the best passing hypothesis and the detection time. `--geometric` is not implemented with `--scale-search`; `--sync` is (the synchronization then runs at every factor, section 11).

### Candidates considered

`T` is the cost of one resample and phase search (about 40 ms single-threaded for a 384-pixel image at `c = 4`, from the scale-search report), and `H` the hypotheses of one phase search (`64c²`).

| Method | Estimates | Cost per image | Hypotheses (false-positive exposure) | Notes |
|---|---|---|---|---|
| Search over angles (and scales), as in section 11 | rotation, scale | `T` per candidate: about 40 angles for ±5° at `c = 4` (step 0.25°), times the 70 scales, about 2,800 `T` ≈ 2 min | `H` times the candidates (about 2.9 · 10⁶ at `c = 4`) | Reuses everything; affordable only for small ranges. Leaves no room for error correction (section 14). |
| Autocorrelation of the residual (**implemented**, above) | the 2 × 2 linear map (rotation, scale, shear, aspect) | one FFT of the prefiltered plane and a peak search, then `T` per candidate map | `H` times `1 + n` | The tile repeats with period `8c`, so the autocorrelation peaks on the image of the tile lattice. Needs no change to the embedding. Perspective only as a locally affine map. Periodic content (textiles, grids) and the JPEG 8 × 8 block grid also make lattice peaks; the latter coincides with the tile at `c = 1`, and its multiples with the tile at larger `c` (the identity, always searched). |
| Peaks of the Fourier magnitude | the same map | one FFT and a peak search, as above | as above | The same information as the autocorrelation (the power spectrum is its Fourier transform). A separate template of a few strong peaks would take part of the distortion budget and can be found and removed by anyone, since it does not depend on the key. |
| Log-polar (Fourier–Mellin) transform | rotation and scale, as shifts | a few FFTs and an interpolation | small | Sensitive to cropping and to the interpolation of the transform; it covers rotation and scale, not shear or perspective. Tried as a source of initial candidates for the estimate above, correlated against the comb of the tile's harmonics, and removed after the measurement (`docs/contributing/results/2026-12-04-logpolar-candidates.md`). |

## 16. Robustness levels (experiment)

A QR code offers four error-correction levels, L, M, Q and H, each with a fraction of its codewords it can restore, and a reader learns the level from strongly protected format information before it reads the body. The settings of the sections above (amplitude, chip size and channel, packet code, correction radius, synchronization, prefilter) are gathered here into three named levels, each with two guarantees. The settings are chosen from the measurements of `docs/contributing/results/2026-11-30-detector-prefilter.md`, `docs/contributing/results/2026-12-01-ecc-sync.md` and `docs/contributing/results/2026-12-01-sync.md`; the measured guarantees are in `docs/contributing/results/2026-12-01-levels.md`.

**PoC choice.** An option of the embedding and the detector (`rakkan_format::Level`, `rakkan_embed::embed_level`, `rakkan_detect::LevelDetector`). **Level `L` is the default** (`Level::default()`): `rakkan_embed::embed` is `embed_level` at `L`, `rakkan_detect::detect` is the detector of `L` (both take the interleaved image), and `rakkan-eval` without options is `--level L`. The reason: at the same amplitude, chips, channel, hypotheses and fair-coin bound as the plain packet without a prefilter (sections 3 to 6), `L` read 39 of 40 untransformed real images against 15, and its packets are 8 bits apart instead of 4 (`docs/contributing/results/2026-12-01-levels.md`). The consequence: images embedded with the plain packet are not read by the default detector. The plain packet is available as an explicit option (`embed_with`, `detect_with`, `--legacy`), which reproduces its output byte for byte.

| Level | `A` | Chip `c`, channel | Code | Radius `t` | Synchronization | Prefilter | Hypotheses per image, at most | `N_t` | Fair-coin bound per image |
|---|---|---|---|---|---|---|---|---|---|
| `L` | 1 | 1, blue | parity | 0 | none | `wiener` | 64 | 1 | 1.5 · 10⁻⁸ |
| `M` | 2 | 4, luma | parity | 1 | none | `wiener` | 1,024 | 65 | 1.5 · 10⁻⁵ |
| `H` | 4 | 4, luma | parity | 1 | `K = 2`, whitened, score ≥ 0.015, homography from 3 × 3 windows, scales 0.45–1.25 with the densest lattice and one place for 0.8–1.25, peak voting and the harmonic order, and a second reading under maps below 0.8 (section 15) | `wiener` | 4,096, and 3,072 of the second reading | 65, and 1 in the second reading | 6.3 · 10⁻⁵ |

- **Why these.** `L` is the strength of the design (`A = 1`, `c = 1`, blue, PSNR about 53 dB): it is meant to be invisible, and was read in most real images after lossless storage (39 of 40) and crops (37), not in all. `M` and `H` use the configuration that read best in the prefilter report (`c = 4`, luma). `M` takes `A = 2` (about 42 dB), which reads JPEG down to quality 50 on most real images; `H` takes `A = 4` (about 36 dB) and adds the synchronization of section 15, which recovers rotations, aspect changes, keystones (perspective, through the homography from windows) and downscales without the original size in most images, not in all, at a cost of at most 7 times the hypotheses, 3 of them without correction. Downscales were measured at 75 % and 50 %; 0.45 is only the lowest scale that is searched. Every level uses the parity code: without correction it has the same 32 check bits as the plain packet and read within about 1 % of it, and its packets are 8 bits apart instead of 4, which is what keeps a misread from producing another ID (`docs/contributing/results/2026-12-01-sync.md` found one wrong ID with the plain packet under synchronization, none with the parity code). `t = 1` is the radius that read at least as much as no correction in every configuration with no wrong ID and no false positive (section 14); no level uses `t = 2` or more (below).
- **Prefilter.** `wiener` is a detector option only; it does not change the hypotheses or the fair-coin bound, and it read more than no prefilter in every configuration of the prefilter report.
- **Scale search: an option, not part of any level** (`docs/contributing/results/2026-12-01-scale-levels.md`). No level searches the scale. `LevelDetector::with_scales` runs the level's whole search at every factor of section 11 and multiplies its hypotheses and fair-coin bound by the number of factors: with step 0.36 (3 factors) `H` read 99 and 100 of 100 synthetic and 39 and 39 of 40 real images after downscales to 75 % and 50 %, at 1.9 · 10⁻⁴ per image; with step 0.01 (70 factors) `M` read 100, 99, 36 and 33, at 1.1 · 10⁻³. It is not made the default of `M` or `H` because it would raise their bound for every image (3 and 70 times), multiply the detection time by about 7 and 80 (to half a minute per phone-sized image), `M`'s fixed grid does not read a 75 % downscale at 1080 × 2400, and the levels' other condition sets were not rerun with it; `L`'s chips do not survive resampling, so it gains nothing. Because it is a detector policy, images embedded today can be read with it later. **Level `H` reads these downscales without it**, through the wider scale range of its synchronization (section 15), at the 4,096 hypotheses and 6.2 · 10⁻⁵ per image that it had before the second reading: 921 of 1,000 synthetic and 360 of 400 real trials of 75 % and 50 % downscales by two filters, with and without JPEG 75 after them, and 186 of 200 and 384 of 400 at 1080 × 2400, and loses one trial that the range `[0.8, 1.25]` reads (a periodic texture under a keystone with JPEG) in every condition set it was measured on (`docs/contributing/results/2026-12-02-scale-default.md`). A two-stage reader (the level, then the scale search only if nothing passed; section 11) was measured and not adopted: it raises the bound of every image it does not read in the first stage, unmarked ones included, 3 times for `H` and 70 times for `M`, and multiplies their time by 10 to 25. `M` keeps no scale reading by default.

### Guarantee 1: wrong bits (proven, given the code's distance)

Let `p` be the embedded packet, `r` the 64 bits read at the hypothesis aligned with the embedding (the right phase, and the right map under synchronization), and `w` the number of bits where they differ. If that hypothesis is decodable (section 6, step 4):

1. **`w ≤ t`: the embedded ID passes.** The syndrome is affine in the bits (section 14), so two error patterns with the same syndrome differ by a pattern whose flip turns `p` into another packet. With both of weight at most `t`, that other packet is at most `2t < d` bits from `p`, which the minimum distance `d` forbids. Exactly one pattern of the decoder's table matches, the soft decision has nothing to choose, and no tie occurs.
2. **`t < w ≤ d − 1 − t`: nothing passes at that hypothesis, never another ID.** A matching pattern of weight at most `t` would give a packet at most `w + t ≤ d − 1` bits from `p`, so it would be `p` itself, which needs the pattern to equal the actual error, of weight `w > t`.

With `d = 8` for the parity code (established by enumerating syndromes in the tests `parity_code_has_minimum_distance_six` and `minimum_distances_of_the_packet_codes`, and proven for the [Lean model](../../formal/README.md)):

| Level | Read with up to (of 64 bits) | Rejected, never another ID, with |
|---|---|---|
| `L` | 0 (0 %) | 1 to 7 wrong bits (up to 10.9 %) |
| `M`, `H` | 1 (1.6 %) | 2 to 6 wrong bits (up to 9.4 %) |

The image's decision is `detected` with the embedded ID at `τ = 0` unless another hypothesis passes with a different ID, which makes it `unknown`; that is the false-positive event of guarantee 2, applied to the other hypotheses. This guarantee is in bits, the analogue of QR's codewords, and its fractions are small because the 32 redundant bits are only half the packet; most of the redundancy of the watermark is the repetition of every bit in every tile, which guarantee 1 does not count. The test `levels_correct_within_their_radius_and_never_give_another_id_below_the_distance` checks both statements on the decoder (every pattern within the radius, 2,000 sampled patterns of each weight above it), and `flipping_whole_positions_reads_up_to_the_radius_and_never_a_wrong_id` checks them end to end on an image.

### Chips: what the repetition adds (model, then measured)

Each bit is carried by one chip in each of the `n` tiles (`n` is 4,096 for `c = 1` and 256 for `c = 4` on a 512-pixel image). In a hard-decision model, where each chip is read as its own sign and a bit is the majority of its `n` chips, a bit is wrong only if at least half of its chips are flipped. Then:

- **Anywhere (worst placement).** A level reads if fewer than `(t + 1) · n / 2` chips are flipped in all: `(t + 1) / 128` of the chips, 0.8 % for `L` and 1.6 % for `M` and `H`. An attacker who knew the key could concentrate flips on `t + 1` positions; this is the chip form of guarantee 1.
- **Spread over the positions.** A level reads whenever fewer than half the chips of each position are flipped, whatever their number, so random flips with probability below 50 % lose a bit only with the binomial tail, which is negligible at these `n`.

The detector is not this model. It averages real residuals, so a flipped chip subtracts its signal from its position's mean instead of losing one vote, the image content adds noise to every chip, and the tile mean and the prefilter couple the positions. Random flips with probability `q` scale every position's mean by `1 − 2q`, as if the amplitude were `A (1 − 2q)`, and the read rate then depends on the content's noise as it does on the amplitude. The chip guarantee is therefore measured: the harness option `--flips` negates the embedded change of chosen chips (random chips, a strip of the image, or every chip of 1 to 3 positions) or removes it, and the results file reports for each level the largest flipped fraction that still read, with the images and conditions.

### Guarantee 2: false positives (estimated, and measured on unmarked images)

If the read bits of an unmarked image were independent fair coins, one hypothesis would pass with probability `N_t · 2⁻³²` (section 14) and an image with at most `H` hypotheses with at most `H · N_t · 2⁻³²`, or the sum of this over the two readings of level `H`, `(4,096 · 65 + 3,072 · 1) · 2⁻³²`: the last column of the levels table. This is an estimate under that model, not a bound on real images: `docs/contributing/results/2026-12-01-ecc-sync.md` found real images where 3-bit corrections passed twice as often as the model predicts. The measured rate on unmarked images is reported with the number of trials; when no event is observed, `n` trials bound the rate only at `3 / n` (95 %), far above the estimate.

`t = 2` was not given a level: its `N_t` of 2,081 gives 5.0 · 10⁻⁴ per image at `c = 4` without synchronization and 1.5 · 10⁻³ with it, and the scale search (`docs/contributing/results/2026-12-01-ecc-sync.md`) observed 7 false positives in 300 unmarked trials at that radius.

### The fair-coin bound is an average over keys

On an unmarked image a hypothesis reads `w ⊕ g`, where `w` is the content's sign word (key-free) and `g` the key's 64 chips. If `g` is uniform on `{0, 1}⁶⁴`, `w ⊕ g` is uniform for every fixed `w`, so **averaged over keys** each hypothesis passes with probability exactly `N_t · 2⁻³²`, whatever the image and however the hypotheses depend on each other (`docs/contributing/results/2026-12-04-tile-shapes.md`, section H). For one fixed key the rate on a kind of content can lie above or below that value. The family's keys (`docs/reference/formats.md`) are 256 fixed points of an affine space, not uniform keys, so the argument covers no single member and covers the family's average only as a heuristic; the measured totals over all 256 members stayed near the fair-coin expectation (`docs/contributing/results/2026-12-05-key-false-passes.md`).

**Keys made from seeds (proven for the Lean model, `formal/README.md`, "Unmarked images: how many keys pass").** Real keys are not uniform on `{0, 1}⁶⁴`: a key's chips come from a 32-bit seed (section 4), so there are only `2³² − 1` keys. Averaged over all of these, the fair-coin value is not a bound for the parity packet, which every level uses. For a fixed content word `w`, the share of the seeds under which it passes depends on `w`:

| `t` | Uniform chips, `N_t · 2⁻³²` | Seeds, one kind of `w` | Seeds, the other kind |
|---|---|---|---|
| 0 (level `L`) | 1 · 2⁻³² | about 2 · 2⁻³² | about 0 |
| 1 (levels `M` and `H`) | 65 · 2⁻³² | about 68 · 2⁻³² | about 62 · 2⁻³² |

So for one hypothesis with the least favourable content, the average over the seeds is about twice the fair-coin value at `t = 0`, and about 1.05 times at `t = 1`. For an image, the sum over the hypotheses gives only an upper limit: the average can be up to about twice the bound in the levels table at `L`, and up to about 1.05 times at `M` and `H`. The numbers of seeds, 0 or 2 and 62 or 68, are exact over all `2³²` seeds. The seed 0 is not usable, so over the keys they are at most these, divided by `2³² − 1`. The cause is that the seeds reach only half of the `2³²` syndromes, each from two seeds: `s` and `s ⊕ 0xcf3f755e` give the same marks (`docs/contributing/results/2026-12-03-format-seeds.md`). With the plain packet the seeds reach every syndrome once, and the fair-coin value is exact for the average over all `2³²` seeds. How often real images have content of either kind has not been measured. These are averages over all seeds, not rates of one key or of the family.

**Mechanism (derived, exact by linearity; `docs/contributing/results/2026-12-05-key-false-passes.md`, section 2).** Let `s(x)` be the 32-bit syndrome of the parity code (`s(x) = 0` exactly for packets) and `s_lin(x) = s(x) ⊕ s(0)` its linear part. Since `s(a ⊕ b) = s(a) ⊕ s_lin(b)`, a hypothesis with content word `w` passes under chips `g` exactly when `s_lin(w) ⊕ s(g)` lies in the set `E` of the syndromes of the correctable error patterns (at `t = 1`, `0` and the 64 columns `s_lin(e_k)`: 65 values). So a key acts on unmarked images only through its 32-bit key syndrome `κ = s(g)`, and an image only through the content syndromes `s_lin(w)` of its hypotheses.

- **One key.** A key's rate on a kind of image is the probability that some content syndrome falls in its own points `κ ⊕ E`. It exceeds the fair-coin value exactly when the content syndromes are not spread uniformly, and the excess sits at the keys whose points meet syndromes that carry mass.
- **Recurring pairs.** At `t = 1`, a (key, ID) pair that passes on two images needs two content words within distance 1 of the same pattern `b ⊕ g`, so within distance 2 of each other; for fair-coin content words that has probability about `2⁻⁶⁴` per pair of hypotheses. A pair that recurs therefore means that content words themselves recur across images, and a key hit by such a word passes on every image that shows it, always with the same ID.
- **Which words recur (derived only in part).** (a) Where the content's residual is close to affine across a tile in a common direction (for example the band along the image border where the `wiener` window is cut), the position means are an affine function of the tile coordinates and the word is a **half-plane of the tile**: the positions on one side of a straight line, whatever the colours. The 8 × 8 tile has 2,566 half-planes (exact enumeration, complements, the empty and the full tile included), so smooth images of different seeds share them. (b) Where the content is periodic with the tile's period (period 32 pixels at angle 0 with `c = 4`), the position means are **the texture itself** at that phase, so all images of that kind and period share their words up to colours (a swap of the two colours complements the word). That the recurring passes observed are of type (a) or (b) is a description after the fact.
- **The family.** Chips are a GF(2)-linear function of the seed (xorshift32 is linear), and the family is the namespace seed XORed with the span of `d_0 … d_7`, so the 256 key syndromes form an affine space of dimension at most 8. A given recurring word hits some member with probability about `256 · 65 · 2⁻³² ≈ 3.9 · 10⁻⁶`; which members are hit is decided by where their syndromes fall, and cannot be told from the key without the images.

**Measured (level `M`, the 8 × 8 tile, read with the search over its 8 turns and mirrors, 8,192 hypotheses per read; all 256 family members).** On 1,462 unmarked images (480 synthetic, 960 periodic, 22 real, 512 × 512), the synthetic set had 45 events against a fair-coin expectation of 30.4 (P = 0.008), and the same (member, ID) passed on 2 to 7 images of a kind (`docs/contributing/results/2026-12-04-tile-shapes.md`, section H). On 1,920 new images of the same generators (960 synthetic, 960 periodic), the three (member, ID) pairs selected on the earlier images passed on 18 synthetic and 8 periodic images against a fair-coin expectation of 1.7 · 10⁻¹⁰, member 11 had 17 image events on the synthetic set against 0.24, and the events were spread over the members far more unevenly than a key-independent rate allows (dispersion test, P ≤ 10⁻⁵ on both sets). Over all 256 members the totals stayed near the expectation (72 and 42 image events against 60.9 per set): the excess sits at a few keys. Member 11's recurring pattern is within distance 4 of a half-plane (type (a)); member 38's recurs on weaves of period 32 at angle 0 (type (b)) (`docs/contributing/results/2026-12-05-key-false-passes.md`). Level `H` and real images as evaluation data were not measured.

Countermeasures that act after decoding without adding a hypothesis (ignoring passes of smooth packets, excluding (key, ID) pairs or whole keys) were studied (`docs/contributing/results/2026-12-04-risky-ids.md`, `docs/contributing/results/2026-12-04-smooth-packets.md`, `docs/contributing/results/2026-12-05-key-false-passes.md`). None is part of a level or a policy, and whether to adopt any is open.

### Reading without knowing the level

**Decision: no header.** The detector needs a level's chip size and channel and its code, not its amplitude (which the detector never uses) nor its radius or synchronization (which are detector policies; the embedded packet is the same for every radius). All levels use the parity code, so only two embeddings differ in what the detector must know: `c = 1` blue (`L`) and `c = 4` luma (`M`, `H`). `rakkan_detect::detect_any_level` therefore runs, for each of these, the search of the level with the largest radius and the most maps among those that share it (`L`, and `H`, whose search includes every hypothesis of `M` because the identity map is always searched), pools the hypotheses, and applies the decision rule of section 6 to all of them. Its fair-coin bound is the sum, at most 7,232 hypotheses and 1.5 · 10⁻⁸ + 6.3 · 10⁻⁵ per image, 1.0002 times that of `H` alone.

A header in the manner of QR's format information was rejected for these reasons:

- **It would cost chips or visibility.** The 64 positions of a tile all carry the packet. A header needs a separate layer (more distortion) or a larger tile (fewer chips per bit, about 3 dB per bit at 128 positions; section 14).
- **It would have to be the most robust part.** To be read before the body it must survive whatever the strongest level survives, so it would be embedded like `H` (`c = 4`, luma, `A ≥ 4`) also on an `L` image, adding the visible cost that `L` exists to avoid.
- **It would not remove the search.** A header is found by the same phase search and synchronization, so its own hypotheses add exposure; the levels share their exposure only because the strongest search already contains the others.
- **QR needs one for reasons rakkan does not have.** A QR level changes the layout of the data and error-correction codewords, and its modules are visible anyway; rakkan's levels share the layout and the code.

A detector told the level searches only that level and keeps its bound (1.5 · 10⁻⁸ for `L`); a detector not told pays the pooled bound for every image, including those marked at `L`. A future level with another code or chip size adds its search to the pool, and a level whose radius exceeds that of a level with the same pattern raises the pooled exposure for all of them.

- **Harness.** `--level L|M|H` stands for the flags of the level (`--amplitudes`, `--chip`, `--channel`, `--prefilter`, `--code`, `--correct` and, for `H`, `--sync 2 --sync-whiten 6,3,20 --sync-min-score 0.015 --sync-windows 3 --sync-scales 0.45,1.25 --sync-dense --sync-harmonic --sync-vote --sync-reread`) and adds a parameter line to `summary.md`; it is not accepted together with any of them or `--masking` (a masked run of a level spells the level's flags out). With `--scale-search`, the level's search runs at every factor (section 11). A run with none of these flags (nor `--scale-search`) is `--level L`, byte for byte; a run with some of them takes `L`'s value for each one not given (except the prefilter with `--scale-search` without `--level`, and the code with `--masking`, which stay `none` and the plain packet). `--legacy` selects the plain packet of sections 3 to 6 (amplitudes 1, 2 and 4, no prefilter, and the plain packet with the check of section 6 unless `--code` or `--correct` is given); it is not accepted with `--level`. `--any-level` embeds at the given level and detects with `detect_any_level`. `--flips` replaces the conditions with: none; random chips negated with probability 10, 20, 30, 40 and 45 % (the same draws for every probability, so the sets are nested); the chips of the left 10, 25 and 40 % of the chip columns negated; the change of the left 50, 75 and 90 % removed; every chip of 1, 2 and 3 payload positions (3, 30 and 57: one each in the head, the ID and the CRC) negated. A negated chip block becomes `clamp(2 · original − marked)`. Unmarked images are run only unchanged, since they have no change to flip.
