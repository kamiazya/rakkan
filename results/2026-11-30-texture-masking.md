# Texture masking and SSIM (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are. `rakkan-gpu` now compares the default packet code (parity) first, then the default level against `rakkan_embed::embed`, the masked embedding, and last the plain packet code against `embed_with`; the hashes of each set are unchanged.

**False positives did not increase, and no wrong ID was added.** The unmarked trials do not depend on the embedding, and their records are byte for byte the same with and without masking in every configuration: 0 false positives in 600 unmarked trials per configuration on the 40 real images and in 1,500 on the 100 synthetic images, as before. With 40 images this bounds the false-positive rate at 0.5 % per configuration (95 %, `3 / n`), not lower. Every wrong ID in a masked run is a wrong ID that the uniform embedding also gives, on the same image, condition and decoded ID, at the amplitude equal to the masked run's flat amplitude `⌊G / 16⌋` (details under "Unmarked trials and errors"). Masked runs report more wrong IDs in total only because they run more strength settings (11 gains against 3 amplitudes).

**Question.** The embedding adds the same amplitude everywhere. The eye, and SSIM, notice a change less in textured areas than in flat ones. Does an amplitude that grows with the local texture of the image (texture masking) read better than the uniform embedding when both look the same by SSIM, with the detector's prefilters of `2026-11-30-detector-prefilter.md`?

The images, IDs, transformations and detector are those of `2026-11-30-detector-prefilter.md`. Only the embedding changes, and SSIM is added to the measurements. Raw output is not committed; the commands below regenerate it.

## Result in short

- **On real images, masking reads more at equal SSIM without a prefilter and with `highpass`, and less with `wiener`.** Real images, `c = 1`, blue, at the SSIM of the uniform `A = 1` (0.9973), the masked `G = 12` (SSIM 0.9982, so no worse) reads, without a prefilter / `highpass` / `wiener`: untransformed 23 / 35 / 14 of 40 (uniform 15 / 31 / 39), crop to 50 % 14 / 25 / 12 (5 / 18 / 37), all 15 conditions together 57 / 94 / 40 detections (30 / 76 / 113).
- **The best detector for each embedding decides the comparison, and it depends on the transformation.** At that SSIM, the uniform embedding read by `wiener` still reads the most untransformed and cropped images (39 and 37 of 40, blue and luma alike). With luma, the masked embedding read by `highpass` reads more after JPEG: JPEG 95 with 4:2:0, 34 of 40 (uniform with `wiener`: 10); JPEG 75, 8 (0). Over all 15 conditions: blue, uniform with `wiener` 113, masked with `highpass` 94; luma, 133 and 219.
- **With `c = 4` and luma, the best configuration of the prefilter report, masking does not help.** At the SSIM of uniform `A = 2` (0.9765), uniform with `wiener` makes 428 detections over all conditions and masked `G = 24` with `wiener` 408. At the SSIM of `A = 4` (0.9216): 500 and 496.
- **On the synthetic images, masking reads less at equal SSIM.** These images are mostly smooth. Below `G = 16` the masked embedding leaves flat areas untouched; at `G = 12`, 48 of 100 images (blue) and 50 (luma) are not changed at all, and almost nothing is read. From `G = 16` on, flat areas get 1 level, as with `A = 1`, and SSIM falls below the uniform one.
- **Why `wiener` loses with masking (supported, not isolated).** Masking moves the energy from flat to textured areas, and `wiener` weights each pixel by the inverse of the local variance, so it relies on the flat areas. At `G = 16`, where flat areas again get 1 level, `wiener` reads 40 of 40 untransformed real images again (blue, `c = 1`).
- **PSNR moves the other way.** At equal SSIM the masked embedding has a lower PSNR on real images: at the `A = 1` level by 4.4 dB (blue: 48.57 against 52.97 dB) and 5.2 dB (luma: 42.96 against 48.20 dB), at the `A = 4` level by 1.4 and 1.7 dB. The rule is tuned to SSIM (spec, section 13), so an equal-SSIM comparison favours it by construction; no viewing test was run.
- **SSIM of the existing configurations** (uniform, real images, mean of 40, `A = 1 / 2 / 4`): blue `c = 1` 0.9973 / 0.9896 / 0.9643, luma `c = 1` 0.9920 / 0.9694 / 0.8953. Unlike PSNR, SSIM depends on the chip size: larger chips score higher at the same amplitude (luma, `A = 4`: 0.8953 at `c = 1`, 0.9452 at `c = 8`). Table under "SSIM of the existing configurations".
- **The GPU shader gives the same bytes as the CPU.** `embed_masked.wesl` on lavapipe equals `rakkan_embed::embed_masked` on every byte of 2,424 cases (85,030,176 bytes); two broken copies are detected.

