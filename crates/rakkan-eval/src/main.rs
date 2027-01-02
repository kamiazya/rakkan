//! Evaluation harness for the rakkan PoC (docs/reference/specification.md, section 8).
//!
//! For every image it embeds one ID at each amplitude, applies each transformation to the
//! marked and the unmarked image, runs detection with the key of `rakkan-poc`, and writes
//! one JSON line per trial plus a Markdown summary.

use core::num::NonZeroU32;
use image::imageops::{self, FilterType};
use image::{ImageFormat, RgbImage};
use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};
#[cfg(test)]
use rakkan_detect::blue_plane;
use rakkan_detect::internals::{
    self, detect_any_level_with_maps, detect_coded, detect_prefiltered, detect_scaled_with,
    detect_synced, smoothness, Decoder, Estimate, Prefilter, Sync, Whiten,
};
use rakkan_detect::{any_level_detectors, Decision, Detection, LevelDetector, Passing};
#[cfg(test)]
use rakkan_detect::{
    detect_any_level, detect_with,
    internals::{detect_level_with_maps, detect_scaled},
};
#[cfg(test)]
use rakkan_embed::embed_with;
use rakkan_embed::internals::{
    embed_amplitudes, embed_channels, embed_coded, texture_amplitudes, Masking,
};
use rakkan_format::internals::{chip_words, chips, marked_channels, packet_coded};
use rakkan_format::{Channel, Code, Key, Level, Pattern};
use rakkan_kernels::random::xorshift32::xorshift32_step;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

// PSNR and SSIM, shared with the research tool `rakkan-tiles`.
mod quality;
#[cfg(test)]
use quality::{gaussian11, ssim_channel};
use quality::{psnr, ssim};

/// The amplitudes of `--legacy` (the plain packet of spec sections 3 to 6).
const LEGACY_AMPLITUDES: [u8; 3] = [1, 2, 4];
/// Texture masking of `--masking texture`: knee `V0 = 29`, about `C2 / 2` of SSIM
/// (`(0.03 · 255)² / 2`), and amplitudes up to 8 levels.
const TEXTURE_MASKING: Masking = Masking { knee: 29, max: 8 };
const RESIZE_FILTER: FilterType = FilterType::Triangle;
const RESIZE_FILTER_NAME: &str = "image 0.25 imageops::resize, FilterType::Triangle (linear)";
/// The resampling filter of `--fit`, the one `rakkan-prepare` uses for the real images.
const FIT_FILTER: FilterType = FilterType::Lanczos3;
const JPEG_ENCODER: &str = "jpeg-encoder 0.7.1 (baseline, default tables, std only, no SIMD)";
const JPEG_DECODER: &str = "image 0.25 (zune-jpeg)";
const DEFAULT_EVAL_SEED: u32 = 0x2026_1130;
const DEFAULT_IMAGE_SEED: u32 = 0x0005_EED5;
/// The scale search covers downscales to this factor (the first candidate at or below it).
const MIN_SCALE: f64 = 0.5;

const USAGE: &str = "\
usage: rakkan-eval (--synthetic COUNT [--size PX] [--image-seed HEX] | --periodic COUNT [--size PX]
                    [--image-seed HEX] | --images DIR)
                   --out DIR [--eval-seed HEX | --ids FILE] [--threads N] [--chip C] [--channel blue|luma]
                   [--scale-search STEP] [--prefilter none|highpass|wiener]
                   [--amplitudes LIST] [--masking texture] [--ssim] [--equal ssim|zmin]
                   [--code plain|parity] [--correct T] [--geometric] [--sync K]
                   [--level L|M|H [--any-level] | --legacy] [--flips] [--p-value] [--drop-smooth T] [--fit WxH]
                   [--sync-windows N] [--perspective] [--downscales] [--scale-fallback STEP]
                   [--scale-window PX] [--sync-scales MIN,MAX] [--sync-dense]
                   [--sync-harmonic] [--sync-vote] [--sync-reread] [--embed-seed HEX] [--detect-seed HEX]
                   [--rotscale] [--embed-channel blue|luma] [--colour-shifts] [--write-sources]
                   [--shifts] [--chip-grid] [--fixed-px P]

Without options, the embedding and the detection are those of level L (the default): a run with none of the flags --level stands for is the same as --level L, and
each of those flags that is not given takes the value of level L. --legacy selects the
plain packet of spec sections 3 to 6 instead.

  --synthetic COUNT  generate COUNT procedural images (gradients, smooth noise, shapes, mixed)
  --size PX          side of the synthetic images (default 512, or the longer side of --fit)
  --image-seed HEX   seed of the synthetic images (default 5eed5)
  --periodic COUNT   generate COUNT periodic textures instead (stripes, checks and plain weaves,
                     periods 8 to 64 pixels, many near 32, turned by up to 20 degrees)
  --images DIR       use the *.png files of DIR, in file-name order, instead
  --out DIR          where trials.jsonl, images.jsonl and summary.md are written
  --write-sources    only write the source images (unmarked) to --out as NNN-KIND.png and
                     exit, for research tools that read a directory (rakkan-tiles)
  --eval-seed HEX    xorshift32 seed of the embedded IDs (default 20261130)
  --ids FILE         embed the IDs of FILE instead, one decimal ID per line in image order
                     (lines starting with # are skipped; at least one ID per image)
  --threads N        worker threads (default: available parallelism)
  --chip C           side of the pixel block each chip covers (default 1, as level L)
  --channel CH       blue (default, as level L) or luma (the same amplitude added to R, G and B)
  --scale-search STEP  detect under the scales 1, (1 - STEP), (1 - STEP)^2, ... down to the
                     first at or below 0.5, without knowing the original size; runs only
                     the conditions none, resize-75 and resize-50 (as is); with --level, the
                     whole search of the level (prefilter, decoder, synchronization) runs at
                     every scale
  --prefilter F      filter the plane before detection: none, highpass (minus the mean of the
                     8c × 8c window) or wiener (the same, divided by the window variance, at
                     least 1; the default, as level L); with --scale-search and without
                     --level, the default is none
  --amplitudes LIST  comma-separated amplitudes, 1 to 255 (default 1, as level L); with
                     --masking, gains in sixteenths of a level; `none` runs the unmarked
                     trials only (the same unmarked trials as with any amplitudes)
  --masking texture  embed with an amplitude that grows with the variance of the plane over
                     a 7 × 7 window (knee 29, at most 8 levels); the detector is unchanged
  --equal WHAT       with --masking or --embed-channel: for every image and every amplitude A
                     of --amplitudes, choose the gain of that embedding by bisection against the uniform
                     embedding at A of the same image: with ssim, the largest gain whose SSIM
                     is at least the uniform one's; with zmin, the smallest gain whose Z_min
                     on the untransformed image reaches the uniform one's (no mark is embedded
                     where the uniform one is not read); the chosen gains are written to
                     images.jsonl
  --ssim             also report the SSIM of each marked PNG against the original
  --code CODE        the 16 head bits of the packet: plain (the magic) or parity (16 parity
                     bits over ID and CRC; the default, as level L); with --masking the
                     default is plain with the check of section 6
  --correct T        detect with the soft-decision decoder, correcting up to T bits (0 to 4)
                     before the check (default 0, as level L)
  --geometric        run the geometric conditions instead: none, JPEG 75 (4:2:0), rotations
                     by ±1, ±3, ±5 and ±10 degrees, 1.1 times the width, keystones of 2 % and
                     4 %, each also followed by JPEG 75 with 4:2:0; not with --scale-search
  --sync K           estimate the tile lattice and also search under up to K estimated maps
                     besides the identity (at every scale, with --scale-search)
  --sync-whiten R,F,C  whiten the power spectrum of the lattice estimate: each bin weighted by
                     its ratio to the mean of the ring of bins R out (without its 3 × 3),
                     minus F, clamped to [0, C] (level H uses 6,3,20)
  --sync-min-score S keep only estimated maps with a score of at least S (level H: 0.015)
  --sync-diagnose    record, per trial, the autocorrelation peaks at the true tile lattice and
                     the image's own peaks (needs --sync or --level H)
  --level LEVEL      a named robustness level (L, M or H): the same as the flags it stands
                     for (--amplitudes, --chip, --channel, --prefilter, --code, --correct and,
                     for H, --sync, --sync-whiten, --sync-min-score, --sync-windows,
                     --sync-scales, --sync-dense, --sync-harmonic, --sync-vote and
                     --sync-reread); not with any of them or --masking; with --scale-search, the level's search
                     runs at every scale
  --any-level        with --level (or the default, level L): embed at that level, but detect
                     without knowing it, by the pooled searches of all levels; not with
                     --scale-search
  --legacy           the plain packet of spec sections 3 to 6 for every flag not given:
                     amplitudes 1,2,4, prefilter none, and the plain packet with the check
                     of section 6 unless --code or --correct is given; not
                     with --level
  --flips            run the chip-flip conditions instead: the embedded change of chosen chips
                     negated (random chips, a left strip of the image, or every chip of 1 to 3
                     payload positions) or removed (a left strip); unmarked images are run
                     unchanged only; not with --scale-search or --geometric
  --sync-windows N   with --sync: also estimate the lattice in an N × N grid of windows, fit a
                     homography to the local maps and search under it as one more map
                     (level H: 3)
  --perspective      run the perspective conditions instead: none, JPEG 75 (4:2:0), keystones
                     with the top edge 2, 4, 6, 8 and 12 % shorter and the left edge 4 and 8 %
                     shorter, each also followed by JPEG 75 with 4:2:0
  --p-value          also write each trial's p-value and syndrome weights, and add a section
                     that compares them with the fair-coin model on the unmarked trials
  --drop-smooth T    experiment option: ignore passing hypotheses whose packet's sign pattern
                     has smoothness at least T (1 to 128), and write the smoothness of every
                     passing and ignored hypothesis
  --downscales       run the downscale conditions instead: none, JPEG 75 (4:2:0), and downscales
                     to 75 % and 50 % without the original size, by the Triangle filter and by
                     Lanczos3, each also followed by JPEG 75 with 4:2:0; with --perspective, downscales to 75, 60
                     and 50 % alone and followed by keystones of 4 % and 8 % and a left keystone
                     of 4 %, each also followed by JPEG 75
  --scale-fallback STEP  a second stage: only when the search finds no passing hypothesis,
                     run it again under the scales (1 - STEP)^i below 1 down to the first at or
                     below 0.5; both stages are pooled in the counts and the p-value
  --scale-window PX  with --scale-search or --scale-fallback: each scale s searches only the
                     central round(PX * s) pixels per side
  --sync-scales MIN,MAX  the scale range of the lattice estimate (default 0.8,1.25; level H:
                     0.45,1.25)
  --sync-dense       prefer the densest lattice: also refine the index-2 superlattices of the
                     refined maps and drop maps whose lattice is a sublattice of a comparable one
                     (level H)
  --sync-harmonic    order the estimated maps that pass the score floors by the share of the
                     tile's harmonics (reciprocal-lattice points) that carry power (level H)
  --sync-vote        also refine the lattices that most autocorrelation peaks vote for, outside
                     the homography's windows (level H)
  --sync-reread      under a map that scales by less than 0.8, also read after the prefilter of
                     chip size 1, without correcting a bit (level H)
  --rotscale         run the rotation-and-scale conditions instead: none, JPEG 75 (4:2:0),
                     rotations by ±15, ±20, ±30 and 45 degrees, scales of 50, 60, 70, 80, 120
                     and 140 %, shears of 5 and 10 %, 1.2 times the width, keystones of 4 and
                     8 %, and five combinations, each also followed by JPEG 75 with 4:2:0; not
                     with --geometric, --perspective, --flips, --downscales or --scale-search
  --embed-seed HEX   embed with the key of this xorshift32 seed instead of that of rakkan-poc
  --detect-seed HEX  detect with the key of this seed instead of that of rakkan-poc; with
                     --embed-seed, marks of one seed are read with another, and a detected ID
                     counts as a wrong ID unless it is the embedded one
  --fit WxH          bring every source image to W × H pixels before embedding: scale it
                     (Lanczos3) to the smallest size that covers W × H, then take the centre;
                     synthetic and periodic images are generated with side max(W, H) unless
                     --size is given, so they are only cropped
  --embed-channel CH an experiment, in no level: embed in CH (blue or luma) and detect on its
                     plane, while --channel (or the level's) stays the reference of --equal;
                     the gain is in 256ths of a level, rounded per pixel with a fixed
                     threshold; with --equal ssim|zmin it is chosen per image against the
                     uniform embedding of --channel; not with --masking, --any-level or
                     --flips
  --colour-shifts    run the colour-correction conditions instead: none, JPEG 75 (4:2:0 and
                     4:4:4), JPEG 50 (4:2:0), gamma 0.8 and 1.25, a warm and a cool white
                     balance (R and B scaled by 1.08 and 0.92), saturation 1.25 and 0.8 about
                     BT.601 luma, each also followed by JPEG 75 with 4:2:0; not with
                     --scale-search, --geometric, --flips, --perspective, --downscales or
                     --rotscale
  --shifts           run the shift conditions instead: (ox, oy) columns and rows removed at the
                     top left, for (0, 0), (1, 3), (2, 1) and (3, 2), each also followed by
                     JPEG 75 with 4:2:0; not with any other condition set or --scale-search
  --chip-grid        an experiment, in no level (docs/contributing/results/2026-12-05-prestage-experiments.md):
                     record per trial, for every map the search undid (the identity, each
                     estimated map, the homography), the mean squared difference of the
                     prefiltered plane between neighbouring columns (rows) per x mod c (y mod c),
                     and per x mod lcm(c, 8) (y mod lcm(c, 8)); computed without the key; also
                     writes the detection time (detect_ms); not with --scale-search,
                     --scale-fallback or --any-level
  --fixed-px P       an experiment, in no level (docs/contributing/results/2026-12-05-fixed-pixels.md): embed on a
                     grey canvas whose shorter side is P pixels and add the change, resized to the
                     image (Triangle), so that the tile is a fixed share of the shorter side; detect
                     after resizing the image so that its shorter side is P (one scale factor of
                     the scale search); with --chip-grid, the statistic is taken on that plane;
                     not with --scale-search, --scale-fallback, --any-level, --masking,
                     --embed-channel or --flips";

// ---------------------------------------------------------------------------------------
// Image sources

enum Source {
    Synthetic {
        count: usize,
        size: u32,
        seed: u32,
    },
    /// `--periodic`: the textures of [`periodic`].
    Periodic {
        count: usize,
        size: u32,
        seed: u32,
    },
    Directory(PathBuf),
}

struct SourceImage {
    /// Where the image came from: a generator description or a file name.
    origin: String,
    /// SHA-256 of the PNG bytes the image was read from (or encoded to, for synthetic ones).
    sha256: String,
    image: RgbImage,
}

impl Source {
    fn label(&self) -> String {
        match self {
            Source::Synthetic { count, size, seed } => {
                format!("synthetic images ({count} procedural images of {size}×{size}, image seed {seed:#010x})")
            }
            Source::Periodic { count, size, seed } => format!(
                "periodic textures ({count} procedural stripes, checks and weaves of {size}×{size}, image seed {seed:#010x})"
            ),
            Source::Directory(dir) => format!("images from directory {}", dir.display()),
        }
    }

    fn len(&self) -> Result<usize, String> {
        match self {
            Source::Synthetic { count, .. } | Source::Periodic { count, .. } => Ok(*count),
            Source::Directory(dir) => Ok(png_files(dir)?.len()),
        }
    }

    fn load(&self, index: usize) -> Result<SourceImage, String> {
        match self {
            Source::Synthetic { size, seed, .. } => {
                let (kind, image) = synthetic(*seed, index, *size);
                let png = encode_png(&image);
                Ok(SourceImage {
                    origin: format!("synthetic:{kind}:{index}"),
                    sha256: sha256_hex(&png),
                    image,
                })
            }
            Source::Periodic { size, seed, .. } => {
                let (label, image) = periodic(*seed, index, *size);
                let png = encode_png(&image);
                Ok(SourceImage {
                    origin: format!("periodic:{label}:{index}"),
                    sha256: sha256_hex(&png),
                    image,
                })
            }
            Source::Directory(dir) => {
                let path = &png_files(dir)?[index];
                let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
                let image = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
                    .map_err(|e| format!("{}: {e}", path.display()))?
                    .to_rgb8();
                let origin = path.file_name().unwrap().to_string_lossy().into_owned();
                Ok(SourceImage {
                    origin,
                    sha256: sha256_hex(&bytes),
                    image,
                })
            }
        }
    }
}

fn png_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .collect();
    files.sort();
    Ok(files)
}

/// Small PRNG for the generator and the IDs, stepping the Evident-generated xorshift32.
struct Prng(u32);
impl Prng {
    fn new(seed: u32) -> Prng {
        Prng(NonZeroU32::new(seed).map_or(0x9E37_79B9, NonZeroU32::get))
    }
    fn next(&mut self) -> u32 {
        self.0 = xorshift32_step(self.0);
        self.0
    }
    fn unit(&mut self) -> f64 {
        self.next() as f64 / 4_294_967_296.0
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn color(&mut self) -> [f64; 3] {
        [
            self.range(0.0, 255.0),
            self.range(0.0, 255.0),
            self.range(0.0, 255.0),
        ]
    }
}

/// Multi-octave value noise in roughly [0, 1], bilinear with smoothstep.
struct ValueNoise {
    octaves: Vec<(usize, Vec<f64>)>, // (cell size, lattice values)
    n: usize,
}
impl ValueNoise {
    fn new(rng: &mut Prng, size: u32) -> ValueNoise {
        let octaves = [128usize, 64, 32, 16]
            .iter()
            .map(|&cell| {
                let n = size as usize / cell + 2;
                (cell, (0..n * n).map(|_| rng.unit()).collect())
            })
            .collect();
        ValueNoise {
            octaves,
            n: size as usize,
        }
    }
    fn at(&self, x: u32, y: u32) -> f64 {
        let mut total = 0.0;
        let mut weight = 1.0;
        let mut weights = 0.0;
        for (cell, lattice) in &self.octaves {
            let stride = self.n / cell + 2;
            let (fx, fy) = (x as f64 / *cell as f64, y as f64 / *cell as f64);
            let (ix, iy) = (fx as usize, fy as usize);
            let s = |t: f64| t * t * (3.0 - 2.0 * t);
            let (tx, ty) = (s(fx - ix as f64), s(fy - iy as f64));
            let v = |i: usize, j: usize| lattice[j * stride + i];
            let top = v(ix, iy) * (1.0 - tx) + v(ix + 1, iy) * tx;
            let bottom = v(ix, iy + 1) * (1.0 - tx) + v(ix + 1, iy + 1) * tx;
            total += weight * (top * (1.0 - ty) + bottom * ty);
            weights += weight;
            weight *= 0.5;
        }
        total / weights
    }
}

const KINDS: [&str; 4] = ["gradient", "smooth-noise", "shapes", "mixed"];

/// Procedural image `index`: kind `index mod 4`, content from a seed derived from both.
fn synthetic(seed: u32, index: usize, size: u32) -> (&'static str, RgbImage) {
    let kind = KINDS[index % KINDS.len()];
    let mut rng = Prng::new(seed ^ (index as u32).wrapping_mul(0x9E37_79B9) ^ 0x6A09_E667);
    for _ in 0..8 {
        rng.next();
    }
    let mut px = vec![[0f64; 3]; (size * size) as usize];
    let at = |x: u32, y: u32| (y * size + x) as usize;
    let paint_gradient = |rng: &mut Prng, px: &mut Vec<[f64; 3]>| {
        let (c0, c1) = (rng.color(), rng.color());
        let angle = rng.range(0.0, std::f64::consts::TAU);
        let (dx, dy) = (angle.cos(), angle.sin());
        let half = size as f64 / 2.0;
        let span = half * (dx.abs() + dy.abs());
        for y in 0..size {
            for x in 0..size {
                let t = (((x as f64 - half) * dx + (y as f64 - half) * dy) / span + 1.0) / 2.0;
                px[at(x, y)] = [0, 1, 2].map(|c| c0[c] + (c1[c] - c0[c]) * t);
            }
        }
    };
    let paint_noise = |rng: &mut Prng, px: &mut Vec<[f64; 3]>| {
        let fields: Vec<ValueNoise> = (0..3).map(|_| ValueNoise::new(rng, size)).collect();
        let (lo, hi) = (rng.color(), rng.color());
        for y in 0..size {
            for x in 0..size {
                px[at(x, y)] = [0, 1, 2].map(|c| lo[c] + (hi[c] - lo[c]) * fields[c].at(x, y));
            }
        }
    };
    let paint_shapes = |rng: &mut Prng, px: &mut Vec<[f64; 3]>, count: u32, opacity: f64| {
        for _ in 0..count {
            let color = rng.color();
            let (cx, cy) = (rng.range(0.0, size as f64), rng.range(0.0, size as f64));
            let r = rng.range(8.0, size as f64 / 4.0);
            let circle = rng.unit() < 0.5;
            let (w, h) = (
                rng.range(8.0, size as f64 / 3.0),
                rng.range(8.0, size as f64 / 3.0),
            );
            for y in 0..size {
                for x in 0..size {
                    let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                    let inside = if circle {
                        (fx - cx).powi(2) + (fy - cy).powi(2) <= r * r
                    } else {
                        (fx - cx).abs() <= w / 2.0 && (fy - cy).abs() <= h / 2.0
                    };
                    if inside {
                        let p = &mut px[at(x, y)];
                        *p = [0, 1, 2].map(|c| p[c] * (1.0 - opacity) + color[c] * opacity);
                    }
                }
            }
        }
    };
    match kind {
        "gradient" => paint_gradient(&mut rng, &mut px),
        "smooth-noise" => paint_noise(&mut rng, &mut px),
        "shapes" => {
            let bg = rng.color();
            px.iter_mut().for_each(|p| *p = bg);
            let n = 20 + rng.next() % 41;
            paint_shapes(&mut rng, &mut px, n, 1.0);
        }
        _ => {
            paint_noise(&mut rng, &mut px);
            let n = 10 + rng.next() % 21;
            paint_shapes(&mut rng, &mut px, n, 0.5);
            for p in px.iter_mut() {
                for c in p.iter_mut() {
                    *c += (rng.next() % 7) as f64 - 3.0; // grain of ±3 levels
                }
            }
        }
    }
    let mut img = RgbImage::new(size, size);
    for (dst, src) in img.pixels_mut().zip(&px) {
        dst.0 = src.map(|v| v.round().clamp(0.0, 255.0) as u8);
    }
    (kind, img)
}

const PERIODIC_KINDS: [&str; 3] = ["stripes", "checks", "weave"];
/// Periods of [`periodic`], in pixels: the tile period 32 of `c = 4` and its neighbours
/// within the synchronization's range 0.8–1.25 (26–40), the tile period 8 of `c = 1`, and
/// others between and around them.
const PERIODS: [f64; 16] = [
    32.0, 30.0, 34.0, 28.0, 36.0, 26.0, 40.0, 31.0, 33.0, 8.0, 12.0, 16.0, 20.0, 24.0, 48.0, 64.0,
];

/// Periodic texture `index`: kind `index mod 3` (stripes, checks or a plain weave), period
/// `PERIODS[(index / 3) mod 16]`, every one of the three kinds at every period once in 48
/// images. The pattern is turned by an angle drawn uniformly from ±20° (0 for every fourth
/// image of a kind), its two colours, its edge sharpness and the weave's ratio of weft to
/// warp period (1 to 1.15) are drawn too, and a grain of ±3 levels is added. Returns a label
/// `kind-pPERIOD-aANGLE` and the image.
fn periodic(seed: u32, index: usize, size: u32) -> (String, RgbImage) {
    let kind = PERIODIC_KINDS[index % PERIODIC_KINDS.len()];
    let period = PERIODS[(index / PERIODIC_KINDS.len()) % PERIODS.len()];
    let mut rng = Prng::new(seed ^ (index as u32).wrapping_mul(0x9E37_79B9) ^ 0x3C6E_F372);
    for _ in 0..8 {
        rng.next();
    }
    let angle = if (index / PERIODIC_KINDS.len()).is_multiple_of(4) {
        0.0
    } else {
        rng.range(-20.0, 20.0)
    };
    let (c0, c1) = (rng.color(), rng.color());
    let sharp = rng.range(1.0, 6.0);
    let ratio = rng.range(1.0, 1.15);
    let (s, c) = angle.to_radians().sin_cos();
    let half = size as f64 / 2.0;
    let tau = std::f64::consts::TAU;
    let edge = |t: f64| (sharp * t).tanh() / sharp.tanh(); // in [-1, 1]
    let mut img = RgbImage::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f64 + 0.5 - half, y as f64 + 0.5 - half);
            let (u, v) = (c * fx + s * fy, -s * fx + c * fy);
            let t = match kind {
                "stripes" => edge((tau * u / period).sin()),
                "checks" => edge((tau * u / period).sin() * (tau * v / period).sin() * 2.0),
                _ => {
                    // Plain weave: threads of width P/2 in both directions; the warp (along v)
                    // lies on top where the cell parity is even. Each thread is shaded across
                    // its width, so the texture repeats with period P along u and ratio · P
                    // along v.
                    let (pu, pv) = (period, period * ratio);
                    let (a, b) = (2.0 * u / pu, 2.0 * v / pv);
                    let (i, j) = (a.floor() as i64, b.floor() as i64);
                    let across = if (i + j).rem_euclid(2) == 0 {
                        a - a.floor()
                    } else {
                        b - b.floor()
                    };
                    edge((std::f64::consts::PI * across).sin() * 2.0 - 1.0)
                }
            };
            let w = (t + 1.0) / 2.0;
            let grain = (rng.next() % 7) as f64 - 3.0;
            let px = [0, 1, 2].map(|k| {
                (c0[k] + (c1[k] - c0[k]) * w + grain)
                    .round()
                    .clamp(0.0, 255.0) as u8
            });
            img.put_pixel(x, y, image::Rgb(px));
        }
    }
    (format!("{kind}-p{period}-a{angle:.1}"), img)
}

