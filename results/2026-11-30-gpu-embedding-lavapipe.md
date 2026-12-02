# GPU embedding against the CPU reference, on lavapipe (2026-11-30)

> **Note (2026-12-01): the default changed to level `L`** (section 16 of `docs/poc-algorithm.md`). The runs, numbers and digests of the default below were made with the earlier default, the plain packet without a prefilter at amplitudes 1, 2 and 4. The current `rakkan-eval` reproduces them with `--legacy` added to each command line without `--level`; lines with `--level` reproduce as they are. `rakkan-gpu` now compares the default packet code (parity) first, then the default level against `rakkan_embed::embed`, the masked embedding, and last the plain packet code against `embed_with`; the hashes of each set are unchanged.

**Question.** Does the embedding shader `crates/rakkan-gpu/shaders/embed.wesl`, run with wgpu, give the same bytes as `rakkan::embed_with` on the CPU for the same image, ID, seed, amplitude, chip size and channel?

## Result in short

- **On the tested driver and image set, every output byte is equal.** 2,460 cases, 107,648,240 bytes, of which the CPU embedding changed 48,532,088; 0 mismatched bytes. The FNV-1a 64 hash of all GPU outputs equals that of all CPU outputs (`4ecbd169fe0a5f3a`).
- **The comparison detects a broken shader.** Two copies of the shader, each with one place changed, both fail: the clamp's upper bound 255 changed to 254 (1,667 cases and 8,221,590 bytes mismatched), and chips 32 to 63 read from `G0` instead of `G1` (1,076 cases and 14,249,668 bytes mismatched).

## What is compared

The shader imports the chip words and the CRC from the WESL package `evident_kernels` and computes, per pixel byte, the position, the sign and the clamped sum by hand (the split is in `PROVENANCE.md`, section "GPU embedding"). The program `crates/rakkan-gpu/src/main.rs` links it with `wesl` 0.6.0, runs it with wgpu 30.0.2 on the Vulkan backend, and compares the result with `rakkan::embed_with` byte by byte.

Both channels are in scope. The embedding has no floating-point step: with `blue` it adds the integer `A · s_k` to B, with `luma` it adds the same integer to R, G and B, each clamped to `[0, 255]` (`docs/poc-algorithm.md`, sections 5 and 10). The integer BT.601 luma and all floating-point arithmetic are in the detector, which is not ported to the GPU and not covered here.

## Image set

Fixed in `cases()` of `crates/rakkan-gpu/src/main.rs`; the program builds it, nothing is read from disk.

- Small images: every combination of the sizes 1×1, 7×5, 8×8, 13×17, 64×64 and 257×129; the contents `random` (bytes from xorshift32), `zero` (all 0), `full` (all 255) and `edges` (bytes in 0–3 or 252–255, where the clamp acts); 3 or 4 bytes per pixel; chip sizes 1, 2, 3, 4 and 8; channels `blue` and `luma`; amplitudes 0, 1, 2, 4 and 255. 2,400 cases.
- Large images: 512×512, `random` content, every combination of 3 or 4 bytes per pixel, the five chip sizes, both channels and amplitudes 1, 2 and 4. 60 cases.
- Seeds and IDs: case `i` takes seed `i mod 8` of `0xd5976a94` (the PoC seed), `1`, `0xffffffff`, `0x80000000`, `0xb66351fb`, `0x12345678`, `0xdeadbeef`, `42`, and ID `(i div 8) mod 8` of `0`, `1`, `0x12345678`, `0xffffffff`, `0x80000000`, `0x0000ffff`, `0xcafef00d`, `0x20261130`. Every seed meets every ID.

These are synthetic test images, not photographs; byte equality does not depend on image statistics, but only these inputs were run.

## Run

- Command (from this directory): `bash crates/rakkan-gpu/run.sh`. It makes lavapipe the only Vulkan driver, builds with `--locked`, runs the comparison, then the two negative controls, and exits nonzero if the comparison fails or a negative control does not fail. Wall time of the comparison: about 2.5 s.
- Driver: Mesa lavapipe, package `mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5, Vulkan loader `libvulkan1` 1.3.275.0-1build1. Adapter: "llvmpipe (LLVM 20.1.2, 256 bits)", device type CPU, driver info "Mesa 25.2.8-0ubuntu0.24.04.5 (LLVM 20.1.2)", vendor 0x10005.
- Environment: Ubuntu 24.04.5 LTS, Linux 6.18 x86_64, 4 × Intel Xeon @ 2.10 GHz, rustc 1.97.1 (8bab26f4f 2026-07-14). `Cargo.lock` SHA-256 `dab8a6e50917823446a9efe0aca9fb6fd549dff8a0e2fced0b8d35209bb04fae`; `embed.wesl` SHA-256 `cdc35a8138b40f2252e1f7d71faf670f969d806985a3d3b183610c3055ef9360`.
- Evident: `evident-kernels` at takakazu commit `3fc9c13f793d9f98f4492298835d6b323da1311c`, as in `PROVENANCE.md`.
- Input hash (FNV-1a 64 of all input bytes): `1694aaabfed09321`. Two runs gave the same output hashes.
- Adding the crate leaves the rest unchanged: the 30 existing tests pass, and `rakkan-eval --synthetic 100` gives `summary.md` SHA-256 `537bbcea…31ba` and `trials.jsonl` `439e0b9a…8b48`, as before.

## Claims

| Claim | Status | Scope |
|---|---|---|
| The shader's output equals `rakkan::embed_with` on every byte of the image set above | tested | lavapipe only, with the versions above |
| The comparison fails when the clamp bound or the chip lookup of the shader is broken | tested | the two negative controls of `run.sh`, same driver |
| Equality on other images, sizes, seeds, IDs or parameters | unknown | not run; in particular images whose byte count is 2^31 or more are rejected by the program |
| Equality on other drivers, on GPU hardware, or with other wgpu or wesl versions | unknown | not run |
| The imported functions compute their Lean references | proven for the WGSL ASTs under Evident's semantics (`ChipWord.chipWordWgsl_eval`, `ChipWord.state32Wgsl_eval`, `Crc16.crcWgsl_eval`; two of them trust `bv_decide`), not for a driver | see `PROVENANCE.md` |