## Method

`docs/poc-algorithm.md`, section 13, specifies the masked embedding and SSIM. In short:

- **Masked amplitude.** For each pixel, `v` is the variance of the plane the detector reads (blue, or integer luma) of the original image over the `7 × 7` window around it, edges clamped, rounded down. The amplitude is `a = min(8, ⌊G · √((v + 29) / 29) / 16⌋)`, computed exactly in integers. `G` is the gain in sixteenths of a level: a flat area gets `⌊G / 16⌋` levels, textured areas more, up to 8. The sign pattern, chip size, channel and detector are unchanged.
- **Why 29.** For noise of variance `a²` in a window of content variance `σ²`, the structure term of SSIM is about `(2σ² + C2) / (2σ² + a² + C2)`; the same loss everywhere needs `a ∝ √(σ² + C2 / 2)`, and `C2 / 2 ≈ 29`.
- **SSIM.** Wang et al. (2004): `11 × 11` Gaussian window, `σ = 1.5`, `K1 = 0.01`, `K2 = 0.03`, the mean over all window positions inside the image, for R, G and B separately and averaged, between the original and the marked PNG. It is computed in `f64`. Two tests check it: against a direct window sum on small random images (to `1e-12`), and against closed forms (equal images give 1; two flat images give the luminance term).
- **Comparing at equal SSIM.** The uniform embedding has three strengths (`A = 1, 2, 4`) and the masked one eleven (`G = 8, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64`). Both have integer amplitudes, so their SSIM values do not coincide. For each uniform `A`, the tables give the masked gain with the lowest mean SSIM that is still at least the uniform one ("SSIM ≥ uniform"), and the gain `G = 16 A`, which gives flat areas the same amplitude as `A` and textured areas more ("same flat amplitude"). The mean is over the image set, not per image.

Considered but not run: luminance masking (brightness); other knees, caps or windows; a dithered fractional amplitude, which would give both embeddings finer SSIM steps in flat areas.

## Run

- Commands (from this directory):

  ```
  cargo build --release
  datasets/wallpaper-pd-cc0/fetch.sh
  G=8,12,16,20,24,28,32,40,48,56,64
  for s in real syn; do
    if [ $s = real ]; then set="--images datasets/wallpaper-pd-cc0/png"; else set="--synthetic 100"; fi
    for c in 1 4; do for ch in blue luma; do for f in none highpass wiener; do
      ./target/release/rakkan-eval $set --chip $c --channel $ch --prefilter $f --ssim --out runs/$s-uniform-$f-c$c-$ch
      ./target/release/rakkan-eval $set --chip $c --channel $ch --prefilter $f --masking texture --amplitudes $G --ssim \
        --out runs/$s-masked-$f-c$c-$ch
    done; done; done
    for c in 2 8; do for ch in blue luma; do
      ./target/release/rakkan-eval $set --chip $c --channel $ch --ssim --out runs/$s-uniform-none-c$c-$ch
    done; done
  done
  bash crates/rakkan-embed/run.sh
  ```

  Defaults used: evaluation seed `0x20261130`, image seed `0x5eed5`, threads = available parallelism (4).
- PoC source: commit `1dfc455` plus the changes of this report. Environment: Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz; rustc 1.97.1 (8bab26f4f 2026-07-14); `Cargo.lock` unchanged, SHA-256 `81f0a3a2…6225`.
- Images: `fetch.sh` reported all 40 downloads and prepared PNGs equal to their recorded SHA-256. Wikimedia Commons answered with HTTP 429 for part of the downloads; the first run (`DELAY=20`) stopped after 21 images, and a second run with `DELAY=60`, started after a pause of 5 minutes, completed the set. No evaluation run used the image directory while `fetch.sh` was writing to it.
- **Defaults are unchanged.** `rakkan-eval --synthetic 100` gives `summary.md` `537bbcea…31ba` and `trials.jsonl` `439e0b9a…8b48`. `rakkan-eval --images datasets/wallpaper-pd-cc0/png` gives `summary.md` `3243b8c4…be82`, `trials.jsonl` `5d84fb97…a9` and `images.jsonl` `5306df6a…58`, as in the earlier reports. `--ssim` only adds the SSIM table to `summary.md` and `ssim_by_amplitude` to `images.jsonl`. The 35 earlier tests pass, with 7 new ones (42 in total).
- Reproducibility: a second run of the masked embedding with `wiener`, `c = 1`, luma, synthetic images, gave byte-identical `summary.md` (`d5cdfdf9…002d`), `trials.jsonl` (`7d2b47b2…020`) and `images.jsonl` (`69b5adf9…acd`).
- A masked run with `G = 8` or `G = 12` can leave an image unchanged (infinite PSNR). The first masked synthetic run (`c = 1`, blue, no prefilter) wrote that as `inf`, which is not JSON; the harness now writes `null`, and that run was repeated. No other failed or aborted run.
- Wall time: the uniform runs took about as long as in the prefilter report; a masked run, with 11 strengths instead of 3, about 3 to 4 times as long. Most runs shared the machine with another run, so no per-run time is given.

