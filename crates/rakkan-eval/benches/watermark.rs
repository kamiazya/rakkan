//! Benchmarks run on every pull request: the embedding at a tile and at a phone-wallpaper
//! capture, and the detection at the tile size. The detection at the capture size is the
//! `watermark_full` target, which takes about 25 s of wall time per pass and runs on a
//! schedule.
//!
//! Run locally with `cargo bench -p rakkan-eval --bench watermark` (wall time, divan), or with
//! `cargo codspeed build -p rakkan-eval --bench watermark && cargo codspeed run` (CodSpeed).
//!
//! Every input is made before the timed call and is the same on every run (see `common`).
//! Each detection's answer is checked once before it is timed, so a benchmark that stopped
//! finding the mark (and might return early) fails instead of getting faster. Each timed call
//! returns its result, so the optimizer cannot drop the work.

mod common;

use common::*;
use divan::{black_box, Bencher};
use rakkan_detect::{detect_any_level, LevelDetector};
use rakkan_embed::embed_level;
use rakkan_format::{Key, Level};

#[cfg(not(codspeed))]
#[global_allocator]
static ALLOC: divan::AllocProfiler = divan::AllocProfiler::system();

fn main() {
    divan::main();
}

const TILE: (usize, usize) = SIZES[0];

/// `S` indexes `SIZES`: 0 is a 512 × 512 tile, 1 a 1080 × 2400 capture.
#[divan::bench(args = [Level::L, Level::M, Level::H], consts = [0, 1])]
fn embed<const S: usize>(bencher: Bencher, level: Level) {
    let (w, h) = SIZES[S];
    let key = Key::poc();
    let base = picture(w, h);
    bencher.with_inputs(|| base.clone()).bench_local_refs(|px| {
        embed_level(&key, black_box(ID), level, px, w, h, RGBA);
        black_box(px);
    });
}

#[divan::bench(args = [Level::L, Level::M, Level::H])]
fn detect_known_level(bencher: Bencher, level: Level) {
    let (w, h) = TILE;
    let key = Key::poc();
    let px = marked(level, w, h);
    let det = LevelDetector::new(level);
    assert_eq!(found(&det.detect(&key, &px, w, h, RGBA).0), Some(ID));
    bencher.bench_local(|| det.detect(&key, black_box(&px), w, h, RGBA));
}

/// The level is not known: every level's search is pooled.
#[divan::bench]
fn detect_unknown_level(bencher: Bencher) {
    let (w, h) = TILE;
    let key = Key::poc();
    let px = marked(Level::M, w, h);
    assert_eq!(found(&detect_any_level(&key, &px, w, h, RGBA).0), Some(ID));
    bencher.bench_local(|| detect_any_level(&key, black_box(&px), w, h, RGBA));
}

/// An unmarked picture: the whole search runs and must find nothing.
#[divan::bench(args = [Level::L, Level::M, Level::H])]
fn detect_unmarked(bencher: Bencher, level: Level) {
    let (w, h) = TILE;
    let key = Key::poc();
    let px = picture(w, h);
    let det = LevelDetector::new(level);
    assert_eq!(found(&det.detect(&key, &px, w, h, RGBA).0), None);
    bencher.bench_local(|| det.detect(&key, black_box(&px), w, h, RGBA));
}

/// After JPEG at quality 85 with 4:2:0 chroma (the levels meant to survive it).
#[divan::bench(args = [Level::M, Level::H])]
fn detect_after_jpeg(bencher: Bencher, level: Level) {
    let (w, h) = TILE;
    let key = Key::poc();
    let px = jpeg85(&marked(level, w, h), w, h);
    let det = LevelDetector::new(level);
    assert_eq!(found(&det.detect(&key, &px, w, h, RGBA).0), Some(ID));
    bencher.bench_local(|| det.detect(&key, black_box(&px), w, h, RGBA));
}
