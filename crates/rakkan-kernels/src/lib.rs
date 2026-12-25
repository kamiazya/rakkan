//! The kernels of the rakkan watermark, generated from the Lean models in `lean/` for Rust and
//! WGSL. This file is written by hand. The generated files are listed in
//! `lean/evident-kernels.sha256` and the hand-written ones in `hand-written.txt`; see
//! `PROVENANCE.md` at the repository root.
//!
//! This crate is the shared computation base of the other rakkan crates, not a supported public
//! API. Its items are `pub` so that those crates, the shaders and the tools of this workspace can
//! use them; that accessibility promises no stability to users outside the workspace, and any item
//! may change or move in any release. The API that rakkan offers is that of `rakkan-format`,
//! `rakkan-embed` and `rakkan-detect` (still a research preview; see `README.md`). Some generated
//! items have no caller outside this crate's own tests and shaders today (for example
//! `xorshift32_next`, `random::xorshift32::host::gpu_seed_buffer` and `tile_pattern_word`); they
//! are kept as generated, not removed, renamed or made private, until the generated items can be
//! chosen from what the other crates use.
//!
//! Rust: one module per model: `random::xorshift32` (with `random::xorshift32::host`),
//! `random::chip_word`, `image::tile_pattern` and `checksum::crc16_ccitt_false`.
//!
//! WESL, with the feature `shaders` (off by default; it needs Rust 1.97.1 or later): the same
//! models as the WESL package `rakkan_kernels`, one module per model
//! (`src/shaders/<domain>/<model>.wesl`). Add `shaders::PACKAGE` to the `wesl` compiler and
//! import single items, as in `import rakkan_kernels::random::xorshift32::xorshift32_step;`.
//!
//! `shaders::PACKAGE` has the type `StaticPackage` of wesl-core 0.1.0, on which wesl 0.6
//! depends, so a consumer needs `wesl` 0.6 (tested with 0.6.0). A wesl version that depends
//! on another wesl-core does not accept it.
//!
//! Tests (`cargo test`): for each model, `src/<domain>/<model>/tests.rs` compares the Rust
//! functions with `vectors.txt`, test vectors printed by the model's Lean generator from its
//! reference, and links an entry that imports every public function of the WESL module with
//! `wesl` and validates the linked WGSL with `naga`. The vectors are finite samples of the
//! inputs. The WESL functions are not run here; the GPU embedding of `rakkan-embed`
//! (`crates/rakkan-embed/run.sh`, CI job `gpu`) runs the ones it imports.

pub mod random;

pub mod image;

pub mod checksum;

#[cfg(feature = "shaders")]
wesl_core::wesl_pkg!(
    /// The WESL package `rakkan_kernels`, built from `src/shaders` by the build script.
    pub shaders,
    "rakkan_kernels.rs"
);

#[cfg(test)]
mod test_support;

#[cfg(test)]
#[path = "random/xorshift32/tests.rs"]
mod random_xorshift32_tests;

#[cfg(test)]
#[path = "random/chip_word/tests.rs"]
mod random_chip_word_tests;

#[cfg(test)]
#[path = "image/tile_pattern/tests.rs"]
mod image_tile_pattern_tests;

#[cfg(test)]
#[path = "checksum/crc16_ccitt_false/tests.rs"]
mod checksum_crc16_ccitt_false_tests;