## Threshold

In all 59 evaluation runs (the 56 above, the two default runs and the repeated run), no hypothesis passed magic and CRC on any unmarked trial, so the rule leaves `τ = 0`, and every count below is also the count at the chosen `τ`.

## Real images (40)

Each cell: detected with the right ID out of 40, without a prefilter / `highpass` / `wiener`. "All 15 conditions": detections summed over the 15 conditions (at most 600). SSIM: mean over the 40 images, with the lowest image in brackets. PSNR over R, G and B, mean of the 40 images. SSIM and PSNR do not depend on the prefilter (checked: identical in all three runs). The conditions not shown (crop to 75 %, the resizes as is, the resize to 50 % restored, JPEG 85 and 50, and 4:4:4) are counted in the last column and listed in each run's `summary.md`.

**`c = 1`, blue**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9973 (0.991) | 52.97 | 15 / 31 / 39 | 5 / 18 / 37 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 30 / 76 / 113 |
| masked G = 12 (SSIM ≥ uniform) | 0.9982 (0.996) | 48.57 | 23 / 35 / 14 | 14 / 25 / 12 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 57 / 94 / 40 |
| masked G = 16 (same flat amplitude) | 0.9950 (0.989) | 45.30 | 34 / 40 / 40 | 28 / 40 / 40 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 96 / 122 / 120 |
| uniform A = 2 | 0.9896 (0.968) | 46.96 | 37 / 37 / 40 | 22 / 31 / 37 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 88 / 105 / 117 |
| masked G = 24 (SSIM ≥ uniform) | 0.9908 (0.984) | 42.60 | 37 / 40 / 40 | 33 / 40 / 40 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 114 / 128 / 120 |
| masked G = 32 (same flat amplitude) | 0.9813 (0.959) | 40.51 | 40 / 40 / 40 | 38 / 40 / 40 | 0 / 1 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 127 / 131 / 121 |
| uniform A = 4 | 0.9643 (0.916) | 40.97 | 40 / 40 / 40 | 37 / 39 / 40 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 116 / 119 / 121 |
| masked G = 40 (SSIM ≥ uniform) | 0.9759 (0.953) | 39.53 | 40 / 40 / 40 | 39 / 40 / 40 | 0 / 2 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 128 / 131 / 120 |
| masked G = 64 (same flat amplitude) | 0.9472 (0.898) | 37.22 | 40 / 40 / 40 | 40 / 40 / 40 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 131 / 133 / 121 |

**`c = 1`, luma**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9920 (0.973) | 48.20 | 19 / 30 / 39 | 2 / 13 / 37 | 6 / 16 / 10 | 0 / 0 / 0 | 0 / 0 / 0 | 45 / 97 / 133 |
| masked G = 12 (SSIM ≥ uniform) | 0.9940 (0.989) | 42.96 | 27 / 35 / 14 | 15 / 24 / 12 | 26 / 34 / 12 | 4 / 8 / 0 | 0 / 0 / 0 | 159 / 219 / 64 |
| masked G = 16 (same flat amplitude) | 0.9840 (0.964) | 39.89 | 37 / 40 / 40 | 28 / 40 / 40 | 33 / 34 / 13 | 9 / 9 / 0 | 0 / 0 / 0 | 221 / 247 / 148 |
| uniform A = 2 | 0.9694 (0.907) | 42.19 | 37 / 37 / 40 | 22 / 30 / 37 | 31 / 33 / 21 | 0 / 0 / 0 | 0 / 0 / 0 | 158 / 181 / 159 |
| masked G = 24 (SSIM ≥ uniform) | 0.9711 (0.948) | 37.28 | 39 / 40 / 40 | 35 / 40 / 40 | 35 / 37 / 15 | 10 / 13 / 0 | 0 / 0 / 0 | 246 / 270 / 152 |
| masked G = 32 (same flat amplitude) | 0.9428 (0.874) | 35.38 | 40 / 40 / 40 | 39 / 40 / 40 | 37 / 38 / 22 | 10 / 10 / 0 | 0 / 0 / 0 | 261 / 266 / 166 |
| uniform A = 4 | 0.8953 (0.754) | 36.20 | 40 / 40 / 40 | 37 / 39 / 40 | 40 / 40 / 34 | 2 / 2 / 0 | 0 / 0 / 0 | 224 / 228 / 190 |
| masked G = 40 (SSIM ≥ uniform) | 0.9270 (0.858) | 34.49 | 40 / 40 / 40 | 40 / 40 / 40 | 38 / 40 / 23 | 9 / 10 / 0 | 0 / 0 / 0 | 268 / 276 / 168 |
| masked G = 64 (same flat amplitude) | 0.8438 (0.704) | 32.34 | 40 / 40 / 40 | 40 / 40 / 40 | 40 / 40 / 36 | 7 / 8 / 0 | 0 / 0 / 0 | 272 / 274 / 202 |

