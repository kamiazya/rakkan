# Working on rakkan

Code pull requests are not accepted for now; see [CONTRIBUTING.md](../../CONTRIBUTING.md). This page is for anyone who wants to check what the documents claim: run the tests, compare the GPU shader with the CPU, or repeat a measurement. To check the calculations with your own code or with Lean, see [check the calculations yourself](../how-to-guides/check-the-calculations.md).

CI uses the Rust version named by `RUST_TOOLCHAIN` in `.github/workflows/ci.yml`. Every command uses `--locked`, so `Cargo.lock` decides the dependencies.

## Tests

```sh
cargo test --workspace --locked
```

This includes the doctests: the example in the root README and every complete Rust example under `docs/`, which `crates/rakkan-embed/src/lib.rs` includes. Fragments of a longer example are marked `ignore`.

CI also runs Clippy on each crate alone, without features and with each feature alone (`cargo hack clippy --workspace --each-feature --locked -- -D warnings`), as a crate that depends on it builds it. On a pull request it compares the crates with the base (`.github/scripts/compat.py`): a removed crate, feature or default feature, or a crate made `publish = false`, fails the check unless `public-crates.txt` has a `removed` line that says why. The api-diff report (not required) lists the public items that the base has without features and the head lacks: an item moved behind a new feature is one of them.

## The GPU embedding

The WESL compute shaders of `rakkan-embed` (feature `gpu`) are compared byte for byte with the CPU embedding on Mesa lavapipe, a Vulkan driver that runs on the CPU:

```sh
bash crates/rakkan-embed/run.sh
```

The script also compares the generated CRC with a CRC written from its definition, value by value. It needs the Vulkan loader and lavapipe (on Debian and Ubuntu, `apt-get install mesa-vulkan-drivers libvulkan1`). It runs negative controls too, copies of the shaders with one place broken, which must fail.

## The evaluation harness

`rakkan-eval` embeds into a set of images, applies conditions such as crops, JPEG, resizes and rotations, and detects, with unmarked trials alongside:

```sh
cargo build --release --locked -p rakkan-eval
./target/release/rakkan-eval --synthetic 100 --out runs/synthetic-default
```

`--synthetic N` generates images, `--images DIR` reads PNG files, and `--level L|M|H` picks a level (the default is `L`). The real images of the reports are fetched by `datasets/wallpaper-pd-cc0/fetch.sh` ([its README](../../datasets/wallpaper-pd-cc0/README.md)). A run writes `summary.md`, `trials.jsonl` and `images.jsonl`; their SHA-256 digests are what a report records, so a rerun can be compared with it byte for byte. CI does this for the default on 100 synthetic images, against `crates/rakkan-eval/default-output.sha256`; when a change is meant to alter the default's output, update that file and `docs/reference/formats.md` in the same change.

To see what a change does to the evaluation, `crates/rakkan-eval/eval-diff.sh` builds an earlier commit next to the working tree, runs `rakkan-eval` with the same arguments on both, and prints the digests of the three files side by side, with the trials whose verdict changed (that part needs `jq`):

```sh
bash crates/rakkan-eval/eval-diff.sh HEAD~1 -- --synthetic 100 --level M
```

The crate also has research binaries that read no image or that study variants outside the levels: `rakkan-seeds` and `rakkan-separation` (format seeds and their family), `rakkan-phases` (second passes and risky IDs at phases off the embedding), `rakkan-tiles` (tiles of other shapes) and `rakkan-words` (the words level `M` reads at each phase of an unmarked image). Each one's usage is at the top of its source in `crates/rakkan-eval/src/bin/`, and the report it was written for names the commands.

## Results

Each measurement is a report in [results](results/README.md), with the commands, versions and digests that reproduce it, and the way to add one. The conclusions of the reports are catalogued in [findings](findings.md), with their status and whether they are adopted.
