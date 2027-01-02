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
- The mark of every level (`L`, `M` and `H`) is written down as constants, computed from the specification and not from the code, in `crates/rakkan-eval/tests/marked_images_stay_readable.rs`. The test checks that the embedding still writes these marks and that the detectors still read them, for five IDs in one unmodified image. It does not promise that a later preview reads them.
- Backward reading compatibility (a v1 detector reads every v1 format) is planned for v1, with its own rules for deprecation and safety exceptions. It is not in force before v1.
- Formats are told apart by the seed of their pattern, not by version bits in the packet. The three preview formats below are the exception: they share one seed and differ in packet code or chip layout instead. A new format gets its own seed, the next unused number of the seed family (below).
- A new seed does not by itself keep formats apart (`docs/contributing/results/2026-12-03-format-seeds.md`): the seed enters only through the chip mask XORed onto the packet, so on an aligned tile whether a detector for one format accepts marks of another is decided by the seed difference, for every ID at once. Seeds of new formats are therefore taken from a fixed family (`docs/contributing/results/2026-12-04-format-separation.md`), not derived by hashing the format's name: a new format takes the next unused family number, and the registry below maps format names to numbers. No check per seed is needed, because every two members of the family are at least 8 bits apart on an aligned tile (the same distance as two IDs within one format), shown by an exhaustive check of all 255 differences. This holds only between formats with the same layout and code, and only on an aligned tile: misreadings on shifted tiles and on rotated or mirrored images come from the layout and code and are not reduced by the seed.

## Formats

All current formats use the namespace `rakkan-poc`, its seed `0xd5976a94` (`docs/reference/specification.md`, section 2), xorshift32 (13, 17, 5) chips with `G0 = 0x5b8ee2c9` and `G1 = 0x41648457` (section 4), the 8 × 8 tile with one position per payload bit, and the 32-bit ID with CRC-16/CCITT-FALSE over `magic || id` (section 3). They differ in the packet code and in the chip size and channel.

| Format | Packet code | Chip, channel | Used by |
|---|---|---|---|
| `rakkan-poc/parity/c1-blue` | `parity` (section 14): 16 parity bits over `id || crc`, polynomial `0x3D65` | `c = 1`, blue | level `L`, the default (`rakkan_embed::embed`, `rakkan_detect::detect`) |
| `rakkan-poc/parity/c4-luma` | `parity` | `c = 4`, integer BT.601 luma | levels `M` and `H` |
| `rakkan-poc/plain/c1-blue` | `plain` (section 3): magic `0x524B` in the head | `c = 1`, blue | no level; `embed_with`, `detect_with`, `rakkan-eval --legacy` |

### Seed family and registry

The family has 256 seeds. The seed of number `n` (0 to 255) is `0xd5976a94` XORed with the generators `d_k` of the bits `k` set in `n` (bit 0 is `d_0`):

```
d_0 … d_7 = 0xd02cb81c, 0xa2cc6aeb, 0xddb2b943, 0x146b19c0, 0xed3d59d5, 0x8652d53e, 0xab813350, 0x9cae6756
```

Number 0 is the seed of the namespace `rakkan-poc`, so the existing formats are its first member; their seed is still computed from the namespace (section 2) and does not change. The family is closed under XOR, so the difference of any two members is itself one of the 255 nonzero differences; the test `the_family_is_pinned_and_its_members_are_far_apart` (`crates/rakkan-eval/src/bin/rakkan-separation.rs`) pins the generators and checks for each difference that the coset distance is at least 8, that the mask weights have the same parity, and that no seed is 0. The first 16 seeds are listed in `docs/contributing/results/2026-12-04-format-separation.md`, section 1.

The fair-coin bounds of the detection policies (`docs/reference/specification.md`, section 16, "The fair-coin bound is an average over keys") hold as an average over uniform 64-bit chip words, not for each member of the family; over all seeds the average can be up to about twice as large at `L`, and about 1.05 times at `M` and `H`, on the least favourable content (the same section). A member's chips act on unmarked images only through their 32-bit syndrome, and on structured content (smooth images, periodic textures at the tile's period) some members pass more often than the bound, with the same ID on many images (`docs/contributing/results/2026-12-05-key-false-passes.md`). Which members are affected depends on the content and cannot be told from the seed alone; the separation check above does not cover it.

Tile shapes other than 8 × 8 were studied as a way to have more formats, 512 with the shapes 8 × 8 and 4 × 16 (`docs/contributing/results/2026-12-04-tile-shapes.md`, `docs/contributing/results/2026-12-05-format-count.md`); whether to adopt 4 × 16 is undecided. 2 × 32, which would have made 768, is not added as a format: it reads less than 8 × 8 on photographs at levels `M` and `H` (decided on 2026-12-05; F-067 in `docs/contributing/findings.md`). 512 would be the number of formats that can be assigned, not a guarantee of no false detection: different shapes remove only the misreads that are certain on every image, the others remain at about the fair-coin rate, and a detector that searches more formats adds their hypotheses to its fair-coin bound.

