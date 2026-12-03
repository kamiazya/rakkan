# Working on rakkan

Code pull requests are not accepted for now; see [CONTRIBUTING.md](../../CONTRIBUTING.md). This page is for anyone who wants to check what the documents claim: run the tests, compare the GPU shader with the CPU, or repeat a measurement.

CI uses the Rust version named by `RUST_TOOLCHAIN` in `.github/workflows/ci.yml`. Every command uses `--locked`, so `Cargo.lock` decides the dependencies.

## Tests

```sh
cargo test --workspace --locked
```

This includes the doctests: the example in the root README and every complete Rust example under `docs/`, which `crates/rakkan-embed/src/lib.rs` includes. Fragments of a longer example are marked `ignore`.

## The GPU embedding

The WESL compute shaders of `rakkan-embed` (feature `gpu`) are compared byte for byte with the CPU embedding on Mesa lavapipe, a Vulkan driver that runs on the CPU:

```sh
bash crates/rakkan-embed/run.sh
```

It needs the Vulkan loader and lavapipe (on Debian and Ubuntu, `apt-get install mesa-vulkan-drivers libvulkan1`). The script also runs negative controls, copies of the shaders with one place broken, which must fail.

## The evaluation harness

`rakkan-eval` embeds into a set of images, applies conditions such as crops, JPEG, resizes and rotations, and detects, with unmarked trials alongside:

```sh
cargo build --release --locked -p rakkan-eval
./target/release/rakkan-eval --synthetic 100 --out runs/synthetic-default
```

`--synthetic N` generates images, `--images DIR` reads PNG files, and `--level L|M|H` picks a level (the default is `L`). The real images of the reports are fetched by `datasets/wallpaper-pd-cc0/fetch.sh` ([its README](../../datasets/wallpaper-pd-cc0/README.md)). A run writes `summary.md`, `trials.jsonl` and `images.jsonl`; their SHA-256 digests are what a report records, so a rerun can be compared with it byte for byte. CI does this for the default on 100 synthetic images, against `crates/rakkan-eval/default-output.sha256`; when a change is meant to alter the default's output, update that file and `docs/reference/formats.md` in the same change.

## Results

Each measurement is a report in [results](results/README.md), with the commands, versions and digests that reproduce it, and the way to add one.