**`c = 4`, blue**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9979 (0.989) | 52.97 | 0 / 6 / 28 | 0 / 4 / 13 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 5 / 27 | 0 / 28 / 146 |
| masked G = 12 (SSIM ≥ uniform) | 0.9986 (0.997) | 48.57 | 3 / 2 / 5 | 1 / 1 / 1 | 0 / 0 / 1 | 0 / 0 / 0 | 1 / 1 / 3 | 11 / 10 / 20 |
| masked G = 16 (same flat amplitude) | 0.9960 (0.987) | 45.30 | 7 / 21 / 35 | 1 / 6 / 15 | 1 / 1 / 1 | 0 / 0 / 0 | 4 / 15 / 33 | 31 / 92 / 188 |
| uniform A = 2 | 0.9920 (0.966) | 46.96 | 7 / 19 / 35 | 0 / 9 / 24 | 0 / 1 / 2 | 0 / 0 / 0 | 5 / 15 / 34 | 29 / 105 / 236 |
| masked G = 24 (SSIM ≥ uniform) | 0.9929 (0.982) | 42.60 | 14 / 26 / 38 | 3 / 12 / 23 | 3 / 7 / 2 | 0 / 0 / 0 | 6 / 18 / 36 | 74 / 172 / 236 |
| masked G = 32 (same flat amplitude) | 0.9857 (0.957) | 40.51 | 18 / 32 / 39 | 7 / 21 / 35 | 6 / 14 / 8 | 0 / 0 / 0 | 11 / 28 / 38 | 120 / 242 / 293 |
| uniform A = 4 | 0.9731 (0.920) | 40.97 | 21 / 31 / 40 | 11 / 20 / 32 | 4 / 13 / 23 | 0 / 0 / 0 | 12 / 27 / 39 | 117 / 232 / 331 |
| masked G = 40 (SSIM ≥ uniform) | 0.9817 (0.951) | 39.53 | 24 / 35 / 39 | 12 / 26 / 35 | 8 / 18 / 11 | 0 / 0 / 0 | 15 / 30 / 39 | 151 / 274 / 310 |
| masked G = 64 (same flat amplitude) | 0.9600 (0.904) | 37.22 | 28 / 38 / 40 | 19 / 31 / 38 | 16 / 27 / 27 | 0 / 0 / 0 | 23 / 36 / 40 | 212 / 330 / 360 |

**`c = 4`, luma**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9937 (0.969) | 48.20 | 0 / 2 / 28 | 0 / 2 / 10 | 0 / 3 / 27 | 0 / 2 / 23 | 0 / 2 / 27 | 0 / 29 / 283 |
| masked G = 12 (SSIM ≥ uniform) | 0.9953 (0.991) | 42.96 | 2 / 4 / 4 | 1 / 1 / 0 | 2 / 5 / 4 | 1 / 3 / 3 | 1 / 1 / 3 | 19 / 37 / 42 |
| masked G = 16 (same flat amplitude) | 0.9874 (0.959) | 39.89 | 6 / 13 / 33 | 1 / 3 / 12 | 5 / 13 / 33 | 5 / 12 / 29 | 2 / 7 / 30 | 55 / 130 / 338 |
| uniform A = 2 | 0.9765 (0.902) | 42.19 | 6 / 16 / 35 | 1 / 4 / 20 | 5 / 16 / 35 | 5 / 15 / 35 | 2 / 12 / 35 | 47 / 167 / 428 |
| masked G = 24 (SSIM ≥ uniform) | 0.9778 (0.943) | 37.28 | 13 / 21 / 38 | 3 / 7 / 20 | 13 / 21 / 38 | 11 / 19 / 32 | 7 / 14 / 35 | 128 / 221 / 408 |
| masked G = 32 (same flat amplitude) | 0.9563 (0.870) | 35.38 | 18 / 30 / 39 | 7 / 13 / 33 | 18 / 30 / 39 | 16 / 29 / 38 | 11 / 23 / 38 | 180 / 339 / 490 |
| uniform A = 4 | 0.9216 (0.769) | 36.20 | 20 / 29 / 40 | 6 / 15 / 30 | 20 / 29 / 40 | 20 / 29 / 40 | 11 / 23 / 39 | 209 / 331 / 500 |
| masked G = 40 (SSIM ≥ uniform) | 0.9447 (0.855) | 34.49 | 23 / 35 / 39 | 8 / 18 / 35 | 23 / 35 / 39 | 22 / 31 / 39 | 14 / 27 / 39 | 242 / 387 / 496 |
| masked G = 64 (same flat amplitude) | 0.8824 (0.724) | 32.34 | 32 / 38 / 40 | 12 / 26 / 38 | 32 / 38 / 40 | 29 / 37 / 40 | 23 / 35 / 40 | 338 / 456 / 516 |