// ---------------------------------------------------------------------------------------
// Transformations

#[derive(Clone, Copy)]
enum Transform {
    None,
    Crop(u32),         // percent of width and height kept, centred
    Resize(u32, bool), // percent, restored to the original size
    Jpeg(u8, bool),    // quality, 4:2:0 (true) or 4:4:4 (false)
    Geo(Geo, bool),    // a geometric distortion, followed by JPEG 75 with 4:2:0 (true)
    Flip(Flip),        // chips of the embedded change negated or removed (`--flips`)
    /// A downscale to the percent without the original size (`--downscales`): with
    /// Lanczos3 instead of the harness's Triangle filter (true), and followed by JPEG 75
    /// with 4:2:0 (true).
    Down(u32, bool, bool),
    /// A downscale to the percent without the original size, then the distortion if any
    /// (`--downscales --perspective`), followed by JPEG 75 with 4:2:0 (true).
    DownGeo(u32, Option<Geo>, bool),
    /// A global colour correction (`--colour-shifts`), followed by JPEG 75 with 4:2:0 (true).
    Tone(Tone, bool),
    /// `(ox, oy)` columns and rows removed at the top left (`--shifts`), followed by JPEG 75
    /// with 4:2:0 (true).
    Shift(u32, u32, bool),
}

/// A global colour correction of `--colour-shifts`, applied to every pixel and rounded.
#[derive(Clone, Copy)]
enum Tone {
    /// `255 · (v / 255)^(percent / 100)` in each channel.
    Gamma(u32),
    /// R scaled by `percent / 100` and B by `(200 − percent) / 100`, G unchanged.
    Balance(u32),
    /// Each channel moved to `Y + (percent / 100) · (v − Y)`, `Y` the BT.601 luma in `f64`.
    Saturation(u32),
}

impl Tone {
    fn name(self) -> String {
        match self {
            Tone::Gamma(p) => format!("gamma-{p}"),
            Tone::Balance(p) => format!("balance-{p}"),
            Tone::Saturation(p) => format!("saturation-{p}"),
        }
    }

    fn apply(self, img: &RgbImage) -> RgbImage {
        let mut out = img.clone();
        for px in out.pixels_mut() {
            let v = px.0.map(|c| c as f64);
            let y = 0.299 * v[0] + 0.587 * v[1] + 0.114 * v[2];
            let new = match self {
                Tone::Gamma(p) => v.map(|c| 255.0 * (c / 255.0).powf(p as f64 / 100.0)),
                Tone::Balance(p) => [
                    v[0] * p as f64 / 100.0,
                    v[1],
                    v[2] * (200 - p) as f64 / 100.0,
                ],
                Tone::Saturation(p) => v.map(|c| y + p as f64 / 100.0 * (c - y)),
            };
            px.0 = new.map(|c| c.round().clamp(0.0, 255.0) as u8);
        }
        out
    }
}

/// The conditions of `--colour-shifts`.
const TONE_TRANSFORMS: [Transform; 16] = [
    Transform::None,
    Transform::Jpeg(75, true),
    Transform::Jpeg(75, false),
    Transform::Jpeg(50, true),
    Transform::Tone(Tone::Gamma(80), false),
    Transform::Tone(Tone::Gamma(125), false),
    Transform::Tone(Tone::Balance(108), false),
    Transform::Tone(Tone::Balance(92), false),
    Transform::Tone(Tone::Saturation(125), false),
    Transform::Tone(Tone::Saturation(80), false),
    Transform::Tone(Tone::Gamma(80), true),
    Transform::Tone(Tone::Gamma(125), true),
    Transform::Tone(Tone::Balance(108), true),
    Transform::Tone(Tone::Balance(92), true),
    Transform::Tone(Tone::Saturation(125), true),
    Transform::Tone(Tone::Saturation(80), true),
];

/// A chip-flip condition of `--flips`. It acts on the embedded change `marked − original`
/// of each chip block (the `c × c` pixels of one chip, counted from the image origin, where
/// the embedding starts its tiles): a flipped block becomes `clamp(2 · original − marked)`,
/// the change negated; an erased block becomes the original.
#[derive(Clone, Copy)]
enum Flip {
    /// Each chip block flipped independently with this probability in percent; the draws are
    /// the same for every percentage, so the flipped sets are nested.
    Random(u32),
    /// Every chip block whose column is in the left `percent` % of the block columns.
    Area(u32),
    /// The same strip as [`Flip::Area`], with the change removed instead of negated.
    Erase(u32),
    /// Every chip block of the first `m` positions of [`FLIP_POSITIONS`].
    Bits(usize),
}

/// Payload positions whose chips `Flip::Bits` negates: one in the head, the ID and the CRC.
const FLIP_POSITIONS: [usize; 3] = [3, 30, 57];

const FLIP_TRANSFORMS: [Transform; 15] = [
    Transform::None,
    Transform::Flip(Flip::Random(10)),
    Transform::Flip(Flip::Random(20)),
    Transform::Flip(Flip::Random(30)),
    Transform::Flip(Flip::Random(40)),
    Transform::Flip(Flip::Random(45)),
    Transform::Flip(Flip::Area(10)),
    Transform::Flip(Flip::Area(25)),
    Transform::Flip(Flip::Area(40)),
    Transform::Flip(Flip::Erase(50)),
    Transform::Flip(Flip::Erase(75)),
    Transform::Flip(Flip::Erase(90)),
    Transform::Flip(Flip::Bits(1)),
    Transform::Flip(Flip::Bits(2)),
    Transform::Flip(Flip::Bits(3)),
];

impl Flip {
    fn name(self) -> String {
        match self {
            Flip::Random(p) => format!("flip-random-{p}"),
            Flip::Area(p) => format!("flip-area-{p}"),
            Flip::Erase(p) => format!("erase-area-{p}"),
            Flip::Bits(m) => format!("flip-bits-{m}"),
        }
    }

    /// `marked` with its change against `original` negated or removed on the chosen chip
    /// blocks of chip size `chip`; `seed` draws the random blocks.
    fn apply(self, original: &RgbImage, marked: &RgbImage, chip: usize, seed: u32) -> RgbImage {
        let w = marked.width() as usize;
        let (bw, bh) = (w.div_ceil(chip), (marked.height() as usize).div_ceil(chip));
        let mut rng = Prng::new(seed);
        let chosen: Vec<bool> = (0..bw * bh)
            .map(|b| {
                let (bx, by) = (b % bw, b / bw);
                match self {
                    Flip::Random(p) => rng.unit() * 100.0 < p as f64,
                    Flip::Area(p) | Flip::Erase(p) => bx * 100 < p as usize * bw,
                    Flip::Bits(m) => FLIP_POSITIONS[..m].contains(&(bx % 8 + 8 * (by % 8))),
                }
            })
            .collect();
        let mut out = marked.clone();
        let (o, m) = (original.as_raw(), marked.as_raw());
        for (i, v) in out.iter_mut().enumerate() {
            let p = i / 3;
            if chosen[(p / w / chip) * bw + (p % w) / chip] {
                *v = match self {
                    Flip::Erase(_) => o[i],
                    _ => (2 * o[i] as i16 - m[i] as i16).clamp(0, 255) as u8,
                };
            }
        }
        out
    }
}

/// A geometric distortion of `--geometric`. Each is applied with bilinear sampling (edges
/// clamped) and cropped to a rectangle that holds no pixel from outside the image.
#[derive(Clone, Copy)]
enum Geo {
    /// Rotation by this many degrees about the centre: the map of the original into the
    /// distorted image, relative to the centres (x right, y down), is
    /// `[cos θ, −sin θ; sin θ, cos θ]`. The output is the largest centred rectangle of the
    /// original's aspect inside the rotated image.
    Rotate(i32),
    /// Width times `percent / 100`, height unchanged; nothing is cropped.
    Aspect(u32),
    /// The homography that moves the top corners inwards by `percent / 2` % of the width each
    /// (the top edge becomes `percent` % shorter) and keeps the bottom corners; the output is
    /// the central `W − 2 ⌈W · percent / 200⌉` columns, over the full height.
    Keystone(u32),
    /// The same with the left edge `percent` % shorter: the left corners move inwards by
    /// `percent / 2` % of the height each; the output is the central `H − 2 ⌈H · percent /
    /// 200⌉` rows, over the full width.
    KeystoneLeft(u32),
    /// The linear map `R(deg) · [sx, k; 0, sy]` about the centre, with `sx` and `sy` the
    /// scales along x and y in percent and `k = shear / 100` (x grows by `k` per unit of y),
    /// then the rotation by `deg` degrees as in [`Geo::Rotate`]. The output is the largest
    /// centred rectangle of the original's aspect inside the image of the original (larger
    /// than the original for an upscale).
    Linear {
        deg: i32,
        sx: u32,
        sy: u32,
        shear: i32,
    },
}

impl Geo {
    /// An isotropic scale to `percent`, after which the image is turned by `deg` degrees.
    const fn similar(deg: i32, percent: u32) -> Geo {
        Geo::Linear {
            deg,
            sx: percent,
            sy: percent,
            shear: 0,
        }
    }
}

/// The distortions of `--rotscale`: rotations beyond those of [`GEOS`], isotropic scales,
/// shears, a change of aspect, keystones, and combinations.
const ROTSCALE: [Geo; 23] = [
    Geo::Rotate(15),
    Geo::Rotate(-15),
    Geo::Rotate(20),
    Geo::Rotate(-20),
    Geo::Rotate(30),
    Geo::Rotate(-30),
    Geo::Rotate(45),
    Geo::similar(0, 50),
    Geo::similar(0, 60),
    Geo::similar(0, 70),
    Geo::similar(0, 80),
    Geo::similar(0, 120),
    Geo::similar(0, 140),
    Geo::Linear {
        deg: 0,
        sx: 100,
        sy: 100,
        shear: 5,
    },
    Geo::Linear {
        deg: 0,
        sx: 100,
        sy: 100,
        shear: 10,
    },
    Geo::Linear {
        deg: 0,
        sx: 120,
        sy: 100,
        shear: 0,
    },
    Geo::Keystone(4),
    Geo::Keystone(8),
    Geo::similar(20, 70),
    Geo::similar(-30, 120),
    Geo::similar(-20, 60),
    Geo::Linear {
        deg: 15,
        sx: 110,
        sy: 100,
        shear: 0,
    },
    Geo::Linear {
        deg: 10,
        sx: 90,
        sy: 90,
        shear: 5,
    },
];

/// The conditions of `--rotscale`: two controls, then every [`ROTSCALE`] entry without and
/// with JPEG 75.
fn rotscale_transforms() -> &'static [Transform] {
    static LIST: std::sync::OnceLock<Vec<Transform>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let mut v = vec![Transform::None, Transform::Jpeg(75, true)];
        for jpeg in [false, true] {
            v.extend(ROTSCALE.iter().map(|&g| Transform::Geo(g, jpeg)));
        }
        v
    })
}

/// The distortions of `--perspective`: keystones of increasing strength along both axes.
const PERSPECTIVE: [Geo; 7] = [
    Geo::Keystone(2),
    Geo::Keystone(4),
    Geo::Keystone(6),
    Geo::Keystone(8),
    Geo::Keystone(12),
    Geo::KeystoneLeft(4),
    Geo::KeystoneLeft(8),
];

/// The conditions of `--perspective`: two controls, then every [`PERSPECTIVE`] entry
/// without and with JPEG 75.
fn perspective_transforms() -> &'static [Transform] {
    static LIST: std::sync::OnceLock<Vec<Transform>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let mut v = vec![Transform::None, Transform::Jpeg(75, true)];
        for jpeg in [false, true] {
            v.extend(PERSPECTIVE.iter().map(|&g| Transform::Geo(g, jpeg)));
        }
        v
    })
}

/// The conditions of `--downscales --perspective`: downscales to 75, 60 and 50 % without the
/// original size, each alone and followed by three keystones, without and with JPEG 75.
fn downscaled_perspective_transforms() -> &'static [Transform] {
    static LIST: std::sync::OnceLock<Vec<Transform>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let geos = [
            None,
            Some(Geo::Keystone(4)),
            Some(Geo::Keystone(8)),
            Some(Geo::KeystoneLeft(4)),
        ];
        let mut v = Vec::new();
        for p in [75, 60, 50] {
            for g in geos {
                v.extend([false, true].map(|jpeg| Transform::DownGeo(p, g, jpeg)));
            }
        }
        v
    })
}

const GEOS: [Geo; 11] = [
    Geo::Rotate(1),
    Geo::Rotate(-1),
    Geo::Rotate(3),
    Geo::Rotate(-3),
    Geo::Rotate(5),
    Geo::Rotate(-5),
    Geo::Rotate(10),
    Geo::Rotate(-10),
    Geo::Aspect(110),
    Geo::Keystone(2),
    Geo::Keystone(4),
];

/// The conditions of `--geometric`: two controls, then every [`GEOS`] entry without and with
/// JPEG 75.
fn geometric_transforms() -> &'static [Transform] {
    static LIST: std::sync::OnceLock<Vec<Transform>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let mut v = vec![Transform::None, Transform::Jpeg(75, true)];
        for jpeg in [false, true] {
            v.extend(GEOS.iter().map(|&g| Transform::Geo(g, jpeg)));
        }
        v
    })
}

impl Geo {
    fn name(self) -> String {
        match self {
            Geo::Rotate(d) => format!("rotate{d:+}"),
            Geo::Aspect(p) => format!("aspect-{p}"),
            Geo::Keystone(p) => format!("keystone-{p}"),
            Geo::KeystoneLeft(p) => format!("keystone-left-{p}"),
            Geo::Linear { deg, sx, sy, shear } => {
                let mut parts = Vec::new();
                if deg != 0 {
                    parts.push(format!("rotate{deg:+}"));
                }
                if sx == sy && sx != 100 {
                    parts.push(format!("scale-{sx}"));
                } else if sx != sy {
                    parts.push(format!("stretch-{sx}x{sy}"));
                }
                if shear != 0 {
                    parts.push(format!("shear{shear:+}"));
                }
                if parts.is_empty() {
                    parts.push("linear-identity".into());
                }
                parts.join("+")
            }
        }
    }

    /// The 2 × 2 map of [`Geo::Linear`], row-major.
    fn linear(deg: i32, sx: u32, sy: u32, shear: i32) -> [f64; 4] {
        let (s, c) = (deg as f64).to_radians().sin_cos();
        let (sx, sy, k) = (sx as f64 / 100.0, sy as f64 / 100.0, shear as f64 / 100.0);
        [c * sx, c * k - s * sy, s * sx, s * k + c * sy]
    }

    /// The size of the output of a [`Geo::Linear`] with map `m`: the largest `t · w × t · h`
    /// (floored) whose corners, centred, come from inside the original.
    fn linear_size(m: [f64; 4], w: u32, h: u32) -> (u32, u32) {
        let det = m[0] * m[3] - m[1] * m[2];
        let (wf, hf) = (w as f64, h as f64);
        let mut t = f64::INFINITY;
        for sy in [1.0, -1.0] {
            // The original point of the corner `(w / 2, sy · h / 2)`, by `M⁻¹`; the other two
            // corners are its negatives.
            let (qx, qy) = (wf / 2.0, sy * hf / 2.0);
            let (px, py) = ((m[3] * qx - m[1] * qy) / det, (m[0] * qy - m[2] * qx) / det);
            t = t.min(wf / 2.0 / px.abs()).min(hf / 2.0 / py.abs());
        }
        ((t * wf).floor() as u32, (t * hf).floor() as u32)
    }

