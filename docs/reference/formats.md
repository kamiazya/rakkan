# Formats, profiles and detection policies (preview)

rakkan is a preview. The software version, the watermark format, the embedding profile and the detection policy are versioned separately, because they change for different reasons:

- **Format.** What a detector must know to read a mark: the seed derivation, the PRNG, the packet code, the tile and chip layout, and the channel. Changing any of these makes a new format; images marked in an old format are not read by a detector that knows only the new one.
- **Embedding profile.** How strongly a format is embedded (the amplitude, and options such as texture masking). The detector never uses the amplitude, so a profile can change without a new format.
- **Detection policy.** How a detector searches and decides: the prefilter, the correction radius, synchronization, the scale search and the threshold. A policy can change without a new format, and images marked today can be read later with a policy that does not exist yet.
- **Software version.** The crates' version. Releases are `0.x` while rakkan is a preview.

The names in this file are labels for the preview, given so that the current formats can be referred to and reproduced. They are not stable identifiers and are not embedded in the mark (the mark has no header; `docs/reference/specification.md`, section 16, "Reading without knowing the level").

## Preview guarantees

- A format, a profile or a policy may change or be removed in any preview release. Nothing is promised about reading marks made by an earlier preview.
- The output of the default (level `L`) does not change without an entry in this file. CI runs `rakkan-eval --synthetic 100` on every change and compares its `summary.md`, `trials.jsonl` and `images.jsonl` with the SHA-256 digests in `crates/rakkan-eval/default-output.sha256`; a change of the default updates that file and this one together.
- Backward reading compatibility (a v1 detector reads every v1 format) is planned for v1, with its own rules for deprecation and safety exceptions. It is not in force before v1.
- Formats are told apart by the seed of their pattern, not by version bits in the packet. The three preview formats below are the exception: they share one seed and differ in packet code or chip layout instead. A new format gets its own seed.

## Formats

All current formats use the namespace `rakkan-poc`, its seed `0xd5976a94` (`docs/reference/specification.md`, section 2), xorshift32 (13, 17, 5) chips with `G0 = 0x5b8ee2c9` and `G1 = 0x41648457` (section 4), the 8 × 8 tile with one position per payload bit, and the 32-bit ID with CRC-16/CCITT-FALSE over `magic || id` (section 3). They differ in the packet code and in the chip size and channel.

| Format | Packet code | Chip, channel | Used by |
|---|---|---|---|
| `rakkan-poc/parity/c1-blue` | `parity` (section 14): 16 parity bits over `id || crc`, polynomial `0x3D65` | `c = 1`, blue | level `L`, the default (`rakkan_embed::embed`, `rakkan_detect::detect`) |
| `rakkan-poc/parity/c4-luma` | `parity` | `c = 4`, integer BT.601 luma | levels `M` and `H` |
| `rakkan-poc/plain/c1-blue` | `plain` (section 3): magic `0x524B` in the head | `c = 1`, blue | no level; `embed_with`, `detect_with`, `rakkan-eval --legacy` |

Other combinations of the options (`--code`, `--chip`, `--channel`) are experiments of the evaluation harness, not formats.

## Embedding profiles

| Profile | Format | Amplitude `A` | Notes |
|---|---|---|---|
| `L` | `rakkan-poc/parity/c1-blue` | 1 | PSNR about 53 dB |
| `M` | `rakkan-poc/parity/c4-luma` | 2 | about 42 dB |
| `H` | `rakkan-poc/parity/c4-luma` | 4 | about 36 dB |
| `legacy` | `rakkan-poc/plain/c1-blue` | 1, 2 or 4 (given by the caller) | |

Texture masking (`embed_masked`, section 13) is an experiment, not a profile.

## Detection policies

| Policy | Formats searched | Prefilter | Radius `t` | Synchronization | Hypotheses per image, at most |
|---|---|---|---|---|---|
| `L` | `rakkan-poc/parity/c1-blue` | `wiener` | 0 | none | 64 |
| `M` | `rakkan-poc/parity/c4-luma` | `wiener` | 1 | none | 1,024 |
| `H` | `rakkan-poc/parity/c4-luma` | `wiener` | 1 | `K = 2`, whitened, windows (section 15) | 4,096 |
| `any-level` | both parity formats | `wiener` | as `L` and `H` | as `L` and `H` | 4,160 |
| `legacy` | `rakkan-poc/plain/c1-blue` | none | 0 | none | 64 |

The scale search (section 11) is an option of a policy, not part of one. The fair-coin bounds of each policy are in section 16.

## References

- Specification: `docs/reference/specification.md`, sections 2 to 6 (seed, payload, chips, embedding, detection), 14 (packet codes), 16 (levels).
- Test vectors: seed and chip words (sections 2 and 4; tests `seed_vector` and `chip_vectors` in `crates/rakkan-format/src/lib.rs`), CRC of the payload (section 3; tests `crc_check_value` and `crc_payload_vectors`), the parity code against an independent long division (`parity_matches_long_division`), and the minimum distances (`parity_code_has_minimum_distance_six` in `crates/rakkan-format/src/lib.rs`, `minimum_distances_of_the_packet_codes` in `crates/rakkan-detect/src/lib.rs`).
- Generated code: `evident-kernels` at the pinned commit, with the SHA-256 of each generated file, in `PROVENANCE.md`.
- Output digests of the default on synthetic images: `crates/rakkan-eval/default-output.sha256`, checked by CI. On the real images of `datasets/wallpaper-pd-cc0`, which CI does not fetch: [its README](../../datasets/wallpaper-pd-cc0/README.md). Of `--legacy`: `docs/contributing/results/2026-12-01-levels.md`, section "Default".