**Reading the tables.** These statements rest on 40 images and on mean SSIM.

- Without a prefilter and with `highpass`, the masked row at "SSIM ≥ uniform" reads at least as many images as the uniform row in every shown cell and total, with two exceptions: `c = 1`, luma, no prefilter, JPEG 95 at the `A = 4` level (38 against 40); and `c = 4` with `highpass` at the `A = 1` level, where both read little (blue: 2 against 6 untransformed, 10 against 28 over all conditions; luma: 1 against 2 after the crop and after the restored resize). With `wiener` it reads fewer in most cells.
- The largest gains are under JPEG with luma: at the `A = 1` level, `c = 1`, JPEG 95 4:2:0 reads 26 / 34 against 6 / 16; at the `A = 2` level, `c = 4`, without a prefilter, 13 against 5.
- `G = 16 A` reads at least as much as the uniform `A` in every shown cell and total, on both image sets and with all three prefilters, at a lower SSIM (for example 0.9950 against 0.9973) and a lower PSNR (7.7 dB lower for blue and 8.3 dB for luma at `G = 16`, 3.8 and 3.9 dB at `G = 64`).
- **Mean SSIM hides where the cost goes.** At the `A = 1` level, blue, `c = 1`, the masked embedding raises the SSIM of smooth images and lowers that of textured ones: per kind (5 images each), gradient 0.9965 → 0.9989, space 0.9952 → 0.9985, texture 0.9988 → 0.9973, illustration 0.9982 → 0.9975 (uniform `A = 1` → masked `G = 12`). The lowest image rises (0.991 → 0.996). Whether the extra change in texture is visible is not measured.

### Unmarked trials and errors

0 false positives in 600 unmarked trials for each of the 24 configurations (2 embeddings, 3 prefilters, 2 chip sizes, 2 channels) and for each of the 4 uniform runs at `c = 2` and `c = 8`. The unmarked records of each masked run are byte for byte those of the uniform run with the same configuration (checked by comparing the lines). No wrong ID and no `unknown` result in any marked trial.

## Synthetic images (100)

Detected out of 100, without a prefilter / `highpass` / `wiener`; otherwise as for the real images.

**`c = 1`, blue**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9951 (0.994) | 52.90 | 72 / 86 / 100 | 48 / 68 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 185 / 235 / 300 |
| masked G = 12 (SSIM ≥ uniform) | 0.9995 (0.998) | 53.01 (48 unchanged) | 2 / 2 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 3 / 0 |
| masked G = 16 (same flat amplitude) | 0.9944 (0.993) | 50.36 | 87 / 100 / 100 | 57 / 88 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 222 / 281 / 300 |
| uniform A = 2 | 0.9812 (0.979) | 46.89 | 99 / 100 / 100 | 83 / 94 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 277 / 292 / 300 |
| masked G = 28 (SSIM ≥ uniform) | 0.9932 (0.991) | 49.29 | 89 / 100 / 100 | 69 / 91 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 240 / 287 / 300 |
| masked G = 32 (same flat amplitude) | 0.9795 (0.978) | 45.27 | 100 / 100 / 100 | 89 / 97 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 289 / 297 / 300 |
| uniform A = 4 | 0.9362 (0.929) | 40.87 | 100 / 100 / 100 | 98 / 100 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 298 / 300 / 300 |
| masked G = 56 (SSIM ≥ uniform) | 0.9578 (0.956) | 42.29 | 100 / 100 / 100 | 97 / 99 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 298 / 300 / 300 |
| masked G = 64 (same flat amplitude) | 0.9339 (0.929) | 40.26 | 100 / 100 / 100 | 99 / 100 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 301 / 300 |