    /// The homography `H` (row-major 3 × 3, pixel coordinates with centres at `+ 0.5`) that
    /// maps a point of the original to the distorted image before cropping.
    fn homography(self, w: u32, h: u32) -> [f64; 9] {
        let (wf, hf) = (w as f64, h as f64);
        match self {
            Geo::Rotate(d) => {
                let (s, c) = (d as f64).to_radians().sin_cos();
                let (cx, cy) = (wf / 2.0, hf / 2.0);
                [
                    c,
                    -s,
                    cx - c * cx + s * cy,
                    s,
                    c,
                    cy - s * cx - c * cy,
                    0.0,
                    0.0,
                    1.0,
                ]
            }
            Geo::Aspect(p) => {
                let ow = (wf * p as f64 / 100.0).round();
                [ow / wf, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
            }
            Geo::Keystone(p) => {
                let d = wf * p as f64 / 200.0;
                let from = [(0.0, 0.0), (wf, 0.0), (wf, hf), (0.0, hf)];
                let to = [(d, 0.0), (wf - d, 0.0), (wf, hf), (0.0, hf)];
                homography_from(from, to)
            }
            Geo::KeystoneLeft(p) => {
                let d = hf * p as f64 / 200.0;
                let from = [(0.0, 0.0), (wf, 0.0), (wf, hf), (0.0, hf)];
                let to = [(0.0, d), (wf, 0.0), (wf, hf), (0.0, hf - d)];
                homography_from(from, to)
            }
            Geo::Linear { deg, sx, sy, shear } => {
                // The centre of the original lands on the centre of the output.
                let m = Geo::linear(deg, sx, sy, shear);
                let (cw, ch) = Geo::linear_size(m, w, h);
                let (cx, cy) = (wf / 2.0, hf / 2.0);
                let (ox, oy) = (cw as f64 / 2.0, ch as f64 / 2.0);
                [
                    m[0],
                    m[1],
                    ox - m[0] * cx - m[1] * cy,
                    m[2],
                    m[3],
                    oy - m[2] * cx - m[3] * cy,
                    0.0,
                    0.0,
                    1.0,
                ]
            }
        }
    }

    /// The crop `(x, y, width, height)` of the distorted image of [`Geo::homography`].
    fn crop(self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        match self {
            Geo::Rotate(d) => {
                let (s, c) = (d as f64).to_radians().sin_cos();
                let (s, c) = (s.abs(), c.abs());
                let (wf, hf) = (w as f64, h as f64);
                let t = (wf / (wf * c + hf * s)).min(hf / (wf * s + hf * c));
                let (cw, ch) = ((t * wf).floor() as u32, (t * hf).floor() as u32);
                ((w - cw) / 2, (h - ch) / 2, cw, ch)
            }
            Geo::Aspect(p) => (0, 0, (w as f64 * p as f64 / 100.0).round() as u32, h),
            Geo::Keystone(p) => {
                let d = (w as f64 * p as f64 / 200.0).ceil() as u32;
                (d, 0, w - 2 * d, h)
            }
            Geo::KeystoneLeft(p) => {
                let d = (h as f64 * p as f64 / 200.0).ceil() as u32;
                (0, d, w, h - 2 * d)
            }
            Geo::Linear { deg, sx, sy, shear } => {
                let (cw, ch) = Geo::linear_size(Geo::linear(deg, sx, sy, shear), w, h);
                (0, 0, cw, ch)
            }
        }
    }

    /// The distorted and cropped image, sampled bilinearly (edges clamped) and rounded.
    fn apply(self, img: &RgbImage) -> RgbImage {
        let (w, h) = img.dimensions();
        let inv = invert3(self.homography(w, h));
        let (x0, y0, cw, ch) = self.crop(w, h);
        let raw = img.as_raw();
        let px = |x: usize, y: usize, c: usize| raw[(y * w as usize + x) * 3 + c] as f64;
        let mut out = RgbImage::new(cw, ch);
        for y in 0..ch {
            for x in 0..cw {
                let (qx, qy) = ((x + x0) as f64 + 0.5, (y + y0) as f64 + 0.5);
                let z = inv[6] * qx + inv[7] * qy + inv[8];
                let sx =
                    ((inv[0] * qx + inv[1] * qy + inv[2]) / z - 0.5).clamp(0.0, (w - 1) as f64);
                let sy =
                    ((inv[3] * qx + inv[4] * qy + inv[5]) / z - 0.5).clamp(0.0, (h - 1) as f64);
                let (ix, iy) = (sx.floor() as usize, sy.floor() as usize);
                let (jx, jy) = ((ix + 1).min(w as usize - 1), (iy + 1).min(h as usize - 1));
                let (fx, fy) = (sx - ix as f64, sy - iy as f64);
                let p = out.get_pixel_mut(x, y);
                // `c` is the channel both of the four source pixels and of the output pixel.
                #[allow(clippy::needless_range_loop)]
                for c in 0..3 {
                    let top = px(ix, iy, c) * (1.0 - fx) + px(jx, iy, c) * fx;
                    let bottom = px(ix, jy, c) * (1.0 - fx) + px(jx, jy, c) * fx;
                    p.0[c] = (top * (1.0 - fy) + bottom * fy).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }

    /// The linear part of the map of the original into the cropped distorted image at the
    /// centre of the crop (for the keystone, the Jacobian of the homography there), in the
    /// convention of `rakkan_detect::internals::Estimate::map`.
    fn map_at_centre(self, w: u32, h: u32) -> [f64; 4] {
        let hm = self.homography(w, h);
        let (x0, y0, cw, ch) = self.crop(w, h);
        let q = (x0 as f64 + cw as f64 / 2.0, y0 as f64 + ch as f64 / 2.0);
        let inv = invert3(hm);
        let z = inv[6] * q.0 + inv[7] * q.1 + inv[8];
        let p = (
            (inv[0] * q.0 + inv[1] * q.1 + inv[2]) / z,
            (inv[3] * q.0 + inv[4] * q.1 + inv[5]) / z,
        );
        let zp = hm[6] * p.0 + hm[7] * p.1 + hm[8];
        let (u, v) = (
            (hm[0] * p.0 + hm[1] * p.1 + hm[2]) / zp,
            (hm[3] * p.0 + hm[4] * p.1 + hm[5]) / zp,
        );
        [
            (hm[0] - hm[6] * u) / zp,
            (hm[1] - hm[7] * u) / zp,
            (hm[3] - hm[6] * v) / zp,
            (hm[4] - hm[7] * v) / zp,
        ]
    }
}

/// The inverse of a 3 × 3 matrix (row-major), by the adjugate.
fn invert3(m: [f64; 9]) -> [f64; 9] {
    let c = [
        m[4] * m[8] - m[5] * m[7],
        m[2] * m[7] - m[1] * m[8],
        m[1] * m[5] - m[2] * m[4],
        m[5] * m[6] - m[3] * m[8],
        m[0] * m[8] - m[2] * m[6],
        m[2] * m[3] - m[0] * m[5],
        m[3] * m[7] - m[4] * m[6],
        m[1] * m[6] - m[0] * m[7],
        m[0] * m[4] - m[1] * m[3],
    ];
    let det = m[0] * c[0] + m[1] * c[3] + m[2] * c[6];
    c.map(|v| v / det)
}

/// The homography with `h[8] = 1` that maps the four points `from` to `to`, by Gauss–Jordan
/// elimination with partial pivoting on the usual 8 × 8 system.
fn homography_from(from: [(f64, f64); 4], to: [(f64, f64); 4]) -> [f64; 9] {
    let mut a = [[0f64; 9]; 8];
    for i in 0..4 {
        let ((x, y), (u, v)) = (from[i], to[i]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for col in 0..8 {
        let pivot = (col..8)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .unwrap();
        a.swap(col, pivot);
        for row in 0..8 {
            if row != col {
                let f = a[row][col] / a[col][col];
                // Row `row` −= f · row `col`: two rows of one matrix, column by column.
                #[allow(clippy::needless_range_loop)]
                for k in col..9 {
                    a[row][k] -= f * a[col][k];
                }
            }
        }
    }
    let mut h = [0f64; 9];
    for i in 0..8 {
        h[i] = a[i][8] / a[i][i];
    }
    h[8] = 1.0;
    h
}

const TRANSFORMS: [Transform; 15] = [
    Transform::None,
    Transform::Crop(75),
    Transform::Crop(50),
    Transform::Resize(75, false),
    Transform::Resize(50, false),
    Transform::Resize(75, true),
    Transform::Resize(50, true),
    Transform::Jpeg(95, true),
    Transform::Jpeg(85, true),
    Transform::Jpeg(75, true),
    Transform::Jpeg(50, true),
    Transform::Jpeg(95, false),
    Transform::Jpeg(85, false),
    Transform::Jpeg(75, false),
    Transform::Jpeg(50, false),
];

/// The conditions of `--downscales`: the controls none and JPEG 75, then downscales to 75 %
/// and 50 % without the original size, by the Triangle filter and by Lanczos3, each also
/// followed by JPEG 75 with 4:2:0.
/// The conditions of `--shifts`: shifts that cover every offset modulo 4 on each axis, each
/// without and with JPEG 75 (4:2:0), so that the chip grid of `c = 4` and the JPEG block grid
/// fall apart (`docs/contributing/results/2026-12-05-prestage-experiments.md`).
const SHIFT_TRANSFORMS: [Transform; 8] = [
    Transform::Shift(0, 0, false),
    Transform::Shift(1, 3, false),
    Transform::Shift(2, 1, false),
    Transform::Shift(3, 2, false),
    Transform::Shift(0, 0, true),
    Transform::Shift(1, 3, true),
    Transform::Shift(2, 1, true),
    Transform::Shift(3, 2, true),
];

const DOWNSCALE_TRANSFORMS: [Transform; 10] = [
    Transform::None,
    Transform::Jpeg(75, true),
    Transform::Resize(75, false),
    Transform::Resize(50, false),
    Transform::Down(75, false, true),
    Transform::Down(50, false, true),
    Transform::Down(75, true, false),
    Transform::Down(50, true, false),
    Transform::Down(75, true, true),
    Transform::Down(50, true, true),
];

/// The conditions run with a scale search: the unscaled control and the resizes as is.
const SCALE_TRANSFORMS: [Transform; 3] = [
    Transform::None,
    Transform::Resize(75, false),
    Transform::Resize(50, false),
];

/// Geometric scale candidates `(1 − step)^i`, from 1 down to the first at or below
/// [`MIN_SCALE`].
fn scale_grid(step: f64) -> Vec<f64> {
    rakkan_detect::scale_grid(step, MIN_SCALE)
}

impl Transform {
    fn name(self) -> String {
        match self {
            Transform::None => "none".into(),
            Transform::Crop(p) => format!("crop-{p}"),
            Transform::Resize(p, false) => format!("resize-{p}"),
            Transform::Resize(p, true) => format!("resize-{p}-restored"),
            Transform::Jpeg(q, true) => format!("jpeg-{q}-420"),
            Transform::Jpeg(q, false) => format!("jpeg-{q}-444"),
            Transform::Geo(g, false) => g.name(),
            Transform::Geo(g, true) => format!("{}+jpeg-75-420", g.name()),
            Transform::Flip(f) => f.name(),
            Transform::Down(p, lanczos, jpeg) => {
                format!(
                    "resize-{}{p}{}",
                    if lanczos { "lanczos-" } else { "" },
                    if jpeg { "+jpeg-75-420" } else { "" }
                )
            }
            Transform::DownGeo(p, g, jpeg) => format!(
                "resize-{p}{}{}",
                g.map_or(String::new(), |g| format!("+{}", g.name())),
                if jpeg { "+jpeg-75-420" } else { "" }
            ),
            Transform::Tone(t, false) => t.name(),
            Transform::Tone(t, true) => format!("{}+jpeg-75-420", t.name()),
            Transform::Shift(ox, oy, false) => format!("shift-{ox}-{oy}"),
            Transform::Shift(ox, oy, true) => format!("shift-{ox}-{oy}+jpeg-75-420"),
        }
    }

    /// The transformed image, and the crop offset modulo 8 for crops.
    fn apply(self, img: &RgbImage) -> Result<(RgbImage, Option<(u32, u32)>), String> {
        let (w, h) = img.dimensions();
        Ok(match self {
            Transform::None => {
                let png = encode_png(img);
                (decode(&png, ImageFormat::Png)?, None)
            }
            Transform::Crop(p) => {
                let (cw, ch) = (w * p / 100, h * p / 100);
                let (ox, oy) = ((w - cw) / 2, (h - ch) / 2);
                (
                    imageops::crop_imm(img, ox, oy, cw, ch).to_image(),
                    Some((ox % 8, oy % 8)),
                )
            }
            Transform::Resize(p, restore) => {
                let small = imageops::resize(img, w * p / 100, h * p / 100, RESIZE_FILTER);
                let out = if restore {
                    imageops::resize(&small, w, h, RESIZE_FILTER)
                } else {
                    small
                };
                (out, None)
            }
            Transform::Jpeg(q, subsample) => (jpeg(img, q, subsample)?, None),
            Transform::Geo(g, false) => (g.apply(img), None),
            Transform::Geo(g, true) => (jpeg(&g.apply(img), 75, true)?, None),
            Transform::Flip(_) => return Err("a chip flip needs the original image".into()),
            Transform::Down(p, lanczos, with_jpeg) => {
                let small = imageops::resize(
                    img,
                    w * p / 100,
                    h * p / 100,
                    if lanczos { FIT_FILTER } else { RESIZE_FILTER },
                );
                (
                    if with_jpeg {
                        jpeg(&small, 75, true)?
                    } else {
                        small
                    },
                    None,
                )
            }
            Transform::DownGeo(p, g, with_jpeg) => {
                let small = imageops::resize(img, w * p / 100, h * p / 100, RESIZE_FILTER);
                let out = match g {
                    Some(g) => g.apply(&small),
                    None => small,
                };
                (
                    if with_jpeg {
                        jpeg(&out, 75, true)?
                    } else {
                        out
                    },
                    None,
                )
            }
            Transform::Tone(t, false) => (t.apply(img), None),
            Transform::Tone(t, true) => (jpeg(&t.apply(img), 75, true)?, None),
            Transform::Shift(ox, oy, with_jpeg) => {
                let cut = imageops::crop_imm(img, ox, oy, w - ox, h - oy).to_image();
                (
                    if with_jpeg {
                        jpeg(&cut, 75, true)?
                    } else {
                        cut
                    },
                    Some((ox % 8, oy % 8)),
                )
            }
        })
    }

    /// The map of the original into the transformed image, for the conditions of
    /// `--geometric`.
    fn attack_map(self, w: u32, h: u32) -> Option<[f64; 4]> {
        match self {
            Transform::Geo(g, _) => Some(g.map_at_centre(w, h)),
            Transform::None | Transform::Jpeg(..) => Some(internals::IDENTITY),
            _ => None,
        }
    }
}

/// A JPEG round trip at quality `q`, with 4:2:0 (`subsample`) or 4:4:4.
fn jpeg(img: &RgbImage, q: u8, subsample: bool) -> Result<RgbImage, String> {
    let (w, h) = img.dimensions();
    let mut bytes = Vec::new();
    let mut enc = Encoder::new(&mut bytes, q);
    enc.set_sampling_factor(if subsample {
        SamplingFactor::R_4_2_0
    } else {
        SamplingFactor::R_4_4_4
    });
    enc.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
    enc.encode(img.as_raw(), w as u16, h as u16, ColorType::Rgb)
        .map_err(|e| e.to_string())?;
    decode(&bytes, ImageFormat::Jpeg)
}

fn encode_png(img: &RgbImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png)
        .expect("PNG encoding into memory");
    out.into_inner()
}

fn decode(bytes: &[u8], format: ImageFormat) -> Result<RgbImage, String> {
    Ok(image::load_from_memory_with_format(bytes, format)
        .map_err(|e| e.to_string())?
        .to_rgb8())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// `--fit`: `img` scaled by `s = max(w / W, h / H)` (sides rounded, at least `w` and `h`)
/// with [`FIT_FILTER`], then cropped to the centre `w × h` at offset
/// `(floor((W' − w) / 2), floor((H' − h) / 2))`. When `s = 1` the image is only cropped.
fn fit(img: &RgbImage, w: u32, h: u32) -> RgbImage {
    let (iw, ih) = img.dimensions();
    let s = (w as f64 / iw as f64).max(h as f64 / ih as f64);
    let (sw, sh) = (
        ((iw as f64 * s).round() as u32).max(w),
        ((ih as f64 * s).round() as u32).max(h),
    );
    let scaled = if (sw, sh) == (iw, ih) {
        img.clone()
    } else {
        imageops::resize(img, sw, sh, FIT_FILTER)
    };
    imageops::crop_imm(&scaled, (sw - w) / 2, (sh - h) / 2, w, h).to_image()
}

/// `--fixed-px P`: the size with the shorter side `p` and the other side scaled with it and
/// rounded (at least 1), and the factor `s` that maps it to `w × h` (`s = min(w, h) / p`).
fn fixed_dims(w: usize, h: usize, p: usize) -> (f64, usize, usize) {
    let s = w.min(h) as f64 / p as f64;
    (
        s,
        ((w as f64 / s).round() as usize).max(1),
        ((h as f64 / s).round() as usize).max(1),
    )
}

/// `--fixed-px P` (`docs/contributing/results/2026-12-05-fixed-pixels.md`): [`embed_coded`] on a grey canvas
/// of [`fixed_dims`], whose change (exactly `±a` per channel, since 128 ± `a` never clamps)
/// is resized to the image with [`RESIZE_FILTER`] in `f32`, added and rounded. Without a
/// change of size this is `embed_coded` on the image itself.
fn embed_fixed(
    key: &Key,
    id: u32,
    code: Code,
    a: u8,
    pattern: Pattern,
    img: &RgbImage,
    p: usize,
) -> RgbImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (_, cw, ch) = fixed_dims(w, h, p);
    let mut out = img.clone();
    if (cw, ch) == (w, h) {
        embed_coded(key, id, code, a, pattern, &mut out, w, h, 3);
        return out;
    }
    let mut canvas = RgbImage::from_pixel(cw as u32, ch as u32, image::Rgb([128; 3]));
    embed_coded(key, id, code, a, pattern, &mut canvas, cw, ch, 3);
    // Values in [0, 1], as the resize of an `f32` image clamps there; the filter's weights
    // are not negative, so nothing is clamped.
    let unit = image::Rgb32FImage::from_fn(cw as u32, ch as u32, |x, y| {
        image::Rgb(canvas.get_pixel(x, y).0.map(|v| v as f32 / 255.0))
    });
    let change = imageops::resize(&unit, w as u32, h as u32, RESIZE_FILTER);
    for (px, d) in out.pixels_mut().zip(change.pixels()) {
        for k in 0..3 {
            px.0[k] = (px.0[k] as f32 + d.0[k] * 255.0 - 128.0)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Parses `WxH` (or `W×H`) with both sides from 8 to 65,535 (the JPEG limit).
fn parse_dims(s: &str) -> Result<(u32, u32), String> {
    let (a, b) = s
        .split_once(['x', '×'])
        .ok_or(format!("--fit {s}: expected WxH"))?;
    let side = |v: &str| v.parse::<u32>().ok().filter(|v| (8..=65_535).contains(v));
    match (side(a), side(b)) {
        (Some(w), Some(h)) => Ok((w, h)),
        _ => Err(format!(
            "--fit {s}: expected WxH with sides from 8 to 65535"
        )),
    }
}

// ---------------------------------------------------------------------------------------
// Trials

/// The smoothness of each passing hypothesis, and the hypotheses ignored with theirs.
type Smoothness = (Vec<u32>, Vec<(Passing, u32)>);

struct Trial {
    image: usize,
    amplitude: Option<u8>, // None: unmarked
    id: Option<u32>,
    condition: String,
    width: u32,
    height: u32,
    crop_mod8: Option<(u32, u32)>,
    detection: Detection,
    /// Detection time in milliseconds; recorded only with a scale search.
    detect_ms: Option<f64>,
    /// Detected with a [`Decoder`]; the corrected bits are then written.
    coded: bool,
    /// With `--geometric`: the map of the original into the transformed image (at its
    /// centre); written then.
    attack_map: Option<[f64; 4]>,
    /// With `--sync`: the estimated maps, best first; written then.
    estimates: Option<Vec<Estimate>>,
    /// Detection time in milliseconds; written with `--geometric`, `--sync` or `--chip-grid`
    /// (and, as `detect_ms`, with a scale search). With `--fixed-px` it includes the resize.
    elapsed_ms: f64,
    /// With `--sync-diagnose`: the JSON object of [`diagnosis_json`].
    diagnosis: Option<String>,
    /// With `--p-value`: write the p-value and the syndrome weights.
    p_value: bool,
    /// With `--scale-fallback`: the stage that gave the detection (1: the search without
    /// the scales found a passing hypothesis; 2: it did not, and the scales were searched
    /// too); written then.
    stage: Option<u8>,
    /// With `--drop-smooth`: the smoothness of each passing hypothesis, and the hypotheses
    /// ignored with theirs; written then.
    smooth: Option<Smoothness>,
    /// With `--chip-grid`: the edge energies of every searched map; written then.
    chip_grid: Option<Vec<ChipGrid>>,
}

type ImageOutcome = Result<(ImageRecord, Vec<Trial>), String>;

struct ImageRecord {
    origin: String,
    sha256: String,
    id: u32,
    psnr: Vec<f64>,         // per amplitude
    ssim: Option<Vec<f64>>, // per amplitude, with --ssim
    /// With `--equal`: the gain chosen per amplitude, in levels; `None` where the uniform
    /// embedding was not read (`--equal zmin`) and nothing was embedded.
    gains: Option<Vec<Option<f64>>>,
}

/// `--equal`: what the masked embedding has in common with the uniform one.
#[derive(Clone, Copy, PartialEq)]
enum Equal {
    Ssim,
    Zmin,
}

/// The weights of [`embed_channels`] for `--embed-channel`, in 256ths of a level per colour
/// channel: blue alone or all three (luma).
fn channel_weights(channel: Channel) -> [u32; 3] {
    let marked = marked_channels(channel);
    core::array::from_fn(|c| if marked.contains(&c) { 256 } else { 0 })
}

/// The largest `g` in `0..=limit` with `ok(g)`, by bisection, for an `ok` that holds at 0 and
/// does not hold again once it has failed. For any other `ok` that holds at 0, some `g` with
/// `ok(g)` such that `g` is `limit` or `ok(g + 1)` fails.
fn bisect(limit: u32, mut ok: impl FnMut(u32) -> bool) -> u32 {
    if ok(limit) {
        return limit;
    }
    let (mut lo, mut hi) = (0, limit);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if ok(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// How the mark is embedded and what is measured on the marked image.
struct Embedding {
    amplitudes: Vec<u8>,
    masking: Option<Masking>,
    /// `--equal`: the gain of the masked embedding is chosen per image.
    equal: Option<Equal>,
    /// `--embed-channel`: the channel embedded and read instead of the pattern's.
    channel: Option<Channel>,
    ssim: bool,
    /// The decoder of `--code` and `--correct`; its code is also the one embedded. `None`
    /// keeps the plain packet and the check of section 6.
    decoder: Option<Decoder>,
    /// `--fit`: the size every source image is brought to by [`fit`] before embedding.
    fit: Option<(u32, u32)>,
    /// `--fixed-px`: embed by [`embed_fixed`] and detect after resizing to [`fixed_dims`].
    fixed_px: Option<usize>,
}

/// What the harness runs besides the embedding: the conditions and the detector options
/// that are not in [`Embedding`].
#[derive(Clone, Copy)]
struct Detector<'a> {
    filter: Prefilter,
    scales: Option<&'a [f64]>,
    /// `--geometric`: the conditions of [`geometric_transforms`].
    geometric: bool,
    /// `--perspective`: the conditions of [`perspective_transforms`].
    perspective: bool,
    /// `--rotscale`: the conditions of [`rotscale_transforms`].
    rotscale: bool,
    sync: Option<Sync>,
    /// `--level`: the level the options were set from.
    level: Option<Level>,
    /// `--any-level`: detect with [`detect_any_level_with_maps`] instead of the options above.
    any_level: bool,
    /// `--flips`: the conditions of [`FLIP_TRANSFORMS`].
    flips: bool,
    /// `--sync-diagnose`: record the lattice diagnosis of [`diagnosis_json`] per trial.
    diagnose: bool,
    /// `--p-value`: record the p-value of each trial and compare them with the fair-coin
    /// model.
    p_value: bool,
    /// `--downscales`: the conditions of [`DOWNSCALE_TRANSFORMS`].
    downscales: bool,
    /// `--colour-shifts`: the conditions of [`TONE_TRANSFORMS`].
    tones: bool,
    /// `--scale-fallback`: the scales (without 1) searched only when the search without
    /// them finds no passing hypothesis.
    fallback: Option<&'a [f64]>,
    /// `--scale-window`: each scale searches only the central `PX · s` pixels per side.
    window: Option<usize>,
    /// `--drop-smooth`: [`Detection::drop_smooth`] at this smoothness.
    drop_smooth: Option<u32>,
    /// `--shifts`: the conditions of [`SHIFT_TRANSFORMS`].
    shifts: bool,
    /// `--chip-grid`: record [`chip_grid`] per trial.
    chip_grid: bool,
}

/// [`detect_scaled_with`], or with `window` (`--scale-window`), the same scale by scale on the
/// central `min(W, round(window · s)) × min(H, round(window · s))` pixels, which the
/// resampling brings to about `window` pixels a side whatever the image size, so that a
/// wrong factor moves the tile grid by at most about `ε · window / 2` pixels.
#[allow(clippy::too_many_arguments)]
fn scaled_search(
    key: &Key,
    plane: &[u8],
    w: usize,
    h: usize,
    chip: usize,
    scales: &[f64],
    filter: Prefilter,
    dec: Option<&Decoder>,
    sync: Option<&Sync>,
    window: Option<usize>,
) -> (Detection, Vec<Estimate>) {
    let Some(px) = window else {
        return detect_scaled_with(key, plane, w, h, chip, scales, filter, dec, sync);
    };
    let mut d = Detection::empty();
    let mut estimates = Vec::new();
    for &s in scales {
        let side = (px as f64 * s).round() as usize;
        let (cw, ch) = (w.min(side), h.min(side));
        let (x0, y0) = ((w - cw) / 2, (h - ch) / 2);
        let crop: Vec<u8> = (0..ch)
            .flat_map(|y| plane[(y0 + y) * w + x0..][..cw].iter().copied())
            .collect();
        let (found, e) = detect_scaled_with(key, &crop, cw, ch, chip, &[s], filter, dec, sync);
        d.absorb(found, |p| p);
        estimates.extend(e);
    }
    (d, estimates)
}

#[allow(clippy::too_many_arguments)]
fn run_image(
    key: &Key,
    embed_key: &Key,
    pattern: Pattern,
    embedding: &Embedding,
    detector: Detector,
    src: &SourceImage,
    id: u32,
    index: usize,
) -> ImageOutcome {
    let Detector {
        filter,
        scales,
        geometric,
        perspective,
        rotscale,
        sync,
        any_level,
        flips,
        diagnose,
        p_value,
        downscales,
        tones,
        fallback,
        window,
        drop_smooth,
        shifts,
        chip_grid: grid,
        ..
    } = detector;
    let mut trials = Vec::new();
    let mut psnrs = Vec::new();
    let mut ssims = Vec::new();
    let mut gains = Vec::new();
    // The search of the options on one image, without the second stage of `--scale-fallback`.
    let primary = |out: &RgbImage, plane: &[u8]| -> (Detection, Option<Vec<Estimate>>) {
        let (wu, hu) = (out.width() as usize, out.height() as usize);
        if let Some(p) = embedding.fixed_px {
            let (s, _, _) = fixed_dims(wu, hu, p);
            let (d, e) = scaled_search(
                key,
                plane,
                wu,
                hu,
                pattern.chip,
                &[s],
                filter,
                embedding.decoder.as_ref(),
                sync.as_ref(),
                None,
            );
            return (d, sync.is_some().then_some(e));
        }
        match (scales, &embedding.decoder, &sync) {
            _ if any_level => {
                let (d, e) = detect_any_level_with_maps(key, out.as_raw(), wu, hu, 3);
                (d, Some(e))
            }
            (None, dec, Some(sync)) => {
                let (d, e) =
                    detect_synced(key, plane, wu, hu, pattern.chip, filter, dec.as_ref(), sync);
                (d, Some(e))
            }
            (None, None, None) => (
                detect_prefiltered(key, plane, wu, hu, pattern.chip, filter),
                None,
            ),
            (None, Some(dec), None) => (
                detect_coded(key, plane, wu, hu, pattern.chip, filter, dec),
                None,
            ),
            (Some(scales), dec, sync) => {
                let (d, e) = scaled_search(
                    key,
                    plane,
                    wu,
                    hu,
                    pattern.chip,
                    scales,
                    filter,
                    dec.as_ref(),
                    sync.as_ref(),
                    window,
                );
                (d, sync.is_some().then_some(e))
            }
        }
    };
    let (w, h) = (src.image.width() as usize, src.image.height() as usize);
    let code = embedding
        .decoder
        .as_ref()
        .map_or(Code::Plain, Decoder::code);
    let uniform = |a: u8| {
        if let Some(p) = embedding.fixed_px {
            return embed_fixed(embed_key, id, code, a, pattern, &src.image, p);
        }
        let mut marked = src.image.clone();
        embed_coded(embed_key, id, code, a, pattern, &mut marked, w, h, 3);
        marked
    };
    // The masked embedding at a gain in sixteenths of a level.
    let original_plane = pattern.channel.plane(src.image.as_raw(), 3);
    let masked = |mask: Masking, gain: u32| {
        let amplitudes = texture_amplitudes(&original_plane, w, h, gain as u8, mask);
        let mut marked = src.image.clone();
        embed_amplitudes(
            embed_key,
            id,
            code,
            &amplitudes,
            pattern,
            &mut marked,
            w,
            h,
            3,
        );
        marked
    };
    // `--embed-channel`: the embedding at a gain in 256ths of a level, and the plane read.
    let channel_weights = embedding
        .channel
        .map_or(Vec::new(), |c| vec![channel_weights(c); w * h]);
    let channelled = |gain: u32| {
        let mut marked = src.image.clone();
        embed_channels(
            embed_key,
            id,
            code,
            gain,
            &channel_weights,
            pattern.chip,
            &mut marked,
            w,
            h,
            3,
        );
        marked
    };
    let read_plane = |img: &RgbImage| {
        embedding
            .channel
            .unwrap_or(pattern.channel)
            .plane(img.as_raw(), 3)
    };
    // Z_min of the untransformed image where the embedded ID is read, 0 elsewhere.
    let z_min = |img: &RgbImage| {
        let d = primary(img, &read_plane(img)).0;
        match d.decide(0.0) {
            Decision::Detected(got) if got == id => d.best().map_or(0.0, |b| b.z_min),
            _ => 0.0,
        }
    };
    let variants: Vec<(Option<u8>, RgbImage)> = std::iter::once((None, src.image.clone()))
        .chain(embedding.amplitudes.iter().map(|&a| {
            let marked = match (embedding.masking, embedding.channel) {
                (None, None) => uniform(a),
                (mask, _) => {
                    // With masking, `--amplitudes` counts sixteenths of a level; so does the
                    // largest gain. With `--embed-channel`, the gain is in 256ths of a level.
                    let unit = if mask.is_some() { 16 } else { 256 };
                    let at = |g: u32| mask.map_or_else(|| channelled(g), |m| masked(m, g));
                    let limit = 255 * unit / 16;
                    let gain = match embedding.equal {
                        None => Some(a as u32 * if mask.is_some() { unit / 16 } else { unit }),
                        Some(Equal::Ssim) => {
                            let target = ssim(&src.image, &uniform(a));
                            Some(bisect(limit, |g| ssim(&src.image, &at(g)) >= target))
                        }
                        Some(Equal::Zmin) => {
                            let target = z_min(&uniform(a));
                            (target > 0.0)
                                .then(|| (bisect(limit, |g| z_min(&at(g)) < target) + 1).min(limit))
                        }
                    };
                    gains.push(gain.map(|g| g as f64 / unit as f64));
                    at(gain.unwrap_or(0))
                }
            };
            psnrs.push(psnr(&src.image, &marked));
            if embedding.ssim {
                ssims.push(ssim(&src.image, &marked));
            }
            (Some(a), marked)
        }))
        .collect();
    for (amplitude, img) in &variants {
        let conditions = if rotscale {
            rotscale_transforms()
        } else if tones {
            &TONE_TRANSFORMS
        } else if shifts {
            &SHIFT_TRANSFORMS
        } else {
            transforms(scales.is_some(), geometric, flips, perspective, downscales)
        };
        for &t in conditions {
            let (out, crop_mod8) = match t {
                // An unmarked image has no change to flip; it is run once, unchanged.
                Transform::Flip(_) if amplitude.is_none() => continue,
                Transform::Flip(f) => (
                    f.apply(&src.image, img, pattern.chip, flip_seed(index)),
                    None,
                ),
                _ => t.apply(img)?,
            };
            let (w, h) = out.dimensions();
            let plane = read_plane(&out);
            let start = Instant::now();
            let (wu, hu) = (w as usize, h as usize);
            let (mut detection, mut estimates) = primary(&out, &plane);
            // `--drop-smooth`, applied to each stage before the decision to run the next.
            let mut dropped = Vec::new();
            let mut ignore_smooth = |d: &mut Detection| {
                dropped.extend(drop_smooth.map_or(Vec::new(), |t| d.drop_smooth(key, code, t)))
            };
            ignore_smooth(&mut detection);
            // The second stage: only if the first found no passing hypothesis, the whole search
            // again under every fallback scale; both stages are counted (`Detection::absorb`).
            let mut stage = fallback.map(|_| 1);
            if let Some(f) = fallback.filter(|_| detection.passing.is_empty()) {
                let (mut d, e) = scaled_search(
                    key,
                    &plane,
                    wu,
                    hu,
                    pattern.chip,
                    f,
                    filter,
                    embedding.decoder.as_ref(),
                    sync.as_ref(),
                    window,
                );
                ignore_smooth(&mut d);
                detection.absorb(d, |p| p);
                if let Some(est) = estimates.as_mut() {
                    est.extend(e);
                }
                stage = Some(2);
            }
            let (iw, ih) = img.dimensions();
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let detect_ms = (scales.is_some() || fallback.is_some()).then_some(elapsed_ms);
            let attack_map = if geometric || perspective || rotscale {
                t.attack_map(iw, ih)
            } else {
                None
            };
            let diagnosis = match (diagnose, &sync) {
                (true, Some(sync)) => Some(diagnosis_json(
                    &plane,
                    wu,
                    hu,
                    pattern.chip,
                    sync,
                    attack_map.unwrap_or(internals::IDENTITY),
                )),
                _ => None,
            };
            let chip_grid = grid.then(|| {
                let est = estimates.as_deref().unwrap_or(&[]);
                match embedding.fixed_px.map(|p| fixed_dims(wu, hu, p)) {
                    Some((_, nw, nh)) if (nw, nh) != (wu, hu) => chip_grid(
                        &internals::resample(&plane, wu, hu, nw, nh),
                        nw,
                        nh,
                        pattern.chip,
                        filter,
                        sync.as_ref(),
                        est,
                    ),
                    _ => chip_grid(&plane, wu, hu, pattern.chip, filter, sync.as_ref(), est),
                }
            });
            let smooth = drop_smooth.map(|_| {
                let of = |p: &Passing| smoothness(packet_coded(p.id, code) ^ chips(key));
                (
                    detection.passing.iter().map(of).collect(),
                    dropped.iter().map(|p| (*p, of(p))).collect(),
                )
            });
            trials.push(Trial {
                image: index,
                amplitude: *amplitude,
                id: amplitude.map(|_| id),
                condition: t.name(),
                width: w,
                height: h,
                crop_mod8,
                detection,
                detect_ms,
                coded: embedding.decoder.is_some(),
                attack_map,
                estimates,
                elapsed_ms,
                diagnosis,
                p_value,
                stage,
                smooth,
                chip_grid,
            });
        }
    }
    let ssim = embedding.ssim.then_some(ssims);
    let gains = embedding.equal.map(|_| gains);
    Ok((
        ImageRecord {
            origin: src.origin.clone(),
            sha256: src.sha256.clone(),
            id,
            psnr: psnrs,
            ssim,
            gains,
        },
        trials,
    ))
}

/// The seed of the random chip flips of image `index`.
fn flip_seed(index: usize) -> u32 {
    0xF11B_5EED ^ (index as u32).wrapping_mul(0x9E37_79B9)
}

fn transforms(
    scale_search: bool,
    geometric: bool,
    flips: bool,
    perspective: bool,
    downscales: bool,
) -> &'static [Transform] {
    if downscales && perspective {
        downscaled_perspective_transforms()
    } else if downscales {
        &DOWNSCALE_TRANSFORMS
    } else if perspective {
        perspective_transforms()
    } else if flips {
        &FLIP_TRANSFORMS
    } else if scale_search {
        &SCALE_TRANSFORMS
    } else if geometric {
        geometric_transforms()
    } else {
        &TRANSFORMS
    }
}

/// Two maps count as the same lattice in the diagnosis when they are this close in every
/// entry (the tolerance of `docs/contributing/results/2026-12-01-sync.md`).
const DIAG_SAME: f64 = 5e-3;

/// The lattice diagnosis of one trial (`--sync-diagnose`), as a JSON object, with `truth`
/// the map of the original into the image (the identity for unmarked and undistorted
/// trials):
///
/// - `tile_basis`: the autocorrelation peaks next to `8c · truth · e₁` and `8c · truth · e₂`;
/// - `tile_score`: the score of `truth` (the mean autocorrelation at its lattice points);
/// - `peaks`: the annulus peaks the coarse bases come from, `[value, dx, dy]`, highest first;
/// - `tile_peak_rank`: the rank (from 1) of the first of them within 1.5 pixels of
///   `± 8c · truth · e₁` or `± 8c · truth · e₂`, or null;
/// - `found`: the refined maps in range, `truth_rank` the rank (from 1) of the first within
///   0.005 of `truth` among them, `truth_score` its score, `best_other` the best score of a
///   map not within 0.005 of `truth`.
fn diagnosis_json(
    plane: &[u8],
    w: usize,
    h: usize,
    chip: usize,
    sync: &Sync,
    truth: [f64; 4],
) -> String {
    let Some(lat) = internals::lattices(plane, w, h, chip, sync) else {
        return "null".into();
    };
    let num = |v: f64| {
        if v.is_finite() {
            v.to_string()
        } else {
            "null".into()
        }
    };
    let p = lat.period;
    let basis = lat
        .basis_peaks(truth)
        .map(|b| b.map_or("null".into(), |(_, v)| num(v)));
    let tips = [(p * truth[0], p * truth[2]), (p * truth[1], p * truth[3])];
    let near_tip = |dx: i64, dy: i64| {
        tips.iter().any(|&(tx, ty)| {
            [(tx, ty), (-tx, -ty)]
                .iter()
                .any(|&(x, y)| (dx as f64 - x).hypot(dy as f64 - y) <= 1.5)
        })
    };
    let tile_rank = lat
        .peaks
        .iter()
        .position(|&(_, dx, dy)| near_tip(dx, dy))
        .map(|i| i + 1);
    let near = |m: [f64; 4]| m.iter().zip(&truth).all(|(a, b)| (a - b).abs() < DIAG_SAME);
    let truth_rank = lat.found.iter().position(|e| near(e.map));
    let best_other = lat.found.iter().find(|e| !near(e.map)).map(|e| e.score);
    let peaks: Vec<String> = lat
        .peaks
        .iter()
        .map(|&(v, dx, dy)| format!("[{},{dx},{dy}]", num(v)))
        .collect();
    // With --sync-harmonic: the harmonic coverage of the true map and of the best other map.
    let coverage = lat.spectrum.as_ref().map_or(String::new(), |s| {
        let other = lat.found.iter().find(|e| !near(e.map));
        format!(
            ",\"truth_coverage\":{},\"best_other_coverage\":{}",
            num(internals::harmonic_coverage(s, truth, p)),
            other.map_or("null".into(), |e| num(internals::harmonic_coverage(
                s, e.map, p
            )))
        )
    });
    format!(
        "{{\"tile_basis\":[{},{}],\"tile_score\":{},\"peaks\":[{}],\"tile_peak_rank\":{},\"found\":{},\"truth_rank\":{},\
\"truth_score\":{},\"best_other\":{}{coverage}}}",
        basis[0],
        basis[1],
        num(lat.score(truth)),
        peaks.join(","),
        opt(tile_rank),
        lat.found.len(),
        opt(truth_rank.map(|i| i + 1)),
        truth_rank.map_or("null".into(), |i| num(lat.found[i].score)),
        best_other.map_or("null".into(), num),
    )
}

/// The edge energies of one searched plane (`--chip-grid`).
struct ChipGrid {
    /// The map the search undid, as in [`Passing::map`] (the homography by its Jacobian at
    /// the centre).
    map: [f64; 4],
    /// `cols[r]`: the mean of `(Q[y][x] − Q[y][x − 1])²` over the pixels with `x ≥ 1` and
    /// `x mod c = r`, `Q` the prefiltered plane; a chip-block edge of sub-chip offset `qx`
    /// lies before every column `x ≡ qx (mod c)`.
    cols: Vec<f64>,
    /// The same between neighbouring rows, per `y mod c`.
    rows: Vec<f64>,
    /// `cols` and `rows` per `x mod m` and `y mod m` with `m = lcm(c, 8)`, so that the
    /// differences across the JPEG block edges (`x ≡ 0 mod 8`) can be told apart
    /// (`docs/contributing/results/2026-12-05-fixed-pixels.md`).
    cols8: Vec<f64>,
    rows8: Vec<f64>,
}

/// `--chip-grid` (`docs/contributing/results/2026-12-05-prestage-experiments.md`): [`ChipGrid`] of every plane
/// that [`detect_synced`] (or, without `sync`, the plain search) searches: the plane itself,
/// `warp` under each of `estimates`, and `warp_homography` under the homography if one is
/// fitted. A function of the plane and of key-free estimates only: it takes no key and no ID.
fn chip_grid(
    plane: &[u8],
    w: usize,
    h: usize,
    chip: usize,
    filter: Prefilter,
    sync: Option<&Sync>,
    estimates: &[Estimate],
) -> Vec<ChipGrid> {
    let energies = |p: &[u8], w: usize, h: usize, map: [f64; 4]| {
        let q = internals::prefilter(p, w, h, chip, filter);
        let m = (1..=8)
            .map(|k| chip * k)
            .find(|v| v % 8 == 0)
            .unwrap_or(8 * chip);
        let (mut cols, mut rows) = (vec![(0.0, 0usize); chip], vec![(0.0, 0usize); chip]);
        let (mut cols8, mut rows8) = (vec![(0.0, 0usize); m], vec![(0.0, 0usize); m]);
        let add = |e: &mut (f64, usize), d: f64| *e = (e.0 + d, e.1 + 1);
        for y in 0..h {
            for x in 0..w {
                let v = q[y * w + x];
                if x >= 1 {
                    let d = (v - q[y * w + x - 1]).powi(2);
                    add(&mut cols[x % chip], d);
                    add(&mut cols8[x % m], d);
                }
                if y >= 1 {
                    let d = (v - q[(y - 1) * w + x]).powi(2);
                    add(&mut rows[y % chip], d);
                    add(&mut rows8[y % m], d);
                }
            }
        }
        let mean = |v: Vec<(f64, usize)>| v.into_iter().map(|(s, n)| s / n.max(1) as f64).collect();
        ChipGrid {
            map,
            cols: mean(cols),
            rows: mean(rows),
            cols8: mean(cols8),
            rows8: mean(rows8),
        }
    };
    let mut out = vec![energies(plane, w, h, internals::IDENTITY)];
    let Some(sync) = sync else { return out };
    for e in estimates {
        let (warped, ww, wh) = internals::warp(plane, w, h, e.map);
        out.push(energies(&warped, ww, wh, e.map));
    }
    if let (_, Some(hom)) = internals::estimate_homography(plane, w, h, chip, sync) {
        if let Some((warped, ww, wh)) = internals::warp_homography(plane, w, h, &hom) {
            out.push(energies(&warped, ww, wh, hom.a));
        }
    }
    out
}

fn map_json(m: [f64; 4]) -> String {
    format!("[{},{},{},{}]", m[0], m[1], m[2], m[3])
}

fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or("null".into(), |v| v.to_string())
}

fn result_name(d: Decision) -> &'static str {
    match d {
        Decision::Detected(_) => "detected",
        Decision::Unknown => "unknown",
        Decision::NotDetected => "not_detected",
    }
}

fn trial_json(t: &Trial, images: &[ImageRecord]) -> String {
    let d = &t.detection;
    let decision = d.decide(0.0);
    let decoded = match decision {
        Decision::Detected(id) => Some(id),
        _ => None,
    };
    let best = d.best();
    // The scale fields are written only with a scale search, so that default runs keep
    // their earlier output byte for byte.
    let scaled = t.detect_ms.is_some();
    let hyp = |p: &Passing, smooth: Option<u32>| {
        let scale = if scaled {
            format!(",\"scale\":{}", p.scale)
        } else {
            String::new()
        };
        let corrected = if t.coded {
            format!(",\"corrected\":{}", p.corrected)
        } else {
            String::new()
        };
        let map = if t.estimates.is_some() {
            format!(",\"map\":{}", map_json(p.map))
        } else {
            String::new()
        };
        let smooth = smooth.map_or(String::new(), |e| format!(",\"smoothness\":{e}"));
        format!(
            "{{\"dx\":{},\"dy\":{},\"id\":{},\"z_min\":{}{scale}{corrected}{map}{smooth}}}",
            p.dx, p.dy, p.id, p.z_min
        )
    };
    let hyps: Vec<String> = d
        .passing
        .iter()
        .enumerate()
        .map(|(i, p)| hyp(p, t.smooth.as_ref().map(|(kept, _)| kept[i])))
        .collect();
    let mut extra = match t.detect_ms {
        Some(ms) => format!(
            ",\"best_scale\":{},\"detect_ms\":{ms:.1}",
            opt(best.map(|b| b.scale))
        ),
        None => String::new(),
    };
    if t.coded {
        let _ = write!(
            extra,
            ",\"best_corrected\":{}",
            opt(best.map(|b| b.corrected))
        );
    }
    if let Some(m) = t.attack_map {
        let _ = write!(extra, ",\"attack_map\":{}", map_json(m));
    }
    if t.detect_ms.is_none()
        && (t.attack_map.is_some() || t.estimates.is_some() || t.chip_grid.is_some())
    {
        let _ = write!(extra, ",\"detect_ms\":{:.1}", t.elapsed_ms);
    }
    if let Some(diag) = &t.diagnosis {
        let _ = write!(extra, ",\"diagnosis\":{diag}");
    }
    if let Some(stage) = t.stage {
        let _ = write!(extra, ",\"stage\":{stage}");
    }
    if let Some((_, dropped)) = &t.smooth {
        let list: Vec<String> = dropped.iter().map(|(p, e)| hyp(p, Some(*e))).collect();
        let _ = write!(extra, ",\"smooth_dropped\":[{}]", list.join(","));
    }
    if let Some(grid) = &t.chip_grid {
        let list: Vec<String> = grid
            .iter()
            .map(|g| {
                let join = |e: &[f64]| e.iter().map(f64::to_string).collect::<Vec<_>>().join(",");
                format!(
                    "{{\"map\":{},\"cols\":[{}],\"rows\":[{}],\"cols8\":[{}],\"rows8\":[{}]}}",
                    map_json(g.map),
                    join(&g.cols),
                    join(&g.rows),
                    join(&g.cols8),
                    join(&g.rows8)
                )
            })
            .collect();
        let _ = write!(extra, ",\"chip_grid\":[{}]", list.join(","));
    }
    if t.p_value {
        let w: Vec<String> = d.syndrome_weights.iter().map(usize::to_string).collect();
        let _ = write!(
            extra,
            ",\"p_value\":{:e},\"syndrome_weights\":[{}]",
            d.p_value(),
            w.join(",")
        );
    }
    if let Some(e) = &t.estimates {
        let list: Vec<String> = e
            .iter()
            .map(|e| format!("{{\"map\":{},\"score\":{}}}", map_json(e.map), e.score))
            .collect();
        let _ = write!(
            extra,
            ",\"best_map\":{},\"estimates\":[{}]",
            best.map_or("null".into(), |b| map_json(b.map)),
            list.join(",")
        );
    }
    format!(
        "{{\"image\":{},\"image_sha256\":\"{}\",\"marked\":{},\"amplitude\":{},\"embedded_id\":{},\"condition\":\"{}\",\
\"width\":{},\"height\":{},\"crop_offset_mod8\":{},\"result_tau0\":\"{}\",\"decoded_id\":{},\"best_phase\":{},\
\"z_min\":{},\"passing\":{},\"magic_only\":{},\"decodable\":{},\"passing_hypotheses\":[{}]{extra}}}",
        t.image,
        images[t.image].sha256,
        t.amplitude.is_some(),
        opt(t.amplitude),
        opt(t.id),
        t.condition,
        t.width,
        t.height,
        t.crop_mod8.map_or("null".into(), |(x, y)| format!("[{x},{y}]")),
        result_name(decision),
        opt(decoded),
        best.map_or("null".into(), |b| format!("[{},{}]", b.dx, b.dy)),
        opt(best.map(|b| b.z_min)),
        d.passing.len(),
        d.magic_only,
        d.decodable,
        hyps.join(","),
    )
}

// ---------------------------------------------------------------------------------------
// Summary

fn pct(k: usize, n: usize) -> String {
    if n == 0 {
        "–".into()
    } else {
        format!("{k}/{n} ({:.1} %)", 100.0 * k as f64 / n as f64)
    }
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    (!v.is_empty()).then(|| v[v.len() / 2])
}

fn tables(trials: &[Trial], amplitudes: &[u8], tau: f64, out: &mut String) {
    // The conditions in the order they were run (the order of [`transforms`]).
    let mut names: Vec<String> = Vec::new();
    for t in trials {
        if !names.contains(&t.condition) {
            names.push(t.condition.clone());
        }
    }
    let _ = writeln!(out, "Marked trials:\n");
    let _ = writeln!(out, "| Condition | A | n | Detected (right ID) | Wrong ID | Unknown | Not detected | Median Z_min of detected |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|---|");
    for name in &names {
        for &a in amplitudes {
            let set: Vec<&Trial> = trials
                .iter()
                .filter(|t| t.amplitude == Some(a) && &t.condition == name)
                .collect();
            let n = set.len();
            let (mut right, mut wrong, mut unknown, mut none, mut z) = (0, 0, 0, 0, Vec::new());
            for t in &set {
                match t.detection.decide(tau) {
                    Decision::Detected(id) if Some(id) == t.id => {
                        right += 1;
                        z.push(t.detection.best().unwrap().z_min);
                    }
                    Decision::Detected(_) => wrong += 1,
                    Decision::Unknown => unknown += 1,
                    Decision::NotDetected => none += 1,
                }
            }
            let _ = writeln!(
                out,
                "| {name} | {a} | {n} | {} | {} | {} | {} | {} |",
                pct(right, n),
                pct(wrong, n),
                pct(unknown, n),
                pct(none, n),
                median(z).map_or("–".into(), |m| format!("{m:.2}"))
            );
        }
    }
    let _ = writeln!(out, "\nUnmarked trials:\n");
    let _ = writeln!(out, "| Condition | n | False positive | 95 % upper bound | Unknown | Magic-only hypotheses / decodable | Ratio to 2⁻¹⁶ |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|");
    let (mut all_magic, mut all_decodable) = (0, 0);
    for name in &names {
        let set: Vec<&Trial> = trials
            .iter()
            .filter(|t| t.amplitude.is_none() && &t.condition == name)
            .collect();
        let n = set.len();
        if n == 0 {
            // Only with --flips, which runs unmarked images unchanged only.
            continue;
        }
        let fp = set
            .iter()
            .filter(|t| matches!(t.detection.decide(tau), Decision::Detected(_)))
            .count();
        let unknown = set
            .iter()
            .filter(|t| t.detection.decide(tau) == Decision::Unknown)
            .count();
        let magic: usize = set.iter().map(|t| t.detection.magic_only).sum();
        let decodable: usize = set.iter().map(|t| t.detection.decodable).sum();
        all_magic += magic;
        all_decodable += decodable;
        let bound = if fp == 0 && n > 0 {
            format!("{:.3}", 3.0 / n as f64)
        } else {
            "–".into()
        };
        let ratio = if decodable > 0 {
            format!("{:.2}", magic as f64 / decodable as f64 * 65536.0)
        } else {
            "–".into()
        };
        let _ = writeln!(
            out,
            "| {name} | {n} | {} | {bound} | {} | {magic}/{decodable} | {ratio} |",
            pct(fp, n),
            pct(unknown, n)
        );
    }
    let ratio = if all_decodable > 0 {
        all_magic as f64 / all_decodable as f64 * 65536.0
    } else {
        f64::NAN
    };
    let _ = writeln!(
        out,
        "| all | | | | | {all_magic}/{all_decodable} | {ratio:.2} |"
    );
}

#[allow(clippy::too_many_arguments)]
fn summary(
    source: &Source,
    eval_seed: u32,
    ids_file: Option<&str>,
    key: &Key,
    seeds: Option<(Key, Key)>,
    pattern: Pattern,
    embedding: &Embedding,
    detector: Detector,
    images: &[ImageRecord],
    trials: &[Trial],
) -> String {
    let Detector {
        filter,
        scales,
        geometric,
        perspective,
        rotscale,
        sync,
        level,
        any_level,
        flips,
        p_value,
        downscales,
        tones,
        fallback,
        window,
        shifts,
        chip_grid,
        ..
    } = detector;
    let amplitudes = &embedding.amplitudes;
    let mut out = String::new();
    let _ = writeln!(out, "# rakkan PoC evaluation: {}\n", source.label());
    let _ = writeln!(out, "## Parameters\n");
    match seeds {
        None => {
            let (g0, g1) = chip_words(key);
            let _ = writeln!(
                out,
                "- Namespace `{}`, seed `{:#010x}`, chips G0 `{:#010x}`, G1 `{:#010x}`",
                rakkan_format::internals::NAMESPACE,
                key.seed(),
                g0,
                g1
            );
        }
        // Printed only with `--embed-seed` or `--detect-seed`.
        Some((e, d)) => {
            let ((e0, e1), (d0, d1)) = (chip_words(&e), chip_words(&d));
            let _ = writeln!(
                out,
                "- Embedded with seed `{:#010x}` (chips G0 `{:#010x}`, G1 `{:#010x}`), detected with seed `{:#010x}` (G0 `{:#010x}`, \
G1 `{:#010x}`), given by `--embed-seed` and `--detect-seed`; the seed of `{}` is `{:#010x}`",
                e.seed(),
                e0,
                e1,
                d.seed(),
                d0,
                d1,
                rakkan_format::internals::NAMESPACE,
                Key::poc().seed()
            );
        }
    }
    let tile = 8 * pattern.chip;
    let _ = writeln!(out, "- Magic `{:#06x}`, CRC-16/CCITT-FALSE, tile {tile} × {tile}, phase search over all {} offsets", rakkan_format::internals::MAGIC, tile * tile);
    // Printed only away from the defaults, so that a default run reproduces earlier summaries.
    if pattern != Pattern::default() {
        let _ = writeln!(
            out,
            "- Chip size {} × {} pixels, channel {}",
            pattern.chip,
            pattern.chip,
            pattern.channel.name()
        );
    }
    if filter != Prefilter::None {
        let _ = writeln!(
            out,
            "- Detector prefilter `{}` ({} × {} window); the embedding is unchanged",
            filter.name(),
            tile,
            tile
        );
    }
    if let Some(scales) = scales {
        // Every scale runs the whole search, with the maps of the synchronization if any.
        let maps = sync.map_or(1, |s| 1 + s.candidates + usize::from(s.windows > 0));
        let _ = writeln!(
            out,
            "- Scale search without the original size: {} candidates from {} to {:.4} (geometric), {} hypotheses per image{}; \
conditions none, resize-75 and resize-50 (as is) only",
            scales.len(),
            scales[0],
            scales[scales.len() - 1],
            scales.len() * maps * tile * tile,
            if maps > 1 { " at most (every scale runs the synchronization)" } else { "" }
        );
    }
    if let Some(f) = fallback {
        let maps = sync.map_or(1, |s| 1 + s.candidates + usize::from(s.windows > 0));
        let ran = trials.iter().filter(|t| t.stage == Some(2)).count();
        let _ = writeln!(
            out,
            "- Scale fallback (two stages): only when the search without it finds no passing hypothesis, the same search \
runs again under {} scales from {:.4} to {:.4} (geometric, without 1), up to {} more hypotheses per image; counts and \
passing hypotheses of both stages are pooled, so the p-value and the bound count every stage that ran; {ran} of {} trials \
ran the second stage",
            f.len(),
            f[0],
            f[f.len() - 1],
            f.len() * maps * tile * tile,
            trials.len()
        );
    }
    if let Some(px) = window {
        let _ = writeln!(out, "- Scale window: each scale `s` searches only the central round({px} · s) pixels per side (at most the image)");
    }
    if downscales && perspective {
        let _ = writeln!(
            out,
            "- Downscale-and-perspective conditions: a downscale to 75, 60 or 50 % without the original size \
(`resize-P`), alone or followed by a keystone whose top edge is 4 or 8 % shorter, cropped to the columns inside, or whose \
left edge is 4 % shorter, cropped to the rows inside; bilinear sampling; `+jpeg-75-420` adds JPEG 75 with 4:2:0 at the end"
        );
    } else if downscales {
        let _ = writeln!(
            out,
            "- Downscale conditions: none, JPEG 75 (4:2:0), and downscales to 75 % and 50 % without the original size by \
the Triangle filter (`resize-*`) and by Lanczos3 (`resize-lanczos-*`), each also followed by JPEG 75 with 4:2:0"
        );
    }
    if let Some(sync) = sync.as_ref().filter(|_| !any_level) {
        let identities = |t: &Trial| {
            scales.map_or(1, <[f64]>::len)
                + if t.stage == Some(2) {
                    fallback.map_or(0, <[f64]>::len)
                } else {
                    0
                }
        };
        let tried: usize = trials
            .iter()
            .map(|t| identities(t) + t.estimates.as_ref().map_or(0, Vec::len))
            .sum();
        let _ = writeln!(
            out,
            "- Synchronization: the tile lattice is estimated from the autocorrelation of the `wiener`-filtered central \
{w} × {w} pixels (at most), basis lengths and determinant within scales {} to {}, score at least {} of the best; \
the phase search runs under the identity and up to {} estimated maps, so up to {} hypotheses per image; {:.3} maps per \
trial on average",
            sync.min_scale,
            sync.max_scale,
            sync.min_relative_score,
            sync.candidates,
            (1 + sync.candidates) * tile * tile,
            tried as f64 / trials.len().max(1) as f64,
            w = sync.window,
        );
        if sync.windows > 0 {
            let _ = writeln!(
                out,
                "- Homography: the lattice is also estimated in a {n} × {n} grid of overlapping windows, a homography is fitted \
to the local maps, and the phase search also runs under it, so up to {} hypotheses per image",
                (2 + sync.candidates) * tile * tile,
                n = sync.windows
            );
        }
        if sync.reread {
            let _ = writeln!(
                out,
                "- Second reading: under a map that scales by less than 0.8, the phase search also runs after the prefilter of \
chip size 1, without correcting a bit, so up to {} more hypotheses per image",
                sync.searches().1 * tile * tile
            );
        }
        if sync.min_score > 0.0 {
            let _ = writeln!(
                out,
                "- Estimated maps also need a score of at least {}",
                sync.min_score
            );
        }
        if sync.harmonic {
            let _ = writeln!(
                out,
                "- Harmonic order: the maps that pass the floors are ordered by the share of the tile's harmonics \
(reciprocal-lattice points inside the chip's first zero) whose whitened power is positive"
            );
        }
        if sync.vote {
            let _ = writeln!(
                out,
                "- Peak voting: the lattices that most autocorrelation peaks vote for are also refined and scored"
            );
        }
        if let Some(wh) = sync.whiten {
            let _ = writeln!(
                out,
                "- Spectral whitening of the lattice estimate: each power-spectrum bin weighted by its ratio to the mean of \
the ring around it ({r} bins out, without its central 3 × 3), minus {}, clamped to [0, {}]",
                wh.floor,
                wh.cap,
                r = wh.radius,
            );
        }
    }
    if perspective && !downscales {
        let _ = writeln!(
            out,
            "- Perspective conditions: keystones whose top edge is 2, 4, 6, 8 or 12 % shorter, cropped to the columns \
inside, and whose left edge is 4 or 8 % shorter, cropped to the rows inside; bilinear sampling; `+jpeg-75-420` adds \
JPEG 75 with 4:2:0 after the distortion"
        );
    }
    if rotscale {
        let _ = writeln!(
            out,
            "- Rotation-and-scale conditions: rotations about the centre, isotropic scales (`scale-P`, to P %), shears \
(`shear+P`: x grows by P % of y), 1.2 times the width (`stretch-120x100`) and their combinations (scale, stretch and \
shear first, then the rotation), each cropped to the largest centred rectangle of the original's aspect inside the image \
of the original; keystones whose top edge is 4 % or 8 % shorter, cropped to the columns inside; bilinear sampling without \
a low-pass filter; `+jpeg-75-420` adds JPEG 75 with 4:2:0 after the distortion"
        );
    }
    if geometric {
        let _ = writeln!(
            out,
            "- Geometric conditions: rotations about the centre, cropped to the largest centred rectangle of the same \
aspect; 1.1 times the width; keystones whose top edge is 2 % or 4 % shorter, cropped to the columns inside; bilinear \
sampling; `+jpeg-75-420` adds JPEG 75 with 4:2:0 after the distortion"
        );
    }
    if let Some(level) = level {
        let d = match scales {
            Some(s) => LevelDetector::new(level).with_scales(s.to_vec()),
            None => LevelDetector::new(level),
        };
        let p = level.pattern();
        let _ = writeln!(
            out,
            "- Robustness level `{}` (section 16 of the spec): A = {}, chip size {}, channel {}, code {}, up to {} corrected \
bits, prefilter `{}`, {}; at most {} hypotheses per image, fair-coin bound {:.3e} per image",
            level.name(),
            level.amplitude(),
            p.chip,
            p.channel.name(),
            level.code().name(),
            level.max_errors(),
            d.filter.name(),
            d.sync.map_or("no synchronization".into(), |s| {
                let h = if s.windows > 0 { format!(" and a homography from {0} × {0} windows", s.windows) } else { String::new() };
                format!("synchronization with up to {} maps{h}", s.candidates)
            }) + &d.scales.as_ref().map_or(String::new(), |s| format!(", under {} scales", s.len())),
            d.hypotheses(),
            d.fair_coin_bound()
        );
    }
    if any_level {
        let parts: Vec<String> = any_level_detectors()
            .iter()
            .map(|d| {
                format!(
                    "level `{}` ({} hypotheses, {} syndromes)",
                    d.level.name(),
                    d.hypotheses(),
                    d.decoder.syndromes()
                )
            })
            .collect();
        let bound: f64 = any_level_detectors()
            .iter()
            .map(LevelDetector::fair_coin_bound)
            .sum();
        let _ = writeln!(
            out,
            "- Detection without knowing the level: the searches of {} are pooled, fair-coin bound {bound:.3e} per image; \
the options above set the embedding only",
            parts.join(" and ")
        );
    }
    if flips {
        let _ = writeln!(
            out,
            "- Chip-flip conditions: the embedded change of chosen chip blocks negated (`flip-*`) or removed (`erase-*`): \
random blocks with the given probability (nested draws), the blocks of the left given percent of block columns, or every \
block of payload positions {:?} (the first 1, 2 or 3); unmarked images are run unchanged only",
            FLIP_POSITIONS
        );
    }
    if let Some(dec) = embedding.decoder.as_ref().filter(|_| !any_level) {
        // Every map of the synchronization, the homography from windows included.
        let each = scales.map_or(1, |s| s.len()) * tile * tile;
        let (corrected, exact) = sync.map_or((1, 0), |s| s.searches());
        let (hyps, exact) = (each * corrected, each * exact);
        let n = dec.syndromes();
        let _ = writeln!(
            out,
            "- Packet code `{}` (head bits: {}); soft-decision decoder correcting up to {} bits before the check. \
It accepts {n} syndromes, so if the read bits were fair coins a hypothesis would pass with {n} · 2⁻³² = {:.3e} and an \
image ({hyps} hypotheses{}) with about {:.3e}. The magic-only column counts hypotheses whose head bits are \
those of the packet of the ID as read, before correction",
            dec.code().name(),
            match dec.code() {
                Code::Plain => "the magic",
                Code::Parity => "16 parity bits over ID and CRC",
                other => panic!("no description of the head bits of {other:?}"),
            },
            dec.max_errors(),
            n as f64 / 4_294_967_296.0,
            if exact > 0 {
                format!(", and {exact} of the second reading, which accept 1 syndrome")
            } else {
                String::new()
            },
            (hyps * n + exact) as f64 / 4_294_967_296.0
        );
    }
    if let Some(m) = embedding.masking {
        let _ = writeln!(
            out,
            "- Texture masking: amplitude `min({}, ⌊G · √((v + {}) / {}) / 16⌋)` per pixel, `v` the floored variance of the \
original plane over the 7 × 7 window (edges clamped); the column A below is the gain G in sixteenths of a level",
            m.max, m.knee, m.knee
        );
    }
    if let Some(c) = embedding.channel {
        let _ = writeln!(
            out,
            "- Embedded channel (experiment, `--embed-channel`, section 10 of the spec): {}; amplitude `⌊(g · W_c + d) / 65536⌋` \
per pixel and channel, `g` the gain in 256ths of a level, `W_c` the channel's weight in 256ths and `d` the fixed 16-bit \
threshold of the pixel; the detector reads the {} plane of the image it receives; the reference of `--equal` is the uniform \
embedding in {}",
            c.name(),
            c.name(),
            pattern.channel.name()
        );
    }
    if tones {
        let _ = writeln!(
            out,
            "- Colour-correction conditions: none, JPEG 75 (4:2:0, 4:4:4), JPEG 50 (4:2:0), gamma 0.8 and 1.25, white balance \
with R × 1.08 and B × 0.92 (`balance-108`) and the reverse (`balance-92`), saturation 1.25 and 0.8 about BT.601 luma, each \
also followed by JPEG 75 with 4:2:0"
        );
    }
    if shifts {
        let _ = writeln!(out, "- Shift conditions: (ox, oy) columns and rows removed at the top left, for (0, 0), (1, 3), (2, 1) and (3, 2), each also followed by JPEG 75 with 4:2:0");
    }
    if chip_grid {
        let _ = writeln!(
            out,
            "- Chip-grid statistic (experiment, `--chip-grid`): per trial and searched map, the mean squared difference of the \
prefiltered plane between neighbouring columns (rows) per x mod c (y mod c), and per x mod lcm(c, 8) (y mod lcm(c, 8)), in \
`chip_grid` of trials.jsonl; computed without the key"
        );
    }
    if let Some(p) = embedding.fixed_px {
        let _ = writeln!(
            out,
            "- Fixed pixels (experiment, `--fixed-px {p}`): embedded on a grey canvas whose shorter side is {p} pixels, the change \
resized to the image (Triangle) and added; detected after resizing the image so that its shorter side is {p} (one factor of \
the scale search)"
        );
    }
    if let Some(equal) = embedding.equal {
        let chosen: Vec<f64> = images
            .iter()
            .flat_map(|r| r.gains.iter().flatten().flatten().copied())
            .collect();
        let _ = writeln!(
            out,
            "- Gains chosen per image (`--equal`): for the column A below, {}; {} gains chosen, mean {:.3} levels, {} images \
without one",
            match equal {
                Equal::Ssim => "the largest gain whose SSIM against the original is at least that of the uniform embedding at amplitude A",
                Equal::Zmin => "the smallest gain whose Z_min on the untransformed image reaches that of the uniform embedding at amplitude A",
            },
            chosen.len(),
            chosen.iter().sum::<f64>() / chosen.len().max(1) as f64,
            images.iter().flat_map(|r| r.gains.iter().flatten()).filter(|g| g.is_none()).count()
        );
    }
    match ids_file {
        None => {
            let _ = writeln!(out, "- Amplitudes {:?}; evaluation seed `{eval_seed:#010x}` (IDs: successive xorshift32 outputs, one per image)", amplitudes);
        }
        Some(path) => {
            let _ = writeln!(
                out,
                "- Amplitudes {:?}; IDs from `{path}`, one per image in order",
                amplitudes
            );
        }
    }
    let _ = writeln!(out, "- Images: {}, {} images", source.label(), images.len());
    if let Some((w, h)) = embedding.fit {
        let _ = writeln!(
            out,
            "- Fitted to {w} × {h} before embedding: each source image scaled (Lanczos3) to the smallest size covering it, \
then the centre taken; the recorded digests are those of the fitted images"
        );
    }
    let _ = writeln!(out, "- Crop: central 75 % and 50 %, offset floor((W − w) / 2); resize filter: {RESIZE_FILTER_NAME}");
    let _ = writeln!(
        out,
        "- JPEG encoder: {JPEG_ENCODER}; 4:2:0 uses box-averaged chroma; decoder: {JPEG_DECODER}"
    );
    let _ = writeln!(out, "- `resize-*-restored` is assisted: it scales back to the known original size before detection");

    let mut crops: Vec<String> = trials
        .iter()
        .filter_map(|t| {
            t.crop_mod8
                .map(|(x, y)| format!("{} → ({x}, {y})", t.condition))
        })
        .collect();
    crops.sort();
    crops.dedup();
    let _ = writeln!(out, "- Crop offsets mod 8: {}", crops.join(", "));

    let _ = writeln!(
        out,
        "\n## PSNR of the marked PNG against the original (R, G, B)\n"
    );
    let _ = writeln!(
        out,
        "| A | n | Mean dB | Min dB | Max dB |\n|---|---|---|---|---|"
    );
    for (i, a) in amplitudes.iter().enumerate() {
        let v: Vec<f64> = images.iter().map(|r| r.psnr[i]).collect();
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        let min = v.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let _ = writeln!(
            out,
            "| {a} | {} | {mean:.2} | {min:.2} | {max:.2} |",
            v.len()
        );
    }
    if embedding.ssim {
        let _ = writeln!(
            out,
            "\n## SSIM of the marked PNG against the original (mean of R, G and B; 11 × 11 Gaussian window, σ = 1.5)\n"
        );
        let _ = writeln!(out, "| A | n | Mean | Min | Max |\n|---|---|---|---|---|");
        for (i, a) in amplitudes.iter().enumerate() {
            let v: Vec<f64> = images
                .iter()
                .map(|r| r.ssim.as_ref().expect("SSIM was measured")[i])
                .collect();
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            let min = v.iter().cloned().fold(f64::INFINITY, f64::min);
            let max = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let _ = writeln!(
                out,
                "| {a} | {} | {mean:.5} | {min:.5} | {max:.5} |",
                v.len()
            );
        }
    }

    // τ rule: the smallest threshold above every Z_min of a hypothesis that passed on an
    // unmarked trial. If none passed, the data give no reason to raise τ above 0.
    let unmarked_pass: Vec<f64> = trials
        .iter()
        .filter(|t| t.amplitude.is_none())
        .flat_map(|t| t.detection.passing.iter().map(|p| p.z_min))
        .collect();
    let chosen = unmarked_pass
        .iter()
        .cloned()
        .fold(None, |m: Option<f64>, z| Some(m.map_or(z, |m| m.max(z))));

    let _ = writeln!(out, "\n## Results at τ = 0\n");
    tables(trials, amplitudes, 0.0, &mut out);
    let _ = writeln!(out, "\n## Threshold τ\n");
    let _ = writeln!(
        out,
        "Rule: τ is set just above the largest Z_min of any hypothesis that passed magic and CRC on an unmarked trial; \
if no such hypothesis exists, τ stays 0."
    );
    match chosen {
        None => {
            let _ = writeln!(out, "\nNo hypothesis passed on any unmarked trial, so the chosen τ is 0 and the results above apply unchanged.");
        }
        Some(z) => {
            let tau = z.next_up();
            let _ = writeln!(
                out,
                "\n{} unmarked hypotheses passed; largest Z_min {z:.4}, so τ = {tau:.4}.\n",
                unmarked_pass.len()
            );
            let _ = writeln!(out, "## Results at τ = {tau:.4}\n");
            tables(trials, amplitudes, tau, &mut out);
        }
    }
    if p_value {
        p_value_section(trials, &mut out);
    }
    if let Some(t_min) = detector.drop_smooth {
        let count = |marked: bool| {
            let ts: Vec<&Trial> = trials
                .iter()
                .filter(|t| {
                    t.amplitude.is_some() == marked
                        && t.smooth.as_ref().is_some_and(|s| !s.1.is_empty())
                })
                .collect();
            (
                ts.len(),
                ts.iter()
                    .map(|t| t.smooth.as_ref().map_or(0, |s| s.1.len()))
                    .sum::<usize>(),
            )
        };
        let ((mt, mh), (ut, uh)) = (count(true), count(false));
        let _ = writeln!(
            out,
            "\n## Smooth packets ignored (`--drop-smooth {t_min}`)\n\nPassing hypotheses whose packet's sign pattern has smoothness at \
least {t_min} were ignored before the decision: {uh} in {ut} unmarked trials, {mh} in {mt} marked trials. The tables above count \
the decisions without them."
        );
    }
    out
}

/// The `--p-value` section: the syndrome weights of the unmarked hypotheses against the
/// binomial `B(32, 1/2)` of the fair-coin model, and the p-values of the unmarked trials
/// against their nominal rates (spec section 6, "p-value").
fn p_value_section(trials: &[Trial], out: &mut String) {
    let unmarked: Vec<&Trial> = trials.iter().filter(|t| t.amplitude.is_none()).collect();
    let mut weights = [0usize; 33];
    for t in &unmarked {
        for (a, b) in weights.iter_mut().zip(t.detection.syndrome_weights) {
            *a += b;
        }
    }
    let total: usize = weights.iter().sum();
    let _ = writeln!(out, "\n## p-values\n");
    let _ = writeln!(
        out,
        "Fair-coin model: at each hypothesis the 32 check bits disagree with those recomputed from the read ID in `w` \
places, `w ~ B(32, 1/2)`. Observed: the {total} decodable hypotheses of the {} unmarked trials. A ratio above 1 means \
more hypotheses came that close to a packet than the model predicts.\n",
        unmarked.len()
    );
    let _ = writeln!(out, "| w at most | Hypotheses | Expected | Ratio |");
    let _ = writeln!(out, "|---|---|---|---|");
    let mut cum = 0usize;
    for (w, &n) in weights.iter().enumerate().take(13) {
        cum += n;
        let expected = total as f64 * internals::binomial32_cdf(w as u32);
        let ratio = if expected > 0.0 {
            format!("{:.2}", cum as f64 / expected)
        } else {
            "–".into()
        };
        let _ = writeln!(out, "| {w} | {cum} | {expected:.3} | {ratio} |");
    }
    let n = unmarked.len();
    let _ = writeln!(
        out,
        "\nUnmarked trials with p ≤ α: a calibrated p-value gives at most `α · n` (n = {n}); a count above it shows the \
p-value too small.\n"
    );
    let _ = writeln!(out, "| α | Trials with p ≤ α | α · n |");
    let _ = writeln!(out, "|---|---|---|");
    for alpha in [1.0, 0.5, 0.2, 0.1, 0.05, 0.01, 0.001] {
        let k = unmarked
            .iter()
            .filter(|t| t.detection.p_value() <= alpha)
            .count();
        let _ = writeln!(out, "| {alpha} | {k} | {:.2} |", alpha * n as f64);
    }
    let smallest = unmarked
        .iter()
        .map(|t| t.detection.p_value())
        .fold(f64::INFINITY, f64::min);
    let detected: Vec<f64> = trials
        .iter()
        .filter(|t| {
            t.amplitude.is_some() && matches!(t.detection.decide(0.0), Decision::Detected(_))
        })
        .map(|t| t.detection.p_value())
        .collect();
    let largest = detected.iter().cloned().fold(0.0, f64::max);
    let _ = writeln!(
        out,
        "\nSmallest p-value of an unmarked trial: {smallest:.3e}. Marked trials detected at τ = 0: {}, largest p-value among \
them {largest:.3e}.",
        detected.len()
    );
}

// ---------------------------------------------------------------------------------------

/// The flags that `--level` stands for.
fn level_flags(level: Level) -> Vec<String> {
    let d = LevelDetector::new(level);
    let p = level.pattern();
    let mut flags = vec![
        "--amplitudes".to_string(),
        level.amplitude().to_string(),
        "--chip".into(),
        p.chip.to_string(),
        "--channel".into(),
        p.channel.name().into(),
        "--prefilter".into(),
        d.filter.name().into(),
        "--code".into(),
        level.code().name().into(),
        "--correct".into(),
        level.max_errors().to_string(),
    ];
    if let Some(s) = d.sync {
        flags.extend(["--sync".into(), s.candidates.to_string()]);
        if let Some(w) = s.whiten {
            flags.extend([
                "--sync-whiten".into(),
                format!("{},{},{}", w.radius, w.floor, w.cap),
            ]);
        }
        if s.min_score > 0.0 {
            flags.extend(["--sync-min-score".into(), s.min_score.to_string()]);
        }
        if s.windows > 0 {
            flags.extend(["--sync-windows".into(), s.windows.to_string()]);
        }
        let d = Sync::default();
        if (s.min_scale, s.max_scale) != (d.min_scale, d.max_scale) {
            flags.extend([
                "--sync-scales".into(),
                format!("{},{}", s.min_scale, s.max_scale),
            ]);
        }
        if s.dense {
            flags.push("--sync-dense".into());
        }
        if s.harmonic {
            flags.push("--sync-harmonic".into());
        }
        if s.vote {
            flags.push("--sync-vote".into());
        }
        if s.reread {
            flags.push("--sync-reread".into());
        }
    }
    flags
}

/// The flags that `--level` stands for, besides `--masking`, which it excludes, and
/// `--scale-search`, which it allows (the search then runs under the level) but which unsets
/// the default level when given without `--level`.
const LEVEL_SET: [&str; 17] = [
    "--chip",
    "--channel",
    "--prefilter",
    "--amplitudes",
    "--masking",
    "--code",
    "--correct",
    "--sync",
    "--sync-whiten",
    "--sync-min-score",
    "--sync-windows",
    "--sync-scales",
    "--sync-dense",
    "--sync-harmonic",
    "--sync-vote",
    "--sync-reread",
    "--scale-search",
];

/// Resolves `--level`, `--legacy` and the default level: returns the level the run stands
/// for, with its flags appended to `args`, and whether `--legacy` was given. A run with
/// `--level X` stands for `X`; one with none of [`LEVEL_SET`] and no `--legacy` stands for
/// [`Level::default`], so that a run without options is `--level L`.
fn resolve_level(args: &mut Vec<String>) -> Result<(Option<Level>, bool), String> {
    let legacy = args.iter().any(|a| a == "--legacy");
    let named = match args.iter().position(|a| a == "--level") {
        None => None,
        Some(i) => {
            let name = args.get(i + 1).ok_or("--level needs a value")?;
            Some(Level::from_name(name).ok_or(format!("--level {name}: expected L, M or H"))?)
        }
    };
    // `--scale-search` runs under a named level; without one it leaves the level unset, as
    // the other flags do. `--amplitudes none` (unmarked trials only) is allowed with a level.
    let unmarked_only = args
        .windows(2)
        .any(|w| w[0] == "--amplitudes" && w[1] == "none");
    let given = LEVEL_SET
        .iter()
        .filter(|f| {
            named.is_none()
                || (**f != "--scale-search" && !(unmarked_only && **f == "--amplitudes"))
        })
        .find(|f| args.iter().any(|a| a == *f));
    let level = match (named, given) {
        (Some(_), _) if legacy => return Err("--legacy is not allowed with --level".into()),
        (Some(_), Some(flag)) => {
            return Err(format!("{flag} is not allowed with --level, which sets it"))
        }
        (Some(level), None) => Some(level),
        (None, None) if !legacy => Some(Level::default()),
        (None, _) => None,
    };
    if let Some(level) = level {
        args.extend(level_flags(level));
    }
    Ok((level, legacy))
}

fn parse_hex(s: &str) -> Result<u32, String> {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).map_err(|e| format!("{s}: {e}"))
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}\n\n{USAGE}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let (level, legacy) = resolve_level(&mut args)?;
    let any_level = args.iter().any(|a| a == "--any-level");
    if any_level && level.is_none() {
        return Err("--any-level needs --level, or none of the flags it stands for".into());
    }
    // Each flag of `--level` that is not given takes the value of the default level, unless
    // `--legacy`; with no such flag the arguments already carry the default level's flags.
    let base = (!legacy).then(Level::default);
    let args = args;
    let get = |flag: &str| -> Option<String> {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).cloned()
    };
    let out = PathBuf::from(get("--out").ok_or("--out is required")?);
    let eval_seed = get("--eval-seed")
        .map(|s| parse_hex(&s))
        .transpose()?
        .unwrap_or(DEFAULT_EVAL_SEED);
    let threads = match get("--threads") {
        Some(s) => s.parse::<usize>().map_err(|e| e.to_string())?.max(1),
        None => std::thread::available_parallelism().map_or(1, |n| n.get()),
    };
    let fit_dims = get("--fit").map(|s| parse_dims(&s)).transpose()?;
    let default_size = fit_dims.map_or(512, |(w, h)| w.max(h));
    let size = || {
        get("--size").map_or(Ok(default_size), |s| {
            s.parse().map_err(|_| format!("--size {s}: not a size"))
        })
    };
    let image_seed = || {
        get("--image-seed")
            .map(|s| parse_hex(&s))
            .transpose()
            .map(|s| s.unwrap_or(DEFAULT_IMAGE_SEED))
    };
    let source = match (get("--synthetic"), get("--periodic"), get("--images")) {
        (Some(n), None, None) => Source::Synthetic {
            count: n
                .parse()
                .map_err(|_| format!("--synthetic {n}: not a count"))?,
            size: size()?,
            seed: image_seed()?,
        },
        (None, Some(n), None) => Source::Periodic {
            count: n
                .parse()
                .map_err(|_| format!("--periodic {n}: not a count"))?,
            size: size()?,
            seed: image_seed()?,
        },
        (None, None, Some(dir)) => Source::Directory(dir.into()),
        _ => return Err("give exactly one of --synthetic, --periodic and --images".into()),
    };
    if args.iter().any(|a| a == "--write-sources") {
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        for i in 0..source.len()? {
            let src = source.load(i)?;
            let name = format!(
                "{i:03}-{}.png",
                src.origin.split(':').nth(1).unwrap_or("image")
            );
            std::fs::write(out.join(&name), encode_png(&src.image))
                .map_err(|e| format!("{name}: {e}"))?;
        }
        return Ok(());
    }

    let chip = get("--chip").map_or(Ok(base.map_or(1, |l| l.pattern().chip)), |s| {
        s.parse::<usize>()
            .map_err(|_| format!("--chip {s}: not a size"))
    })?;
    if chip == 0 {
        return Err("--chip must be at least 1".into());
    }
    let channel = match get("--channel").as_deref() {
        None => base.map_or(Channel::Blue, |l| l.pattern().channel),
        Some("blue") => Channel::Blue,
        Some("luma") => Channel::Luma,
        Some(other) => return Err(format!("--channel {other}: expected blue or luma")),
    };
    let pattern = Pattern { chip, channel };
    let scales = match get("--scale-search") {
        None => None,
        Some(s) => match s.parse::<f64>() {
            Ok(step) if step > 0.0 && step < 0.5 => Some(scale_grid(step)),
            _ => {
                return Err(format!(
                    "--scale-search {s}: expected a step between 0 and 0.5"
                ))
            }
        },
    };
    let filter = match get("--prefilter").as_deref() {
        // Without `--level`, the scale search uses no prefilter.
        None => match base {
            Some(l) if scales.is_none() => LevelDetector::new(l).filter,
            _ => Prefilter::None,
        },
        Some("none") => Prefilter::None,
        Some("highpass") => Prefilter::HighPass,
        Some("wiener") => Prefilter::Wiener,
        Some(other) => {
            return Err(format!(
                "--prefilter {other}: expected none, highpass or wiener"
            ))
        }
    };
    let amplitudes = match get("--amplitudes") {
        None => base.map_or(LEGACY_AMPLITUDES.to_vec(), |l| vec![l.amplitude()]),
        // Unmarked trials only: no marked variant is embedded or detected.
        Some(s) if s == "none" => Vec::new(),
        Some(s) => {
            let v: Vec<u8> = s
                .split(',')
                .map(|a| a.parse::<u8>().ok().filter(|&a| a > 0))
                .collect::<Option<_>>()
                .ok_or(format!(
                    "--amplitudes {s}: expected comma-separated values from 1 to 255"
                ))?;
            let mut sorted = v.clone();
            sorted.sort();
            sorted.dedup();
            if sorted.len() != v.len() {
                return Err(format!("--amplitudes {s}: values repeat"));
            }
            v
        }
    };
    let masking = match get("--masking").as_deref() {
        None => None,
        Some("texture") => Some(TEXTURE_MASKING),
        Some(other) => return Err(format!("--masking {other}: expected texture")),
    };
    let embed_channel = match get("--embed-channel").as_deref() {
        None => None,
        Some("blue") => Some(Channel::Blue),
        Some("luma") => Some(Channel::Luma),
        Some(other) => return Err(format!("--embed-channel {other}: expected blue or luma")),
    };
    if embed_channel.is_some()
        && (masking.is_some() || args.iter().any(|a| a == "--any-level" || a == "--flips"))
    {
        return Err(
            "--embed-channel is not implemented with --masking, --any-level or --flips".into(),
        );
    }
    let equal = match (
        get("--equal").as_deref(),
        masking.is_some() || embed_channel.is_some(),
    ) {
        (None, _) => None,
        (Some(_), false) => return Err("--equal needs --masking or --embed-channel".into()),
        (Some("ssim"), _) => Some(Equal::Ssim),
        (Some("zmin"), _) => Some(Equal::Zmin),
        (Some(other), _) => return Err(format!("--equal {other}: expected ssim or zmin")),
    };
    // Without `--code`, masking keeps the plain packet, the packet of the masked runs in the
    // reports.
    let base_code = base.filter(|_| masking.is_none());
    let code = match get("--code").as_deref() {
        None => base_code.map_or(Code::Plain, Level::code),
        Some("plain") => Code::Plain,
        Some("parity") => Code::Parity,
        Some(other) => return Err(format!("--code {other}: expected plain or parity")),
    };
    let correct = match get("--correct") {
        None => None,
        Some(s) => match s.parse::<u32>() {
            Ok(t) if t <= 4 => Some(t),
            _ => return Err(format!("--correct {s}: expected 0 to 4")),
        },
    };
    let geometric = args.iter().any(|a| a == "--geometric");
    let perspective = args.iter().any(|a| a == "--perspective");
    if perspective && (geometric || args.iter().any(|a| a == "--flips" || a == "--scale-search")) {
        return Err(
            "--perspective is not implemented with --geometric, --flips or --scale-search".into(),
        );
    }
    let flips = args.iter().any(|a| a == "--flips");
    if flips && (geometric || scales.is_some()) {
        return Err("--flips is not implemented with --geometric or --scale-search".into());
    }
    let whiten = match get("--sync-whiten") {
        None => None,
        Some(s) => {
            let v: Vec<&str> = s.split(',').collect();
            let parsed = match v[..] {
                [r, f, c] => (|| {
                    Some((
                        r.parse::<usize>().ok()?,
                        f.parse::<f64>().ok()?,
                        c.parse::<f64>().ok()?,
                    ))
                })(),
                _ => None,
            };
            match parsed {
                Some((radius, floor, cap)) if radius >= 2 && floor >= 0.0 && cap > 0.0 && cap.is_finite() => {
                    Some(Whiten { radius, floor, cap })
                }
                _ => {
                    return Err(format!(
                        "--sync-whiten {s}: expected RADIUS,FLOOR,CAP with RADIUS at least 2, FLOOR at least 0 and CAP above 0"
                    ))
                }
            }
        }
    };
    let min_score = match get("--sync-min-score") {
        None => 0.0,
        Some(s) => match s.parse::<f64>() {
            Ok(v) if (0.0..1.0).contains(&v) => v,
            _ => {
                return Err(format!(
                    "--sync-min-score {s}: expected a score from 0 to below 1"
                ))
            }
        },
    };
    let windows = match get("--sync-windows") {
        None => 0,
        Some(s) => match s.parse::<usize>() {
            Ok(n) if (2..=8).contains(&n) => n,
            _ => return Err(format!("--sync-windows {s}: expected 2 to 8")),
        },
    };
    if windows > 0 && get("--sync").is_none() {
        return Err("--sync-windows needs --sync".into());
    }
    let sync_scales = match get("--sync-scales") {
        None => (Sync::default().min_scale, Sync::default().max_scale),
        Some(s) => match s
            .split_once(',')
            .and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)))
        {
            Some((lo, hi)) if lo > 0.0 && lo < 1.0 && hi > 1.0 && hi.is_finite() => (lo, hi),
            _ => {
                return Err(format!(
                    "--sync-scales {s}: expected MIN,MAX with 0 < MIN < 1 < MAX"
                ))
            }
        },
    };
    let (harmonic, vote, reread) = (
        args.iter().any(|a| a == "--sync-harmonic"),
        args.iter().any(|a| a == "--sync-vote"),
        args.iter().any(|a| a == "--sync-reread"),
    );
    if (harmonic || vote || reread) && get("--sync").is_none() {
        return Err(
            "--sync-harmonic, --sync-vote and --sync-reread need --sync or --level H".into(),
        );
    }
    if (get("--sync-scales").is_some() || args.iter().any(|a| a == "--sync-dense"))
        && get("--sync").is_none()
    {
        return Err("--sync-scales and --sync-dense need --sync or --level H".into());
    }
    let sync = match get("--sync") {
        None => None,
        Some(s) => match s.parse::<usize>() {
            Ok(k) if k >= 1 => Some(Sync {
                candidates: k,
                whiten,
                min_score,
                windows,
                min_scale: sync_scales.0,
                max_scale: sync_scales.1,
                dense: args.iter().any(|a| a == "--sync-dense"),
                harmonic,
                vote,
                reread,
                ..Sync::default()
            }),
            _ => return Err(format!("--sync {s}: expected a count of at least 1")),
        },
    };
    if (whiten.is_some() || min_score > 0.0) && sync.is_none() {
        return Err("--sync-whiten and --sync-min-score need --sync or --level H".into());
    }
    if scales.is_some() && (geometric || any_level) {
        return Err("--geometric and --any-level are not implemented with --scale-search".into());
    }
    let downscales = args.iter().any(|a| a == "--downscales");
    let tones = args.iter().any(|a| a == "--colour-shifts");
    if tones
        && (geometric
            || flips
            || perspective
            || downscales
            || scales.is_some()
            || args.iter().any(|a| a == "--rotscale"))
    {
        return Err("--colour-shifts is not implemented with --geometric, --flips, --perspective, --downscales, --rotscale or --scale-search".into());
    }
    if downscales && (geometric || flips) {
        return Err("--downscales is not implemented with --geometric or --flips".into());
    }
    let rotscale = args.iter().any(|a| a == "--rotscale");
    if rotscale && (geometric || flips || perspective || downscales || scales.is_some()) {
        return Err("--rotscale is not implemented with --geometric, --flips, --perspective, --downscales or --scale-search".into());
    }
    // The second stage searches the scales below 1 only: the factor 1 is the first stage.
    let fallback = match get("--scale-fallback") {
        None => None,
        Some(s) => match s.parse::<f64>() {
            Ok(step) if step > 0.0 && step < 0.5 => Some(scale_grid(step)[1..].to_vec()),
            _ => {
                return Err(format!(
                    "--scale-fallback {s}: expected a step between 0 and 0.5"
                ))
            }
        },
    };
    if fallback.is_some() && (scales.is_some() || any_level) {
        return Err(
            "--scale-fallback is not implemented with --scale-search or --any-level".into(),
        );
    }
    let window = match get("--scale-window") {
        None => None,
        Some(s) => match s.parse::<usize>() {
            Ok(px) if px >= 64 && (fallback.is_some() || scales.is_some()) => Some(px),
            _ => return Err(format!("--scale-window {s}: expected at least 64 pixels, with --scale-search or --scale-fallback")),
        },
    };
    // Without --code and --correct, `--legacy` and masking keep the check of section 6.
    let coded = args.iter().any(|a| a == "--code") || correct.is_some() || base_code.is_some();
    let decoder = coded.then(|| {
        Decoder::new(
            code,
            correct.unwrap_or(base_code.map_or(0, Level::max_errors)),
        )
    });
    let fixed_px = match get("--fixed-px") {
        None => None,
        Some(s) => match s.parse::<usize>() {
            Ok(p) if p >= 64 => Some(p),
            _ => return Err(format!("--fixed-px {s}: expected at least 64 pixels")),
        },
    };
    if fixed_px.is_some()
        && (scales.is_some()
            || fallback.is_some()
            || masking.is_some()
            || embed_channel.is_some()
            || flips
            || args.iter().any(|a| a == "--any-level"))
    {
        return Err("--fixed-px is not implemented with --scale-search, --scale-fallback, --any-level, --masking, --embed-channel or --flips".into());
    }
    let embedding = Embedding {
        amplitudes,
        masking,
        equal,
        channel: embed_channel,
        ssim: args.iter().any(|a| a == "--ssim"),
        decoder,
        fit: fit_dims,
        fixed_px,
    };