| Format | Family number | Seed |
|---|---|---|
| `rakkan-poc/parity/c1-blue` | 0 | `0xd5976a94` |
| `rakkan-poc/parity/c4-luma` | 0 | `0xd5976a94` |
| `rakkan-poc/plain/c1-blue` | 0 | `0xd5976a94` |

IDs that are read as another ID with certainty (on every image) are not to be issued (a rule for issuers, not yet implemented): the 102 IDs of level `L` (`docs/contributing/results/2026-12-04-risky-ids.md`, counted over all 2³² IDs), and the certain collisions between formats, at shifted phases and under turns and mirrors, counted in `docs/contributing/results/2026-12-05-format-count.md`, section 1, and `docs/contributing/results/2026-12-04-tile-shapes.md`, section B. No issuer applies this rule yet, so the IDs issued today are not filtered by it.

The next unused number is 1. Numbers are not reused: a new format never takes a number that is already in this table.

Other combinations of the options (`--code`, `--chip`, `--channel`) are experiments of the evaluation harness, not formats.

## Embedding profiles

| Profile | Format | Amplitude `A` | Notes |
|---|---|---|---|
| `L` | `rakkan-poc/parity/c1-blue` | 1 | PSNR at least 52.9 dB |
| `M` | `rakkan-poc/parity/c4-luma` | 2 | at least 42.1 dB |
| `H` | `rakkan-poc/parity/c4-luma` | 4 | at least 36.0 dB |
| `legacy` | `rakkan-poc/plain/c1-blue` | 1, 2 or 4 (given by the caller) | |

The PSNR is over R, G and B, for one embedding in an image. Each value moves by at most `A`, so the mean squared error is at most `A² / 3` with `c1-blue` and `A²` with `c4-luma`, and the PSNR at least `10 · log₁₀(255² / MSE)`. Values that are clamped at 0 or 255 move less, which only raises it.

Texture masking (`rakkan_embed::internals::embed_masked`, section 13) is an experiment, not a profile.

## Detection policies

| Policy | Formats searched | Prefilter | Radius `t` | Synchronization | Hypotheses per image, at most |
|---|---|---|---|---|---|
| `L` | `rakkan-poc/parity/c1-blue` | `wiener` | 0 | none | 64 |
| `M` | `rakkan-poc/parity/c4-luma` | `wiener` | 1 | none | 1,024 |
| `H` | `rakkan-poc/parity/c4-luma` | `wiener` | 1; 0 in the second reading | `K = 2`, whitened, windows, a second reading of reduced images (section 15) | 7,168 |
| `any-level` | both parity formats | `wiener` | as `L` and `H` | as `L` and `H` | 7,232 |
| `legacy` | `rakkan-poc/plain/c1-blue` | none | 0 | none | 64 |

The scale search (section 11) is an option of a policy, not part of one. The fair-coin bounds of each policy are in section 16.

## References

- Specification: `docs/reference/specification.md`, sections 2 to 6 (seed, payload, chips, embedding, detection), 14 (packet codes), 16 (levels).
- Test vectors: packets and error correction, one line each, for any language ([`packet_and_decode.txt`](../../test-vectors/README.md#packet_and_decodetxt)), reading from pixels at the levels `L` and `M` ([`read_from_pixels.txt`](../../test-vectors/README.md#read_from_pixelstxt)), seed and chip words (sections 2 and 4; tests `seed_vector` and `chip_vectors` in `crates/rakkan-format/src/lib.rs`), the seed family (`the_family_is_pinned_and_its_members_are_far_apart` in `crates/rakkan-eval/src/bin/rakkan-separation.rs`), CRC of the payload (section 3; tests `crc_check_value` and `crc_payload_vectors`), the parity code against an independent long division (`parity_matches_long_division`), and the minimum distances (`parity_code_has_minimum_distance_six` in `crates/rakkan-format/src/lib.rs`, `minimum_distances_of_the_packet_codes` in `crates/rakkan-detect/src/lib.rs`).
- Generated code: `crates/rakkan-kernels`, first generated by Evident from Lean models and now maintained by hand (`crates/rakkan-kernels/from-evident.txt`, `PROVENANCE.md`).
- Output digests of the default on synthetic images: `crates/rakkan-eval/default-output.sha256`, checked by CI. On 2026-12-30 a sentence of `summary.md` about the magic-only count was corrected; the marks, the answers and the other two files stayed the same. On the real images of `datasets/wallpaper-pd-cc0`, which CI does not fetch: [its README](../../datasets/wallpaper-pd-cc0/README.md). Of `--legacy`: `docs/contributing/results/2026-12-01-levels.md`, section "Default".