**`c = 1`, luma**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9852 (0.983) | 48.13 | 93 / 95 / 100 | 73 / 83 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 254 / 270 / 300 |
| masked G = 12 (SSIM ≥ uniform) | 0.9985 (0.993) | 50.14 (50 unchanged) | 2 / 4 / 0 | 0 / 0 / 0 | 0 / 1 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 6 / 0 |
| masked G = 16 (same flat amplitude) | 0.9831 (0.976) | 46.37 | 100 / 100 / 100 | 83 / 96 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 279 / 294 / 300 |
| uniform A = 2 | 0.9435 (0.937) | 42.11 | 100 / 100 / 100 | 96 / 99 / 100 | 8 / 9 / 6 | 0 / 0 / 0 | 0 / 0 / 0 | 311 / 317 / 312 |
| masked G = 28 (SSIM ≥ uniform) | 0.9799 (0.969) | 45.20 | 100 / 100 / 100 | 93 / 98 / 100 | 7 / 9 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 305 / 315 / 300 |
| masked G = 32 (same flat amplitude) | 0.9384 (0.929) | 40.86 | 100 / 100 / 100 | 100 / 100 / 100 | 17 / 17 / 7 | 0 / 0 / 0 | 0 / 0 / 0 | 334 / 334 / 314 |
| uniform A = 4 | 0.8083 (0.787) | 36.10 | 100 / 100 / 100 | 100 / 100 / 100 | 44 / 45 / 45 | 0 / 0 / 0 | 0 / 0 / 0 | 389 / 390 / 390 |
| masked G = 56 (SSIM ≥ uniform) | 0.8740 (0.867) | 37.68 | 100 / 100 / 100 | 100 / 100 / 100 | 31 / 31 / 23 | 0 / 0 / 0 | 0 / 0 / 0 | 362 / 362 / 346 |
| masked G = 64 (same flat amplitude) | 0.8018 (0.787) | 35.58 | 100 / 100 / 100 | 100 / 100 / 100 | 53 / 53 / 45 | 0 / 0 / 0 | 0 / 0 / 0 | 406 / 406 / 390 |

**`c = 4`, blue**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9967 (0.996) | 52.90 | 28 / 55 / 100 | 18 / 49 / 99 | 0 / 0 / 0 | 0 / 0 / 0 | 22 / 52 / 100 | 142 / 337 / 646 |
| masked G = 12 (SSIM ≥ uniform) | 0.9996 (0.998) | 53.01 (48 unchanged) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| masked G = 16 (same flat amplitude) | 0.9961 (0.994) | 50.36 | 30 / 58 / 100 | 18 / 49 / 99 | 0 / 0 / 0 | 0 / 0 / 0 | 23 / 53 / 100 | 146 / 347 / 646 |
| uniform A = 2 | 0.9871 (0.984) | 46.89 | 52 / 72 / 100 | 33 / 56 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 40 / 67 / 100 | 285 / 472 / 731 |
| masked G = 28 (SSIM ≥ uniform) | 0.9952 (0.993) | 49.29 | 33 / 66 / 100 | 18 / 52 / 99 | 0 / 0 / 0 | 0 / 0 / 0 | 24 / 56 / 100 | 157 / 376 / 646 |
| masked G = 32 (same flat amplitude) | 0.9858 (0.983) | 45.28 | 56 / 76 / 100 | 33 / 57 / 100 | 0 / 0 / 0 | 0 / 0 / 0 | 44 / 69 / 100 | 310 / 502 / 731 |
| uniform A = 4 | 0.9551 (0.945) | 40.87 | 72 / 86 / 100 | 48 / 71 / 100 | 27 / 43 / 54 | 0 / 0 / 0 | 64 / 77 / 100 | 530 / 678 / 867 |
| masked G = 56 (SSIM ≥ uniform) | 0.9705 (0.966) | 42.29 | 67 / 82 / 100 | 44 / 68 / 100 | 5 / 16 / 10 | 0 / 0 / 0 | 55 / 75 / 100 | 452 / 620 / 809 |
| masked G = 64 (same flat amplitude) | 0.9533 (0.945) | 40.27 | 78 / 92 / 100 | 52 / 75 / 100 | 31 / 47 / 56 | 0 / 0 / 0 | 65 / 78 / 100 | 565 / 717 / 869 |

**`c = 4`, luma**