    // `--embed-seed` and `--detect-seed`: keys from raw seeds, for marks of one seed read with
    // another (`docs/contributing/results/2026-12-03-format-seeds.md`); either defaults to `rakkan-poc`.
    let seed_key = |flag: &str| -> Result<Option<Key>, String> {
        get(flag)
            .map(|s| {
                NonZeroU32::new(parse_hex(&s)?)
                    .map(Key::from_seed)
                    .ok_or(format!("{flag} must be nonzero"))
            })
            .transpose()
    };
    let (embed_seed, detect_seed) = (seed_key("--embed-seed")?, seed_key("--detect-seed")?);
    let key = detect_seed.unwrap_or_else(Key::poc);
    let embed_key = embed_seed.unwrap_or_else(Key::poc);
    let seeds = (embed_seed.is_some() || detect_seed.is_some()).then_some((embed_key, key));
    let count = source.len()?;
    let mut ids = Prng::new(eval_seed);
    if ids.0 != eval_seed {
        return Err("--eval-seed must be nonzero".into());
    }
    let ids_file = get("--ids");
    let ids: Vec<u32> = match &ids_file {
        None => (0..count).map(|_| ids.next()).collect(),
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("--ids {path}: {e}"))?;
            let listed = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| {
                    l.parse::<u32>()
                        .map_err(|_| format!("--ids {path}: {l}: not a decimal ID"))
                })
                .collect::<Result<Vec<u32>, String>>()?;
            if listed.len() < count {
                return Err(format!(
                    "--ids {path}: {} IDs for {count} images",
                    listed.len()
                ));
            }
            listed[..count].to_vec()
        }
    };

    let diagnose = args.iter().any(|a| a == "--sync-diagnose");
    if diagnose && sync.is_none() {
        return Err("--sync-diagnose needs --sync or --level H".into());
    }
    let p_value = args.iter().any(|a| a == "--p-value");
    let shifts = args.iter().any(|a| a == "--shifts");
    if shifts
        && (geometric
            || flips
            || perspective
            || downscales
            || tones
            || rotscale
            || scales.is_some())
    {
        return Err(
            "--shifts is not implemented with any other condition set or --scale-search".into(),
        );
    }
    let chip_grid = args.iter().any(|a| a == "--chip-grid");
    if chip_grid && (scales.is_some() || fallback.is_some() || any_level) {
        return Err(
            "--chip-grid is not implemented with --scale-search, --scale-fallback or --any-level"
                .into(),
        );
    }
    let drop_smooth = match get("--drop-smooth") {
        None => None,
        Some(s) => match s.parse::<u32>() {
            Ok(t @ 1..=128) => Some(t),
            _ => return Err(format!("--drop-smooth {s}: expected 1 to 128")),
        },
    };
    let detector = Detector {
        filter,
        scales: scales.as_deref(),
        geometric,
        perspective,
        rotscale,
        sync,
        level,
        any_level,
        flips,
        diagnose,
        p_value,
        downscales,
        tones,
        fallback: fallback.as_deref(),
        window,
        drop_smooth,
        shifts,
        chip_grid,
    };
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<ImageOutcome>>> = Mutex::new((0..count).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..threads.min(count.max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count {
                    break;
                }
                let r = source
                    .load(i)
                    .map(|src| match embedding.fit {
                        None => src,
                        Some((w, h)) => {
                            let image = fit(&src.image, w, h);
                            SourceImage {
                                origin: src.origin,
                                sha256: sha256_hex(&encode_png(&image)),
                                image,
                            }
                        }
                    })
                    .and_then(|src| {
                        run_image(
                            &key, &embed_key, pattern, &embedding, detector, &src, ids[i], i,
                        )
                    });
                eprintln!("image {}/{count} done", i + 1);
                results.lock().unwrap()[i] = Some(r);
            });
        }
    });
    let mut images = Vec::new();
    let mut trials = Vec::new();
    for r in results.into_inner().unwrap() {
        let (img, t) = r.expect("every image was processed")?;
        images.push(img);
        trials.extend(t);
    }

    let mut jsonl = String::new();
    for t in &trials {
        jsonl.push_str(&trial_json(t, &images));
        jsonl.push('\n');
    }
    let mut image_lines = String::new();
    for (i, r) in images.iter().enumerate() {
        let by_amplitude = |v: &[f64]| {
            // A masked embedding with a small gain can leave an image unchanged, which makes
            // its PSNR infinite; JSON has no infinity, so that is written as null.
            let value = |p: &f64| {
                if p.is_finite() {
                    p.to_string()
                } else {
                    "null".into()
                }
            };
            embedding
                .amplitudes
                .iter()
                .zip(v)
                .map(|(a, p)| format!("\"{a}\":{}", value(p)))
                .collect::<Vec<_>>()
                .join(",")
        };
        // Written only with --ssim, so that other runs keep their earlier output.
        let mut ssim = r.ssim.as_ref().map_or(String::new(), |s| {
            format!(",\"ssim_by_amplitude\":{{{}}}", by_amplitude(s))
        });
        // Written only with --equal: the gain chosen for each amplitude, in levels.
        if let Some(g) = &r.gains {
            let gains: Vec<f64> = g.iter().map(|g| g.unwrap_or(f64::NAN)).collect();
            let _ = write!(ssim, ",\"gain_by_amplitude\":{{{}}}", by_amplitude(&gains));
        }
        let _ = writeln!(
            image_lines,
            "{{\"image\":{i},\"origin\":{:?},\"sha256\":\"{}\",\"embedded_id\":{},\"psnr_by_amplitude\":{{{}}}{ssim}}}",
            // Debug quoting escapes quotes, backslashes and control characters, which is
            // valid JSON for the file names and generator labels used here.
            r.origin,
            r.sha256,
            r.id,
            by_amplitude(&r.psnr)
        );
    }
    let text = summary(
        &source,
        eval_seed,
        ids_file.as_deref(),
        &key,
        seeds,
        pattern,
        &embedding,
        detector,
        &images,
        &trials,
    );
    for (name, body) in [
        ("trials.jsonl", &jsonl),
        ("images.jsonl", &image_lines),
        ("summary.md", &text),
    ] {
        let path = out.join(name);
        std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    print!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(kind_index: usize, amplitude: u8, id: u32) -> RgbImage {
        let (_, mut img) = synthetic(DEFAULT_IMAGE_SEED, kind_index, 256);
        embed_with(
            &Key::poc(),
            id,
            amplitude,
            Pattern::default(),
            &mut img,
            256,
            256,
            3,
        );
        img
    }

    fn decide(img: &RgbImage) -> Decision {
        let (w, h) = img.dimensions();
        detect_with(
            &Key::poc(),
            &blue_plane(img.as_raw(), 3),
            w as usize,
            h as usize,
            1,
        )
        .decide(0.0)
    }

    // A pipeline check, not a robustness claim: at quality 100 without subsampling the
    // JPEG round trip changes values by about a level, so a strong mark must survive.
    #[test]
    fn jpeg_path_can_carry_a_strong_mark() {
        let img = marked(3, 4, 0xC0FFEE);
        let (out, _) = Transform::Jpeg(100, false).apply(&img).unwrap();
        assert_eq!(decide(&out), Decision::Detected(0xC0FFEE));
    }

    #[test]
    fn bisect_finds_the_last_gain_that_holds() {
        for limit in [1u32, 2, 7, 255, 4080] {
            for last in [0, 1, limit / 2, limit - 1, limit] {
                let mut calls = 0;
                assert_eq!(
                    bisect(limit, |g| {
                        calls += 1;
                        g <= last
                    }),
                    last,
                    "limit {limit}"
                );
                assert!(calls <= 13, "{calls} evaluations");
            }
        }
    }

    #[test]
    fn png_round_trip_and_crop_keep_the_mark() {
        let img = marked(3, 2, 7);
        for t in [Transform::None, Transform::Crop(75), Transform::Crop(50)] {
            let (out, _) = t.apply(&img).unwrap();
            assert_eq!(decide(&out), Decision::Detected(7), "{}", t.name());
        }
    }

    // The harness's own resize (image's Triangle filter), read back without the original
    // size. Smooth noise is the image kind that reads best with chip size 4 and luma.
    #[test]
    fn scale_search_reads_the_resize_as_is() {
        let key = Key::poc();
        let pattern = Pattern {
            chip: 4,
            channel: Channel::Luma,
        };
        let (_, mut img) = synthetic(DEFAULT_IMAGE_SEED, 1, 512);
        embed_with(&key, 0xC0FFEE, 4, pattern, &mut img, 512, 512, 3);
        let scales = scale_grid(0.01);
        for (t, scale) in [
            (Transform::Resize(75, false), 0.75),
            (Transform::Resize(50, false), 0.5),
        ] {
            let (out, _) = t.apply(&img).unwrap();
            let (w, h) = (out.width() as usize, out.height() as usize);
            let plane = pattern.channel.plane(out.as_raw(), 3);
            let plain = detect_with(&key, &plane, w, h, pattern.chip).decide(0.0);
            assert!(
                !matches!(plain, Decision::Detected(_)),
                "{}: {plain:?}",
                t.name()
            );
            let d = detect_scaled(&key, &plane, w, h, pattern.chip, &scales);
            assert_eq!(d.decide(0.0), Decision::Detected(0xC0FFEE), "{}", t.name());
            assert!(
                (d.best().unwrap().scale - scale).abs() < 0.01,
                "{}: {:?}",
                t.name(),
                d.best()
            );
        }
    }

    /// The maps the harness records for its distortions, against independent expectations:
    /// the rotation matrix, the width ratio, and finite differences of the keystone.
    #[test]
    fn geometric_maps_match_the_distortions() {
        let near =
            |m: [f64; 4], w: [f64; 4], tol: f64| m.iter().zip(&w).all(|(a, b)| (a - b).abs() < tol);
        for d in [1, -1, 10, -10] {
            let (s, c) = (d as f64).to_radians().sin_cos();
            let m = Geo::Rotate(d).map_at_centre(512, 512);
            assert!(near(m, [c, -s, s, c], 1e-12), "{d}: {m:?}");
        }
        assert!(near(
            Geo::Aspect(110).map_at_centre(512, 512),
            [563.0 / 512.0, 0.0, 0.0, 1.0],
            1e-12
        ));
        for p in [2, 4] {
            let g = Geo::Keystone(p);
            let h = g.homography(512, 512);
            let apply = |x: f64, y: f64| {
                let z = h[6] * x + h[7] * y + h[8];
                (
                    (h[0] * x + h[1] * y + h[2]) / z,
                    (h[3] * x + h[4] * y + h[5]) / z,
                )
            };
            let d = 512.0 * p as f64 / 200.0;
            for (from, to) in [
                ((0.0, 0.0), (d, 0.0)),
                ((512.0, 0.0), (512.0 - d, 0.0)),
                ((512.0, 512.0), (512.0, 512.0)),
            ] {
                let got = apply(from.0, from.1);
                assert!(
                    (got.0 - to.0).abs() < 1e-9 && (got.1 - to.1).abs() < 1e-9,
                    "{p}: {from:?} → {got:?}"
                );
            }
            // The original point `o` that lands on the crop centre; the recorded map must be
            // the derivative of the homography there, here by central differences.
            let (x0, y0, cw, ch) = g.crop(512, 512);
            let q = (x0 as f64 + cw as f64 / 2.0, y0 as f64 + ch as f64 / 2.0);
            let inv = invert3(h);
            let z = inv[6] * q.0 + inv[7] * q.1 + inv[8];
            let o = (
                (inv[0] * q.0 + inv[1] * q.1 + inv[2]) / z,
                (inv[3] * q.0 + inv[4] * q.1 + inv[5]) / z,
            );
            assert!(
                (apply(o.0, o.1).0 - q.0).abs() < 1e-9 && (apply(o.0, o.1).1 - q.1).abs() < 1e-9
            );
            let e = 1e-3;
            let (xp, xm, yp, ym) = (
                apply(o.0 + e, o.1),
                apply(o.0 - e, o.1),
                apply(o.0, o.1 + e),
                apply(o.0, o.1 - e),
            );
            let fd = [
                (xp.0 - xm.0) / (2.0 * e),
                (yp.0 - ym.0) / (2.0 * e),
                (xp.1 - xm.1) / (2.0 * e),
                (yp.1 - ym.1) / (2.0 * e),
            ];
            let m = g.map_at_centre(512, 512);
            assert!(near(m, fd, 1e-7), "{p}: {m:?} vs {fd:?}");
            assert!(
                m[0] < 1.0 && m[1].abs() < 1e-9,
                "{p}: the keystone narrows the image at its centre, without shear along x"
            );
        }
    }

    /// The linear distortions of `--rotscale`, against independent expectations: the recorded
    /// map is the product of the rotation and the scale, stretch and shear; a rotation alone
    /// gives the image of [`Geo::Rotate`]; a halving gives the mean of each 2 × 2 block; and
    /// a 45° turn of a square keeps `1 / √2` of its side.
    #[test]
    fn linear_distortions_scale_shear_and_turn_as_named() {
        let near = |m: [f64; 4], w: [f64; 4]| m.iter().zip(&w).all(|(a, b)| (a - b).abs() < 1e-12);
        let (s, c) = 20f64.to_radians().sin_cos();
        assert!(near(
            Geo::similar(20, 70).map_at_centre(512, 384),
            [0.7 * c, -0.7 * s, 0.7 * s, 0.7 * c]
        ));
        assert!(near(
            Geo::Linear {
                deg: 0,
                sx: 120,
                sy: 100,
                shear: 0
            }
            .map_at_centre(512, 512),
            [1.2, 0.0, 0.0, 1.0]
        ));
        // A shear moves x by 5 % of y; with the rotation after it: R · [1, 0.05; 0, 1].
        let (s, c) = 10f64.to_radians().sin_cos();
        let m = Geo::Linear {
            deg: 10,
            sx: 100,
            sy: 100,
            shear: 5,
        }
        .map_at_centre(512, 512);
        assert!(near(m, [c, 0.05 * c - s, s, 0.05 * s + c]), "{m:?}");
        assert_eq!(Geo::similar(-30, 120).name(), "rotate-30+scale-120");
        assert_eq!(
            Geo::Linear {
                deg: 10,
                sx: 90,
                sy: 90,
                shear: 5
            }
            .name(),
            "rotate+10+scale-90+shear+5"
        );
        assert_eq!(
            Geo::Linear {
                deg: 15,
                sx: 110,
                sy: 100,
                shear: 0
            }
            .name(),
            "rotate+15+stretch-110x100"
        );

        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 3, 64);
        assert_eq!(
            Geo::similar(15, 100).apply(&img),
            Geo::Rotate(15).apply(&img)
        );
        let half = Geo::similar(0, 50).apply(&img);
        assert_eq!(half.dimensions(), (32, 32));
        for (x, y, p) in half.enumerate_pixels() {
            // `ch` is the channel both of the four source pixels and of the output pixel.
            #[allow(clippy::needless_range_loop)]
            for ch in 0..3 {
                let sum: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .iter()
                    .map(|&(i, j)| img.get_pixel(2 * x + i, 2 * y + j).0[ch] as u32)
                    .sum();
                assert_eq!(
                    p.0[ch] as f64,
                    (sum as f64 / 4.0).round(),
                    "({x}, {y}) channel {ch}"
                );
            }
        }
        assert_eq!(Geo::similar(0, 140).apply(&img).dimensions(), (89, 89));
        assert_eq!(Geo::similar(45, 100).apply(&img).dimensions(), (45, 45));
        // The conditions: the two controls, then the 23 distortions without and with JPEG 75,
        // each with its map recorded.
        let list = rotscale_transforms();
        assert_eq!(list.len(), 48);
        assert!(list.iter().all(|t| t.attack_map(512, 512).is_some()));
        let mut names: Vec<String> = list.iter().map(|t| t.name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 48, "the condition names are distinct");
    }

    /// The harness's own rotation (5°, then JPEG 75), read back with the lattice estimate
    /// and not without it. Smooth noise, `c = 4`, luma, `A = 4`, `wiener`.
    #[test]
    fn sync_reads_the_harness_rotation() {
        let key = Key::poc();
        let pattern = Pattern {
            chip: 4,
            channel: Channel::Luma,
        };
        let (_, mut img) = synthetic(DEFAULT_IMAGE_SEED, 1, 512);
        embed_with(&key, 0xC0FFEE, 4, pattern, &mut img, 512, 512, 3);
        for t in [
            Transform::Geo(Geo::Rotate(5), false),
            Transform::Geo(Geo::Rotate(-5), true),
        ] {
            let (out, _) = t.apply(&img).unwrap();
            let (w, h) = (out.width() as usize, out.height() as usize);
            let plane = pattern.channel.plane(out.as_raw(), 3);
            let plain = detect_prefiltered(&key, &plane, w, h, 4, Prefilter::Wiener).decide(0.0);
            assert!(
                !matches!(plain, Decision::Detected(_)),
                "{}: {plain:?}",
                t.name()
            );
            let (d, _) = detect_synced(
                &key,
                &plane,
                w,
                h,
                4,
                Prefilter::Wiener,
                None,
                &Sync::default(),
            );
            assert_eq!(d.decide(0.0), Decision::Detected(0xC0FFEE), "{}", t.name());
            let want = t.attack_map(512, 512).unwrap();
            let got = d.best().unwrap().map;
            assert!(
                got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-3),
                "{}: {got:?} vs {want:?}",
                t.name()
            );
        }
    }

    /// The blue embedding by `--embed-channel` at level `L`'s pattern is read on the blue
    /// plane of the marked image, also after a white balance, and the unmarked image is not;
    /// the conditions of `--colour-shifts` have distinct names and act as stated.
    #[test]
    fn channel_embedding_is_read_and_colour_shifts_act_as_stated() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 256);
        let mut marked = img.clone();
        embed_channels(
            &key,
            0xC0FFEE,
            Code::Parity,
            256,
            &vec![channel_weights(Channel::Blue); 256 * 256],
            1,
            &mut marked,
            256,
            256,
            3,
        );
        let dec = Decoder::new(Code::Parity, 0);
        let read = |i: &RgbImage| {
            detect_coded(
                &key,
                &Channel::Blue.plane(i.as_raw(), 3),
                256,
                256,
                1,
                Prefilter::Wiener,
                &dec,
            )
            .decide(0.0)
        };
        assert_eq!(read(&marked), Decision::Detected(0xC0FFEE));
        assert_eq!(
            read(&Tone::Balance(108).apply(&marked)),
            Decision::Detected(0xC0FFEE)
        );
        assert_eq!(read(&img), Decision::NotDetected);
        let names: std::collections::BTreeSet<String> =
            TONE_TRANSFORMS.iter().map(|t| t.name()).collect();
        assert_eq!(names.len(), TONE_TRANSFORMS.len());
        let grey = RgbImage::from_pixel(4, 4, image::Rgb([100, 100, 100]));
        assert_eq!(
            Tone::Gamma(125).apply(&grey).get_pixel(0, 0).0,
            [79, 79, 79]
        );
        assert_eq!(Tone::Saturation(125).apply(&grey), grey);
    }

    /// `--shifts` and `--chip-grid`: after removing `ox` columns and `oy` rows of an image
    /// marked at level `M` (`c = 4`), the passing hypothesis has the sub-chip offset
    /// `(−ox mod 4, −oy mod 4)`, the column and row edge energies peak there on the plain
    /// shift, and the shift conditions have distinct names. Smooth noise, 256 × 256.
    #[test]
    fn shifts_move_the_chip_grid_and_the_edge_energies_find_it() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 256);
        let mut marked = img.clone();
        rakkan_embed::embed_level(&key, 0xC0FFEE, Level::M, &mut marked, 256, 256, 3);
        let det = LevelDetector::new(Level::M);
        let argmax = |e: &[f64]| {
            (0..e.len())
                .max_by(|&a, &b| e[a].total_cmp(&e[b]).then(b.cmp(&a)))
                .unwrap()
        };
        for t in [
            Transform::Shift(1, 3, false),
            Transform::Shift(2, 1, false),
            Transform::Shift(3, 2, true),
        ] {
            let Transform::Shift(ox, oy, with_jpeg) = t else {
                unreachable!()
            };
            let (out, _) = t.apply(&marked).unwrap();
            let (w, h) = (out.width() as usize, out.height() as usize);
            assert_eq!((w, h), (256 - ox as usize, 256 - oy as usize));
            let d = det.detect(&key, out.as_raw(), w, h, 3);
            assert_eq!(d.decide(0.0), Decision::Detected(0xC0FFEE), "{}", t.name());
            let want = ((4 - ox as usize) % 4, (4 - oy as usize) % 4);
            let best = d.best().unwrap();
            assert_eq!(
                (best.dx % 4, best.dy % 4),
                want,
                "{}: {:?}",
                t.name(),
                d.passing
            );
            let plane = Level::M.pattern().channel.plane(out.as_raw(), 3);
            let grid = chip_grid(&plane, w, h, 4, Prefilter::Wiener, None, &[]);
            assert_eq!(grid.len(), 1);
            if !with_jpeg {
                assert_eq!(
                    (argmax(&grid[0].cols), argmax(&grid[0].rows)),
                    want,
                    "{}",
                    t.name()
                );
            }
        }
        let names: std::collections::BTreeSet<String> =
            SHIFT_TRANSFORMS.iter().map(|t| t.name()).collect();
        assert_eq!(names.len(), SHIFT_TRANSFORMS.len());
    }

    /// `--fixed-px`: a mark embedded on a canvas whose shorter side is 192 pixels, in a
    /// 384 × 288 image, is read after the image is resized so that its shorter side is 192
    /// again, with a passing hypothesis at the phase (0, 0), also after a 75 % downscale; the
    /// unmarked image is not detected. `--chip-grid` also gives the energies per `x mod 8`,
    /// whose sums per `x mod 4` are those per `x mod c`.
    #[test]
    fn fixed_pixels_read_at_the_canvas_phase_after_a_downscale() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 384);
        let img = imageops::crop_imm(&img, 0, 0, 384, 288).to_image();
        assert_eq!(fixed_dims(384, 288, 192), (1.5, 256, 192));
        assert_eq!(fixed_dims(288, 384, 192), (1.5, 192, 256));
        assert_eq!(fixed_dims(384, 288, 288), (1.0, 384, 288));
        let pattern = Level::M.pattern();
        let marked = embed_fixed(&key, 0xC0FFEE, Code::Parity, 2, pattern, &img, 192);
        let dec = Decoder::new(Code::Parity, 1);
        let read = |i: &RgbImage| {
            let (w, h) = (i.width() as usize, i.height() as usize);
            let (s, _, _) = fixed_dims(w, h, 192);
            detect_scaled_with(
                &key,
                &pattern.channel.plane(i.as_raw(), 3),
                w,
                h,
                4,
                &[s],
                Prefilter::Wiener,
                Some(&dec),
                None,
            )
            .0
        };
        for t in [Transform::None, Transform::Resize(75, false)] {
            let (out, _) = t.apply(&marked).unwrap();
            let d = read(&out);
            assert_eq!(d.decide(0.0), Decision::Detected(0xC0FFEE), "{}", t.name());
            assert!(
                d.passing.iter().any(|p| (p.dx, p.dy) == (0, 0)),
                "{}: {:?}",
                t.name(),
                d.passing
            );
        }
        assert!(!matches!(read(&img).decide(0.0), Decision::Detected(_)));
        let plane = pattern.channel.plane(marked.as_raw(), 3);
        let g = &chip_grid(&plane, 384, 288, 4, Prefilter::Wiener, None, &[])[0];
        assert_eq!((g.cols8.len(), g.rows8.len()), (8, 8));
        for r in 0..4 {
            let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(1.0);
            // Columns 1..384: residues 1..7 have 48 differences each, residue 0 has 47.
            let pooled = (g.cols8[r] * if r == 0 { 47.0 } else { 48.0 } + g.cols8[r + 4] * 48.0)
                / if r == 0 { 95.0 } else { 96.0 };
            assert!(near(pooled, g.cols[r]), "{r}: {pooled} {}", g.cols[r]);
        }
    }

    /// Every level reads its own embedding, and detection without the level reads it too;
    /// neither detects anything on the unmarked image. Smooth noise, 256 × 256.
    #[test]
    fn levels_read_their_embedding_with_and_without_knowing_the_level() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 256);
        let raw = |i: &RgbImage| i.as_raw().clone();
        for &level in Level::ALL {
            let mut marked = img.clone();
            rakkan_embed::embed_level(&key, 0xC0FFEE, level, &mut marked, 256, 256, 3);
            let det = LevelDetector::new(level);
            assert_eq!(
                det.detect(&key, &raw(&marked), 256, 256, 3).decide(0.0),
                Decision::Detected(0xC0FFEE),
                "{level:?}"
            );
            assert_eq!(
                detect_any_level(&key, &raw(&marked), 256, 256, 3).decide(0.0),
                Decision::Detected(0xC0FFEE),
                "{level:?}"
            );
            assert_eq!(
                det.detect(&key, &raw(&img), 256, 256, 3).decide(0.0),
                Decision::NotDetected,
                "{level:?}"
            );
        }
        assert_eq!(
            detect_any_level(&key, &raw(&img), 256, 256, 3).decide(0.0),
            Decision::NotDetected
        );
    }

    /// Marks of one seed read with the key of another (`docs/contributing/results/2026-12-03-format-seeds.md`).
    /// A seed whose mask differs from that of `rakkan-poc` by a packet difference plus one
    /// bit (`0xd5976a94 ⊕ 0x478699d9`) is read by level `M` (radius 1) as the ID shifted by
    /// `0xb00a755f`, and not by level `L` (radius 0); a candidate seed of a format name
    /// (coset distance 8) is read by neither. Smooth noise, 256 × 256.
    #[test]
    fn marks_of_another_seed_are_read_only_within_the_coset_distance() {
        let poc = Key::poc();
        let near = Key::from_seed(NonZeroU32::new(0xd597_6a94 ^ 0x4786_99d9).unwrap());
        let far = Key::from_seed(NonZeroU32::new(0x6f21_8026).unwrap());
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 256);
        let read = |key: &Key, level: Level| {
            let mut marked = img.clone();
            rakkan_embed::embed_level(key, 0xC0FFEE, level, &mut marked, 256, 256, 3);
            LevelDetector::new(level)
                .detect(&poc, marked.as_raw(), 256, 256, 3)
                .decide(0.0)
        };
        assert_eq!(
            read(&near, Level::M),
            Decision::Detected(0xC0FFEE ^ 0xb00a_755f)
        );
        assert_eq!(read(&near, Level::L), Decision::NotDetected);
        assert_eq!(read(&far, Level::M), Decision::NotDetected);
        assert_eq!(read(&far, Level::L), Decision::NotDetected);
    }

    /// A run without options stands for the default level, `L`, with exactly its flags;
    /// `--legacy` and any flag of `--level` leave the level unset, so the old defaults (with
    /// `--legacy`) or the default level's values (without) apply flag by flag.
    #[test]
    fn the_default_run_is_level_l_and_legacy_is_explicit() {
        let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        let mut a = args("--synthetic 4 --out x");
        assert_eq!(resolve_level(&mut a), Ok((Some(Level::L), false)));
        let mut with_level = args("--synthetic 4 --out x --level L");
        assert_eq!(resolve_level(&mut with_level), Ok((Some(Level::L), false)));
        assert_eq!(
            a,
            [args("--synthetic 4 --out x"), level_flags(Level::L)].concat()
        );
        assert_eq!(with_level[..6], args("--synthetic 4 --out x --level L")[..]);
        assert_eq!(with_level[6..], level_flags(Level::L)[..]);
        let mut legacy = args("--synthetic 4 --out x --legacy");
        assert_eq!(resolve_level(&mut legacy), Ok((None, true)));
        assert_eq!(legacy, args("--synthetic 4 --out x --legacy"));
        let mut partial = args("--synthetic 4 --out x --prefilter none");
        assert_eq!(resolve_level(&mut partial), Ok((None, false)));
        assert!(resolve_level(&mut args("--level M --legacy")).is_err());
        assert!(resolve_level(&mut args("--level M --chip 2")).is_err());
        // The scale search runs under a named level; without one it unsets the default
        // level.
        let mut scaled = args("--synthetic 4 --out x --level H --scale-search 0.2");
        assert_eq!(resolve_level(&mut scaled), Ok((Some(Level::H), false)));
        assert_eq!(scaled[8..], level_flags(Level::H)[..]);
        assert_eq!(
            resolve_level(&mut args("--synthetic 4 --out x --scale-search 0.2")),
            Ok((None, false))
        );
    }

    /// The harness's scale search under a level is the library's: the detection of a trial
    /// equals [`detect_level_with_maps`] with the same scales, for `M` and `H`.
    #[test]
    fn harness_scale_search_under_a_level_is_the_level_detector() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 192);
        for level in [Level::M, Level::H] {
            let mut marked = img.clone();
            rakkan_embed::embed_level(&key, 0xC0FFEE, level, &mut marked, 192, 192, 3);
            let (out, _) = Transform::Resize(75, false).apply(&marked).unwrap();
            let (w, h) = (out.width() as usize, out.height() as usize);
            let det = LevelDetector::new(level).with_scales(scale_grid(0.2));
            let plane = level.pattern().channel.plane(out.as_raw(), 3);
            let harness = detect_scaled_with(
                &key,
                &plane,
                w,
                h,
                4,
                &scale_grid(0.2),
                det.filter,
                Some(&det.decoder),
                det.sync.as_ref(),
            );
            assert_eq!(
                harness,
                detect_level_with_maps(&det, &key, out.as_raw(), w, h, 3),
                "{level:?}"
            );
        }
    }

    /// The downscale conditions: 75 % and 50 % of each side by either filter, and JPEG after
    /// them only where named.
    #[test]
    fn downscale_conditions_scale_and_compress_as_named() {
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 2, 200);
        let names: Vec<String> = DOWNSCALE_TRANSFORMS.iter().map(|t| t.name()).collect();
        let mut unique = names.clone();
        unique.dedup();
        assert_eq!(unique.len(), names.len());
        for t in DOWNSCALE_TRANSFORMS {
            let (out, _) = t.apply(&img).unwrap();
            let name = t.name();
            let side = match (name.starts_with("resize"), name.contains("-50")) {
                (false, _) => 200,
                (true, true) => 100,
                (true, false) => 150,
            };
            assert_eq!(out.dimensions(), (side, side), "{name}");
        }
        let plain = Transform::Down(50, true, false).apply(&img).unwrap().0;
        assert_eq!(plain, imageops::resize(&img, 100, 100, FIT_FILTER));
        assert_eq!(
            Transform::Down(50, true, true).apply(&img).unwrap().0,
            jpeg(&plain, 75, true).unwrap()
        );
        let triangle = Transform::Resize(50, false).apply(&img).unwrap().0;
        assert_eq!(
            Transform::Down(50, false, true).apply(&img).unwrap().0,
            jpeg(&triangle, 75, true).unwrap()
        );
        assert_ne!(plain, triangle);
    }

    /// `--level` stands for the flags of the level, and nothing else.
    #[test]
    fn level_flags_spell_out_the_level() {
        assert_eq!(
            level_flags(Level::H).join(" "),
            "--amplitudes 4 --chip 4 --channel luma --prefilter wiener --code parity --correct 1 --sync 2 --sync-whiten 6,3,20 \
--sync-min-score 0.015 --sync-windows 3 --sync-scales 0.45,1.25 --sync-dense --sync-harmonic --sync-vote --sync-reread"
        );
        let args = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        assert!(resolve_level(&mut args("--level H --sync-scales 0.8,1.25")).is_err());
        assert!(resolve_level(&mut args("--level H --sync-dense")).is_err());
        assert!(resolve_level(&mut args("--level H --sync-vote")).is_err());
        assert_eq!(
            level_flags(Level::L).join(" "),
            "--amplitudes 1 --chip 1 --channel blue --prefilter wiener --code parity --correct 0"
        );
    }

    /// The bit guarantee end to end: negating every chip of `t` payload positions still reads
    /// the ID, of `t + 1` positions reads nothing, and never another ID (the parity code is 8
    /// bits apart, so up to `7 − t` wrong bits are rejected).
    #[test]
    fn flipping_whole_positions_reads_up_to_the_radius_and_never_a_wrong_id() {
        let key = Key::poc();
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 1, 256);
        for level in [Level::L, Level::M] {
            let mut marked = img.clone();
            rakkan_embed::embed_level(&key, 0xC0FFEE, level, &mut marked, 256, 256, 3);
            let t = level.max_errors() as usize;
            for m in 1..=3 {
                let out = Flip::Bits(m).apply(&img, &marked, level.pattern().chip, 1);
                let d = LevelDetector::new(level)
                    .detect(&key, out.as_raw(), 256, 256, 3)
                    .decide(0.0);
                if m <= t {
                    assert_eq!(d, Decision::Detected(0xC0FFEE), "{level:?} m={m}");
                } else {
                    assert!(
                        !matches!(d, Decision::Detected(_)),
                        "{level:?} m={m}: {d:?}"
                    );
                }
            }
        }
    }

    /// The flips act on the embedded change only: none at 0 %, the original after erasing
    /// everything, and every block flipped at 100 % whether drawn at random or by area.
    /// Flipping twice gives the mark back where nothing clamps.
    #[test]
    fn flips_negate_or_remove_the_embedded_change() {
        let key = Key::poc();
        let img = RgbImage::from_fn(40, 24, |x, y| {
            image::Rgb([60 + x as u8, 100 + y as u8, 128])
        });
        let mut marked = img.clone();
        rakkan_embed::embed_level(&key, 7, Level::M, &mut marked, 40, 24, 3);
        assert_eq!(Flip::Random(0).apply(&img, &marked, 4, 3), marked);
        assert_eq!(Flip::Erase(100).apply(&img, &marked, 4, 3), img);
        let all = Flip::Area(100).apply(&img, &marked, 4, 3);
        assert_eq!(Flip::Random(100).apply(&img, &marked, 4, 3), all);
        for (o, (m, f)) in img
            .as_raw()
            .iter()
            .zip(marked.as_raw().iter().zip(all.as_raw()))
        {
            assert_eq!(*f as i16 - *o as i16, *o as i16 - *m as i16);
        }
        assert_eq!(Flip::Area(100).apply(&img, &all, 4, 3), marked);
        // A strip: 25 % of 10 block columns is the first 3 (blocks 0, 1, 2 hold 25 % or less).
        let strip = Flip::Erase(25).apply(&img, &marked, 4, 3);
        for (x, y, p) in strip.enumerate_pixels() {
            assert_eq!(
                p,
                if x < 12 {
                    img.get_pixel(x, y)
                } else {
                    marked.get_pixel(x, y)
                },
                "({x}, {y})"
            );
        }
        let changed = |a: &RgbImage| {
            a.pixels()
                .zip(marked.pixels())
                .filter(|(p, q)| p != q)
                .count()
        };
        assert_eq!(changed(&strip), 12 * 24);
        // Whole positions: position 3 holds chip column 3 of chip row 0 in every tile.
        let one = Flip::Bits(1).apply(&img, &marked, 4, 3);
        assert_eq!(changed(&one), 16);
    }

    #[test]
    fn scale_grid_spans_one_to_one_half() {
        let g = scale_grid(0.01);
        assert_eq!(g.len(), 70);
        assert_eq!(g[0], 1.0);
        assert!(
            g[68] > MIN_SCALE && g[69] <= MIN_SCALE,
            "{} {}",
            g[68],
            g[69]
        );
        assert_eq!(scale_grid(0.02).len(), 36);
    }

    // Expected values computed here without the separable passes: the same window, weights
    // and constants summed directly over each 11 × 11 window.
    #[test]
    fn ssim_matches_a_direct_window_sum() {
        let g = gaussian11();
        let (c1, c2) = ((0.01f64 * 255.0).powi(2), (0.03f64 * 255.0).powi(2));
        let mut rng = Prng::new(0x55_1111);
        for (w, h) in [(11, 11), (12, 17), (23, 14)] {
            let a: Vec<u8> = (0..w * h * 3).map(|_| (rng.next() >> 24) as u8).collect();
            let b: Vec<u8> = a
                .iter()
                .map(|&v| v.saturating_add((rng.next() >> 29) as u8))
                .collect();
            for c in 0..3 {
                let mut total = 0.0;
                for y in 0..h - 10 {
                    for x in 0..w - 10 {
                        let mut m = [0f64; 5];
                        for j in 0..11 {
                            for i in 0..11 {
                                let k = ((y + j) * w + x + i) * 3 + c;
                                let (p, q, wt) = (a[k] as f64, b[k] as f64, g[i] * g[j]);
                                m[0] += wt * p;
                                m[1] += wt * q;
                                m[2] += wt * p * p;
                                m[3] += wt * q * q;
                                m[4] += wt * p * q;
                            }
                        }
                        let (vx, vy, cxy) =
                            (m[2] - m[0] * m[0], m[3] - m[1] * m[1], m[4] - m[0] * m[1]);
                        total += ((2.0 * m[0] * m[1] + c1) * (2.0 * cxy + c2))
                            / ((m[0] * m[0] + m[1] * m[1] + c1) * (vx + vy + c2));
                    }
                }
                let expected = total / ((w - 10) * (h - 10)) as f64;
                let got = ssim_channel(&a, &b, w, h, 3, c);
                assert!(
                    (got - expected).abs() < 1e-12,
                    "{w}x{h} channel {c}: {got} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn ssim_of_equal_images_is_one_and_of_a_flat_offset_is_the_luminance_term() {
        let (_, img) = synthetic(DEFAULT_IMAGE_SEED, 3, 64);
        assert!((ssim(&img, &img) - 1.0).abs() < 1e-12);
        // Flat images at 100 and 110: variances 0, so SSIM is (2 · 100 · 110 + C1) / (100² + 110² + C1).
        let (a, b) = (
            RgbImage::from_pixel(20, 20, image::Rgb([100; 3])),
            RgbImage::from_pixel(20, 20, image::Rgb([110; 3])),
        );
        let c1 = (0.01f64 * 255.0).powi(2);
        let expected = (2.0 * 100.0 * 110.0 + c1) / (100.0f64.powi(2) + 110.0f64.powi(2) + c1);
        assert!(
            (ssim(&a, &b) - expected).abs() < 1e-12,
            "{} vs {expected}",
            ssim(&a, &b)
        );
        // Stronger noise lowers SSIM.
        let mut weak = img.clone();
        embed_with(&Key::poc(), 1, 1, Pattern::default(), &mut weak, 64, 64, 3);
        let mut strong = img.clone();
        embed_with(
            &Key::poc(),
            1,
            4,
            Pattern::default(),
            &mut strong,
            64,
            64,
            3,
        );
        assert!(ssim(&img, &strong) < ssim(&img, &weak) && ssim(&img, &weak) < 1.0);
    }

    /// `--fit` gives exactly the asked size: a crop when one side already matches (no
    /// resampling, the pixels are those of the centre), and a Lanczos3 scale that covers the
    /// size before the crop otherwise.
    #[test]
    fn fit_crops_or_scales_to_the_exact_size() {
        let (_, img) = synthetic(1, 3, 96);
        assert_eq!(fit(&img, 96, 96), img);
        let tall = fit(&img, 40, 96);
        assert_eq!(tall, imageops::crop_imm(&img, 28, 0, 40, 96).to_image());
        let wide = fit(&img, 128, 64);
        assert_eq!(wide.dimensions(), (128, 64));
        let scaled = imageops::resize(&img, 128, 128, FIT_FILTER);
        assert_eq!(wide, imageops::crop_imm(&scaled, 0, 32, 128, 64).to_image());
        let (_, odd) = synthetic(1, 1, 100);
        for (w, h) in [(45, 100), (33, 17), (9, 20), (300, 135), (101, 99)] {
            assert_eq!(fit(&odd, w, h).dimensions(), (w, h), "{w}x{h}");
        }
    }

    #[test]
    fn fit_dims_parse_both_separators_and_reject_bad_sides() {
        assert_eq!(parse_dims("1080x2400"), Ok((1080, 2400)));
        assert_eq!(parse_dims("45×100"), Ok((45, 100)));
        for bad in [
            "1080",
            "x2400",
            "7x100",
            "100x0",
            "100x65536",
            "ax3",
            "10x10x10",
        ] {
            assert!(parse_dims(bad).is_err(), "{bad}");
        }
    }

    /// Every level reads an image of phone aspect (not square, sides not multiples of the
    /// tile) brought to its size by `--fit`, and does not detect the unmarked one.
    #[test]
    fn levels_read_a_fitted_image_of_phone_aspect() {
        let key = Key::poc();
        let (_, src) = synthetic(DEFAULT_IMAGE_SEED, 1, 512);
        let img = fit(&src, 230, 511);
        let (w, h) = (230, 511);
        for &level in Level::ALL {
            let mut marked = img.clone();
            rakkan_embed::embed_level(&key, 0xC0FFEE, level, &mut marked, w, h, 3);
            let det = LevelDetector::new(level);
            assert_eq!(
                det.detect(&key, marked.as_raw(), w, h, 3).decide(0.0),
                Decision::Detected(0xC0FFEE),
                "{level:?}"
            );
            assert_eq!(
                det.detect(&key, img.as_raw(), w, h, 3).decide(0.0),
                Decision::NotDetected,
                "{level:?}"
            );
        }
    }

    #[test]
    fn synthetic_images_are_deterministic() {
        for i in 0..4 {
            assert_eq!(synthetic(1, i, 64).1, synthetic(1, i, 64).1);
        }
        assert_ne!(synthetic(1, 0, 64).1, synthetic(2, 0, 64).1);
    }

    /// The periodic textures repeat with their period: the unturned stripes, checks and weave
    /// of period 32 (images 0, 1 and 2) equal themselves shifted by 32 pixels along x, up to
    /// the grain of ±3 levels.
    #[test]
    fn periodic_textures_repeat_with_their_period() {
        for i in 0..3 {
            let (label, img) = periodic(1, i, 128);
            assert!(label.ends_with("-p32-a0.0"), "{label}");
            assert_eq!(periodic(1, i, 128).1, img);
            let mut far = 0;
            for y in 0..128 {
                for x in 0..96 {
                    let (a, b) = (img.get_pixel(x, y).0, img.get_pixel(x + 32, y).0);
                    let d = (0..3)
                        .map(|c| (a[c] as i32 - b[c] as i32).abs())
                        .max()
                        .unwrap();
                    assert!(d <= 7, "{label} at ({x}, {y}): {a:?} against {b:?}");
                    far += (d > 0) as usize;
                }
            }
            assert!(far > 0, "the grain differs between periods");
        }
    }

    /// Peak voting and the harmonic order of level `H`'s synchronization
    /// (`docs/contributing/results/2026-12-03-lattice-scoring.md`), on two periodic textures of the images used
    /// to choose them (image seed 0x7e57, not an evaluation set), with the IDs those runs
    /// embedded. A woven texture of period 34 hides the tile's basis peaks among its own, so
    /// a rotation by 3° is read only with the voting; on a weave of period 24 rotated by 5°
    /// with JPEG 75, the voting adds two lattices of the texture that outscore the tile, and
    /// only the harmonic order keeps the tile's map among the two places.
    #[test]
    fn level_h_votes_for_the_tile_and_orders_maps_by_its_harmonics() {
        let key = Key::poc();
        let read = |index: usize, id: u32, geo: Geo, jpeg: bool, harmonic: bool, vote: bool| {
            let (_, mut img) = periodic(0x7e57, index, 512);
            rakkan_embed::embed_level(&key, id, Level::H, &mut img, 512, 512, 3);
            let (out, _) = Transform::Geo(geo, jpeg)
                .apply(&img)
                .expect("the distortion applies");
            let mut d = LevelDetector::new(Level::H);
            if !(harmonic && vote) {
                d.sync = d.sync.map(|s| Sync {
                    harmonic,
                    vote,
                    ..s
                });
            }
            let (w, h) = out.dimensions();
            d.detect(&key, out.as_raw(), w as usize, h as usize, 3)
                .decide(0.0)
                == Decision::Detected(id)
        };
        assert!(read(8, 2_928_284_456, Geo::Rotate(3), false, true, true));
        assert!(
            !read(8, 2_928_284_456, Geo::Rotate(3), false, true, false),
            "read without the voting"
        );
        assert!(read(41, 3_485_183_109, Geo::Rotate(5), true, true, true));
        assert!(
            !read(41, 3_485_183_109, Geo::Rotate(5), true, false, true),
            "read without the harmonic order"
        );
    }

    /// Level `H` reads a weave that was scaled down only in the second reading, with the smaller
    /// prefilter window, and that reading adds to the first one: the estimated maps and every
    /// passing hypothesis of the first stay, it runs under the maps below 0.8 and no other, and
    /// it accepts one syndrome per hypothesis.
    #[test]
    fn level_h_reads_scaled_down_images_a_second_time() {
        let (key, id) = (Key::poc(), 2_037_059_983);
        let (_, mut img) = periodic(0x0b_22df, 48, 512);
        rakkan_embed::embed_level(&key, id, Level::H, &mut img, 512, 512, 3);
        let tilted = Some(Geo::Keystone(8));
        for (transform, scaled_down, only_second) in [
            (Transform::Down(60, false, false), true, true),
            (Transform::DownGeo(75, tilted, false), true, true),
            (Transform::None, false, false),
            (Transform::Down(90, false, false), false, false),
        ] {
            let name = transform.name();
            let (out, _) = transform.apply(&img).expect("the distortion applies");
            let (w, h) = (out.width() as usize, out.height() as usize);
            let read = |reread: bool| {
                let mut d = LevelDetector::new(Level::H);
                d.sync = d.sync.map(|s| Sync { reread, ..s });
                detect_level_with_maps(&d, &key, out.as_raw(), w, h, 3)
            };
            let ((first, maps), (both, same_maps)) = (read(false), read(true));
            assert_eq!(maps, same_maps, "{name}");
            let added = both.decodable - first.decodable;
            assert!(
                added % 1024 == 0 && added <= 3 * 1024 && (added > 0) == scaled_down,
                "{name}: {added}"
            );
            let passes = both.fair_coin_passes - first.fair_coin_passes;
            assert!(
                (passes - added as f64 / 4_294_967_296.0).abs() < 1e-15,
                "{name}"
            );
            assert!(
                first.passing.iter().all(|p| both.passing.contains(p)),
                "{name}"
            );
            if only_second {
                assert_eq!(first.decide(0.0), Decision::NotDetected, "{name}");
                assert!(both.passing.iter().all(|p| p.corrected == 0), "{name}");
            }
            if scaled_down {
                assert_eq!(both.decide(0.0), Decision::Detected(id), "{name}");
            }
        }
    }
}