| Setting | SSIM mean (min) | PSNR dB | No transformation | Crop 50 % | JPEG 95 4:2:0 | JPEG 75 4:2:0 | Resize 75 %, restored | All 15 conditions |
|---|---|---|---|---|---|---|---|---|
| uniform A = 1 | 0.9899 (0.988) | 48.13 | 41 / 62 / 100 | 28 / 54 / 100 | 38 / 62 / 100 | 31 / 55 / 100 | 37 / 57 / 100 | 401 / 663 / 1126 |
| masked G = 12 (SSIM ≥ uniform) | 0.9988 (0.994) | 50.14 (50 unchanged) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| masked G = 16 (same flat amplitude) | 0.9882 (0.982) | 46.37 | 45 / 65 / 100 | 28 / 54 / 100 | 44 / 64 / 100 | 31 / 58 / 100 | 39 / 60 / 100 | 430 / 686 / 1128 |
| uniform A = 2 | 0.9613 (0.952) | 42.11 | 65 / 82 / 100 | 48 / 67 / 100 | 66 / 82 / 100 | 58 / 74 / 100 | 58 / 73 / 100 | 751 / 975 / 1291 |
| masked G = 28 (SSIM ≥ uniform) | 0.9858 (0.976) | 45.20 | 48 / 70 / 100 | 28 / 56 / 100 | 46 / 69 / 100 | 36 / 64 / 100 | 42 / 64 / 100 | 468 / 743 / 1130 |
| masked G = 32 (same flat amplitude) | 0.9572 (0.948) | 40.86 | 71 / 86 / 100 | 50 / 69 / 100 | 72 / 83 / 100 | 61 / 82 / 100 | 63 / 80 / 100 | 808 / 1027 / 1291 |
| uniform A = 4 | 0.8648 (0.834) | 36.10 | 94 / 99 / 100 | 73 / 90 / 100 | 95 / 99 / 100 | 91 / 96 / 100 | 80 / 90 / 100 | 1125 / 1210 / 1299 |
| masked G = 56 (SSIM ≥ uniform) | 0.9118 (0.899) | 37.68 | 90 / 96 / 100 | 64 / 83 / 100 | 91 / 96 / 100 | 85 / 94 / 100 | 72 / 85 / 100 | 1060 / 1175 / 1299 |
| masked G = 64 (same flat amplitude) | 0.8596 (0.834) | 35.58 | 98 / 99 / 100 | 77 / 91 / 100 | 98 / 99 / 100 | 95 / 98 / 100 | 85 / 92 / 100 | 1172 / 1234 / 1299 |

On these images the masked SSIM steps are coarse: the flat amplitude `⌊G / 16⌋` dominates SSIM, and the masked setting just above each uniform SSIM has a lower flat amplitude, so it reads less. Since flat areas get whole levels only, no masked setting has an SSIM between those of `G = 12` and `G = 16`.

### Unmarked trials and errors

0 false positives in 1,500 unmarked trials for each of the 24 configurations and the 4 uniform runs at `c = 2` and `c = 8`; the unmarked records of each masked run equal those of the uniform run. Wrong IDs:

| Run | Uniform | Masked |
|---|---|---|
| `c = 4` blue, no prefilter, `highpass`, `wiener` | image 85, `A = 4`, JPEG 50 4:4:4 (one per run) | image 85, `G = 64`, JPEG 50 4:4:4, same decoded ID (one per run) |
| `c = 4` luma, no prefilter | image 89, `A = 1`, JPEG 50 with 4:2:0 and 4:4:4 (2) | image 89, `G = 16, 20, 24, 28` (flat amplitude 1), the same two conditions, same decoded ID (8) |

These are the wrong IDs of `2026-11-30-detector-prefilter.md`. `unknown` results occur only after JPEG 50 or 75 on flat images, as before.

## SSIM of the existing configurations

Uniform embedding, no prefilter (SSIM does not depend on it). Mean over the image set at `A = 1 / 2 / 4`, and in brackets the lowest image at `A = 4`.

| Set | Channel | c=1 | c=2 | c=4 | c=8 |
|---|---|---|---|---|---|
| real (40) | blue | 0.9973 / 0.9896 / 0.9643 (0.916) | 0.9974 / 0.9903 / 0.9667 (0.917) | 0.9979 / 0.9920 / 0.9731 (0.920) | 0.9984 / 0.9941 / 0.9809 (0.920) |
| real (40) | luma | 0.9920 / 0.9694 / 0.8953 (0.754) | 0.9924 / 0.9714 / 0.9026 (0.759) | 0.9937 / 0.9765 / 0.9216 (0.769) | 0.9951 / 0.9827 / 0.9452 (0.771) |
| synthetic (100) | blue | 0.9951 / 0.9812 / 0.9362 (0.929) | 0.9955 / 0.9829 / 0.9412 (0.932) | 0.9967 / 0.9871 / 0.9551 (0.945) | 0.9980 / 0.9924 / 0.9731 (0.966) |
| synthetic (100) | luma | 0.9852 / 0.9435 / 0.8083 (0.787) | 0.9865 / 0.9485 / 0.8233 (0.796) | 0.9899 / 0.9613 / 0.8648 (0.834) | 0.9940 / 0.9770 / 0.9189 (0.891) |

SSIM rates larger chips as less visible at the same amplitude. `2026-11-30-detector-prefilter.md` expected the opposite from contrast sensitivity, since a `c = 4` pattern has its energy at a lower spatial frequency, where the eye is more sensitive. SSIM has no model of contrast sensitivity, and a likely reason for the trend (not checked) is that inside its `11 × 11` window a larger chip is closer to a constant offset, which SSIM's luminance term barely counts. So this table does not settle the visual cost of larger chips either.

## GPU embedding

`crates/rakkan-embed/shaders/embed_masked.wesl` (SHA-256 `5908738c…b827`) against `rakkan_embed::embed_masked`, with `bash crates/rakkan-embed/run.sh`, on the driver and versions of `2026-11-30-gpu-embedding-lavapipe.md` (Mesa lavapipe 25.2.8, LLVM 20.1.2, wgpu 30.0.2, wesl 0.6.0).

- **Image set** (`masked_cases` in `crates/rakkan-embed/src/bin/rakkan-gpu.rs`): every combination of the sizes 1×1, 7×5, 13×17, 64×64 and 257×129; the contents `random`, `zero`, `full`, `edges` and `patches` (noise around 128 whose spread changes every 97 bytes from ±128 to ±1, so the window variance varies); 3 or 4 bytes per pixel; chip sizes 1, 3 and 8; both channels; and 8 settings of (gain, knee, largest amplitude): (0, 29, 8), (12, 29, 8), (16, 29, 8), (40, 29, 8), (255, 29, 8), (16, 1, 255), (255, 255, 255), (200, 7, 0). Plus 512 × 512 `patches` with 3 or 4 bytes per pixel, chip sizes 1 and 4, both channels and gains 16, 24 and 40 (knee 29, at most 8). Seeds and IDs rotate as in the uniform set.
- **Result**: 2,424 cases, 85,030,176 bytes, of which the CPU changed 32,399,180; 0 mismatched. FNV-1a 64 of the inputs `e37bc2d51787f429`, of the CPU and of the GPU outputs `563f019a0f14235d`. Two runs gave the same hashes.
- **The uniform shader is unchanged**: `embed.wesl` SHA-256 `cdc35a81…9360`, the same 2,460 cases, 0 mismatched, the same hashes as in `2026-11-30-gpu-embedding-lavapipe.md` (`1694aaabfed09321` in, `4ecbd169fe0a5f3a` out).
- **Negative controls**, each a copy of the shaders with one place broken, which `run.sh` requires to fail: the window radius 3 changed to 2 with the divisor kept at 49 (941 cases and 18,364,551 bytes mismatched), and the amplitude rule changed to exclude its boundary `256 k² V0 = G² (v + V0)` (514 cases and 2,294,009 bytes mismatched). The two earlier controls still fail with the same counts as before.
- Nothing is left unmatched on purpose: the masked embedding has no floating-point step, and the shader reads the window from a separate read-only copy of the original, so it does not depend on the order in which invocations write.

## Claims

| Claim | Status | Scope |
|---|---|---|
| `masked_amplitude` equals `min(max, isqrt(⌊G² (v + V0) / (256 V0)⌋))` | tested | every `v` from 0 to 16,256, 10 gains, 3 knees, 4 caps (test `masked_amplitude_is_the_capped_floor_of_the_root`) |
| `local_variance` equals the floored window variance with clamped edges | tested | 5 sizes, 4 contents, every pixel, against a two-pass `i64` formula |
| The shader's output equals `embed_masked` on every byte of the image set above | tested | lavapipe only, with the versions above |
| The products in the amplitude rule do not overflow `u32` | argued (bounds in the doc comment and spec, section 13); not proven | `V0 ≤ 255`, `G ≤ 255`, `v ≤ 16,256` |
| The masked embedding reads more than the uniform one at equal mean SSIM | measured on these sets; holds on real images without a prefilter and with `highpass`, does not hold with `wiener` or on the synthetic images | 40 real and 100 synthetic images, `c = 1` and `c = 4`, one knee, cap and window |
| SSIM as implemented equals the published definition | tested against a direct window sum and two closed forms; not compared with another implementation | |
| The masked embedding is less visible than the uniform one at the same read rate | unknown | no viewing test; SSIM is the quantity the rule is tuned to |

## What this run does not show

- That the masked embedding looks better to people. Only SSIM and PSNR were measured, they disagree, and the rule is tuned to SSIM. Mean SSIM also moves cost from smooth to textured images.
- Other masking rules: luminance masking, a different knee, cap or window, masking on the chip block instead of the pixel, or a fractional amplitude that would give finer SSIM steps.
- A detector that knows about masking. The detector is unchanged and gives every pixel the weight its prefilter gives; a detector weighting textured areas up (the opposite of `wiener`) was not tried.
- The scale search with the masked embedding, so resizes without restoration are not covered.
- 100 images or more, a random sample of wallpapers, or full-resolution originals (the same limits as `2026-11-30-real-images.md`).
- That the `f64` SSIM values are identical on other platforms, or the GPU result on drivers other than lavapipe.
