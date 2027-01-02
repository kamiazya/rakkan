//! Tiles of other shapes than 8 × 8 with the same 64 positions (4 × 16, 2 × 32, …): the
//! research tool of `docs/contributing/results/2026-12-04-tile-shapes.md`.
//!
//! usage:
//!   rakkan-tiles algebra [SAMPLE] [THREADS]
//!       Markdown, from the code alone (no image): for every ordered pair of shapes (reader,
//!       mark) and every image turn or mirror, the structure of what the reader's 64 phases
//!       read; the exact count of IDs of one format that a reader of another accepts where
//!       the read is a permutation of the tile, and where it averages several positions with
//!       all of them equal; and, for SAMPLE IDs (default 1,000), the expected number of
//!       passes per trial under the strong/weak model of `rakkan-phases`.
//!   rakkan-tiles images DIR OUT [IDS] [THREADS] [WINDOW] [SHAPES]
//!       Embeds IDS IDs (default 2) into every PNG of DIR at levels `L` and `M` with each of
//!       the shapes 8 × 8, 4 × 16, 16 × 4 and 2 × 32, applies crops, strips, resizes that
//!       differ in x and y, JPEG, mirrors and turns, and reads them with the readers of every
//!       shape, with and without a search over the tile's orientations. Writes one JSON line
//!       per read to OUT/reads.jsonl and the tables to OUT/summary.md. WINDOW is the
//!       prefilter's window for the other shapes: `tiles` (default) or `square`
//!       ([`Window`]).
//!   rakkan-tiles sync DIR OUT [IDS] [THREADS] [MAPS] [SHAPES]
//!       Level `H` with each shape (8 × 8, 4 × 16, 16 × 4, 2 × 32, 1 × 64): the library's lattice
//!       estimate on the plane stretched so that the tile is square ([`sync_maps`]), under
//!       rotations, stretches, a keystone, downscales and JPEG. MAPS `stretch` (default)
//!       uses the estimated maps as they are, `frame` puts each in the tile's own frame
//!       ([`tile_frame`]). Unmarked images and marks of other shapes are read as well.
//!   rakkan-tiles rect DIR OUT [IDS] [THREADS] [SHAPES]
//!       `docs/contributing/results/2026-12-05-rect-lattice.md`: level `H` with the global
//!       maps estimated on the stretched plane (`frame`) and directly on the plane as it is
//!       ([`rect_estimate`]), for
//!       each rectangle of SHAPES (default `8x8,4x16,2x32`; a square is read with the
//!       library's estimate), under [`RECT_CONDS`]; marks of member 1 read by member 1,
//!       unmarked images by members 0 and 1. Writes OUT/reads.jsonl and the paired
//!       comparison, the errors of the estimate, false detections and times to OUT/summary.md.
//!   rakkan-tiles rect-summary OUT [SHAPES]
//!       Writes OUT/summary.md of `rect` again from OUT/reads.jsonl.
//!   rakkan-tiles fp DIR OUT LEVEL [THREADS] [SHAPES]
//!       False detections by reader shape: every PNG of DIR, unmarked, under none and JPEG 75
//!       (at `H`: none and +3° with JPEG 75), read by all 256 family members with every shape
//!       (at `L` and `M` with the search over 8 orientations; at `H` through the stretched
//!       estimate). The hypotheses are taken once per shape and read with each member's chips
//!       ([`Hyp`]). Writes OUT/reads.jsonl (one line per image, condition and shape) and the
//!       tables, against the fair-coin model, to OUT/summary.md. SHAPES (comma-separated
//!       `WxH`) limits the reader shapes; default all five.
//!   rakkan-tiles words OUT THREADS DIR...
//!       The content words of the 8 × 8 hypotheses at `M` (8 orientations, none and JPEG 75)
//!       of every PNG of the DIRs that occur on at least 2 images, with their image counts.
//!   rakkan-tiles keys OUT HALF_WORDS ALL_WORDS TUNE_FP EVAL_FP [THREADS]
//!       `docs/contributing/results/2026-12-05-key-false-passes.md`: from the 8 × 8 rows of `fp` runs (comma-
//!       separated directories; EVAL_FP `-` for none), the selections on the tuning runs,
//!       the choice of the screening rules (HALF_WORDS: `words` of the even-numbered tuning
//!       images, ALL_WORDS: of all), and the tests and rules on the evaluation runs. Writes
//!       OUT/summary.md and the excluded pairs and members to OUT/excluded.txt.
//!   rakkan-tiles marked DIR OUT EXCLUDED MEMBERS THREADS
//!       Marks of each member of MEMBERS (comma-separated) on every PNG of DIR, with IDs that
//!       the rules of EXCLUDED (`keys`' `excluded.txt`) do not exclude, read at `M` by the same
//!       member with and without each rule.
//!   rakkan-tiles formats OUT [THREADS]
//!       `docs/contributing/results/2026-12-05-format-count.md`: the IDs read alike on every image across
//!       formats, exact over all 2³² IDs, for all 256 members of 8 × 8, 4 × 16, 2 × 32, 16 × 4
//!       and 32 × 2 and for the configurations of [`CONFIGS`]. Writes OUT/summary.md and, for
//!       `turned`, examples under the axis-swapping turns to OUT/examples.tsv.
//!   rakkan-tiles cross DIR OUT [THREADS]
//!       Statistical misreads at `M` (8 orientations): every PNG of DIR, unmarked and with a
//!       mark of each of 8 × 8, 4 × 16 and 2 × 32, read by all 256 members of each of them.
//!   rakkan-tiles turned DIR OUT EXAMPLES PAIRS PER THREADS
//!       The examples of `formats` for the (reader, mark) PAIRS (`16x4:4x16,…`), embedded in
//!       every PNG of DIR at `M` and read under the four axis-swapping turns.
//!   With SHAPES (comma-separated `WxH`, the first the reference), `images` and `sync` embed
//!   and read only those shapes, with the format's own reader, and compare each shape with
//!   the first trial by trial; `sync` adds the read with the condition's own map.
//!   rakkan-tiles explain FILE LEVEL MARK ID COND READER SEED [frame]
//!       One read in detail: FILE marked (MARK `none` or `WxH`, member 1, ID) at LEVEL, under
//!       condition COND (an index of the `images` conditions, or of the `sync` ones at `H`),
//!       read by the READER shape (`WxH`) of member SEED; prints every passing hypothesis, its
//!       content word and smoothness, and for a mark the model's expected passes of this ID.
//!
//! **Layout.** A shape `w × h` with `w · h = 64` puts payload bit `k` at tile position
//! `(k mod w, k div w)`: pixel `(x, y)` carries bit `(⌊x / c⌋ mod w) + w · (⌊y / c⌋ mod h)`.
//! The 8 × 8 shape is the layout of every current format. The embedding, the `wiener`
//! prefilter, the phase search and the check are those of `rakkan-embed` and `rakkan-detect`
//! with the tile's sides in place of 8 (tests below compare them at 8 × 8); the prefilter's
//! window is either whole tiles, `max(w, 8) c × max(h, 8) c`, or the current `8c × 8c`
//! ([`Window`]). Level `H`'s lattice estimate assumes a square lattice; `sync` reaches it
//! through a stretch of the plane ([`sync_maps`]).
//!
//! **Orientations.** An image turned by 90° or mirrored shows the tile turned or mirrored.
//! A reader that searches orientation `g` reads its bit `k` from tile position `σ_g(k)` of the
//! same phase's sums, so an orientation costs one more decoding per phase, not one more pass
//! over the pixels, as long as `σ_g` keeps the shape (all 8 for a square; identity, the two
//! mirrors and the half turn for a rectangle). The other 4 of a rectangle read the transposed
//! tile, whose sums need one more pass.
//!
//! Nothing here is used by the embedding or the detector, and no shape here is a format.

mod gf2;
#[allow(dead_code)]
#[path = "../quality.rs"]
mod quality;

use gf2::{
    aliases, apply, columns, ell, expand, id_span, mask, nearest_packet, phase_passes, phase_risk,
    s, s_lin, Perm, Span,
};
use image::imageops::{self, FilterType};
use image::{ImageFormat, RgbImage};
use jpeg_encoder::{ChromaSubsamplingMethod, ColorType, Encoder, SamplingFactor};
use rakkan_detect::internals::{
    drop_sublattices, estimate, estimate_homography, lattices, passing, prefilter, resample,
    same_map, syndrome, vote_bases, warp, warp_homography, Autocorrelation, Decoder, Estimate,
    Homography, Prefilter, Spectrum, Sync as SyncParams, CORE_MIN_SCALE, IDENTITY,
};
use rakkan_detect::{Decision, Detection, LevelDetector};
use rakkan_format::internals::{marked_channels, packet_coded, signs_coded};
use rakkan_format::{Code, Key, Level};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The seed of `rakkan-poc`, number 0 of the seed family (`docs/reference/formats.md`).
const POC: u32 = 0xd597_6a94;
/// The generators of the seed family (`docs/reference/formats.md`, "Seed family and registry").
const FAMILY: [u32; 8] = [
    0xd02c_b81c,
    0xa2cc_6aeb,
    0xddb2_b943,
    0x146b_19c0,
    0xed3d_59d5,
    0x8652_d53e,
    0xab81_3350,
    0x9cae_6756,
];
/// Start of the xorshift32 stream of IDs; not the evaluation seed of any other report.
const ID_SEED: u32 = 0x2026_1205;
/// Family members counted exactly in `algebra`.
const MEMBERS: usize = 8;

/// The seed of family number `n`.
fn family(n: usize) -> u32 {
    (0..8)
        .filter(|k| n >> k & 1 == 1)
        .fold(POC, |a, k| a ^ FAMILY[k])
}

fn key(seed: u32) -> Key {
    Key::from_seed(NonZeroU32::new(seed).expect("a family seed is nonzero"))
}

fn xorshift(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}

// ---------------------------------------------------------------------------------------
// Shapes and the maps of the tile

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Shape {
    w: usize,
    h: usize,
}

const fn sh(w: usize, h: usize) -> Shape {
    Shape { w, h }
}

/// Every shape with 64 positions whose sides are powers of two.
const SHAPES: [Shape; 7] = [
    sh(8, 8),
    sh(4, 16),
    sh(16, 4),
    sh(2, 32),
    sh(32, 2),
    sh(1, 64),
    sh(64, 1),
];
/// The shapes embedded and read in `images` and `sync`.
const IMAGE_SHAPES: [Shape; 5] = [sh(8, 8), sh(4, 16), sh(16, 4), sh(2, 32), sh(1, 64)];

impl Shape {
    fn t(self) -> Shape {
        sh(self.h, self.w)
    }
    fn name(self) -> String {
        format!("{}×{}", self.w, self.h)
    }
}

/// Image turn or mirror `g` on pixel coordinates, up to a translation: 0 the identity, 1 and 2
/// the mirrors in x and y, 3 the half turn; 4 to 7 swap the axes (the transpose, the two
/// quarter turns and the anti-transpose).
fn turn(g: usize, x: i64, y: i64) -> (i64, i64) {
    match g {
        0 => (x, y),
        1 => (-x, y),
        2 => (x, -y),
        3 => (-x, -y),
        4 => (y, x),
        5 => (-y, x),
        6 => (y, -x),
        _ => (-y, -x),
    }
}

/// The shape a tile of `s` has after turn `g`.
fn turned(g: usize, s: Shape) -> Shape {
    if g < 4 {
        s
    } else {
        s.t()
    }
}

/// What a reader of shape `r` reads at phase `(dx, dy)` from an image whose mark of shape `k`
/// was turned by `g`: for each reader position, the set of mark positions it averages (bit
/// `j` for position `j`). Reader position `(u, v)` covers the pixels `(dx + u + r.w i, dy + v +
/// r.h j)`; they come from the pixels `turn(g, ·)` of the image as embedded, whose mark
/// positions are their coordinates modulo `k.w` and `k.h`. A translation of the mark only
/// relabels the phases, so the 64 phases with the mark at the origin are all of them.
fn classes(r: Shape, k: Shape, g: usize, dx: usize, dy: usize) -> [u64; 64] {
    let (ex, fx) = (turn(g, r.w as i64, 0), turn(g, 0, r.h as i64));
    let (ax, ay) = (ex.0 + fx.0, ex.1 + fx.1);
    core::array::from_fn(|p| {
        let (u, v) = (p % r.w, p / r.w);
        let (x0, y0) = turn(g, (dx + u) as i64, (dy + v) as i64);
        let xs = (0..64i64).fold(0u64, |m, n| m | 1 << (x0 + n * ax).rem_euclid(k.w as i64));
        let ys = (0..64i64).fold(0u64, |m, n| m | 1 << (y0 + n * ay).rem_euclid(k.h as i64));
        let mut c = 0u64;
        for x in (0..k.w).filter(|&x| xs >> x & 1 == 1) {
            for y in (0..k.h).filter(|&y| ys >> y & 1 == 1) {
                c |= 1 << (x + k.w * y);
            }
        }
        c
    })
}

/// The `w · h` phases of a reader of shape `r`, in the order of the detector.
fn phases(r: Shape) -> impl Iterator<Item = (usize, usize)> {
    (0..r.h).flat_map(move |dy| (0..r.w).map(move |dx| (dx, dy)))
}

/// All maps from reader `r` to mark `k`: `(g, dx, dy, classes)`.
fn maps(r: Shape, k: Shape) -> Vec<(usize, usize, usize, [u64; 64])> {
    (0..8)
        .flat_map(|g| phases(r).map(move |(dx, dy)| (g, dx, dy, classes(r, k, g, dx, dy))))
        .collect()
}

/// The classes as a permutation, if every class is one position.
fn as_perm(c: &[u64; 64]) -> Option<Perm> {
    c.iter()
        .all(|m| m.count_ones() == 1)
        .then(|| core::array::from_fn(|p| c[p].trailing_zeros() as usize))
}

/// Groups of the image's turns: as embedded, turned keeping the axes, axes swapped.
fn group(g: usize) -> usize {
    match g {
        0 => 0,
        1..=3 => 1,
        _ => 2,
    }
}

const GROUPS: [&str; 3] = [
    "as embedded (64 phases)",
    "mirrored or turned by 180° (3 × 64)",
    "axes swapped: turned by 90° or transposed (4 × 64)",
];

// ---------------------------------------------------------------------------------------
// Algebra

/// A GF(2) system in the 32 bits of an ID, eliminated once so that each right-hand side can
/// be checked fast: `rank`, and the combinations of rows (bit `i` for row `i`) whose
/// coefficients sum to 0; a right-hand side is consistent exactly when it sums to 0 over
/// each of them. Then `2^(32 − rank)` IDs solve it.
struct System {
    rank: u32,
    kernel: Vec<u128>,
}

impl System {
    fn new(rows: &[u32]) -> System {
        assert!(rows.len() <= 128);
        let mut basis: Vec<(u32, u128)> = Vec::new();
        let mut kernel = Vec::new();
        for (i, &r) in rows.iter().enumerate() {
            let (mut v, mut c) = (r, 1u128 << i);
            for &(b, bc) in &basis {
                if v ^ b < v {
                    v ^= b;
                    c ^= bc;
                }
            }
            if v == 0 {
                kernel.push(c);
            } else {
                basis.push((v, c));
                basis.sort_by_key(|r| std::cmp::Reverse(r.0));
            }
        }
        System {
            rank: basis.len() as u32,
            kernel,
        }
    }
    fn consistent(&self, rhs: u128) -> bool {
        self.kernel
            .iter()
            .all(|&c| (c & rhs).count_ones().is_multiple_of(2))
    }
}

/// `a[j]`: the ID bits that word bit `j` (payload position `j`) depends on, `ℓ(id)_j = a[j] · id`.
fn id_rows() -> [u32; 64] {
    let basis: Vec<u64> = (0..32).map(|i| ell(1 << i)).collect();
    core::array::from_fn(|j| (0..32).fold(0, |a, i| a | (((basis[i] >> (63 - j)) & 1) as u32) << i))
}

fn wbit(w: u64, j: usize) -> u32 {
    ((w >> (63 - j)) & 1) as u32
}

/// A map whose classes have more than one position, prepared for [`Unanimous::count`]: the
/// IDs of the mark whose embedded signs are equal within every class (so that every reader
/// position reads one sign, whatever the image adds to the tile mean) and whose read word
/// the reader accepts. Classes overlap in components; the signs must be constant on each.
struct Unanimous {
    /// `(j, root)`: word bit `j` must equal word bit `root` of its component.
    pairs: Vec<(usize, usize)>,
    /// One position of each reader position's class.
    rep: Perm,
    system: System,
}

impl Unanimous {
    fn new(c: &[u64; 64], a: &[u32; 64]) -> Unanimous {
        let mut root: [usize; 64] = core::array::from_fn(|j| j);
        fn find(root: &mut [usize; 64], j: usize) -> usize {
            let mut r = j;
            while root[r] != r {
                r = root[r];
            }
            root[j] = r;
            r
        }
        for m in c {
            let first = m.trailing_zeros() as usize;
            for j in (0..64).filter(|&j| m >> j & 1 == 1) {
                let (x, y) = (find(&mut root, first), find(&mut root, j));
                root[x.max(y)] = x.min(y);
            }
        }
        let pairs: Vec<(usize, usize)> = (0..64)
            .map(|j| (j, find(&mut root, j)))
            .filter(|&(j, r)| j != r)
            .collect();
        let rep: Perm = core::array::from_fn(|p| c[p].trailing_zeros() as usize);
        let cols: Vec<u32> = (0..32).map(|i| s_lin(apply(&rep, ell(1 << i)))).collect();
        let mut rows: Vec<u32> = pairs.iter().map(|&(j, r)| a[j] ^ a[r]).collect();
        rows.extend((0..32).map(|b| (0..32).fold(0u32, |acc, i| acc | ((cols[i] >> b) & 1) << i)));
        let system = System::new(&rows);
        Unanimous { pairs, rep, system }
    }

    /// The IDs of the mark (chip mask `gb`) that the reader (chip mask `ga`) accepts within
    /// radius `t` with every class unanimous. Different syndromes give disjoint sets.
    fn count(&self, ga: u64, gb: u64, t: u32, all_cols: &[u32; 64]) -> u64 {
        let base = packet_coded(0, Code::Parity) ^ gb;
        let mut rhs = 0u128;
        for (i, &(j, r)) in self.pairs.iter().enumerate() {
            rhs |= ((wbit(base, j) ^ wbit(base, r)) as u128) << i;
        }
        let v = s(apply(&self.rep, base) ^ ga);
        let n = self.pairs.len();
        let targets = std::iter::once(0).chain(all_cols.iter().copied().filter(|_| t >= 1));
        targets
            .filter(|&target| self.system.consistent(rhs | ((target ^ v) as u128) << n))
            .count() as u64
            * (1u64 << (32 - self.system.rank))
    }
}

/// The IDs whose mark, read by the same format through the permutation `p` (chip mask `g`
/// on both sides), gives a word within `t` of the embedded packet itself: `apply(p, ℓ(id)) ⊕
/// ℓ(id) = apply(p, p₀ ⊕ g) ⊕ g ⊕ p₀ ⊕ e` for an `e` of weight at most `t`. These IDs are
/// accepted and read right.
fn own_reads(p: &Perm, g: u64, t: u32, a: &[u32; 64]) -> u64 {
    let rows: Vec<u32> = (0..64).map(|j| a[p[j]] ^ a[j]).collect();
    let system = System::new(&rows);
    let p0 = packet_coded(0, Code::Parity);
    let c = apply(p, p0 ^ g) ^ g ^ p0;
    let errors = std::iter::once(0u64).chain((0..64).filter(|_| t >= 1).map(|k| 1u64 << (63 - k)));
    let rhs = |w: u64| (0..64).fold(0u128, |r, j| r | (wbit(w, j) as u128) << j);
    errors.filter(|&e| system.consistent(rhs(c ^ e))).count() as u64 * (1u64 << (32 - system.rank))
}

/// The model word and the weak positions (bit `63 − p`) that a reader with chip mask `ga`
/// reads through `c` from the mark word `wb = packet ⊕ g_b`: position `p` sums the signs of
/// its class, `r_p`; the tile mean and the prefilter subtract `S / 64` of the aligned
/// amplitude (`S` the sum of all 64 signs), so in units of `A / 64` it sees
/// `(−1)^(g_a,p) (64 r_p / m − S)` (as `rakkan-phases`, with `m` positions per class).
fn read_word(ga: u64, wb: u64, c: &[u64; 64]) -> (u64, u64) {
    let neg = (0..64).fold(0u64, |a, j| a | (wb >> (63 - j) & 1) << j);
    let total = 64 - 2 * neg.count_ones() as i32;
    let (mut w, mut weak) = (0u64, 0u64);
    for (p, &m) in c.iter().enumerate() {
        let size = m.count_ones() as i32;
        let r = size - 2 * (m & neg).count_ones() as i32;
        let sign = if wbit(ga, p) == 0 { 1 } else { -1 };
        let value = sign * (64 / size * r - total);
        if r == 0 || value == 0 {
            weak |= 1 << (63 - p);
        }
        if value < 0 {
            w |= 1 << (63 - p);
        }
    }
    (w, weak)
}

fn algebra(sample: usize, threads: usize) {
    let cols = columns();
    let a = id_rows();
    let fam: Vec<u32> = (0..MEMBERS).map(family).collect();
    let started = Instant::now();
    println!("# Tile shapes: algebra\n");
    println!(
        "Shapes: {}. Family members 0–{} (`docs/reference/formats.md`).\n",
        SHAPES
            .iter()
            .map(|s| s.name())
            .collect::<Vec<_>>()
            .join(", "),
        MEMBERS - 1
    );

    // 1. Structure.
    println!("## What a reader's phases read\n");
    println!("Per ordered pair (reader R, mark K) and image group: the number of maps (turn and phase) whose read is a permutation of the tile, and the class size m of the others (each reader position averages m mark positions).\n");
    println!(
        "| Reader R | Mark K | {} |\n|---|---|---|---|---|",
        GROUPS.join(" | ")
    );
    for &r in &SHAPES {
        for &k in &SHAPES {
            let mut cells = [String::new(), String::new(), String::new()];
            for (gi, cell) in cells.iter_mut().enumerate() {
                let ms: Vec<_> = maps(r, k)
                    .into_iter()
                    .filter(|m| group(m.0) == gi)
                    .collect();
                let perms = ms.iter().filter(|m| as_perm(&m.3).is_some()).count();
                let sizes: std::collections::BTreeSet<u32> =
                    ms.iter().map(|m| m.3[0].count_ones()).collect();
                *cell = format!(
                    "{perms} of {} permutations; m = {}",
                    ms.len(),
                    sizes
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            println!("| {} | {} | {} |", r.name(), k.name(), cells.join(" | "));
        }
    }

    // 2. Exact counts.
    println!("\n## IDs accepted for certain: exact counts over all 2³² IDs\n");
    println!("For each ordered pair of family members (reader seed a, mark seed b) of 0–{}, the number of the mark's 2³² IDs that the reader accepts, summed over the maps of the group: where the read is a permutation, through `gf2::aliases` (every image); where it averages, only the IDs whose signs are equal within every class (`Unanimous`), which every image then reads alike. The aligned tile (R = K, as embedded, the phase of the embedding) is listed apart. Ranges over the {} pairs a ≠ b, and over the {} pairs a = b (for R = K, the format's own reader: IDs read as another ID of the format; maps that read the embedded ID itself are not counted).\n", MEMBERS - 1, MEMBERS * (MEMBERS - 1), MEMBERS);
    println!("| Reader R | Mark K | t | aligned tile, a ≠ b | {} | a = b: {} |\n|---|---|---|---|---|---|---|---|---|---|", GROUPS.map(|g| format!("{g}, a ≠ b")).join(" | "), GROUPS.join(" | "));
    let pairs: Vec<(usize, usize)> = (0..MEMBERS)
        .flat_map(|i| (0..MEMBERS).map(move |j| (i, j)))
        .collect();
    for &r in &SHAPES {
        for &k in &SHAPES {
            let ms = maps(r, k);
            // counts[t][pair][group], aligned[t][pair]
            let work = |chunk: &[(usize, usize)]| -> Vec<([[u64; 3]; 2], [u64; 2])> {
                let prepared: Vec<_> = ms
                    .iter()
                    .map(|(g, dx, dy, c)| {
                        let aligned = r == k && *g == 0 && (*dx, *dy) == (0, 0);
                        match as_perm(c) {
                            Some(p) => (group(*g), aligned, Ok((id_span(&p), p))),
                            None => (group(*g), aligned, Err(Unanimous::new(c, &a))),
                        }
                    })
                    .collect();
                chunk
                    .iter()
                    .map(|&(i, j)| {
                        let (ga, gb) = (mask(fam[i]), mask(fam[j]));
                        let (mut out, mut al) = ([[0u64; 3]; 2], [0u64; 2]);
                        for t in 0..2u32 {
                            for (gr, aligned, m) in &prepared {
                                let n = match m {
                                    // A reader of the same format through a map that reads the
                                    // embedded ID itself (a mirror of a 2-wide tile is a shift)
                                    // reads right; only other IDs are counted.
                                    Ok((span, p)) => {
                                        let own = if i == j && r == k {
                                            own_reads(p, ga, t, &a)
                                        } else {
                                            0
                                        };
                                        ((aliases(span, p, ga, gb, t, &cols).len() as u64)
                                            << (32 - span.rank()))
                                            - own
                                    }
                                    Err(u) => u.count(ga, gb, t, &cols),
                                };
                                if *aligned {
                                    al[t as usize] = n;
                                } else {
                                    out[t as usize][*gr] += n;
                                }
                            }
                        }
                        (out, al)
                    })
                    .collect()
            };
            let res = par_chunks(&pairs, threads, work);
            for t in 0..2 {
                let range = |sel: &dyn Fn(usize) -> bool, f: &dyn Fn(usize) -> u64| {
                    let v: Vec<u64> = (0..pairs.len()).filter(|&x| sel(x)).map(f).collect();
                    let (lo, hi) = (v.iter().min().unwrap(), v.iter().max().unwrap());
                    if lo == hi {
                        lo.to_string()
                    } else {
                        format!("{lo}–{hi}")
                    }
                };
                let cross = |x: usize| pairs[x].0 != pairs[x].1;
                let same = |x: usize| pairs[x].0 == pairs[x].1;
                let aligned = if r == k {
                    range(&cross, &|x| res[x].1[t])
                } else {
                    "—".into()
                };
                let cg: Vec<String> = (0..3)
                    .map(|gi| range(&cross, &|x| res[x].0[t][gi]))
                    .collect();
                let sg: Vec<String> = (0..3)
                    .map(|gi| range(&same, &|x| res[x].0[t][gi]))
                    .collect();
                println!(
                    "| {} | {} | {t} | {aligned} | {} | {} |",
                    r.name(),
                    k.name(),
                    cg.join(" | "),
                    sg.join(" | ")
                );
            }
        }
    }
    eprintln!("exact counts: {:.0} s", started.elapsed().as_secs_f64());

    // 2b. Phases half a chip off the grid of chips (c ≥ 2).
    println!(
        "\n## Phases half a chip off: IDs read alike on every image, exact over all 2³² IDs\n"
    );
    println!("At a phase half a chip off in x, a reader chip covers two neighbouring chips of the grid in equal parts, so reader position p averages the union of its classes at the whole-chip phases dx and dx + 1 (in y, dy and dy + 1; in both, the four). Counted as above for unanimous classes (`Unanimous`), summed over all 512 maps (turns and whole-chip phases). Pairs of different members a ≠ b, and a = b for R ≠ K; the format's own reader (R = K, a = b) is left out, as its reads there are mostly right.\n");
    println!("| Reader R | Mark K | t | half in x, a ≠ b | half in y, a ≠ b | half in both, a ≠ b | a = b, R ≠ K: x / y / both |\n|---|---|---|---|---|---|---|");
    for &r in &SHAPES {
        for &k in &SHAPES {
            let ms = maps(r, k);
            let union = |c0: &[u64; 64], c1: [u64; 64]| -> [u64; 64] {
                core::array::from_fn(|p| c0[p] | c1[p])
            };
            let prepared: Vec<[Unanimous; 3]> = ms
                .iter()
                .map(|(g, dx, dy, c)| {
                    let x = union(c, classes(r, k, *g, dx + 1, *dy));
                    let y = union(c, classes(r, k, *g, *dx, dy + 1));
                    let both = union(
                        &union(&x, classes(r, k, *g, *dx, dy + 1)),
                        classes(r, k, *g, dx + 1, dy + 1),
                    );
                    [
                        Unanimous::new(&x, &a),
                        Unanimous::new(&y, &a),
                        Unanimous::new(&both, &a),
                    ]
                })
                .collect();
            let chosen: Vec<(usize, usize)> = pairs
                .iter()
                .copied()
                .filter(|&(i, j)| i != j || r != k)
                .collect();
            let work = |chunk: &[(usize, usize)]| -> Vec<[[u64; 3]; 2]> {
                chunk
                    .iter()
                    .map(|&(i, j)| {
                        let (ga, gb) = (mask(fam[i]), mask(fam[j]));
                        let mut out = [[0u64; 3]; 2];
                        for t in 0..2u32 {
                            for u in &prepared {
                                for (o, x) in out[t as usize].iter_mut().zip(u) {
                                    *o += x.count(ga, gb, t, &cols);
                                }
                            }
                        }
                        out
                    })
                    .collect()
            };
            let res = par_chunks(&chosen, threads, work);
            // `t` indexes the inner level of `res[x]` and is printed.
            #[allow(clippy::needless_range_loop)]
            for t in 0..2 {
                let range = |same: bool, h: usize| {
                    let v: Vec<u64> = (0..chosen.len())
                        .filter(|&x| (chosen[x].0 == chosen[x].1) == same)
                        .map(|x| res[x][t][h])
                        .collect();
                    match (v.iter().min(), v.iter().max()) {
                        (Some(lo), Some(hi)) if lo == hi => lo.to_string(),
                        (Some(lo), Some(hi)) => format!("{lo}–{hi}"),
                        _ => "—".into(),
                    }
                };
                let same = if r == k {
                    "—".to_string()
                } else {
                    (0..3)
                        .map(|h| range(true, h))
                        .collect::<Vec<_>>()
                        .join(" / ")
                };
                println!(
                    "| {} | {} | {t} | {} | {} | {} | {same} |",
                    r.name(),
                    k.name(),
                    range(false, 0),
                    range(false, 1),
                    range(false, 2)
                );
            }
        }
    }
    eprintln!("half-chip counts: {:.0} s", started.elapsed().as_secs_f64());

    // 3. The model over a sample of IDs.
    println!("\n## Expected passes per trial under the strong/weak model ({sample} IDs)\n");
    println!("Mark seed b = member 1, reader seed a = member 0 (different seeds) or 1 (the same seed). For each sampled ID of the mark, the sum over the maps of the group of the expected number of packets the reader accepts (positions whose class sums to 0 read fair coins; `gf2::phase_passes`), averaged over the IDs; the largest per-ID sum; and the maps (summed over the IDs) whose whole model word, weak positions at the sign of the tile-mean term, is within t of a packet. For R = K and a = b, passes with the embedded ID are left out (`gf2::phase_risk`). Fair-coin value for comparison: N_t · 2⁻³² per map, 64 maps per group as embedded.\n");
    println!(
        "| Reader R | Mark K | a | t | {} |\n|---|---|---|---|---|---|---|",
        GROUPS
            .map(|g| format!("{g}: mean / largest / whole words"))
            .join(" | ")
    );
    let mut x = ID_SEED;
    let ids: Vec<u32> = (0..sample).map(|_| xorshift(&mut x)).collect();
    let gb = mask(family(1));
    for &r in &SHAPES {
        for &k in &SHAPES {
            let ms = maps(r, k);
            for seed_a in [0usize, 1] {
                let ga = mask(family(seed_a));
                let work = |chunk: &[u32]| -> Vec<[[(f64, u64); 3]; 2]> {
                    chunk
                        .iter()
                        .map(|&id| {
                            let wb = packet_coded(id, Code::Parity) ^ gb;
                            let mut out = [[(0f64, 0u64); 3]; 2];
                            for (g, dx, dy, c) in &ms {
                                if r == k && seed_a == 1 && *g == 0 && (*dx, *dy) == (0, 0) {
                                    continue;
                                }
                                let (w, weak) = read_word(ga, wb, c);
                                // For the format's own reader, passes with the embedded ID are
                                // right reads and are left out.
                                let own =
                                    (r == k && seed_a == 1).then(|| packet_coded(id, Code::Parity));
                                for t in 0..2u32 {
                                    let o = &mut out[t as usize][group(*g)];
                                    o.0 += own.map_or_else(
                                        || phase_passes(w, weak, t, &cols),
                                        |p| phase_risk(w, weak, p, t, &cols),
                                    );
                                    o.1 += u64::from(
                                        nearest_packet(w, t, &cols).is_some_and(|p| Some(p) != own),
                                    );
                                }
                            }
                            out
                        })
                        .collect()
                };
                let res = par_chunks(&ids, threads, work);
                for t in 0..2 {
                    let cells: Vec<String> = (0..3)
                        .map(|gi| {
                            let mean =
                                res.iter().map(|o| o[t][gi].0).sum::<f64>() / ids.len() as f64;
                            let max = res.iter().map(|o| o[t][gi].0).fold(0.0, f64::max);
                            let whole: u64 = res.iter().map(|o| o[t][gi].1).sum();
                            format!("{mean:.2e} / {max:.2e} / {whole}")
                        })
                        .collect();
                    println!(
                        "| {} | {} | {seed_a} | {t} | {} |",
                        r.name(),
                        k.name(),
                        cells.join(" | ")
                    );
                }
            }
        }
    }
    eprintln!("total: {:.0} s", started.elapsed().as_secs_f64());
}

fn par_chunks<I: Sync, T: Send>(
    items: &[I],
    threads: usize,
    f: impl Fn(&[I]) -> Vec<T> + Sync,
) -> Vec<T> {
    let chunk = items.len().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = items.chunks(chunk).map(|c| sc.spawn(|| f(c))).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

// ---------------------------------------------------------------------------------------
// Embedding and detection with a tile of any shape

/// `rakkan_embed::embed_level` with the tile of `shape`.
fn embed(
    key: &Key,
    id: u32,
    shape: Shape,
    level: Level,
    pixels: &mut [u8],
    width: usize,
    height: usize,
) {
    let chip = level.pattern().chip;
    let colours = marked_channels(level.pattern().channel);
    let s = signs_coded(key, id, level.code());
    let a = level.amplitude() as i16;
    for y in 0..height {
        for x in 0..width {
            let d = s[(x / chip) % shape.w + shape.w * ((y / chip) % shape.h)] * a;
            for c in colours.clone() {
                let i = (y * width + x) * 3 + c;
                pixels[i] = (pixels[i] as i16 + d).clamp(0, 255) as u8;
            }
        }
    }
}

/// The prefilter's window for a tile of another shape.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Window {
    /// `max(w, 8) c × max(h, 8) c`: whole tiles, so the pattern only adds a constant
    /// (`docs/reference/specification.md`, section 12), as the current window does for 8 × 8.
    Tiles,
    /// The current `8c × 8c`, whatever the shape: for a long tile it holds only part of it,
    /// so the pattern adds a different amount at each position (the same in every tile).
    Square,
}

/// `rakkan_detect::internals::prefilter` with `Prefilter::Wiener` over the window `[x − wx / 2, x + wx / 2)
/// × [y − wy / 2, y + wy / 2)` of [`Window`], cut at the border.
fn wiener(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    window: Window,
) -> Vec<f64> {
    let stride = width + 1;
    let mut s1 = vec![0f64; stride * (height + 1)];
    let mut s2 = vec![0f64; stride * (height + 1)];
    for y in 0..height {
        let (mut r1, mut r2) = (0f64, 0f64);
        for x in 0..width {
            let b = plane[y * width + x] as f64;
            r1 += b;
            r2 += b * b;
            s1[(y + 1) * stride + x + 1] = s1[y * stride + x + 1] + r1;
            s2[(y + 1) * stride + x + 1] = s2[y * stride + x + 1] + r2;
        }
    }
    let box_sum = |s: &[f64], x0: usize, y0: usize, x1: usize, y1: usize| {
        s[y1 * stride + x1] - s[y0 * stride + x1] - s[y1 * stride + x0] + s[y0 * stride + x0]
    };
    let (hx, hy) = match window {
        Window::Tiles => (shape.w.max(8) * chip / 2, shape.h.max(8) * chip / 2),
        Window::Square => (4 * chip, 4 * chip),
    };
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        let (y0, y1) = (y.saturating_sub(hy), (y + hy).min(height));
        for x in 0..width {
            let (x0, x1) = (x.saturating_sub(hx), (x + hx).min(width));
            let n = ((x1 - x0) * (y1 - y0)) as f64;
            let mean = box_sum(&s1, x0, y0, x1, y1) / n;
            let r = plane[y * width + x] as f64 - mean;
            out.push(r / (box_sum(&s2, x0, y0, x1, y1) / n - mean * mean).max(1.0));
        }
    }
    out
}

/// The sums of one phase: tiles, and per tile position the sums of the residuals and of
/// their squares (as `Residuals` of `rakkan-detect`).
struct PhaseSums {
    dx: usize,
    dy: usize,
    n: usize,
    sum: [f64; 64],
    sq: [f64; 64],
}

/// The sums of every phase of a tile of `shape` (the key does not enter; every reader of the
/// shape and every orientation that keeps it uses them).
fn phase_sums(
    values: &[f64],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
) -> Vec<PhaseSums> {
    let block = (chip * chip) as f64;
    let mut out = Vec::new();
    let mut sums = Vec::new();
    for qy in 0..chip {
        for qx in 0..chip {
            let gw = width.saturating_sub(qx) / chip;
            let gh = height.saturating_sub(qy) / chip;
            sums.clear();
            for j in 0..gh {
                for i in 0..gw {
                    let mut s = 0f64;
                    for v in 0..chip {
                        let row = (qy + j * chip + v) * width + qx + i * chip;
                        s += values[row..row + chip].iter().sum::<f64>();
                    }
                    sums.push(s);
                }
            }
            for py in 0..shape.h {
                for px in 0..shape.w {
                    let nx = gw.saturating_sub(px) / shape.w;
                    let ny = gh.saturating_sub(py) / shape.h;
                    let mut p = PhaseSums {
                        dx: qx + chip * px,
                        dy: qy + chip * py,
                        n: nx * ny,
                        sum: [0.0; 64],
                        sq: [0.0; 64],
                    };
                    let mut tile = [0f64; 64];
                    for ty in 0..ny {
                        for tx in 0..nx {
                            let (x0, y0) = (px + tx * shape.w, py + ty * shape.h);
                            let mut total = 0f64;
                            for v in 0..shape.h {
                                let row = (y0 + v) * gw + x0;
                                for u in 0..shape.w {
                                    let b = sums[row + u];
                                    tile[u + shape.w * v] = b / block;
                                    total += b;
                                }
                            }
                            let mean = total / (64.0 * block);
                            // `tile`, `p.sum` and `p.sq` are indexed together by the position.
                            #[allow(clippy::needless_range_loop)]
                            for k in 0..64 {
                                let r = tile[k] - mean;
                                p.sum[k] += r;
                                p.sq[k] += r * r;
                            }
                        }
                    }
                    out.push(p);
                }
            }
        }
    }
    out
}

/// The tile position of turned shape `turned(g, s)` that reader bit `k` (position `(u, v)`
/// of `s`) is read from under orientation `g`.
fn orientation(g: usize, s: Shape) -> Perm {
    let (fw, fh) = (s.w - 1, s.h - 1);
    let a = turned(g, s);
    core::array::from_fn(|k| {
        let (u, v) = (k % s.w, k / s.w);
        let (x, y) = match g {
            0 => (u, v),
            1 => (fw - u, v),
            2 => (u, fh - v),
            3 => (fw - u, fh - v),
            4 => (v, u),
            5 => (fh - v, u),
            6 => (v, fw - u),
            _ => (fh - v, fw - u),
        };
        x + a.w * y
    })
}

/// Decodes every phase of `sums` for `key` with bit `k` read at position `perm[k]`, and
/// appends the hypotheses to `d` (as `Detection::check` of `rakkan-detect` with a
/// decoder); the orientation of each passing hypothesis is pushed to `orients`.
fn read(
    sums: &[PhaseSums],
    key: &Key,
    perm: &Perm,
    g: usize,
    decoder: &Decoder,
    d: &mut Detection,
    orients: &mut Vec<usize>,
) {
    let mut hs = Vec::new();
    hyps(sums, perm, g, &mut hs);
    read_hyps(&hs, mask(key.seed().get()), decoder, d, orients);
}

/// The key-free part of one decodable hypothesis of [`read`]: its phase, its orientation
/// (or, in `fp` at level `H`, its plane), and per reader bit `k` the sign of `mean / σ`
/// (bit `63 − k` of `neg` if negative, of `pos` if positive; neither if it is ±0) and
/// `|z_k|`. The key only flips signs, so the word read with chip mask `g` is
/// `(neg & !g) | (pos & g)`, and `neg` is the content's own sign word.
struct Hyp {
    dx: usize,
    dy: usize,
    g: usize,
    neg: u64,
    pos: u64,
    z: [f64; 64],
}

/// Appends the hypotheses of `sums` (bit `k` at position `perm[k]`, orientation `g`) that
/// are decodable for every key: a zero mean or a zero spread at some position makes a
/// hypothesis undecodable whatever the key.
fn hyps(sums: &[PhaseSums], perm: &Perm, g: usize, out: &mut Vec<Hyp>) {
    for p in sums {
        if p.n < 2 {
            continue;
        }
        let nf = p.n as f64;
        let mut h = Hyp {
            dx: p.dx,
            dy: p.dy,
            g,
            neg: 0,
            pos: 0,
            z: [0.0; 64],
        };
        let ok = (0..64).all(|k| {
            let j = perm[k];
            let mean = p.sum[j] / nf;
            let var = ((p.sq[j] - p.sum[j] * mean) / (nf - 1.0)).max(0.0);
            let sigma = var.sqrt() / nf.sqrt();
            if sigma == 0.0 || mean == 0.0 {
                return false;
            }
            let z = mean / sigma;
            h.z[k] = z.abs();
            if z < 0.0 {
                h.neg |= 1 << (63 - k);
            } else if z > 0.0 {
                h.pos |= 1 << (63 - k);
            }
            true
        });
        if ok {
            out.push(h);
        }
    }
}

/// Reads the hypotheses `hs` with chip mask `g` (bit `63 − k` for chip `k`), as [`read`].
fn read_hyps(hs: &[Hyp], g: u64, decoder: &Decoder, d: &mut Detection, orients: &mut Vec<usize>) {
    for h in hs {
        let bits = (h.neg & !g) | (h.pos & g);
        d.decodable += 1;
        d.syndrome_weights[syndrome(bits, decoder.code()).count_ones() as usize] += 1;
        d.fair_coin_passes += decoder.syndromes() as f64 / 4_294_967_296.0;
        if decoder.syndrome(bits) >> 16 == 0 {
            d.magic_only += 1;
        }
        if let Some((codeword, flipped)) = decoder.decode(bits, &h.z) {
            let z_min = (0..64)
                .filter(|k| flipped >> (63 - k) & 1 == 0)
                .map(|k| h.z[k])
                .fold(f64::INFINITY, f64::min);
            d.passing.push(passing(
                (h.dx, h.dy),
                (codeword >> 16) as u32,
                z_min,
                flipped.count_ones(),
            ));
            orients.push(h.g);
        }
    }
}

/// Agreeing neighbours of word `x` (bit `63 − k` for tile position `k`) laid out in the tile
/// of `s`, on the torus: 128 pairs, as `rakkan_detect::internals::smoothness` for 8 × 8. For a side of
/// 2 the two neighbours along it are the same position, and for a side of 1 a position is its
/// own neighbour.
fn smoothness_in(s: Shape, x: u64) -> u32 {
    let b = |u: usize, v: usize| x >> (63 - (u % s.w + s.w * (v % s.h))) & 1;
    let mut n = 0;
    for v in 0..s.h {
        for u in 0..s.w {
            n += u32::from(b(u, v) == b(u + 1, v)) + u32::from(b(u, v) == b(u, v + 1));
        }
    }
    n
}

/// Key-free choice between a rectangle `s` and its transpose: the mean product of the
/// `wiener`-filtered plane (the library's, central 512 × 512 at most) with itself shifted by
/// the short side along x and along y; the tile repeats after its short side along one axis
/// only. Two products per pixel; `rakkan_detect::internals::autocorrelation` would give the
/// same two values by an FFT of the whole window, about 5 times slower than a pass of the
/// search here. True for `s` itself.
fn axis_is(s: Shape, plane: &[u8], width: usize, height: usize, chip: usize) -> bool {
    let short = s.w.min(s.h) * chip;
    let (w, h) = (width.min(512), height.min(512));
    let (x0, y0) = ((width - w) / 2, (height - h) / 2);
    let f = prefilter(plane, width, height, chip, Prefilter::Wiener);
    let at = |x: usize, y: usize| f[(y0 + y) * width + x0 + x];
    let lag = |dx: usize, dy: usize| {
        let (mut sum, mut n) = (0f64, 0usize);
        for y in 0..h.saturating_sub(dy) {
            for x in 0..w.saturating_sub(dx) {
                sum += at(x, y) * at(x + dx, y + dy);
                n += 1;
            }
        }
        if n == 0 {
            0.0
        } else {
            sum / n as f64
        }
    };
    // The short side lies along x when the tile repeats after it along x.
    (lag(short, 0) >= lag(0, short)) == (s.w <= s.h)
}

// ---------------------------------------------------------------------------------------
// Level `H` for a tile of any shape

/// The stretch `S = diag(8 / w, 8 / h)` (determinant 1) that takes the tile lattice of `s`,
/// `diag(w c, h c) · Z²`, to the square lattice `8c · Z²` of the library's estimate.
fn stretch(s: Shape) -> (f64, f64) {
    (8.0 / s.w as f64, 8.0 / s.h as f64)
}

/// The maps of level `H`'s synchronization (`docs/reference/specification.md`, section 15) for a tile of
/// `shape`, in the convention of `rakkan_detect::internals::Estimate::map` on `plane` itself: the
/// library's estimate and homography from windows, unchanged, on the plane resampled by
/// [`stretch`] (`internals::resample` of `rakkan_detect`, bilinear), where the lattice is square.
/// With `S₀` the nominal stretch and `S = diag(W' / W, H' / H)` the one applied (the sizes
/// are rounded), a map `M'` estimated there is `M = S⁻¹ M' S₀` here, and a homography
/// `(A', g')` is `(S⁻¹ A' S₀, S₀ g')`. For 8 × 8 nothing is resampled, so the maps are the
/// library's. With `frame`, each map is then put in the tile's own frame ([`tile_frame`]).
/// The key and the ID are not looked at.
fn sync_maps(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    sync: &SyncParams,
    frame: bool,
) -> (Vec<[f64; 4]>, Option<Homography>) {
    sync_maps_with(plane, width, height, chip, shape, sync, frame, false)
}

/// [`sync_maps`]; with `direct`, the maps are those of [`rect_estimate`] on the plane as it
/// is (in the tile's frame by construction) and only the homography comes from the stretched
/// plane (put in the tile's frame if `frame`).
#[allow(clippy::too_many_arguments)]
fn sync_maps_with(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    sync: &SyncParams,
    frame: bool,
    direct: bool,
) -> (Vec<[f64; 4]>, Option<Homography>) {
    let (nx, ny) = stretch(shape);
    let (sw, sh_) = (
        ((width as f64 * nx).round() as usize).max(1),
        ((height as f64 * ny).round() as usize).max(1),
    );
    let owned;
    let p = if (sw, sh_) == (width, height) {
        plane
    } else {
        owned = resample(plane, width, height, sw, sh_);
        &owned[..]
    };
    let (ex, ey) = (sw as f64 / width as f64, sh_ as f64 / height as f64);
    let back = |m: [f64; 4]| from_stretched(m, (nx, ny), (ex, ey));
    let b0 = ((shape.w * chip) as f64, (shape.h * chip) as f64);
    let fix = |m: [f64; 4]| if frame { tile_frame(m, b0) } else { m };
    let maps = if direct {
        rect_estimate(plane, width, height, chip, shape, sync)
    } else {
        estimate(p, sw, sh_, chip, sync)
            .iter()
            .map(|e| fix(back(e.map)))
            .collect()
    };
    let hom = estimate_homography(p, sw, sh_, chip, sync).1.map(|h| {
        let a = back(h.a);
        let g = [h.g[0] * nx, h.g[1] * ny];
        let f = fix(a);
        if f == a {
            return Homography { a, g };
        }
        // `x ↦ H(V x)` with `V = A⁻¹ F`: Jacobian `F` at the centre, `g ↦ Vᵀ g`.
        let d = a[0] * a[3] - a[1] * a[2];
        let inv = [a[3] / d, -a[1] / d, -a[2] / d, a[0] / d];
        let v = [
            inv[0] * f[0] + inv[1] * f[2],
            inv[0] * f[1] + inv[1] * f[3],
            inv[2] * f[0] + inv[3] * f[2],
            inv[2] * f[1] + inv[3] * f[3],
        ];
        Homography {
            a: f,
            g: [v[0] * g[0] + v[2] * g[1], v[1] * g[0] + v[3] * g[1]],
        }
    });
    (maps, hom)
}

/// A map `M'` estimated on the plane stretched by `S = diag(ex, ey)` (the stretch applied),
/// for the tile normalized by `S₀ = diag(nx, ny)` ([`stretch`]), taken back to the plane as it
/// is: `M = S⁻¹ M' S₀`, entry by entry `[a' nx / ex, b' ny / ex, c' nx / ey, d' ny / ey]`.
/// With `S = S₀ = 8 D⁻¹`, `D = diag(w, h)`, this is `M = D M' D⁻¹`: `b'` is multiplied by
/// `w / h` and `c'` by `h / w` (`docs/contributing/results/2026-12-05-rect-lattice.md`, section 1).
fn from_stretched(m: [f64; 4], (nx, ny): (f64, f64), (ex, ey): (f64, f64)) -> [f64; 4] {
    [
        m[0] * nx / ex,
        m[1] * ny / ex,
        m[2] * nx / ey,
        m[3] * ny / ey,
    ]
}

/// The map `M` with its lattice `M · B₀ · Z²` (`B₀ = diag(b₀)`, the tile's sides in pixels)
/// written in the basis that the library's step 4 would choose in the tile's own frame:
/// Lagrange-reduced, and among `(±a, ±b)`, `(±b, ±a)` the one with a positive determinant
/// whose `L B₀⁻¹ / √det` is nearest the identity. The lattice is unchanged; only which of its
/// bases is the tile's frame. In the stretched plane a rotation by `θ` is a shear by
/// `(h / w) sin θ`, so the basis the library reduces there is the tile's own only while that
/// shear is below about one half; a rotated rectangle's own basis is near orthogonal, so it
/// is the reduced one here. Returns `m` itself (bit for bit) when the basis does not change.
fn tile_frame(m: [f64; 4], b0: (f64, f64)) -> [f64; 4] {
    let (mut a, mut b) = ((m[0] * b0.0, m[2] * b0.0), (m[1] * b0.1, m[3] * b0.1));
    let dot = |p: (f64, f64), q: (f64, f64)| p.0 * q.0 + p.1 * q.1;
    for _ in 0..64 {
        if dot(a, a) > dot(b, b) {
            std::mem::swap(&mut a, &mut b);
        }
        let mu = (dot(a, b) / dot(a, a)).round();
        if mu == 0.0 {
            break;
        }
        b = (b.0 - mu * a.0, b.1 - mu * a.1);
    }
    let to_map = |p: (f64, f64), q: (f64, f64)| [p.0 / b0.0, q.0 / b0.1, p.1 / b0.0, q.1 / b0.1];
    let mut best: Option<([f64; 4], f64)> = None;
    for (p, q) in [(a, b), (b, a)] {
        for (sp, sq) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let c = to_map((sp * p.0, sp * p.1), (sq * q.0, sq * q.1));
            let det = c[0] * c[3] - c[1] * c[2];
            if det <= 0.0 {
                continue;
            }
            let r = det.sqrt();
            let dist = (c[0] / r - 1.0).powi(2)
                + (c[1] / r).powi(2)
                + (c[2] / r).powi(2)
                + (c[3] / r - 1.0).powi(2);
            if best.is_none_or(|(_, d)| dist < d) {
                best = Some((c, dist));
            }
        }
    }
    let Some((c, _)) = best else { return m };
    // The same lattice in another basis: the change of basis is an integer matrix; keep `m`
    // when it is the identity.
    let d = m[0] * m[3] - m[1] * m[2];
    let w = [
        (m[3] * c[0] - m[1] * c[2]) / d,
        (m[3] * c[1] - m[1] * c[3]) / d,
        (m[0] * c[2] - m[2] * c[0]) / d,
        (m[0] * c[3] - m[2] * c[1]) / d,
    ];
    if w.iter()
        .zip([1.0, 0.0, 0.0, 1.0])
        .all(|(x, y)| (x - y).abs() < 1e-6)
    {
        m
    } else {
        c
    }
}

/// Level `H`'s detection for a tile of `shape` (as
/// `rakkan_detect::internals::detect_synced`): the phase search on the plane as it is,
/// under every map of [`sync_maps`] and under the homography, each a search of `64c²`
/// hypotheses pooled into one detection; the passing hypotheses record their map. Returns
/// the phase sums of each searched plane (key-free, shared by the readers of the shape)
/// with its map.
#[allow(clippy::too_many_arguments)]
fn sync_sums(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    window: Window,
    sync: &SyncParams,
    frame: bool,
) -> Vec<([f64; 4], Vec<PhaseSums>)> {
    sums_under(
        plane,
        width,
        height,
        chip,
        shape,
        window,
        sync_maps(plane, width, height, chip, shape, sync, frame),
    )
}

/// The phase sums of [`sync_sums`] under the given maps and homography.
#[allow(clippy::too_many_arguments)]
fn sums_under(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    window: Window,
    (maps, hom): (Vec<[f64; 4]>, Option<Homography>),
) -> Vec<([f64; 4], Vec<PhaseSums>)> {
    let sums = |p: &[u8], w: usize, h: usize| {
        phase_sums(&wiener(p, w, h, chip, shape, window), w, h, chip, shape)
    };
    let mut out = vec![(IDENTITY, sums(plane, width, height))];
    for m in maps {
        let (p, w, h) = warp(plane, width, height, m);
        out.push((m, sums(&p, w, h)));
    }
    if let Some(hm) = hom {
        if let Some((p, w, h)) = warp_homography(plane, width, height, &hm) {
            out.push((hm.a, sums(&p, w, h)));
        }
    }
    out
}

/// Reads the sums of [`sync_sums`] for `key` with the tile as embedded, one detection per
/// map absorbed in order (as the library pools them).
fn sync_read(
    sums: &[([f64; 4], Vec<PhaseSums>)],
    key: &Key,
    shape: Shape,
    decoder: &Decoder,
) -> Detection {
    let mut d = Detection::empty();
    for (map, s) in sums {
        let mut one = Detection::empty();
        read(
            s,
            key,
            &orientation(0, shape),
            0,
            decoder,
            &mut one,
            &mut Vec::new(),
        );
        d.absorb(one, |mut p| {
            p.map = *map;
            p
        });
    }
    d
}

// ---------------------------------------------------------------------------------------
// Level `H`: the lattice of a rectangular tile estimated on the plane as it is

/// Peaks taken from each part of an annulus, as the library's `PEAKS`.
const RECT_PEAKS: usize = 8;
/// Peaks of each annulus that span the bases of the vote, half the library's `VOTE_VECTORS`.
const RECT_VOTE_VECTORS: usize = 16;
/// As the library's `VOTE_POINTS` and `VOTED`.
const RECT_VOTE_POINTS: usize = 256;
const RECT_VOTED: usize = 8;

/// The lattice basis `L = M B₀` in pixels of a map `M` (`B₀ = diag(b0)`), in the layout
/// `[a, b, c, d]` of the maps: columns `(a, c)` and `(b, d)`.
fn to_basis(m: [f64; 4], b0: (f64, f64)) -> [f64; 4] {
    [m[0] * b0.0, m[1] * b0.1, m[2] * b0.0, m[3] * b0.1]
}

/// The map `M = L B₀⁻¹` of a basis `L` ([`to_basis`]).
fn to_map(l: [f64; 4], b0: (f64, f64)) -> [f64; 4] {
    [l[0] / b0.0, l[1] / b0.1, l[2] / b0.0, l[3] / b0.1]
}

fn det2(m: [f64; 4]) -> f64 {
    m[0] * m[3] - m[1] * m[2]
}

/// The lattice points `n ≠ 0` of the basis `L` (one of each pair `±n`) with `|L n| ≤
/// radius`. As the library's `lattice_points`, but each index is bounded by `radius` times
/// the length of its row of `L⁻¹` (`|n_k| = |row_k(L⁻¹) · L n|`), which holds for a lattice of
/// any shape; the library's bound assumes a near-square one.
fn rect_points(l: [f64; 4], radius: f64) -> Vec<(f64, f64)> {
    let d = det2(l);
    if d.is_nan() || d.abs() <= 1e-9 {
        return Vec::new();
    }
    let (ri, rj) = (
        (radius * l[3].hypot(l[1]) / d.abs()) as i64,
        (radius * l[2].hypot(l[0]) / d.abs()) as i64,
    );
    let mut out = Vec::new();
    for j in 0..=rj {
        for i in -ri..=ri {
            if j == 0 && i <= 0 {
                continue;
            }
            let (x, y) = (
                l[0] * i as f64 + l[1] * j as f64,
                l[2] * i as f64 + l[3] * j as f64,
            );
            if x * x + y * y <= radius * radius {
                out.push((i as f64, j as f64));
            }
        }
    }
    out
}

/// Bilinear interpolation of `r` between integer lags (the library's, which is private).
fn interpolate(r: &Autocorrelation, x: f64, y: f64) -> Option<f64> {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let v = |dx, dy| r.at(x0 + dx, y0 + dy);
    let top = v(0, 0)? * (1.0 - fx) + v(1, 0)? * fx;
    let bottom = v(0, 1)? * (1.0 - fx) + v(1, 1)? * fx;
    Some(top * (1.0 - fy) + bottom * fy)
}

/// The library's score for the basis `L`: the mean of `r` at the lattice points within
/// `radius` ([`rect_points`]).
fn rect_score(r: &Autocorrelation, l: [f64; 4], radius: f64) -> f64 {
    let v: Vec<f64> = rect_points(l, radius)
        .iter()
        .filter_map(|&(i, j)| interpolate(r, l[0] * i + l[1] * j, l[2] * i + l[3] * j))
        .collect();
    if v.is_empty() {
        f64::NEG_INFINITY
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// The library's refinement (weighted least squares on the sub-pixel peaks near the lattice
/// points, `L = (Σ w p nᵀ)(Σ w n nᵀ)⁻¹`, two passes per radius, the radius growing so that
/// each step predicts the next peaks within the 3 × 3 of `peak_near`) for a basis whose
/// vectors differ in length: first the shorter vector alone from its multiples (radius from
/// 1.5 times its length up to `radius` in steps of its length), then both from every
/// lattice point (radius from 1.5 times the longer vector's length in the same steps). Only
/// the multiples of the shorter vector would lie within the library's starting radius, and
/// the longer one's error times the number of short steps would leave the 3 × 3.
fn rect_refine(r: &Autocorrelation, mut l: [f64; 4], radius: f64) -> Option<[f64; 4]> {
    let col = |l: [f64; 4], k: usize| if k == 0 { (l[0], l[2]) } else { (l[1], l[3]) };
    let len = |v: (f64, f64)| v.0.hypot(v.1);
    let s = usize::from(len(col(l, 1)) < len(col(l, 0)));
    let mut a = col(l, s);
    let step = len(a);
    if step.is_nan() || step <= 0.5 {
        return None;
    }
    let mut rad = (1.5 * step).min(radius);
    loop {
        for _ in 0..2 {
            let (mut sw, mut sx, mut sy) = (0f64, 0f64, 0f64);
            for k in 1..=(rad / len(a)) as i64 {
                let k = k as f64;
                let Some(((px, py), v)) = r.peak_near((k * a.0, k * a.1)) else {
                    continue;
                };
                let w = v.max(0.0);
                sw += w * k * k;
                sx += w * k * px;
                sy += w * k * py;
            }
            if sw.is_nan() || sw <= 0.0 {
                return None;
            }
            a = (sx / sw, sy / sw);
            if len(a) < 0.5 * step {
                return None;
            }
        }
        if rad >= radius {
            break;
        }
        rad = (rad + step).min(radius);
    }
    if s == 0 {
        (l[0], l[2]) = a;
    } else {
        (l[1], l[3]) = a;
    }
    if det2(l).abs() < 0.5 * len(col(l, 0)) * len(col(l, 1)) {
        return None;
    }
    let mut rad = (1.5 * len(col(l, 1 - s))).min(radius);
    loop {
        for _ in 0..2 {
            let (mut snn, mut spn) = ([0f64; 4], [0f64; 4]);
            for (i, j) in rect_points(l, rad) {
                let Some(((px, py), v)) = r.peak_near((l[0] * i + l[1] * j, l[2] * i + l[3] * j))
                else {
                    continue;
                };
                let w = v.max(0.0);
                snn = [
                    snn[0] + w * i * i,
                    snn[1] + w * i * j,
                    snn[2] + w * j * i,
                    snn[3] + w * j * j,
                ];
                spn = [
                    spn[0] + w * px * i,
                    spn[1] + w * px * j,
                    spn[2] + w * py * i,
                    spn[3] + w * py * j,
                ];
            }
            let d = det2(snn);
            // Rejected unless greater, so also when either side is NaN.
            let floor = 1e-12 * (snn[0] + snn[3]).powi(2);
            if d.partial_cmp(&floor) != Some(core::cmp::Ordering::Greater) {
                return None;
            }
            let inv = [snn[3] / d, -snn[1] / d, -snn[2] / d, snn[0] / d];
            l = [
                spn[0] * inv[0] + spn[1] * inv[2],
                spn[0] * inv[1] + spn[1] * inv[3],
                spn[2] * inv[0] + spn[3] * inv[2],
                spn[2] * inv[1] + spn[3] * inv[3],
            ];
            // A basis that the fit made nearly collinear (the pairs' rule of step 3) or shorter
            // than a pixel spans no tile lattice.
            let (u, v) = (col(l, 0), col(l, 1));
            if det2(l).abs() < 0.5 * len(u) * len(v) || len(u).min(len(v)) < 1.0 {
                return None;
            }
        }
        if rad >= radius {
            return Some(l);
        }
        rad = (rad + step).min(radius);
    }
}

/// The library's range check in the tile's units: both columns of `M = L B₀⁻¹` of length in
/// `[lo, hi]` and `det M` in `[lo², hi²]`.
fn rect_in_range(l: [f64; 4], b0: (f64, f64), lo: f64, hi: f64) -> bool {
    let m = to_map(l, b0);
    let ok = |x: f64| x >= lo && x <= hi;
    let d = det2(m);
    ok(m[0].hypot(m[2])) && ok(m[1].hypot(m[3])) && d >= lo * lo && d <= hi * hi
}

/// The library's harmonic coverage for the tile of `s` with basis `L`: the share of the
/// points `f = L⁻ᵀ n` of the reciprocal lattice with `|n₁| < w`, `|n₂| < h` (inside the first
/// zero of the chip along each side; one of each pair `±n`) whose nearest bin of `spectrum`
/// has a positive weight. For `w = h = 8` this is `rakkan_detect::internals::harmonic_coverage`.
fn rect_coverage(spectrum: &Spectrum, l: [f64; 4], s: Shape) -> f64 {
    let d = det2(l);
    if d.is_nan() || d.abs() <= 1e-12 {
        return 0.0;
    }
    let g = [l[3] / d, -l[2] / d, -l[1] / d, l[0] / d];
    let (nx, ny) = (spectrum.nx as i64, spectrum.ny as i64);
    let (mut hit, mut all) = (0usize, 0usize);
    for j in 0..s.h as i64 {
        for i in -(s.w as i64 - 1)..s.w as i64 {
            if j == 0 && i <= 0 {
                continue;
            }
            let (i, j) = (i as f64, j as f64);
            let (fx, fy) = (g[0] * i + g[1] * j, g[2] * i + g[3] * j);
            let kx = ((fx * nx as f64).round() as i64).rem_euclid(nx) as usize;
            let ky = ((fy * ny as f64).round() as i64).rem_euclid(ny) as usize;
            all += 1;
            if spectrum.weights[ky * spectrum.nx + kx] > 0.0 {
                hit += 1;
            }
        }
    }
    hit as f64 / all as f64
}

/// Level `H`'s global maps for a tile of `shape` from its lattice `M B₀ Z²` (`B₀ = diag(wc,
/// hc)`) estimated on the plane as it is, in the tile's frame: the steps of
/// `rakkan_detect::internals::estimate` with the square `8c · Z²` replaced by `B₀ Z²`. For a
/// square tile it is the library's estimate itself.
///
/// 1. The library's window, prefilter, whitened autocorrelation and spectrum
///    (`rakkan_detect::internals::lattices` called with an empty annulus, so that it only
///    computes them), with lags up to `max(⌊min side / 3⌋, ⌈1.5 · max_scale · max(w, h) c⌉ + 2)`: the
///    library's rule with the longer side in place of `8c`.
/// 2. The local maxima of the autocorrelation; the [`RECT_PEAKS`] highest in the annulus of
///    the shorter side `[min_scale, max_scale] · min(w, h) c ± 1` at or above
///    `CORE_MIN_SCALE` of it and as many below, and the same for the longer side.
/// 3. Every pair of a short and a long peak that is not nearly collinear spans a basis; it
///    is reduced and oriented in the tile's frame ([`tile_frame`]), refined
///    ([`rect_refine`]), kept if in range ([`rect_in_range`]) and scored ([`rect_score`]).
///    With `sync.vote`, the lattices that `rakkan_detect::internals::vote_bases` ranks highest (the
///    [`RECT_VOTE_VECTORS`] highest peaks of each annulus span its bases, the
///    [`RECT_VOTE_POINTS`] highest positive maxima vote), up to [`RECT_VOTED`] not refined
///    above; with `sync.dense`, the index-2 superlattices twice and the library's
///    `drop_sublattices`.
/// 4. The library's selection: floors, the harmonic order ([`rect_coverage`]) with
///    `sync.harmonic`, no map near the identity or a better one, and the place kept for the
///    best map of the range of section 15.
///
/// The key and the ID are not looked at.
fn rect_estimate(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    shape: Shape,
    sync: &SyncParams,
) -> Vec<[f64; 4]> {
    if shape.w == shape.h {
        return estimate(plane, width, height, chip, sync)
            .iter()
            .map(|e| e.map)
            .collect();
    }
    let b0 = ((shape.w * chip) as f64, (shape.h * chip) as f64);
    let (short, long) = (b0.0.min(b0.1), b0.0.max(b0.1));
    let (ww, wh) = (width.min(sync.window), height.min(sync.window));
    let want = ((1.5 * sync.max_scale * long).ceil() as usize + 2).max(ww.min(wh) / 3);
    let period = (8 * chip) as f64;
    let probe = SyncParams {
        candidates: 1,
        min_scale: f64::INFINITY,
        max_scale: (want as f64 - 2.5) / (1.5 * period),
        vote: false,
        dense: false,
        harmonic: true,
        windows: 0,
        ..*sync
    };
    let Some(lat) = lattices(plane, width, height, chip, &probe) else {
        return Vec::new();
    };
    let r = &lat.autocorrelation;
    let radius = r.max_lag as f64 - 2.0;
    let (s_lo, s_hi) = (sync.min_scale, sync.max_scale);
    let lo_all = s_lo * short - 1.0;
    let l = r.max_lag as i64 - 1;
    let mut maxima: Vec<(f64, i64, i64)> = Vec::new();
    for dy in 0..=l {
        for dx in -l..=l {
            if dy == 0 && dx <= 0 {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f64).sqrt();
            if dist < lo_all || dist > radius {
                continue;
            }
            let v = r.at(dx, dy).expect("within the range");
            if (-1..=1)
                .flat_map(|j| (-1..=1).map(move |i| (i, j)))
                .filter(|&p| p != (0, 0))
                .all(|(i, j)| r.at(dx + i, dy + j).is_some_and(|n| v > n))
            {
                maxima.push((v, dx, dy));
            }
        }
    }
    maxima.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let dist = |p: &(f64, i64, i64)| ((p.1 * p.1 + p.2 * p.2) as f64).sqrt();
    let annulus = |side: f64, take_all: Option<usize>| -> Vec<(f64, i64, i64)> {
        let (lo, hi, core_lo) = (
            s_lo * side - 1.0,
            s_hi * side + 1.0,
            CORE_MIN_SCALE.max(s_lo) * side - 1.0,
        );
        let inside = maxima.iter().filter(|p| dist(p) >= lo && dist(p) <= hi);
        if let Some(n) = take_all {
            return inside.take(n).copied().collect();
        }
        let (core, below): (Vec<_>, Vec<_>) = inside.partition(|p| dist(p) >= core_lo);
        core.into_iter()
            .take(RECT_PEAKS)
            .chain(below.into_iter().take(RECT_PEAKS))
            .copied()
            .collect()
    };
    let (sp, lp) = (annulus(short, None), annulus(long, None));
    let same = |p: [f64; 4], q: [f64; 4]| same_map(to_map(p, b0), to_map(q, b0));
    // The coarse basis comes from integer peaks, whose direction is too rough to reduce the
    // longer vector against the shorter one; the refined basis is put in the tile's frame again.
    // A coarse basis whose vectors lie outside the annuli (`[min_scale, max_scale]` times the
    // tile's side ± 1 pixel; the index-2 superlattices of `dense` can) is not refined: the fit
    // moves them by less than a pixel, and a short one makes the fit slow.
    let coarse_in = |m: [f64; 4]| {
        let l = to_basis(m, b0);
        let ok = |x: f64, side: f64| x >= s_lo * side - 1.0 && x <= s_hi * side + 1.0;
        ok(l[0].hypot(l[2]), b0.0) && ok(l[1].hypot(l[3]), b0.1)
    };
    let refine_in = |coarse: [f64; 4]| {
        Some(coarse).filter(|&m| coarse_in(m))?;
        rect_refine(r, to_basis(coarse, b0), radius)
            .map(|l| to_basis(tile_frame(to_map(l, b0), b0), b0))
            .filter(|&l| rect_in_range(l, b0, s_lo, s_hi))
            .map(|l| Estimate {
                map: l,
                score: rect_score(r, l, radius),
            })
    };
    let mut found: Vec<Estimate> = Vec::new();
    let mut coarse_maps: Vec<[f64; 4]> = Vec::new();
    for &(_, ax, ay) in &sp {
        for &(_, bx, by) in &lp {
            let (a, b) = ((ax as f64, ay as f64), (bx as f64, by as f64));
            if (a.0 * b.1 - a.1 * b.0).abs() < 0.5 * (a.0.hypot(a.1) * b.0.hypot(b.1)) {
                continue;
            }
            let coarse = tile_frame(to_map([a.0, b.0, a.1, b.1], b0), b0);
            coarse_maps.push(coarse);
            found.extend(refine_in(coarse));
        }
    }
    if sync.vote {
        let vectors: Vec<_> = annulus(short, Some(RECT_VOTE_VECTORS))
            .into_iter()
            .chain(annulus(long, Some(RECT_VOTE_VECTORS)))
            .collect();
        let points: Vec<_> = maxima
            .iter()
            .filter(|p| p.0 > 0.0)
            .take(RECT_VOTE_POINTS)
            .copied()
            .collect();
        let voted = vote_bases(&vectors, &points, 1.0, lo_all, radius);
        let near = |p: [f64; 4], q: [f64; 4]| p.iter().zip(&q).all(|(x, y)| (x - y).abs() < 0.02);
        for coarse in voted
            .into_iter()
            .map(|c| tile_frame(to_map(c, b0), b0))
            .filter(|c| !coarse_maps.iter().any(|d| near(*c, *d)))
            .take(RECT_VOTED)
        {
            if let Some(e) = refine_in(coarse) {
                if !found.iter().any(|f| same(f.map, e.map)) {
                    found.push(e);
                }
            }
        }
    }
    if sync.dense {
        let mut queue: Vec<[f64; 4]> = found.iter().map(|e| e.map).collect();
        for _ in 0..2 {
            let mut next = Vec::new();
            for l in queue {
                let (b1, b2) = ((l[0], l[2]), (l[1], l[3]));
                let half = |v: (f64, f64)| (v.0 / 2.0, v.1 / 2.0);
                let mid = half((b1.0 + b2.0, b1.1 + b2.1));
                for (u, v) in [(half(b1), b2), (b1, half(b2)), (mid, b2)] {
                    let Some(e) = refine_in(tile_frame(to_map([u.0, v.0, u.1, v.1], b0), b0))
                    else {
                        continue;
                    };
                    if !found.iter().any(|f| same(f.map, e.map)) {
                        next.push(e.map);
                        found.push(e);
                    }
                }
            }
            queue = next;
        }
    }
    found.sort_by(|a, b| {
        b.score.total_cmp(&a.score).then(
            a.map
                .partial_cmp(&b.map)
                .unwrap_or(core::cmp::Ordering::Equal),
        )
    });
    if sync.dense {
        found = drop_sublattices(found, sync.min_relative_score);
    }
    // Step 4, as the library's `select_by`.
    let floor = found
        .first()
        .map_or(0.0, |e| sync.min_relative_score * e.score.max(0.0))
        .max(sync.min_score);
    let mut eligible: Vec<Estimate> = found
        .iter()
        .take_while(|e| e.score >= floor)
        .copied()
        .collect();
    if let (true, Some(spec)) = (sync.harmonic, &lat.spectrum) {
        let mut keyed: Vec<(f64, usize, Estimate)> = eligible
            .iter()
            .enumerate()
            .map(|(i, e)| (rect_coverage(spec, e.map, shape), i, *e))
            .collect();
        keyed.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        eligible = keyed.into_iter().map(|k| k.2).collect();
    }
    let mut out: Vec<[f64; 4]> = Vec::new();
    for e in eligible {
        let m = to_map(e.map, b0);
        if !same_map(m, IDENTITY)
            && !out.iter().any(|o| same_map(*o, m))
            && out.len() < sync.candidates
        {
            out.push(m);
        }
    }
    if s_lo < CORE_MIN_SCALE {
        let core = |l: [f64; 4]| rect_in_range(l, b0, CORE_MIN_SCALE, s_hi);
        if !out.iter().any(|&m| core(to_basis(m, b0))) {
            let mut old = found.iter().filter(|e| core(e.map)).peekable();
            let floor = old
                .peek()
                .map_or(0.0, |e| sync.min_relative_score * e.score.max(0.0))
                .max(sync.min_score);
            let reserved = old
                .take_while(|e| e.score >= floor)
                .map(|e| to_map(e.map, b0))
                .find(|&m| !same_map(m, IDENTITY) && !out.iter().any(|o| same_map(*o, m)));
            if let Some(m) = reserved {
                if out.len() == sync.candidates {
                    out.pop();
                }
                out.push(m);
            }
        }
    }
    out
}

/// A condition of the `sync` runs. Rotations and the keystone are applied to each colour
/// plane with the library's resamplers (`warp`, `warp_homography`: bilinear, rounded, the
/// largest centred rectangle of the original's aspect); stretches and downscales with the
/// Triangle filter of [`Cond::Resize`]. They follow the harness's `--geometric` and
/// `--downscales` conditions in kind, not pixel for pixel (the crops and the keystone's
/// fixed edge differ).
#[derive(Clone, Copy, Debug)]
enum SyncCond {
    None,
    Jpeg(u8),
    /// Rotation about the centre by this many degrees, then JPEG 75 if true.
    Rotate(i32, bool),
    /// Stretch by these percentages of width and height.
    Stretch(u32, u32),
    /// Keystone: the scale of the content differs by about this percentage between the top
    /// and the bottom row (the homography `q / (1 + g_y q_y)` with `g_y = −p / (100 H)`).
    Keystone(u32),
    /// Downscale to this percentage without the original size (Triangle filter).
    Down(u32),
}

const SYNC_CONDS: [SyncCond; 10] = [
    SyncCond::None,
    SyncCond::Jpeg(75),
    SyncCond::Rotate(3, false),
    SyncCond::Rotate(-10, false),
    SyncCond::Rotate(3, true),
    SyncCond::Stretch(110, 100),
    SyncCond::Stretch(100, 110),
    SyncCond::Keystone(4),
    SyncCond::Down(75),
    SyncCond::Down(50),
];

impl SyncCond {
    fn name(self) -> String {
        match self {
            SyncCond::None => "none".into(),
            SyncCond::Jpeg(q) => format!("JPEG {q} (4:2:0)"),
            SyncCond::Rotate(d, j) => format!("rotate {d:+}°{}", if j { ", JPEG 75" } else { "" }),
            SyncCond::Stretch(x, y) => format!("stretch {x} % × {y} %"),
            SyncCond::Keystone(p) => format!("keystone {p} %"),
            SyncCond::Down(p) => format!("downscale {p} %"),
        }
    }
    /// Read by all readers (marks of other shapes and seeds), not only the format's own.
    fn cross(self) -> bool {
        matches!(self, SyncCond::None | SyncCond::Rotate(3, false))
    }
    /// The condition's map in the convention of `rakkan_detect::internals::Estimate::map` (a point `x` of
    /// the undistorted image, relative to the centre, lies at `M x`), if it is linear.
    fn true_map(self) -> Option<[f64; 4]> {
        match self {
            SyncCond::None | SyncCond::Jpeg(_) => Some(IDENTITY),
            SyncCond::Rotate(d, _) => {
                let (s, c) = (d as f64).to_radians().sin_cos();
                Some([c, -s, s, c])
            }
            SyncCond::Stretch(x, y) => Some([x as f64 / 100.0, 0.0, 0.0, y as f64 / 100.0]),
            SyncCond::Keystone(_) => None,
            SyncCond::Down(p) => Some([p as f64 / 100.0, 0.0, 0.0, p as f64 / 100.0]),
        }
    }
    fn apply(self, img: &RgbImage) -> RgbImage {
        let (w, h) = (img.width() as usize, img.height() as usize);
        type Plane = (Vec<u8>, usize, usize);
        let per_plane = |f: &dyn Fn(&[u8]) -> Plane| {
            let planes: Vec<_> = (0..3)
                .map(|c| {
                    f(&img
                        .as_raw()
                        .iter()
                        .skip(c)
                        .step_by(3)
                        .copied()
                        .collect::<Vec<u8>>())
                })
                .collect();
            let (ow, oh) = (planes[0].1, planes[0].2);
            let raw = (0..ow * oh)
                .flat_map(|i| planes.iter().map(move |p| p.0[i]))
                .collect();
            RgbImage::from_raw(ow as u32, oh as u32, raw).unwrap()
        };
        match self {
            SyncCond::None => img.clone(),
            SyncCond::Jpeg(q) => Cond::Jpeg(q).apply(img),
            SyncCond::Rotate(d, jpeg) => {
                // The output at q samples the original at R(−θ) q.
                let (s, c) = (d as f64).to_radians().sin_cos();
                let r = per_plane(&|p| warp(p, w, h, [c, s, -s, c]));
                if jpeg {
                    Cond::Jpeg(75).apply(&r)
                } else {
                    r
                }
            }
            SyncCond::Stretch(x, y) => Cond::Resize(10 * x, 10 * y, false).apply(img),
            SyncCond::Keystone(p) => {
                // `1 + g_y y` is 1 at the centre row, `1 ± p / 200` at the top and bottom.
                let gy = -(p as f64 / 100.0) / h as f64;
                let hm = Homography {
                    a: IDENTITY,
                    g: [0.0, gy],
                };
                per_plane(&|pl| warp_homography(pl, w, h, &hm).expect("a keystone fits"))
            }
            SyncCond::Down(p) => Cond::Resize(10 * p, 10 * p, false).apply(img),
        }
    }
}

/// One read of the `sync` runs.
struct SyncRead {
    image: usize,
    id: Option<u32>,
    mark: Option<Shape>,
    cond: usize,
    reader: Shape,
    reader_seed: usize,
    decision: Decision,
    decodable: usize,
    p_value: f64,
    /// Planes searched (1 + estimated maps + the homography if fitted).
    maps: usize,
    /// With a focus: the entry differences of the searched map nearest the condition's map
    /// (the identity included; nearest by the largest entry difference), and the read with
    /// the condition's map in place of the estimate (an oracle).
    map_err: Option<[f64; 4]>,
    oracle: Option<Decision>,
}

fn sync_images(
    dir: &Path,
    out: &Path,
    ids_per_image: usize,
    threads: usize,
    frame: bool,
    focus: Option<&[Shape]>,
) {
    let files = png_list(dir);
    std::fs::create_dir_all(out).unwrap();
    let mut x = ID_SEED;
    let jobs: Vec<(usize, PathBuf, Vec<u32>)> = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                i,
                f.clone(),
                (0..ids_per_image).map(|_| xorshift(&mut x)).collect(),
            )
        })
        .collect();
    let started = Instant::now();
    let level = Level::H;
    let chip = level.pattern().chip;
    let sync = LevelDetector::new(level)
        .sync
        .expect("level H synchronizes");
    let decoder = Decoder::new(level.code(), level.max_errors());
    let mark_key = key(family(1));
    type Out = (
        Vec<SyncRead>,
        Vec<(Shape, f64)>,
        Vec<(Level, Shape, f64, f64)>,
    );
    let work = |chunk: &[(usize, PathBuf, Vec<u32>)]| -> Vec<Out> {
        chunk
            .iter()
            .map(|(i, f, ids)| {
                let img = image::open(f)
                    .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                    .to_rgb8();
                let (w, h) = (img.width() as usize, img.height() as usize);
                let (mut reads, mut times, mut quality) = (Vec::new(), Vec::new(), Vec::new());
                let one = |src: &RgbImage,
                           id: Option<u32>,
                           mark: Option<Shape>,
                           reads: &mut Vec<SyncRead>,
                           times: &mut Vec<(Shape, f64)>| {
                    for (c, cond) in SYNC_CONDS.iter().enumerate() {
                        let t = cond.apply(src);
                        let (tw, th) = (t.width() as usize, t.height() as usize);
                        let plane = level.pattern().channel.plane(t.as_raw(), 3);
                        let readers: Vec<Shape> = IMAGE_SHAPES
                            .iter()
                            .copied()
                            .filter(|&r| {
                                if focus.is_some() {
                                    mark == Some(r)
                                } else {
                                    mark.is_none() || mark == Some(r) || cond.cross()
                                }
                            })
                            .collect();
                        for r in readers {
                            let t0 = Instant::now();
                            let sums =
                                sync_sums(&plane, tw, th, chip, r, Window::Square, &sync, frame);
                            times.push((r, t0.elapsed().as_secs_f64()));
                            for seed in [0usize, 1] {
                                // Unmarked: the reader of member 1; marked: member 1's own
                                // reader, and on the cross conditions every other reader.
                                if seed == 0 && (mark.is_none() || !cond.cross() || focus.is_some())
                                {
                                    continue;
                                }
                                let d = sync_read(&sums, &key(family(seed)), r, &decoder);
                                let truth = cond.true_map().filter(|_| focus.is_some());
                                let largest =
                                    |d: &[f64; 4]| d.iter().fold(0.0, |a: f64, x| a.max(x.abs()));
                                let map_err = truth.map(|m| {
                                    sums.iter()
                                        .map(|(e, _)| core::array::from_fn(|j| e[j] - m[j]))
                                        .min_by(|a, b| largest(a).total_cmp(&largest(b)))
                                        .expect("the plane as it is")
                                });
                                let oracle = truth.map(|m| {
                                    let (p, pw, ph) = warp(&plane, tw, th, m);
                                    let s = phase_sums(
                                        &wiener(&p, pw, ph, chip, r, Window::Square),
                                        pw,
                                        ph,
                                        chip,
                                        r,
                                    );
                                    let mut od = Detection::empty();
                                    read(
                                        &s,
                                        &key(family(seed)),
                                        &orientation(0, r),
                                        0,
                                        &decoder,
                                        &mut od,
                                        &mut Vec::new(),
                                    );
                                    od.decide(0.0)
                                });
                                reads.push(SyncRead {
                                    image: *i,
                                    id,
                                    mark,
                                    cond: c,
                                    reader: r,
                                    reader_seed: seed,
                                    decision: d.decide(0.0),
                                    decodable: d.decodable,
                                    p_value: d.p_value(),
                                    maps: sums.len(),
                                    map_err,
                                    oracle,
                                });
                            }
                        }
                    }
                };
                if focus.is_none() {
                    one(&img, None, None, &mut reads, &mut times);
                }
                for &id in ids {
                    for &shape in focus.unwrap_or(&IMAGE_SHAPES) {
                        let mut marked = img.clone();
                        embed(&mark_key, id, shape, level, &mut marked, w, h);
                        quality.push((
                            level,
                            shape,
                            quality::psnr(&img, &marked),
                            quality::ssim(&img, &marked),
                        ));
                        one(&marked, Some(id), Some(shape), &mut reads, &mut times);
                    }
                }
                eprintln!("image {i} done at {:.0} s", started.elapsed().as_secs_f64());
                (reads, times, quality)
            })
            .collect()
    };
    let results = par_chunks(&jobs, threads, work);
    let (mut reads, mut times, mut quality) = (Vec::new(), Vec::new(), Vec::new());
    for (r, t, q) in results {
        reads.extend(r);
        times.extend(t);
        quality.extend(q);
    }
    let mut lines = String::new();
    for r in &reads {
        let _ = writeln!(
            lines,
            "{{\"image\":{},\"level\":\"H\",\"id\":{},\"mark\":{},\"cond\":\"{}\",\"reader\":\"{}\",\"reader_seed\":{},\"result\":{},\"decodable\":{},\"p_value\":{:e},\"maps\":{},\"map_err\":{},\"oracle\":{}}}",
            r.image,
            r.id.map_or("null".into(), |x| x.to_string()),
            r.mark.map_or("null".into(), |s| format!("\"{}\"", s.name())),
            SYNC_CONDS[r.cond].name(),
            r.reader.name(),
            r.reader_seed,
            decision_json(r.decision),
            r.decodable,
            r.p_value,
            r.maps,
            r.map_err.map_or("null".into(), |e| format!("[{:.5},{:.5},{:.5},{:.5}]", e[0], e[1], e[2], e[3])),
            r.oracle.map_or("null".into(), |d| format!("{{\"result\":{}}}", decision_json(d)))
        );
    }
    std::fs::write(out.join("reads.jsonl"), lines).unwrap();
    if let Some(shapes) = focus {
        let o = sync_focus_summary(&reads, files.len(), ids_per_image, frame, shapes);
        std::fs::write(out.join("summary.md"), &o).unwrap();
        print!("{o}");
        eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
        return;
    }
    let mut o = String::new();
    let _ = writeln!(o, "# Tile shapes: level H on images\n\n{} images, {ids_per_image} IDs each, mark seed: family member 1. Prefilter window: Square. Maps in the tile's frame: {frame}. Threshold τ = 0.\n", files.len());
    quality_table(&mut o, &quality, &[Level::H]);
    let _ = writeln!(
        o,
        "\n## The format's own reader: right IDs read (wrong IDs, unknown) of the marked trials\n"
    );
    let _ = writeln!(
        o,
        "| Condition | n | {} |\n|---|---|{}",
        IMAGE_SHAPES.map(|s| s.name()).join(" | "),
        "---|".repeat(IMAGE_SHAPES.len())
    );
    for (c, cond) in SYNC_CONDS.iter().enumerate() {
        let mut n = 0;
        let cells: Vec<String> = IMAGE_SHAPES
            .iter()
            .map(|&s| {
                let rs: Vec<&SyncRead> = reads
                    .iter()
                    .filter(|r| {
                        r.cond == c && r.mark == Some(s) && r.reader == s && r.reader_seed == 1
                    })
                    .collect();
                n = rs.len();
                cell(rs.iter().map(|r| (r.decision, r.id)))
            })
            .collect();
        let _ = writeln!(o, "| {} | {n} | {} |", cond.name(), cells.join(" | "));
    }
    let _ = writeln!(o, "\n## Unmarked images, and readers of other formats (marks of member 1; readers of the other shapes with member 1, and of every shape with member 0)\n\n| Mark | Reader | Seed | Trials | Detected | Unknown | Planes searched, mean | Smallest p |\n|---|---|---|---|---|---|---|---|");
    for k in std::iter::once(None).chain(IMAGE_SHAPES.iter().map(|&s| Some(s))) {
        for &r in &IMAGE_SHAPES {
            for seed in [0usize, 1] {
                if k == Some(r) && seed == 1 {
                    continue;
                }
                let rs: Vec<&SyncRead> = reads
                    .iter()
                    .filter(|x| x.mark == k && x.reader == r && x.reader_seed == seed)
                    .collect();
                if rs.is_empty() {
                    continue;
                }
                let det = rs
                    .iter()
                    .filter(|x| matches!(x.decision, Decision::Detected(_)))
                    .count();
                let unk = rs
                    .iter()
                    .filter(|x| x.decision == Decision::Unknown)
                    .count();
                let maps = rs.iter().map(|x| x.maps).sum::<usize>() as f64 / rs.len() as f64;
                let pmin = rs.iter().map(|x| x.p_value).fold(1.0, f64::min);
                let _ = writeln!(
                    o,
                    "| {} | {} | {seed} | {} | {det} | {unk} | {maps:.2} | {pmin:.2e} |",
                    k.map_or("none".into(), |s| s.name()),
                    r.name(),
                    rs.len()
                );
            }
        }
    }
    let _ = writeln!(
        o,
        "\nConditions read by the other formats' readers: {}.\n",
        SYNC_CONDS
            .iter()
            .filter(|c| c.cross())
            .map(|c| c.name())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(o, "## Time (one thread): estimate, resampling and phase sums of one reader shape\n\n| Shape | ms, mean |\n|---|---|");
    for &s in &IMAGE_SHAPES {
        let t: Vec<f64> = times.iter().filter(|t| t.0 == s).map(|t| t.1).collect();
        let _ = writeln!(
            o,
            "| {} | {:.0} |",
            s.name(),
            1e3 * t.iter().sum::<f64>() / t.len().max(1) as f64
        );
    }
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// The summary of a `sync` run with a focus: the paired comparison of the shapes, and the
/// diagnosis of each shape's reads by the condition's map.
fn sync_focus_summary(
    reads: &[SyncRead],
    n_images: usize,
    ids: usize,
    frame: bool,
    shapes: &[Shape],
) -> String {
    let mut o = format!("# Tile shapes: level H, the format's own reader\n\n{n_images} images, {ids} IDs each, mark seed: family member 1. Maps in the tile's frame: {frame}. Threshold τ = 0.\n\n");
    let trials: Vec<OwnTrial> = reads
        .iter()
        .map(|r| {
            (
                "H".to_string(),
                SYNC_CONDS[r.cond].name(),
                r.reader,
                r.image,
                r.id.unwrap(),
                r.decision,
            )
        })
        .collect();
    let conds: Vec<String> = SYNC_CONDS.iter().map(|c| c.name()).collect();
    o.push_str(&paired(&trials, "H", &conds, shapes));
    let _ = writeln!(o, "## Diagnosis by the condition's map\n\nMap error: the largest entry difference between the condition's map and the nearest searched map (the identity included); per entry `[a, b, c, d]` (a point x of the image as embedded lies at `(a x + b y, c x + d y)`), the median absolute difference. Oracle: the read with the condition's map in place of the estimate.\n\n| Condition | Shape | n | Right | Planes searched, mean | Map error, median | Per entry, median | Error < 0.01 | Oracle right | Lost, oracle right | Lost, oracle not right | Right, oracle not right |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (c, cond) in SYNC_CONDS.iter().enumerate() {
        for &s in shapes {
            let rs: Vec<&SyncRead> = reads
                .iter()
                .filter(|r| r.cond == c && r.reader == s)
                .collect();
            let ok = |d: Decision, r: &SyncRead| d == Decision::Detected(r.id.unwrap());
            let right = rs.iter().filter(|r| ok(r.decision, r)).count();
            let planes = rs.iter().map(|r| r.maps as f64).sum::<f64>() / rs.len().max(1) as f64;
            let median = |mut v: Vec<f64>| {
                v.sort_by(f64::total_cmp);
                v[v.len() / 2]
            };
            let (err, entries, small, orc, lost_o, lost_n, only) = if cond.true_map().is_some() {
                let e: Vec<f64> = rs
                    .iter()
                    .map(|r| {
                        r.map_err
                            .unwrap()
                            .iter()
                            .fold(0.0, |a: f64, x| a.max(x.abs()))
                    })
                    .collect();
                let per: Vec<String> = (0..4)
                    .map(|j| {
                        format!(
                            "{:.4}",
                            median(rs.iter().map(|r| r.map_err.unwrap()[j].abs()).collect())
                        )
                    })
                    .collect();
                let orc = |r: &&&SyncRead| ok(r.oracle.unwrap(), r);
                (
                    format!("{:.4}", median(e.clone())),
                    per.join(", "),
                    e.iter().filter(|&&x| x < 0.01).count().to_string(),
                    rs.iter().filter(orc).count().to_string(),
                    rs.iter()
                        .filter(|r| !ok(r.decision, r) && orc(r))
                        .count()
                        .to_string(),
                    rs.iter()
                        .filter(|r| !ok(r.decision, r) && !orc(r))
                        .count()
                        .to_string(),
                    rs.iter()
                        .filter(|r| ok(r.decision, r) && !orc(r))
                        .count()
                        .to_string(),
                )
            } else {
                let d = || "—".to_string();
                (d(), d(), d(), d(), d(), d(), d())
            };
            let _ = writeln!(o, "| {} | {} | {} | {right} | {planes:.2} | {err} | {entries} | {small} | {orc} | {lost_o} | {lost_n} | {only} |", cond.name(), s.name(), rs.len());
        }
    }
    o
}

// ---------------------------------------------------------------------------------------
// `rect`: the direct estimate against the stretch at level `H`

/// The conditions of `rect`: those of `sync` and six more rotations.
const RECT_CONDS: [SyncCond; 16] = [
    SyncCond::None,
    SyncCond::Jpeg(75),
    SyncCond::Rotate(3, false),
    SyncCond::Rotate(-10, false),
    SyncCond::Rotate(3, true),
    SyncCond::Stretch(110, 100),
    SyncCond::Stretch(100, 110),
    SyncCond::Keystone(4),
    SyncCond::Down(75),
    SyncCond::Down(50),
    SyncCond::Rotate(5, false),
    SyncCond::Rotate(-5, false),
    SyncCond::Rotate(15, false),
    SyncCond::Rotate(-15, false),
    SyncCond::Rotate(20, false),
    SyncCond::Rotate(-20, false),
];
/// The conditions of the decision rule on rotations (indices into [`RECT_CONDS`]).
const RECT_ROTATIONS: [usize; 6] = [10, 11, 12, 13, 14, 15];

/// Whether `rect` reads the unmarked images under condition `c`.
fn rect_unmarked(c: SyncCond) -> bool {
    matches!(
        c,
        SyncCond::None
            | SyncCond::Jpeg(_)
            | SyncCond::Rotate(5, false)
            | SyncCond::Rotate(-15, false)
            | SyncCond::Rotate(20, false)
            | SyncCond::Down(50)
    )
}

/// How the global maps of level `H` are estimated in `rect`: the library's estimate (the
/// square tile), the estimate on the stretched plane taken back and put in the tile's frame
/// ([`sync_maps`] with `frame`), or [`rect_estimate`]. The homography is the stretched
/// plane's in both rectangular variants.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Variant {
    Library,
    Stretch,
    Direct,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::Library => "library",
            Variant::Stretch => "stretch",
            Variant::Direct => "direct",
        }
    }
    fn of(s: Shape) -> &'static [Variant] {
        if s.w == s.h {
            &[Variant::Library]
        } else {
            &[Variant::Stretch, Variant::Direct]
        }
    }
}

/// One read of `rect`.
struct RectRead {
    image: usize,
    id: Option<u32>,
    shape: Shape,
    variant: Variant,
    cond: usize,
    seed: usize,
    decision: Decision,
    fair_coin: f64,
    planes: usize,
    /// The largest entry difference between the condition's map and the nearest searched
    /// map (the identity included), if the condition is linear.
    err: Option<f64>,
    /// Seconds (one thread): the estimate (maps and homography), and the whole read.
    t_est: f64,
    t_all: f64,
}

/// `rakkan-tiles rect`: see the usage at the top of the file.
fn rect(dir: &Path, out: &Path, ids_per_image: usize, threads: usize, shapes: &[Shape]) {
    let files = png_list(dir);
    std::fs::create_dir_all(out).unwrap();
    let mut x = ID_SEED;
    let jobs: Vec<(usize, PathBuf, Vec<u32>)> = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                i,
                f.clone(),
                (0..ids_per_image).map(|_| xorshift(&mut x)).collect(),
            )
        })
        .collect();
    let started = Instant::now();
    let level = Level::H;
    let chip = level.pattern().chip;
    let sync = LevelDetector::new(level)
        .sync
        .expect("level H synchronizes");
    let decoder = Decoder::new(level.code(), level.max_errors());
    let mark_key = key(family(1));
    let work = |chunk: &[(usize, PathBuf, Vec<u32>)]| -> Vec<Vec<RectRead>> {
        chunk
            .iter()
            .map(|(i, f, ids)| {
                let img = image::open(f)
                    .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                    .to_rgb8();
                let (w, h) = (img.width() as usize, img.height() as usize);
                let mut reads = Vec::new();
                let mut one = |src: &RgbImage, id: Option<u32>, shape: Shape| {
                    for (c, cond) in RECT_CONDS.iter().enumerate() {
                        if id.is_none() && !rect_unmarked(*cond) {
                            continue;
                        }
                        let t = cond.apply(src);
                        let (tw, th) = (t.width() as usize, t.height() as usize);
                        let plane = level.pattern().channel.plane(t.as_raw(), 3);
                        for &v in Variant::of(shape) {
                            let t0 = Instant::now();
                            let est = sync_maps_with(
                                &plane,
                                tw,
                                th,
                                chip,
                                shape,
                                &sync,
                                true,
                                v == Variant::Direct,
                            );
                            let t_est = t0.elapsed().as_secs_f64();
                            let sums = sums_under(&plane, tw, th, chip, shape, Window::Square, est);
                            let largest =
                                |d: [f64; 4]| d.iter().fold(0.0, |a: f64, x| a.max(x.abs()));
                            let err = cond.true_map().map(|m| {
                                sums.iter()
                                    .map(|(e, _)| largest(core::array::from_fn(|j| e[j] - m[j])))
                                    .fold(f64::INFINITY, f64::min)
                            });
                            for seed in if id.is_some() {
                                &[1usize][..]
                            } else {
                                &[0, 1][..]
                            } {
                                let d = sync_read(&sums, &key(family(*seed)), shape, &decoder);
                                reads.push(RectRead {
                                    image: *i,
                                    id,
                                    shape,
                                    variant: v,
                                    cond: c,
                                    seed: *seed,
                                    decision: d.decide(0.0),
                                    fair_coin: d.fair_coin_passes,
                                    planes: sums.len(),
                                    err,
                                    t_est,
                                    t_all: t0.elapsed().as_secs_f64(),
                                });
                            }
                        }
                    }
                };
                for &s in shapes {
                    one(&img, None, s);
                }
                for &id in ids {
                    for &s in shapes {
                        let mut marked = img.clone();
                        embed(&mark_key, id, s, level, &mut marked, w, h);
                        one(&marked, Some(id), s);
                    }
                }
                eprintln!("image {i} done at {:.0} s", started.elapsed().as_secs_f64());
                reads
            })
            .collect()
    };
    let reads: Vec<RectRead> = par_chunks(&jobs, threads, work)
        .into_iter()
        .flatten()
        .collect();
    let mut lines = String::new();
    for r in &reads {
        let _ = writeln!(
            lines,
            "{{\"image\":{},\"file\":\"{}\",\"id\":{},\"shape\":\"{}\",\"variant\":\"{}\",\"cond\":\"{}\",\"seed\":{},\"result\":{},\"fair_coin\":{:e},\"planes\":{},\"err\":{},\"t_est\":{:.5},\"t_all\":{:.5}}}",
            r.image,
            files[r.image].file_name().unwrap().to_string_lossy(),
            r.id.map_or("null".into(), |x| x.to_string()),
            r.shape.name(),
            r.variant.name(),
            RECT_CONDS[r.cond].name(),
            r.seed,
            decision_json(r.decision),
            r.fair_coin,
            r.planes,
            r.err.map_or("null".into(), |e| format!("{e:.5}")),
            r.t_est,
            r.t_all
        );
    }
    std::fs::write(out.join("reads.jsonl"), lines).unwrap();
    let o = rect_summary(&reads, files.len(), ids_per_image, shapes);
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// Exact two-sided McNemar test: `P` of a split at least as uneven as `b : c` of the `b + c`
/// discordant trials under a fair coin, summed in logarithms over the tail (so that it
/// neither underflows nor cancels for thousands of trials).
fn mcnemar(b: usize, c: usize) -> f64 {
    let (n, k) = (b + c, b.max(c));
    if n == 0 {
        return 1.0;
    }
    // ln C(n, i) − n ln 2 for i = k, …, n.
    let mut ln_c: f64 = (0..k).map(|i| ((n - i) as f64 / (i + 1) as f64).ln()).sum();
    let mut tail = 0.0;
    for i in k..=n {
        tail += (ln_c - n as f64 * std::f64::consts::LN_2).exp();
        ln_c += ((n - i) as f64 / (i + 1) as f64).ln();
    }
    (2.0 * tail).min(1.0)
}

/// The reads of `rect` from OUT/reads.jsonl (for [`rect_summary`] without a new run).
fn rect_load(out: &Path) -> Vec<RectRead> {
    let text = std::fs::read_to_string(out.join("reads.jsonl"))
        .unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    // A string field may contain commas (the condition names); a number may not.
    let string = |line: &str, key: &str| -> String {
        let pat = format!("\"{key}\":\"");
        let at = line
            .find(&pat)
            .unwrap_or_else(|| panic!("no {key} in {line}"))
            + pat.len();
        line[at..][..line[at..].find('"').unwrap()].to_string()
    };
    text.lines()
        .map(|line| {
            let num = |key: &str| json_field(line, key);
            let id = num("id").parse::<u32>().ok();
            let decision = match string(line, "result").as_str() {
                "detected" => Decision::Detected(num("read_id").parse().unwrap()),
                "unknown" => Decision::Unknown,
                _ => Decision::NotDetected,
            };
            let shape = string(line, "shape");
            let variant = string(line, "variant");
            let cond = string(line, "cond");
            RectRead {
                image: num("image").parse().unwrap(),
                id,
                shape: *SHAPES.iter().find(|s| s.name() == shape).unwrap(),
                variant: *[Variant::Library, Variant::Stretch, Variant::Direct]
                    .iter()
                    .find(|v| v.name() == variant)
                    .unwrap(),
                cond: RECT_CONDS.iter().position(|c| c.name() == cond).unwrap(),
                seed: num("seed").parse().unwrap(),
                decision,
                fair_coin: num("fair_coin").parse().unwrap(),
                planes: num("planes").parse().unwrap(),
                err: num("err").parse().ok(),
                t_est: num("t_est").parse().unwrap(),
                t_all: num("t_all").parse().unwrap(),
            }
        })
        .collect()
}

/// The tables of `rect` (the decision rules of `docs/contributing/results/2026-12-05-rect-lattice.md`).
fn rect_summary(reads: &[RectRead], n_images: usize, ids: usize, shapes: &[Shape]) -> String {
    let mut o = format!("# Level H: the direct rectangular estimate against the stretch\n\n{n_images} images, {ids} IDs each, mark and reader: family member 1. Threshold τ = 0.\n\n");
    let marked = |s: Shape, v: Variant, c: usize| -> BTreeMap<(usize, u32), &RectRead> {
        reads
            .iter()
            .filter(|r| r.id.is_some() && r.shape == s && r.variant == v && r.cond == c)
            .map(|r| ((r.image, r.id.unwrap()), r))
            .collect()
    };
    let right = |r: &RectRead| r.decision == Decision::Detected(r.id.unwrap());
    // (n, a only, b only) of two sets of trials.
    let pair = |a: &BTreeMap<(usize, u32), &RectRead>, b: &BTreeMap<(usize, u32), &RectRead>| {
        assert_eq!(a.len(), b.len(), "the same trials");
        let only_a = a.iter().filter(|(k, r)| right(r) && !right(b[*k])).count();
        let only_b = a.iter().filter(|(k, r)| !right(r) && right(b[*k])).count();
        (a.len(), only_a, only_b)
    };
    let interval = |n: usize, gain: usize, loss: usize| {
        let n = n as f64;
        let d = (gain as f64 - loss as f64) / n;
        let se = (((gain + loss) as f64 / n - d * d) / n).max(0.0).sqrt();
        (100.0 * d, 100.0 * (d - 1.96 * se), 100.0 * (d + 1.96 * se))
    };
    let verdict = |lo: f64, hi: f64| {
        if lo >= -5.0 && hi <= 5.0 {
            "within ±5"
        } else if hi < -5.0 {
            "lower by more than 5"
        } else if lo > 5.0 {
            "higher by more than 5"
        } else {
            "inconclusive"
        }
    };
    let square = shapes.iter().copied().find(|s| s.w == s.h);
    for &s in shapes.iter().filter(|s| s.w != s.h) {
        let _ = writeln!(o, "## {}: direct against stretch, trial by trial\n\n| Condition | n | 8×8 | Stretch | Direct | Direct only | Stretch only | Difference, points | 95 % interval | McNemar p | Verdict | Stretch − 8×8 | Direct − 8×8 |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|", s.name());
        let (mut all_loss, mut all_stretch_right, mut rot_gain, mut rot_loss, mut rot_n) =
            (0, 0, 0, 0, 0);
        let (mut worse_rot, mut lower) = (Vec::new(), Vec::new());
        for (c, cond) in RECT_CONDS.iter().enumerate() {
            let (st, di) = (
                marked(s, Variant::Stretch, c),
                marked(s, Variant::Direct, c),
            );
            if st.is_empty() {
                continue;
            }
            let (n, gain, loss) = pair(&di, &st);
            let (d, lo, hi) = interval(n, gain, loss);
            let p = mcnemar(gain, loss);
            let sr = st.values().filter(|r| right(r)).count();
            all_loss += loss;
            all_stretch_right += sr;
            if RECT_ROTATIONS.contains(&c) {
                rot_gain += gain;
                rot_loss += loss;
                rot_n += n;
                if loss > gain && p < 0.05 / 6.0 {
                    worse_rot.push(cond.name());
                }
            }
            if hi < -5.0 {
                lower.push(cond.name());
            }
            let vs_square = |v: Variant| {
                square.map_or("—".to_string(), |q| {
                    let sq = marked(q, Variant::Library, c);
                    let x: BTreeMap<(usize, u32), &RectRead> = marked(s, v, c);
                    let (n, g, l) = pair(&x, &sq);
                    let (d, lo, hi) = interval(n, g, l);
                    format!("{d:+.1} ({})", verdict(lo, hi))
                })
            };
            let sq_right = square.map_or("—".to_string(), |q| {
                marked(q, Variant::Library, c)
                    .values()
                    .filter(|r| right(r))
                    .count()
                    .to_string()
            });
            let _ = writeln!(
                o,
                "| {} | {n} | {sq_right} | {sr} | {} | {gain} | {loss} | {d:+.1} | [{lo:+.1}, {hi:+.1}] | {p:.2e} | {} | {} | {} |",
                cond.name(),
                di.values().filter(|r| right(r)).count(),
                verdict(lo, hi),
                vs_square(Variant::Stretch),
                vs_square(Variant::Direct)
            );
        }
        let p = mcnemar(rot_gain, rot_loss);
        let d = if rot_n > 0 {
            100.0 * (rot_gain as f64 - rot_loss as f64) / rot_n as f64
        } else {
            0.0
        };
        let a = rot_n > 0 && p < 0.01 && rot_gain > rot_loss && d >= 5.0;
        let b = worse_rot.is_empty();
        let cc = (all_loss as f64) <= 0.01 * all_stretch_right as f64;
        let dd = lower.is_empty();
        let _ = writeln!(
            o,
            "\nDecision rules for {}: (a) the six new rotations pooled: {rot_gain} gained, {rot_loss} lost of {rot_n}, difference {d:+.1} points, McNemar p = {p:.2e}: {a}; (b) rotations with significantly more losses: {}: {b}; (c) losses over all conditions {all_loss} of {all_stretch_right} read by the stretch (limit 1 %): {cc}; (d) conditions lower by more than 5: {}: {dd}. Direct better than stretch: {}.\n",
            s.name(),
            if worse_rot.is_empty() { "none".to_string() } else { worse_rot.join(", ") },
            if lower.is_empty() { "none".to_string() } else { lower.join(", ") },
            a && b && cc && dd
        );
    }
    let _ = writeln!(o, "## Wrong IDs and `unknown` of the marks' own reader\n\n| Shape | Variant | Trials | Right | Wrong ID | Unknown |\n|---|---|---|---|---|---|");
    for &s in shapes {
        for &v in Variant::of(s) {
            let rs: Vec<&RectRead> = reads
                .iter()
                .filter(|r| r.id.is_some() && r.shape == s && r.variant == v)
                .collect();
            let wrong = rs
                .iter()
                .filter(|r| matches!(r.decision, Decision::Detected(x) if Some(x) != r.id))
                .count();
            let unk = rs
                .iter()
                .filter(|r| r.decision == Decision::Unknown)
                .count();
            let _ = writeln!(
                o,
                "| {} | {} | {} | {} | {wrong} | {unk} |",
                s.name(),
                v.name(),
                rs.len(),
                rs.iter().filter(|r| right(r)).count()
            );
        }
    }
    let _ = writeln!(o, "\n## Error of the estimate and planes searched\n\nThe largest entry difference between the condition's map and the nearest searched map (the identity included): median, and the trials below 0.01. Planes: 1 + estimated maps + the homography if fitted.\n\n| Condition | {} |\n|---|{}", shapes.iter().flat_map(|&s| Variant::of(s).iter().map(move |v| format!("{} {}: median, < 0.01, planes", s.name(), v.name()))).collect::<Vec<_>>().join(" | "), "---|".repeat(shapes.iter().map(|&s| Variant::of(s).len()).sum()));
    for (c, cond) in RECT_CONDS.iter().enumerate() {
        let cells: Vec<String> = shapes
            .iter()
            .flat_map(|&s| Variant::of(s).iter().map(move |&v| (s, v)))
            .map(|(s, v)| {
                let rs: Vec<&RectRead> = reads
                    .iter()
                    .filter(|r| r.id.is_some() && r.shape == s && r.variant == v && r.cond == c)
                    .collect();
                let planes =
                    rs.iter().map(|r| r.planes as f64).sum::<f64>() / rs.len().max(1) as f64;
                let mut e: Vec<f64> = rs.iter().filter_map(|r| r.err).collect();
                if e.is_empty() {
                    return format!("—, —, {planes:.2}");
                }
                e.sort_by(f64::total_cmp);
                format!(
                    "{:.4}, {}, {planes:.2}",
                    e[e.len() / 2],
                    e.iter().filter(|&&x| x < 0.01).count()
                )
            })
            .collect();
        let _ = writeln!(o, "| {} | {} |", cond.name(), cells.join(" | "));
    }
    let _ = writeln!(o, "\n## Unmarked images (members 0 and 1)\n\nConditions: {}. Event: a read with a passing hypothesis (detected or `unknown`); expectation: the sum of the reads' fair-coin passes.\n\n| Shape | Variant | Reads | Detected | Unknown | Expectation | P(X ≥ events) |\n|---|---|---|---|---|---|---|", RECT_CONDS.iter().filter(|c| rect_unmarked(**c)).map(|c| c.name()).collect::<Vec<_>>().join(", "));
    for &s in shapes {
        for &v in Variant::of(s) {
            let rs: Vec<&RectRead> = reads
                .iter()
                .filter(|r| r.id.is_none() && r.shape == s && r.variant == v)
                .collect();
            let det = rs
                .iter()
                .filter(|r| matches!(r.decision, Decision::Detected(_)))
                .count();
            let unk = rs
                .iter()
                .filter(|r| r.decision == Decision::Unknown)
                .count();
            let lambda: f64 = rs.iter().map(|r| r.fair_coin).sum();
            let _ = writeln!(
                o,
                "| {} | {} | {} | {det} | {unk} | {lambda:.2e} | {:.3} |",
                s.name(),
                v.name(),
                rs.len(),
                poisson_at_least(det + unk, lambda)
            );
        }
    }
    let _ = writeln!(o, "\n## Time per read of one image (one thread, marked trials)\n\n| Shape | Variant | Estimate, ms mean | Estimate, ms median | Whole read, ms mean |\n|---|---|---|---|---|");
    for &s in shapes {
        for &v in Variant::of(s) {
            let mut t: Vec<f64> = reads
                .iter()
                .filter(|r| r.id.is_some() && r.shape == s && r.variant == v)
                .map(|r| r.t_est)
                .collect();
            let all: Vec<f64> = reads
                .iter()
                .filter(|r| r.id.is_some() && r.shape == s && r.variant == v)
                .map(|r| r.t_all)
                .collect();
            if t.is_empty() {
                continue;
            }
            let mean = t.iter().sum::<f64>() / t.len() as f64;
            t.sort_by(f64::total_cmp);
            let _ = writeln!(
                o,
                "| {} | {} | {:.0} | {:.0} | {:.0} |",
                s.name(),
                v.name(),
                1e3 * mean,
                1e3 * t[t.len() / 2],
                1e3 * all.iter().sum::<f64>() / all.len() as f64
            );
        }
    }
    o
}

// ---------------------------------------------------------------------------------------
// Image runs

#[derive(Clone, Copy, Debug)]
enum Cond {
    None,
    /// Central crop to these percentages of width and height.
    Crop(u32, u32),
    /// Central strip of this many pixels: of the height (true) or of the width.
    Strip(bool, u32),
    /// Resize by these percentages (in tenths) of width and height with the harness's
    /// Triangle filter; restored to the original size if true (assisted).
    Resize(u32, u32, bool),
    Jpeg(u8),
    /// The image turned or mirrored: `imageops` flip_horizontal (1), rotate180 (3),
    /// rotate90 (5).
    Turn(usize),
    /// The first `dx` columns and `dy` rows cut off: a shift by less than a chip at `c = 4`.
    Shift(u32, u32),
}

const CONDS: [Cond; 16] = [
    Cond::None,
    Cond::Crop(75, 50),
    Cond::Crop(50, 75),
    Cond::Strip(true, 48),
    Cond::Strip(false, 48),
    Cond::Resize(1000, 995, false),
    Cond::Resize(995, 1000, false),
    Cond::Resize(1000, 750, true),
    Cond::Resize(750, 1000, true),
    Cond::Jpeg(75),
    Cond::Turn(1),
    Cond::Turn(3),
    Cond::Turn(5),
    Cond::Shift(1, 0),
    Cond::Shift(2, 2),
    Cond::Shift(3, 1),
];

impl Cond {
    fn name(self) -> String {
        match self {
            Cond::None => "none".into(),
            Cond::Crop(x, y) => format!("crop {x} % × {y} %"),
            Cond::Strip(true, n) => format!("strip full × {n} px"),
            Cond::Strip(false, n) => format!("strip {n} px × full"),
            Cond::Resize(x, y, r) => format!(
                "resize {} × {}{}",
                x as f64 / 10.0,
                y as f64 / 10.0,
                if r { " %, restored" } else { " %" }
            ),
            Cond::Jpeg(q) => format!("JPEG {q} (4:2:0)"),
            Cond::Turn(1) => "mirrored (x)".into(),
            Cond::Turn(3) => "turned 180°".into(),
            Cond::Turn(_) => "turned 90°".into(),
            Cond::Shift(x, y) => format!("shift {x}, {y} px"),
        }
    }
    /// Read by the readers of other formats too.
    fn cross(self) -> bool {
        matches!(
            self,
            Cond::None | Cond::Crop(75, 50) | Cond::Jpeg(_) | Cond::Turn(_) | Cond::Shift(..)
        )
    }
    fn apply(self, img: &RgbImage) -> RgbImage {
        let (w, h) = img.dimensions();
        match self {
            Cond::None => img.clone(),
            Cond::Crop(px, py) => {
                let (cw, ch) = (w * px / 100, h * py / 100);
                imageops::crop_imm(img, (w - cw) / 2, (h - ch) / 2, cw, ch).to_image()
            }
            Cond::Strip(rows, n) => {
                let (cw, ch) = if rows { (w, n) } else { (n, h) };
                imageops::crop_imm(img, (w - cw) / 2, (h - ch) / 2, cw, ch).to_image()
            }
            Cond::Resize(px, py, restore) => {
                let (nw, nh) = (
                    ((w * px) as f64 / 1000.0).round() as u32,
                    ((h * py) as f64 / 1000.0).round() as u32,
                );
                let r = imageops::resize(img, nw, nh, FilterType::Triangle);
                if restore {
                    imageops::resize(&r, w, h, FilterType::Triangle)
                } else {
                    r
                }
            }
            Cond::Jpeg(q) => {
                let mut bytes = Vec::new();
                let mut enc = Encoder::new(&mut bytes, q);
                enc.set_sampling_factor(SamplingFactor::R_4_2_0);
                enc.set_chroma_subsampling_method(ChromaSubsamplingMethod::Average);
                enc.encode(img.as_raw(), w as u16, h as u16, ColorType::Rgb)
                    .expect("JPEG encoding");
                image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg)
                    .expect("JPEG decoding")
                    .to_rgb8()
            }
            Cond::Turn(1) => imageops::flip_horizontal(img),
            Cond::Turn(3) => imageops::rotate180(img),
            Cond::Turn(_) => imageops::rotate90(img),
            Cond::Shift(x, y) => imageops::crop_imm(img, x, y, w - x, h - y).to_image(),
        }
    }
}

/// A reader's search over orientations.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Search {
    /// The tile as embedded only (every current level).
    Plain,
    /// All 8 orientations.
    Turns,
    /// A rectangle: the key-free axis choice of [`axis_is`], then the 4 orientations of that
    /// shape.
    Axis,
}

impl Search {
    fn name(self) -> &'static str {
        match self {
            Search::Plain => "plain",
            Search::Turns => "turns",
            Search::Axis => "axis",
        }
    }
}

/// One read: an image (marked or not), a condition, a reader (shape, seed, search).
struct Read {
    image: usize,
    id: Option<u32>,
    level: Level,
    mark: Option<Shape>,
    cond: usize,
    reader: Shape,
    reader_seed: usize,
    search: Search,
    decision: Decision,
    decodable: usize,
    p_value: f64,
    /// Orientation of the best passing hypothesis.
    orient: Option<usize>,
    /// The axis choice was right (marked, `Axis` only).
    axis_ok: Option<bool>,
    /// Passes over the pixels and decodings per phase that the search needed.
    passes: usize,
    orientations: usize,
}

/// Seconds of one pass over the pixels (prefilter and phase sums) and of one decoding of all
/// phases, per level and shape, summed with their counts.
type Times = BTreeMap<(&'static str, Shape), (f64, usize, f64, usize)>;

fn level_name(l: Level) -> &'static str {
    l.name()
}

/// Runs every reader on one image after one condition.
#[allow(clippy::too_many_arguments)]
fn read_all(
    img: &RgbImage,
    level: Level,
    image: usize,
    id: Option<u32>,
    mark: Option<Shape>,
    cond: usize,
    window: Window,
    focus: Option<&[Shape]>,
    out: &mut Vec<Read>,
    times: &mut Times,
) {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let chip = level.pattern().chip;
    let plane = level.pattern().channel.plane(img.as_raw(), 3);
    let decoder = Decoder::new(level.code(), level.max_errors());
    // Phase sums of every shape used by some reader, and their transposes.
    let mut sums: BTreeMap<Shape, Vec<PhaseSums>> = BTreeMap::new();
    let shapes = focus.unwrap_or(&IMAGE_SHAPES);
    for s in shapes.iter().flat_map(|s| [*s, s.t()]) {
        if sums.contains_key(&s) {
            continue;
        }
        let t0 = Instant::now();
        let v = wiener(&plane, w, h, chip, s, window);
        let ps = phase_sums(&v, w, h, chip, s);
        let e = times.entry((level_name(level), s)).or_default();
        e.0 += t0.elapsed().as_secs_f64();
        e.1 += 1;
        sums.insert(s, ps);
    }
    let marked = id.is_some();
    let cross = CONDS[cond].cross();
    for &r in shapes {
        let axis = (r.w != r.h && focus.is_none()).then(|| {
            let t0 = Instant::now();
            let a = axis_is(r, &plane, w, h, chip);
            let e = times.entry((level_name(level), sh(0, 0))).or_default();
            e.0 += t0.elapsed().as_secs_f64();
            e.1 += 1;
            a
        });
        for seed in [0usize, 1] {
            let own = mark == Some(r) && seed == 1;
            // Unmarked images: the readers of seed 1. Marked: all searches for the format's
            // own reader, the full search for the others' on the conditions they read.
            // With a focus: only the format's own reader, as embedded (over 8 orientations
            // on the turned images).
            let searches: &[Search] = if focus.is_some() {
                match (own, CONDS[cond]) {
                    (false, _) => &[],
                    (true, Cond::Turn(_)) => &[Search::Turns],
                    (true, _) => &[Search::Plain],
                }
            } else if !marked {
                if seed == 1 {
                    &[Search::Plain, Search::Turns, Search::Axis]
                } else {
                    &[]
                }
            } else if own {
                &[Search::Plain, Search::Turns, Search::Axis]
            } else if cross {
                &[Search::Turns]
            } else {
                &[]
            };
            let k = key(family(seed));
            for &search in searches {
                if search == Search::Axis && r.w == r.h {
                    continue;
                }
                let gs: Vec<usize> = match search {
                    Search::Plain => vec![0],
                    Search::Turns => (0..8).collect(),
                    Search::Axis => {
                        if axis == Some(true) {
                            (0..4).collect()
                        } else {
                            (4..8).collect()
                        }
                    }
                };
                let mut d = Detection::empty();
                let mut orients = Vec::new();
                let t0 = Instant::now();
                for &g in &gs {
                    read(
                        &sums[&turned(g, r)],
                        &k,
                        &orientation(g, r),
                        g,
                        &decoder,
                        &mut d,
                        &mut orients,
                    );
                }
                let e = times.entry((level_name(level), r)).or_default();
                e.2 += t0.elapsed().as_secs_f64();
                e.3 += gs.len();
                let best = d
                    .passing
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.z_min.total_cmp(&b.1.z_min))
                    .map(|(i, _)| orients[i]);
                let shapes_used: std::collections::BTreeSet<Shape> =
                    gs.iter().map(|&g| turned(g, r)).collect();
                let turned90 = matches!(CONDS[cond], Cond::Turn(g) if g >= 4);
                out.push(Read {
                    image,
                    id,
                    level,
                    mark,
                    cond,
                    reader: r,
                    reader_seed: seed,
                    search,
                    decision: d.decide(0.0),
                    decodable: d.decodable,
                    p_value: d.p_value(),
                    orient: best,
                    axis_ok: (search == Search::Axis && own).then(|| axis == Some(!turned90)),
                    passes: shapes_used.len(),
                    orientations: gs.len(),
                });
            }
        }
    }
}

/// The PNG files of `dir`, in name order.
fn png_list(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no PNG in {}", dir.display());
    files
}

fn decision_json(d: Decision) -> String {
    match d {
        Decision::Detected(id) => format!("\"detected\",\"read_id\":{id}"),
        Decision::Unknown => "\"unknown\"".into(),
        Decision::NotDetected => "\"not_detected\"".into(),
    }
}

/// `right (wrong, unknown)` of marked reads, or `right` alone.
fn cell(rs: impl Iterator<Item = (Decision, Option<u32>)>) -> String {
    let (mut right, mut wrong, mut unknown) = (0, 0, 0);
    for (d, id) in rs {
        match d {
            Decision::Detected(x) if Some(x) == id => right += 1,
            Decision::Detected(_) => wrong += 1,
            Decision::Unknown => unknown += 1,
            Decision::NotDetected => {}
        }
    }
    if wrong + unknown > 0 {
        format!("{right} ({wrong}, {unknown})")
    } else {
        right.to_string()
    }
}

fn quality_table(o: &mut String, quality: &[(Level, Shape, f64, f64)], levels: &[Level]) {
    let _ = writeln!(o, "## Quality of the embedding (before any condition)\n\n| Level | Shape | PSNR, mean | SSIM, mean |\n|---|---|---|---|");
    for &level in levels {
        for &s in &IMAGE_SHAPES {
            let q: Vec<_> = quality
                .iter()
                .filter(|q| q.0 == level && q.1 == s)
                .collect();
            let n = q.len() as f64;
            let _ = writeln!(
                o,
                "| {} | {} | {:.3} dB | {:.5} |",
                level.name(),
                s.name(),
                q.iter().map(|q| q.2).sum::<f64>() / n,
                q.iter().map(|q| q.3).sum::<f64>() / n
            );
        }
    }
}

fn images(
    dir: &Path,
    out: &Path,
    ids_per_image: usize,
    threads: usize,
    window: Window,
    focus: Option<&[Shape]>,
) {
    let files = png_list(dir);
    std::fs::create_dir_all(out).unwrap();
    let mut x = ID_SEED;
    let jobs: Vec<(usize, PathBuf, Vec<u32>)> = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                i,
                f.clone(),
                (0..ids_per_image).map(|_| xorshift(&mut x)).collect(),
            )
        })
        .collect();
    let started = Instant::now();
    let mark_key = key(family(1));
    // Per job: reads, times, quality rows (level, shape, psnr, ssim).
    type Out = (Vec<Read>, Times, Vec<(Level, Shape, f64, f64)>);
    let work = |chunk: &[(usize, PathBuf, Vec<u32>)]| -> Vec<Out> {
        chunk
            .iter()
            .map(|(i, f, ids)| {
                let img = image::open(f)
                    .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                    .to_rgb8();
                let (w, h) = (img.width() as usize, img.height() as usize);
                let (mut reads, mut times, mut quality) = (Vec::new(), Times::new(), Vec::new());
                for level in [Level::L, Level::M] {
                    for (c, cond) in CONDS.iter().enumerate().filter(|_| focus.is_none()) {
                        read_all(
                            &cond.apply(&img),
                            level,
                            *i,
                            None,
                            None,
                            c,
                            window,
                            None,
                            &mut reads,
                            &mut times,
                        );
                    }
                    for &id in ids {
                        for &shape in focus.unwrap_or(&IMAGE_SHAPES) {
                            let mut marked = img.clone();
                            embed(&mark_key, id, shape, level, &mut marked, w, h);
                            quality.push((
                                level,
                                shape,
                                quality::psnr(&img, &marked),
                                quality::ssim(&img, &marked),
                            ));
                            for (c, cond) in CONDS.iter().enumerate() {
                                read_all(
                                    &cond.apply(&marked),
                                    level,
                                    *i,
                                    Some(id),
                                    Some(shape),
                                    c,
                                    window,
                                    focus,
                                    &mut reads,
                                    &mut times,
                                );
                            }
                        }
                    }
                }
                eprintln!("image {i} done at {:.0} s", started.elapsed().as_secs_f64());
                (reads, times, quality)
            })
            .collect()
    };
    let results = par_chunks(&jobs, threads, work);
    let (mut reads, mut times, mut quality) = (Vec::new(), Times::new(), Vec::new());
    for (r, t, q) in results {
        reads.extend(r);
        for (k, v) in t {
            let e = times.entry(k).or_default();
            *e = (e.0 + v.0, e.1 + v.1, e.2 + v.2, e.3 + v.3);
        }
        quality.extend(q);
    }
    let mut lines = String::new();
    for r in &reads {
        let dec = decision_json(r.decision);
        let _ = writeln!(
            lines,
            "{{\"image\":{},\"level\":\"{}\",\"id\":{},\"mark\":{},\"cond\":\"{}\",\"reader\":\"{}\",\"reader_seed\":{},\"search\":\"{}\",\"result\":{dec},\"decodable\":{},\"p_value\":{:e},\"orientation\":{},\"axis_ok\":{},\"passes\":{},\"orientations\":{}}}",
            r.image,
            r.level.name(),
            r.id.map_or("null".into(), |x| x.to_string()),
            r.mark.map_or("null".into(), |s| format!("\"{}\"", s.name())),
            CONDS[r.cond].name(),
            r.reader.name(),
            r.reader_seed,
            r.search.name(),
            r.decodable,
            r.p_value,
            r.orient.map_or("null".into(), |x| x.to_string()),
            r.axis_ok.map_or("null".into(), |x| x.to_string()),
            r.passes,
            r.orientations
        );
    }
    std::fs::write(out.join("reads.jsonl"), lines).unwrap();
    let summary = match focus {
        Some(shapes) => {
            let trials: Vec<OwnTrial> = reads
                .iter()
                .filter(|r| r.id.is_some())
                .map(|r| {
                    (
                        r.level.name().to_string(),
                        CONDS[r.cond].name(),
                        r.reader,
                        r.image,
                        r.id.unwrap(),
                        r.decision,
                    )
                })
                .collect();
            let conds: Vec<String> = CONDS.iter().map(|c| c.name()).collect();
            let mut o = format!("# Tile shapes: the format's own reader on images\n\n{} images, {ids_per_image} IDs each, mark seed: family member 1. Prefilter window: {window:?}. Search as embedded (the turned images: 8 orientations). Threshold τ = 0.\n\n", files.len());
            for level in ["L", "M"] {
                let _ = writeln!(o, "## Level {level}\n");
                o.push_str(&paired(&trials, level, &conds, shapes));
            }
            o
        }
        None => summarize(&reads, &times, &quality, files.len(), ids_per_image, window),
    };
    std::fs::write(out.join("summary.md"), &summary).unwrap();
    print!("{summary}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// One marked trial of a format's own reader: (level, condition, shape, image, ID, decision).
type OwnTrial = (String, String, Shape, usize, u32, Decision);

/// Each shape of `shapes` against the first on the same trials (image, ID), per condition:
/// right IDs read, the discordant trials, the difference `d` in percentage points with its
/// 95 % interval `d ± 1.96 √((n₁₀ + n₀₁) / n² − d² / n)`, and whether the interval lies within
/// ±5 points (the rule of `docs/contributing/results/2026-12-05-format-count.md`).
fn paired(trials: &[OwnTrial], level: &str, conds: &[String], shapes: &[Shape]) -> String {
    let base = shapes[0];
    let mut o = String::new();
    let _ = writeln!(o, "| Condition | Shape | n | Right, {b} | Right, shape | Shape only | {b} only | Difference, points | 95 % interval | Verdict |\n|---|---|---|---|---|---|---|---|---|---|", b = base.name());
    for c in conds {
        let right = |s: Shape| -> BTreeMap<(usize, u32), bool> {
            trials
                .iter()
                .filter(|t| t.0 == level && t.1 == *c && t.2 == s)
                .map(|t| ((t.3, t.4), t.5 == Decision::Detected(t.4)))
                .collect()
        };
        let rb = right(base);
        if rb.is_empty() {
            continue;
        }
        for &s in &shapes[1..] {
            let rx = right(s);
            assert_eq!(rx.len(), rb.len(), "every trial is read with every shape");
            let n = rb.len() as f64;
            let n10 = rb.iter().filter(|(k, b)| !**b && rx[*k]).count();
            let n01 = rb.iter().filter(|(k, b)| **b && !rx[*k]).count();
            let d = (n10 as f64 - n01 as f64) / n;
            let se = (((n10 + n01) as f64 / n - d * d) / n).max(0.0).sqrt();
            let (lo, hi) = (100.0 * (d - 1.96 * se), 100.0 * (d + 1.96 * se));
            let verdict = if lo >= -5.0 && hi <= 5.0 {
                "within ±5"
            } else if hi < -5.0 {
                "lower by more than 5"
            } else if lo > 5.0 {
                "higher by more than 5"
            } else {
                "inconclusive"
            };
            let _ = writeln!(
                o,
                "| {c} | {} | {} | {} | {} | {n10} | {n01} | {:+.1} | [{lo:+.1}, {hi:+.1}] | {verdict} |",
                s.name(),
                rb.len(),
                rb.values().filter(|&&b| b).count(),
                rx.values().filter(|&&b| b).count(),
                100.0 * d
            );
        }
    }
    o.push('\n');
    o
}

fn summarize(
    reads: &[Read],
    times: &Times,
    quality: &[(Level, Shape, f64, f64)],
    n_images: usize,
    ids: usize,
    window: Window,
) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "# Tile shapes: reads on images\n\n{n_images} images, {ids} IDs each, mark seed: family member 1; readers of members 0 and 1. Prefilter window: {window:?}. Threshold τ = 0.\n");
    quality_table(&mut o, quality, &[Level::L, Level::M]);
    let _ = writeln!(
        o,
        "\n## The format's own reader: right IDs read (wrong IDs, unknown) of the marked trials\n"
    );
    for level in [Level::L, Level::M] {
        let _ = writeln!(o, "### Level {}\n", level.name());
        let head: Vec<String> = IMAGE_SHAPES
            .iter()
            .flat_map(|s| {
                [Search::Plain, Search::Turns, Search::Axis]
                    .into_iter()
                    .filter(move |x| *x != Search::Axis || s.w != s.h)
                    .map(move |x| format!("{} {}", s.name(), x.name()))
            })
            .collect();
        let _ = writeln!(
            o,
            "| Condition | n | {} |\n|---|---|{}",
            head.join(" | "),
            "---|".repeat(head.len())
        );
        for (c, cond) in CONDS.iter().enumerate() {
            let mut cells = Vec::new();
            let mut n = 0;
            for &s in &IMAGE_SHAPES {
                for search in [Search::Plain, Search::Turns, Search::Axis] {
                    if search == Search::Axis && s.w == s.h {
                        continue;
                    }
                    let rs: Vec<&Read> = reads
                        .iter()
                        .filter(|r| {
                            r.level == level
                                && r.cond == c
                                && r.mark == Some(s)
                                && r.reader == s
                                && r.reader_seed == 1
                                && r.search == search
                        })
                        .collect();
                    n = rs.len();
                    cells.push(cell(rs.iter().map(|r| (r.decision, r.id))));
                }
            }
            let _ = writeln!(o, "| {} | {n} | {} |", cond.name(), cells.join(" | "));
        }
        o.push('\n');
    }
    let _ = writeln!(o, "## Axis choice of the rectangles (marked trials, `axis` search)\n\n| Level | Shape | right / trials |\n|---|---|---|");
    for level in [Level::L, Level::M] {
        for &s in IMAGE_SHAPES.iter().filter(|s| s.w != s.h) {
            let rs: Vec<&Read> = reads
                .iter()
                .filter(|r| r.level == level && r.reader == s && r.axis_ok.is_some())
                .collect();
            let ok = rs.iter().filter(|r| r.axis_ok == Some(true)).count();
            let _ = writeln!(
                o,
                "| {} | {} | {ok} / {} |",
                level.name(),
                s.name(),
                rs.len()
            );
        }
    }
    let _ = writeln!(o, "\n## Unmarked images: detections, and hypotheses per image\n\n| Level | Reader | Search | Trials | Detected | Decodable hypotheses, mean | Smallest p |\n|---|---|---|---|---|---|---|");
    for level in [Level::L, Level::M] {
        for &s in &IMAGE_SHAPES {
            for search in [Search::Plain, Search::Turns, Search::Axis] {
                let rs: Vec<&Read> = reads
                    .iter()
                    .filter(|r| {
                        r.level == level && r.id.is_none() && r.reader == s && r.search == search
                    })
                    .collect();
                if rs.is_empty() {
                    continue;
                }
                let det = rs
                    .iter()
                    .filter(|r| matches!(r.decision, Decision::Detected(_)))
                    .count();
                let dec = rs.iter().map(|r| r.decodable).sum::<usize>() as f64 / rs.len() as f64;
                let pmin = rs.iter().map(|r| r.p_value).fold(1.0, f64::min);
                let _ = writeln!(
                    o,
                    "| {} | {} | {} | {} | {det} | {dec:.0} | {pmin:.2e} |",
                    level.name(),
                    s.name(),
                    search.name(),
                    rs.len()
                );
            }
        }
    }
    let _ = writeln!(o, "\n## Readers of other formats (search over all 8 orientations): detections of any ID, and unknown\n\nMark: member 1. Reader seed 0 (another family member) or 1 (the same seed, another shape).\n");
    let _ = writeln!(o, "| Level | Mark | Reader | Seed | Trials | Detected | Unknown | Smallest p |\n|---|---|---|---|---|---|---|---|");
    for level in [Level::L, Level::M] {
        for &k in &IMAGE_SHAPES {
            for &r in &IMAGE_SHAPES {
                for seed in [0usize, 1] {
                    if r == k && seed == 1 {
                        continue;
                    }
                    let rs: Vec<&Read> = reads
                        .iter()
                        .filter(|x| {
                            x.level == level
                                && x.mark == Some(k)
                                && x.reader == r
                                && x.reader_seed == seed
                        })
                        .collect();
                    let det = rs
                        .iter()
                        .filter(|x| matches!(x.decision, Decision::Detected(_)))
                        .count();
                    let unk = rs
                        .iter()
                        .filter(|x| x.decision == Decision::Unknown)
                        .count();
                    let pmin = rs.iter().map(|x| x.p_value).fold(1.0, f64::min);
                    let _ = writeln!(
                        o,
                        "| {} | {} | {} | {seed} | {} | {det} | {unk} | {pmin:.2e} |",
                        level.name(),
                        k.name(),
                        r.name(),
                        rs.len()
                    );
                }
            }
        }
    }
    let conds: Vec<String> = CONDS
        .iter()
        .filter(|c| c.cross())
        .map(|c| c.name())
        .collect();
    let _ = writeln!(
        o,
        "\nConditions read by the other formats' readers: {}.\n",
        conds.join(", ")
    );
    let _ = writeln!(o, "## Time (one thread)\n\n| Level | Shape | One pass over the pixels (prefilter and phase sums), ms | One orientation's decoding of all phases, ms |\n|---|---|---|---|");
    for (&(l, s), &(tp, np, td, nd)) in times {
        if s == sh(0, 0) {
            continue;
        }
        let _ = writeln!(
            o,
            "| {l} | {} | {:.2} | {:.3} |",
            s.name(),
            1e3 * tp / np.max(1) as f64,
            if nd > 0 {
                1e3 * td / nd as f64
            } else {
                f64::NAN
            }
        );
    }
    for (&(l, s), &(tp, np, _, _)) in times {
        if s == sh(0, 0) {
            let _ = writeln!(
                o,
                "\nAxis choice at level {l}: {:.2} ms per image.",
                1e3 * tp / np.max(1) as f64
            );
        }
    }
    o
}

// ---------------------------------------------------------------------------------------
// False detections by reader shape

/// Family members read in `fp`: all 256.
const FP_MEMBERS: usize = 256;
/// The thresholds of the p-value calibration table of `fp`.
const FP_ALPHAS: [f64; 4] = [1e-1, 1e-2, 1e-3, 1e-4];

/// The hypotheses of reader shape `r` on `plane`, key-free (square prefilter window): at `L`
/// and `M` those of the search over the 8 orientations; at `H` those of the planes of
/// [`sync_sums`] with the tile as embedded, `g` the plane's index, whose maps are returned.
/// `cache` keeps the phase sums of each shape for the other readers of the same plane.
#[allow(clippy::too_many_arguments)]
fn shape_hyps(
    plane: &[u8],
    w: usize,
    h: usize,
    level: Level,
    r: Shape,
    cache: &mut BTreeMap<Shape, Vec<PhaseSums>>,
    sync: Option<&SyncParams>,
    frame: bool,
) -> (Vec<Hyp>, Vec<[f64; 4]>) {
    let chip = level.pattern().chip;
    let mut hs = Vec::new();
    if let Some(sync) = sync {
        let planes = sync_sums(plane, w, h, chip, r, Window::Square, sync, frame);
        for (i, (_, s)) in planes.iter().enumerate() {
            hyps(s, &orientation(0, r), i, &mut hs);
        }
        return (hs, planes.into_iter().map(|p| p.0).collect());
    }
    for g in 0..8 {
        let t = turned(g, r);
        let sums = cache.entry(t).or_insert_with(|| {
            phase_sums(&wiener(plane, w, h, chip, t, Window::Square), w, h, chip, t)
        });
        hyps(sums, &orientation(g, r), g, &mut hs);
    }
    (hs, vec![IDENTITY])
}

/// The number of different content words (`neg`) among `hs`.
fn distinct_words(hs: &[Hyp]) -> usize {
    let mut v: Vec<u64> = hs.iter().map(|h| h.neg).collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

/// `P(X ≥ k)` for `X` Poisson with mean `lambda`.
fn poisson_at_least(k: usize, lambda: f64) -> f64 {
    let mut term = (-lambda).exp();
    let mut below = 0.0;
    for i in 0..k {
        below += term;
        term *= lambda / (i + 1) as f64;
    }
    (1.0 - below).max(0.0)
}

/// `P(X ≥ k)` for `X` binomial with `n` trials of probability `p`.
fn binomial_at_least(k: usize, n: usize, p: f64) -> f64 {
    let mut term = (1.0 - p).powi(n as i32);
    let mut below = 0.0;
    for i in 0..k.min(n + 1) {
        below += term;
        term *= (n - i) as f64 / (i + 1) as f64 * p / (1.0 - p);
    }
    if k > n {
        0.0
    } else {
        (1.0 - below).max(0.0)
    }
}

/// One passing hypothesis of `fp` or `explain`.
struct FpPass {
    member: usize,
    dx: usize,
    dy: usize,
    g: usize,
    id: u32,
    corrected: u32,
    z_min: f64,
    /// [`smoothness_in`] the reader's tile of the content word and of the packet xor the
    /// chips (the pattern a mark of this ID would have).
    smooth: u32,
    packet_smooth: u32,
}

/// The reads of one reader shape on one image under one condition, for every member.
struct FpRow {
    image: usize,
    name: String,
    cond: String,
    shape: Shape,
    decodable: usize,
    distinct: usize,
    smooth: f64,
    /// Expected passes under the fair-coin model, per member.
    fair_coin: f64,
    /// Members whose p-value is at most each of [`FP_ALPHAS`].
    p_le: [usize; 4],
    /// Members with at least one pass, and with passes of more than one ID.
    events: usize,
    unknown: usize,
    passes: Vec<FpPass>,
}

/// Reads `hs` for every member in `members`; the passes and the counts of [`FpRow`].
fn read_members(
    hs: &[Hyp],
    r: Shape,
    members: &[usize],
    level: Level,
    decoder: &Decoder,
) -> (f64, [usize; 4], usize, usize, Vec<FpPass>) {
    let (mut fair, mut p_le, mut events, mut unknown, mut passes) =
        (0.0, [0usize; 4], 0, 0, Vec::new());
    for &m in members {
        let g = mask(family(m));
        let (mut d, mut orients) = (Detection::empty(), Vec::new());
        read_hyps(hs, g, decoder, &mut d, &mut orients);
        fair = d.fair_coin_passes;
        let p = d.p_value();
        for (n, a) in p_le.iter_mut().zip(FP_ALPHAS) {
            *n += usize::from(p <= a);
        }
        if !d.passing.is_empty() {
            events += 1;
            unknown += usize::from(d.decide(0.0) == Decision::Unknown);
        }
        for (p, &o) in d.passing.iter().zip(&orients) {
            let h = hs
                .iter()
                .find(|h| (h.dx, h.dy, h.g) == (p.dx, p.dy, o))
                .expect("a passing hypothesis is one of hs");
            let packet = packet_coded(p.id, level.code());
            passes.push(FpPass {
                member: m,
                dx: p.dx,
                dy: p.dy,
                g: o,
                id: p.id,
                corrected: p.corrected,
                z_min: p.z_min,
                smooth: smoothness_in(r, h.neg),
                packet_smooth: smoothness_in(r, packet ^ g),
            });
        }
    }
    (fair, p_le, events, unknown, passes)
}

/// `fp`: unmarked images read by every family member with every reader shape of `shapes`.
fn fp(dir: &Path, out: &Path, level: Level, threads: usize, shapes: &[Shape]) {
    let files = png_list(dir);
    std::fs::create_dir_all(out).unwrap();
    let started = Instant::now();
    let sync = (level == Level::H).then(|| {
        LevelDetector::new(level)
            .sync
            .expect("level H synchronizes")
    });
    let decoder = Decoder::new(level.code(), level.max_errors());
    let members: Vec<usize> = (0..FP_MEMBERS).collect();
    let jobs: Vec<(usize, PathBuf)> = files.into_iter().enumerate().collect();
    let work = |chunk: &[(usize, PathBuf)]| -> Vec<Vec<FpRow>> {
        chunk
            .iter()
            .map(|(i, f)| {
                let img = image::open(f)
                    .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                    .to_rgb8();
                let name = f.file_stem().unwrap().to_string_lossy().into_owned();
                let conds: Vec<(String, RgbImage)> = if level == Level::H {
                    [SyncCond::None, SyncCond::Rotate(3, true)]
                        .iter()
                        .map(|c| (c.name(), c.apply(&img)))
                        .collect()
                } else {
                    [Cond::None, Cond::Jpeg(75)]
                        .iter()
                        .map(|c| (c.name(), c.apply(&img)))
                        .collect()
                };
                let mut rows = Vec::new();
                for (cname, t) in conds {
                    let (w, h) = (t.width() as usize, t.height() as usize);
                    let plane = level.pattern().channel.plane(t.as_raw(), 3);
                    let mut cache = BTreeMap::new();
                    for &r in shapes {
                        let (hs, _) =
                            shape_hyps(&plane, w, h, level, r, &mut cache, sync.as_ref(), false);
                        let (fair_coin, p_le, events, unknown, passes) =
                            read_members(&hs, r, &members, level, &decoder);
                        let smooth = hs
                            .iter()
                            .map(|h| smoothness_in(r, h.neg) as f64)
                            .sum::<f64>()
                            / hs.len().max(1) as f64;
                        rows.push(FpRow {
                            image: *i,
                            name: name.clone(),
                            cond: cname.clone(),
                            shape: r,
                            decodable: hs.len(),
                            distinct: distinct_words(&hs),
                            smooth,
                            fair_coin,
                            p_le,
                            events,
                            unknown,
                            passes,
                        });
                    }
                }
                eprintln!("image {i} done at {:.0} s", started.elapsed().as_secs_f64());
                rows
            })
            .collect()
    };
    let rows: Vec<FpRow> = par_chunks(&jobs, threads, work)
        .into_iter()
        .flatten()
        .collect();
    let mut lines = String::new();
    for r in &rows {
        let passes: Vec<String> = r
            .passes
            .iter()
            .map(|p| {
                format!(
                    "{{\"member\":{},\"dx\":{},\"dy\":{},\"g\":{},\"id\":{},\"corrected\":{},\"z_min\":{:.3},\"smooth\":{},\"packet_smooth\":{}}}",
                    p.member, p.dx, p.dy, p.g, p.id, p.corrected, p.z_min, p.smooth, p.packet_smooth
                )
            })
            .collect();
        let _ = writeln!(
            lines,
            "{{\"image\":{},\"name\":\"{}\",\"level\":\"{}\",\"cond\":\"{}\",\"reader\":\"{}\",\"decodable\":{},\"distinct\":{},\"smooth\":{:.2},\"fair_coin\":{:e},\"p_le\":{:?},\"events\":{},\"unknown\":{},\"passes\":[{}]}}",
            r.image,
            r.name,
            level.name(),
            r.cond,
            r.shape.name(),
            r.decodable,
            r.distinct,
            r.smooth,
            r.fair_coin,
            r.p_le,
            r.events,
            r.unknown,
            passes.join(",")
        );
    }
    std::fs::write(out.join("reads.jsonl"), lines).unwrap();
    let summary = fp_summary(&rows, level, jobs.len());
    std::fs::write(out.join("summary.md"), &summary).unwrap();
    print!("{summary}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

fn fp_summary(rows: &[FpRow], level: Level, n_images: usize) -> String {
    let mut o = String::new();
    let m = FP_MEMBERS as f64;
    let conds: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.cond.as_str()).collect();
    let _ = writeln!(o, "# Tile shapes: unmarked reads by every family member\n\nLevel {}, {n_images} images, conditions: {}; members 0–{} ({FP_MEMBERS} keys) read every image with every shape ({}). A read is one member, image, condition and shape. Event: a read with at least one passing hypothesis (detected or unknown).\n", level.name(), conds.into_iter().collect::<Vec<_>>().join(", "), FP_MEMBERS - 1, if level == Level::H { "the planes of the stretched estimate, tile as embedded" } else { "search over 8 orientations" });
    let total_fair: f64 = rows.iter().map(|r| r.fair_coin * m).sum();
    let total_events: usize = rows.iter().map(|r| r.events).sum();
    let _ = writeln!(o, "## By reader shape\n\n| Shape | Reads | Hypotheses per read, mean | Distinct content words per read, mean | Content smoothness, mean | Fair-coin passes | Passes | P(≥ passes) | Events | Unknown | P(≥ events) | Share of expectation | P(≥ events \\| total) | Members with an event | Most events of one member | Events of members 0, 1 |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for &s in &IMAGE_SHAPES {
        let rs: Vec<&FpRow> = rows.iter().filter(|r| r.shape == s).collect();
        if rs.is_empty() {
            continue;
        }
        let reads = rs.len() * FP_MEMBERS;
        let fair: f64 = rs.iter().map(|r| r.fair_coin * m).sum();
        let passes: usize = rs.iter().map(|r| r.passes.len()).sum();
        let events: usize = rs.iter().map(|r| r.events).sum();
        let unknown: usize = rs.iter().map(|r| r.unknown).sum();
        let mut per_member = vec![std::collections::BTreeSet::new(); FP_MEMBERS];
        for (x, r) in rs.iter().enumerate() {
            for p in &r.passes {
                per_member[p.member].insert(x);
            }
        }
        let with = per_member.iter().filter(|v| !v.is_empty()).count();
        let most = per_member.iter().map(|v| v.len()).max().unwrap_or(0);
        let n = rs.len().max(1) as f64;
        let share = fair / total_fair;
        let _ = writeln!(
            o,
            "| {} | {reads} | {:.0} | {:.0} | {:.2} | {fair:.2} | {passes} | {:.3} | {events} | {unknown} | {:.3} | {share:.3} | {:.3} | {with} | {most} | {}, {} |",
            s.name(),
            rs.iter().map(|r| r.decodable as f64).sum::<f64>() / n,
            rs.iter().map(|r| r.distinct as f64).sum::<f64>() / n,
            rs.iter().map(|r| r.smooth).sum::<f64>() / n,
            poisson_at_least(passes, fair),
            poisson_at_least(events, fair),
            binomial_at_least(events, total_events, share),
            per_member[0].len(),
            per_member[1].len()
        );
    }
    let _ = writeln!(o, "\nContent smoothness: agreeing neighbours of the content's sign word in the reader's tile, on the torus (128 pairs; 64 expected for independent fair signs, 96 for 1 × 64, whose row neighbours are itself). P(≥ ·): Poisson upper tail at the fair-coin expectation; P(≥ events | total): binomial upper tail of the shape's events among all {total_events} at its share of the expectation.\n");
    let _ = writeln!(o, "## p-values: reads at or below α (nominal: at most α · reads)\n\n| Shape | {} |\n|---|---|---|---|---|", FP_ALPHAS.map(|a| format!("α = {a:e}")).join(" | "));
    for &s in &IMAGE_SHAPES {
        let rs: Vec<&FpRow> = rows.iter().filter(|r| r.shape == s).collect();
        if rs.is_empty() {
            continue;
        }
        let reads = (rs.len() * FP_MEMBERS) as f64;
        let cells: Vec<String> = (0..4)
            .map(|i| {
                format!(
                    "{} ({:.1})",
                    rs.iter().map(|r| r.p_le[i]).sum::<usize>(),
                    FP_ALPHAS[i] * reads
                )
            })
            .collect();
        let _ = writeln!(o, "| {} | {} |", s.name(), cells.join(" | "));
    }
    let _ = writeln!(
        o,
        "\n## By image kind and condition: events (fair-coin passes)\n"
    );
    let kind = |n: &str| n.split('-').nth(1).unwrap_or(n).to_string();
    let kinds: std::collections::BTreeSet<(String, String)> = rows
        .iter()
        .map(|r| (kind(&r.name), r.cond.clone()))
        .collect();
    let _ = writeln!(
        o,
        "| Kind | Condition | {} |\n|---|---|{}",
        IMAGE_SHAPES.map(|s| s.name()).join(" | "),
        "---|".repeat(IMAGE_SHAPES.len())
    );
    for (k, c) in &kinds {
        let cells: Vec<String> = IMAGE_SHAPES
            .iter()
            .map(|&s| {
                let rs: Vec<&FpRow> = rows
                    .iter()
                    .filter(|r| r.shape == s && kind(&r.name) == *k && r.cond == *c)
                    .collect();
                format!(
                    "{} ({:.2})",
                    rs.iter().map(|r| r.events).sum::<usize>(),
                    rs.iter().map(|r| r.fair_coin * m).sum::<f64>()
                )
            })
            .collect();
        let _ = writeln!(o, "| {k} | {c} | {} |", cells.join(" | "));
    }
    let _ = writeln!(o, "\n## Every pass\n\n| Image | Condition | Shape | Member | Phase | Orientation or plane | ID | Corrected | Z_min | Content smoothness | Packet smoothness |\n|---|---|---|---|---|---|---|---|---|---|---|");
    for r in rows {
        for p in &r.passes {
            let _ = writeln!(
                o,
                "| {} | {} | {} | {} | ({}, {}) | {} | {:#010x} | {} | {:.2} | {} | {} |",
                r.name,
                r.cond,
                r.shape.name(),
                p.member,
                p.dx,
                p.dy,
                p.g,
                p.id,
                p.corrected,
                p.z_min,
                p.smooth,
                p.packet_smooth
            );
        }
    }
    o
}

/// `explain`: one read in detail (see `main`'s usage).
fn explain(args: &[String]) {
    let file = Path::new(&args[0]);
    let level = parse_level(&args[1]);
    let mark = (args[2] != "none").then(|| parse_shape(&args[2]));
    let id: u32 = args[3].parse().expect("ID: a number");
    let cond: usize = args[4].parse().expect("COND: an index");
    let r = parse_shape(&args[5]);
    let seed: usize = args[6].parse().expect("SEED: a member");
    let frame = args.get(7).is_some_and(|a| a == "frame");
    let mut img = image::open(file)
        .unwrap_or_else(|e| panic!("{}: {e}", file.display()))
        .to_rgb8();
    let (w0, h0) = (img.width() as usize, img.height() as usize);
    if let Some(k) = mark {
        embed(&key(family(1)), id, k, level, &mut img, w0, h0);
    }
    let sync = (level == Level::H).then(|| {
        LevelDetector::new(level)
            .sync
            .expect("level H synchronizes")
    });
    let (t, cname) = if level == Level::H {
        (SYNC_CONDS[cond].apply(&img), SYNC_CONDS[cond].name())
    } else {
        (CONDS[cond].apply(&img), CONDS[cond].name())
    };
    let (w, h) = (t.width() as usize, t.height() as usize);
    let plane = level.pattern().channel.plane(t.as_raw(), 3);
    let (hs, planes) = shape_hyps(
        &plane,
        w,
        h,
        level,
        r,
        &mut BTreeMap::new(),
        sync.as_ref(),
        frame,
    );
    let decoder = Decoder::new(level.code(), level.max_errors());
    let g = mask(family(seed));
    let (mut d, mut orients) = (Detection::empty(), Vec::new());
    read_hyps(&hs, g, &decoder, &mut d, &mut orients);
    let smooth = hs
        .iter()
        .map(|x| smoothness_in(r, x.neg) as f64)
        .sum::<f64>()
        / hs.len().max(1) as f64;
    println!(
        "{}: level {}, mark {}, ID {id:#010x}, condition {cname}, reader {} of member {seed}",
        file.display(),
        level.name(),
        mark.map_or("none".into(), |k| k.name()),
        r.name()
    );
    println!("decodable {}, distinct content words {}, content smoothness mean {smooth:.2}, fair-coin passes {:.3e}, p-value {:.3e}, decision {:?}", d.decodable, distinct_words(&hs), d.fair_coin_passes, d.p_value(), d.decide(0.0));
    if level == Level::H {
        for (i, m) in planes.iter().enumerate() {
            println!("plane {i}: map {m:?}");
        }
    }
    for (p, &o) in d.passing.iter().zip(&orients) {
        let x = hs
            .iter()
            .find(|x| (x.dx, x.dy, x.g) == (p.dx, p.dy, o))
            .expect("a passing hypothesis is one of hs");
        let packet = packet_coded(p.id, level.code());
        let grid: Vec<String> = (0..r.h)
            .map(|v| {
                (0..r.w)
                    .map(|u| {
                        if x.neg >> (63 - (u + r.w * v)) & 1 == 1 {
                            '-'
                        } else {
                            '+'
                        }
                    })
                    .collect()
            })
            .collect();
        println!(
            "pass: phase ({}, {}), {} {o}, ID {:#010x}, corrected {}, Z_min {:.2}, |z| < 1 at {} positions, content smoothness {}, packet smoothness {}, hypotheses with the same content word {}, within 2 bits {}",
            p.dx,
            p.dy,
            if level == Level::H { "plane" } else { "orientation" },
            p.id,
            p.corrected,
            p.z_min,
            x.z.iter().filter(|&&z| z < 1.0).count(),
            smoothness_in(r, x.neg),
            smoothness_in(r, packet ^ g),
            hs.iter().filter(|y| y.neg == x.neg).count(),
            hs.iter().filter(|y| (y.neg ^ x.neg).count_ones() <= 2).count()
        );
        println!("content signs by tile row: {}", grid.join(" "));
    }
    if let Some(k) = mark {
        // The strong/weak model of `algebra` for this ID, against the IDs of `algebra`'s sample.
        let cols = columns();
        let t = level.max_errors().min(1);
        let gb = mask(family(1));
        let ms = maps(r, k);
        let model = |id: u32| -> [f64; 3] {
            let wb = packet_coded(id, Code::Parity) ^ gb;
            let mut out = [0.0; 3];
            for (gr, dx, dy, c) in &ms {
                let own = (r == k && seed == 1).then(|| packet_coded(id, Code::Parity));
                if own.is_some() && *gr == 0 && (*dx, *dy) == (0, 0) {
                    continue;
                }
                let (wd, weak) = read_word(g, wb, c);
                out[group(*gr)] += own.map_or_else(
                    || phase_passes(wd, weak, t, &cols),
                    |p| phase_risk(wd, weak, p, t, &cols),
                );
            }
            out
        };
        let this = model(id);
        let mut x = ID_SEED;
        let sample: Vec<[f64; 3]> = (0..1000).map(|_| model(xorshift(&mut x))).collect();
        let total = |v: &[f64; 3]| v.iter().sum::<f64>();
        let mean = sample.iter().map(total).sum::<f64>() / sample.len() as f64;
        let above = sample.iter().filter(|v| total(v) >= total(&this)).count();
        println!("model (t = {t}): this ID {:.3e} per trial (groups {:.2e} / {:.2e} / {:.2e}); 1,000 sampled IDs: mean {mean:.3e}, largest {:.3e}, at or above this ID {above}", total(&this), this[0], this[1], this[2], sample.iter().map(total).fold(0.0, f64::max));
    }
}

// ---------------------------------------------------------------------------------------
// False passes that depend on the key (`docs/contributing/results/2026-12-05-key-false-passes.md`)

const SQUARE_TILE: Shape = sh(8, 8);

/// Every split of the 8 × 8 tile by a straight line: the positions `(u, v)` on one side of
/// a line through the grid, as a word (bit `63 − k` for `k = u + 8 v`), with its complement,
/// the empty and the full tile; sorted, without repeats. The order of the positions along a
/// direction changes only where the direction is perpendicular to the difference of two
/// positions, so one direction between each two neighbouring such directions, and every
/// threshold along it, gives every split.
fn half_planes() -> Vec<u64> {
    use std::f64::consts::{FRAC_PI_2, PI};
    let mut crit: Vec<f64> = Vec::new();
    for a in -7i32..=7 {
        for b in -7i32..=7 {
            if (a, b) != (0, 0) {
                crit.push((f64::from(b).atan2(f64::from(a)) + FRAC_PI_2).rem_euclid(PI));
            }
        }
    }
    crit.sort_by(f64::total_cmp);
    crit.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
    let mut out = vec![0, u64::MAX];
    for i in 0..crit.len() {
        let next = if i + 1 < crit.len() {
            crit[i + 1]
        } else {
            crit[0] + PI
        };
        let (s, c) = ((crit[i] + next) / 2.0).sin_cos();
        let along = |k: usize| c * (k % 8) as f64 + s * (k / 8) as f64;
        let mut order: Vec<usize> = (0..64).collect();
        order.sort_by(|&p, &q| along(p).total_cmp(&along(q)));
        let mut w = 0u64;
        for &k in &order {
            w |= 1 << (63 - k);
            out.push(w);
            out.push(!w);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The least Hamming distance from `w` to a word of `planes` ([`half_planes`]).
fn plane_distance(planes: &[u64], w: u64) -> u32 {
    planes
        .iter()
        .map(|p| (p ^ w).count_ones())
        .min()
        .unwrap_or(64)
}

/// Every pattern of at most `max` set bits, by the syndrome change it makes.
fn error_patterns(max: u32) -> std::collections::HashMap<u32, Vec<u64>> {
    let cols = columns();
    let mut out: std::collections::HashMap<u32, Vec<u64>> = std::collections::HashMap::new();
    fn walk(
        out: &mut std::collections::HashMap<u32, Vec<u64>>,
        cols: &[u32; 64],
        from: usize,
        left: u32,
        e: u64,
        s: u32,
    ) {
        out.entry(s).or_default().push(e);
        if left == 0 {
            return;
        }
        for k in from..64 {
            walk(out, cols, k + 1, left - 1, e | 1 << (63 - k), s ^ cols[k]);
        }
    }
    walk(&mut out, &cols, 0, max, 0, 0);
    out
}

/// For every member of the family, the IDs whose pattern `packet ⊕ g` lies within distance
/// `r` of one of `words`. A packet within `r` of `w ⊕ g` is `w ⊕ g ⊕ e` with
/// `s_lin(e) = s_lin(w) ⊕ s(g)`, so each word and member is one lookup in `pats`
/// ([`error_patterns`] of at least `r`).
fn near_ids(
    words: &[u64],
    r: u32,
    pats: &std::collections::HashMap<u32, Vec<u64>>,
    threads: usize,
) -> Vec<std::collections::BTreeSet<u32>> {
    let members: Vec<usize> = (0..FP_MEMBERS).collect();
    let lin: Vec<u32> = words.iter().map(|&w| s_lin(w)).collect();
    par_chunks(&members, threads, |ms| {
        ms.iter()
            .map(|&m| {
                let g = mask(family(m));
                let sg = s(g);
                let mut ids = std::collections::BTreeSet::new();
                for (&w, &l) in words.iter().zip(&lin) {
                    if let Some(es) = pats.get(&(l ^ sg)) {
                        for &e in es.iter().filter(|e| e.count_ones() <= r) {
                            let c = w ^ g ^ e;
                            let id = (c >> 16) as u32;
                            debug_assert_eq!(packet_coded(id, Code::Parity), c);
                            ids.insert(id);
                        }
                    }
                }
                ids
            })
            .collect()
    })
}

/// `words`: the content words (`Hyp::neg`) of the 8 × 8 hypotheses at level `M`, with the
/// search over the 8 orientations, under none and JPEG 75, of every PNG of `dirs`; writes
/// those that occur on at least 2 images to `out` as `WORD COUNT` lines (hexadecimal word,
/// number of images), most frequent first.
fn words(out: &Path, threads: usize, dirs: &[String]) {
    let files: Vec<PathBuf> = dirs.iter().flat_map(|d| png_list(Path::new(d))).collect();
    let started = Instant::now();
    let per_image = par_chunks(&files, threads, |chunk| {
        chunk
            .iter()
            .map(|f| {
                let img = image::open(f)
                    .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                    .to_rgb8();
                let mut ws = Vec::new();
                for c in [Cond::None, Cond::Jpeg(75)] {
                    let t = c.apply(&img);
                    let (w, h) = (t.width() as usize, t.height() as usize);
                    let plane = Level::M.pattern().channel.plane(t.as_raw(), 3);
                    let (hs, _) = shape_hyps(
                        &plane,
                        w,
                        h,
                        Level::M,
                        SQUARE_TILE,
                        &mut BTreeMap::new(),
                        None,
                        false,
                    );
                    ws.extend(hs.iter().map(|h| h.neg));
                }
                ws.sort_unstable();
                ws.dedup();
                ws
            })
            .collect()
    });
    let mut all: Vec<u64> = per_image.into_iter().flatten().collect();
    all.sort_unstable();
    let mut counts: Vec<(u64, usize)> = Vec::new();
    for w in all {
        match counts.last_mut() {
            Some((x, n)) if *x == w => *n += 1,
            _ => counts.push((w, 1)),
        }
    }
    let distinct = counts.len();
    counts.retain(|c| c.1 >= 2);
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut o = String::new();
    for (w, n) in &counts {
        let _ = writeln!(o, "{w:016x} {n}");
    }
    std::fs::write(out, o).unwrap();
    eprintln!(
        "{} images, {distinct} distinct words, {} on at least 2 images, {:.0} s",
        files.len(),
        counts.len(),
        started.elapsed().as_secs_f64()
    );
}

fn read_words(path: &str, k: usize) -> Vec<u64> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .filter_map(|l| {
            let (w, n) = l.split_once(' ')?;
            (n.parse::<usize>().ok()? >= k)
                .then(|| u64::from_str_radix(w, 16).expect("a hexadecimal word"))
        })
        .collect()
}

/// One image of an `fp` run, 8 × 8 reader: its reads (both conditions) taken together.
struct KeyImage {
    set: usize,
    image: usize,
    name: String,
    /// Fair-coin passes per member, summed over the conditions (union bound).
    fair: f64,
    hyps: usize,
    /// Every pass: member, ID, orientation.
    passes: Vec<(usize, u32, usize)>,
}

/// The value of `"key":` in one line of `fp`'s `reads.jsonl` (up to the next `,` or `}`).
fn json_field<'a>(line: &'a str, key: &str) -> &'a str {
    let pat = format!("\"{key}\":");
    let at = line
        .find(&pat)
        .unwrap_or_else(|| panic!("no {key} in {line}"))
        + pat.len();
    let rest = &line[at..];
    rest[..rest.find([',', '}']).unwrap_or(rest.len())].trim_matches('"')
}

/// The 8 × 8 rows of the `reads.jsonl` of each `fp` directory, as images.
fn key_images(dirs: &[String]) -> Vec<KeyImage> {
    let mut out: Vec<KeyImage> = Vec::new();
    for (set, d) in dirs.iter().enumerate() {
        let text = std::fs::read_to_string(Path::new(d).join("reads.jsonl"))
            .unwrap_or_else(|e| panic!("{d}: {e}"));
        let mut by_image: BTreeMap<usize, KeyImage> = BTreeMap::new();
        for line in text.lines().filter(|l| json_field(l, "reader") == "8×8") {
            let image: usize = json_field(line, "image").parse().unwrap();
            let e = by_image.entry(image).or_insert_with(|| KeyImage {
                set,
                image,
                name: json_field(line, "name").to_string(),
                fair: 0.0,
                hyps: 0,
                passes: Vec::new(),
            });
            e.fair += json_field(line, "fair_coin").parse::<f64>().unwrap();
            e.hyps += json_field(line, "decodable").parse::<usize>().unwrap();
            let passes = &line[line.find("\"passes\":[").unwrap() + 10..];
            for p in passes.split("},{").filter(|p| p.contains("member")) {
                e.passes.push((
                    json_field(p, "member").parse().unwrap(),
                    json_field(p, "id").parse().unwrap(),
                    json_field(p, "g").parse().unwrap(),
                ));
            }
        }
        out.extend(by_image.into_values());
    }
    out
}

/// A screening rule: whether a (member, ID) pair is excluded.
enum Rule<'a> {
    None,
    /// IDs per member ([`near_ids`]).
    Pairs(&'a [std::collections::BTreeSet<u32>]),
    Members(&'a [usize]),
    /// Pattern smoothness at least this.
    Smooth(u32),
}

impl Rule<'_> {
    fn excludes(&self, m: usize, id: u32) -> bool {
        match self {
            Rule::None => false,
            Rule::Pairs(ids) => ids[m].contains(&id),
            Rule::Members(ms) => ms.contains(&m),
            Rule::Smooth(t) => {
                smoothness_in(
                    SQUARE_TILE,
                    packet_coded(id, Code::Parity) ^ mask(family(m)),
                ) >= *t
            }
        }
    }
}

/// Image events (member and image with a kept pass) and kept passes under `rule`, of the
/// members `members` (all if `None`), with only orientation 0 if `plain`.
fn key_events(
    imgs: &[&KeyImage],
    rule: &Rule,
    members: Option<&[usize]>,
    plain: bool,
) -> (usize, usize) {
    let (mut events, mut passes) = (0, 0);
    for i in imgs {
        let kept: Vec<usize> = i
            .passes
            .iter()
            .filter(|&&(m, id, g)| {
                members.is_none_or(|ms| ms.contains(&m))
                    && (!plain || g == 0)
                    && !rule.excludes(m, id)
            })
            .map(|p| p.0)
            .collect();
        passes += kept.len();
        let mut ms = kept;
        ms.sort_unstable();
        ms.dedup();
        events += ms.len();
    }
    (events, passes)
}

/// `P(X ≥ k)` for `X` Poisson with mean `lambda`, summed upwards from `k` (accurate for
/// small tails, unlike [`poisson_at_least`]).
fn poisson_tail(k: usize, lambda: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    let ln_term = -lambda + k as f64 * lambda.ln() - (1..=k).map(|i| (i as f64).ln()).sum::<f64>();
    let (mut term, mut sum) = (ln_term.exp(), 0.0);
    for i in k..k + 10_000 {
        sum += term;
        term *= lambda / (i + 1) as f64;
        if term < sum * 1e-17 {
            break;
        }
    }
    sum.min(1.0)
}

/// The image events per member, for the dispersion test T3.
fn per_member(imgs: &[&KeyImage]) -> Vec<usize> {
    let mut x = vec![0usize; FP_MEMBERS];
    for i in imgs {
        let mut ms: Vec<usize> = i.passes.iter().map(|p| p.0).collect();
        ms.sort_unstable();
        ms.dedup();
        for m in ms {
            x[m] += 1;
        }
    }
    x
}

fn dispersion(x: &[usize]) -> f64 {
    let n = x.len() as f64;
    let mean = x.iter().sum::<usize>() as f64 / n;
    if mean == 0.0 {
        return 0.0;
    }
    x.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / mean
}

/// T3: `P(D ≥ observed)` when the same total is spread uniformly over the members, from
/// `draws` draws of a fixed xorshift32 stream.
fn dispersion_p(x: &[usize], draws: usize) -> f64 {
    let total: usize = x.iter().sum();
    let d0 = dispersion(x);
    let mut state = 0x2026_1205u32;
    let mut at_least = 0;
    let mut y = vec![0usize; x.len()];
    for _ in 0..draws {
        y.iter_mut().for_each(|v| *v = 0);
        for _ in 0..total {
            y[(xorshift(&mut state) as usize) % x.len()] += 1;
        }
        at_least += usize::from(dispersion(&y) >= d0 - 1e-9);
    }
    (at_least as f64 + 1.0) / (draws as f64 + 1.0)
}

/// The (member, ID) pairs that pass on at least 2 distinct images of `imgs`.
fn recurring_pairs(imgs: &[&KeyImage]) -> BTreeMap<(usize, u32), usize> {
    let mut seen: BTreeMap<(usize, u32), std::collections::BTreeSet<(usize, usize)>> =
        BTreeMap::new();
    for i in imgs {
        for &(m, id, _) in &i.passes {
            seen.entry((m, id)).or_default().insert((i.set, i.image));
        }
    }
    seen.into_iter()
        .filter(|(_, v)| v.len() >= 2)
        .map(|(k, v)| (k, v.len()))
        .collect()
}

/// `keys`: the tests, the mechanism's checks and the screening rules of
/// `docs/contributing/results/2026-12-05-key-false-passes.md` (see `main`'s usage).
fn keys(
    out: &Path,
    half_words: &str,
    all_words: &str,
    tune: &[String],
    eval: &[String],
    threads: usize,
) {
    let started = Instant::now();
    std::fs::create_dir_all(out).unwrap();
    let mut o = String::new();
    let m = FP_MEMBERS as f64;
    let tune_imgs = key_images(tune);
    let tune_all: Vec<&KeyImage> = tune_imgs.iter().collect();
    let tune_fair: f64 = tune_all.iter().map(|i| i.fair).sum();
    let _ = writeln!(o, "# Key-specific false passes: tuning and evaluation\n\nTuning: {} ({} images); evaluation: {}.\n", tune.join(", "), tune_all.len(), if eval.is_empty() { "none".into() } else { eval.join(", ") });

    // Selections on the tuning data.
    let pairs = recurring_pairs(&tune_all);
    let x = per_member(&tune_all);
    let lam = tune_fair;
    let chosen_members: Vec<usize> = (0..FP_MEMBERS)
        .filter(|&mm| poisson_tail(x[mm], lam) < 0.01 / m)
        .collect();
    let _ = writeln!(o, "## Selections on the tuning data\n\nFair-coin image events per member: {lam:.4}. Pairs S (passing on ≥ 2 tuning images): {}. Members M* (Poisson tail < 0.01 / 256): {}.\n", pairs.iter().map(|((mm, id), n)| format!("({mm}, {id:#010x}) on {n}")).collect::<Vec<_>>().join(", "), chosen_members.iter().map(|&mm| format!("{mm} ({} events, P = {:.1e})", x[mm], poisson_tail(x[mm], lam))).collect::<Vec<_>>().join(", "));

    // The half-planes and the distances of the patterns (mechanism).
    let planes = half_planes();
    let mut state = 0x2026_1205u32;
    let random: Vec<u32> = (0..10_000)
        .map(|_| {
            plane_distance(
                &planes,
                (xorshift(&mut state) as u64) << 32 | xorshift(&mut state) as u64,
            )
        })
        .collect();
    let hist = |ds: &[u32]| -> String {
        let n = ds.len().max(1) as f64;
        [0u32, 2, 4, 6, 8, 10, 12]
            .iter()
            .map(|&t| format!("{:.3}", ds.iter().filter(|&&d| d <= t).count() as f64 / n))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let _ = writeln!(o, "## Patterns against half-planes\n\n{} half-planes of the 8 × 8 tile (with complements, the empty and the full tile). Share of patterns `packet ⊕ g` within distance d of a half-plane:\n\n| Patterns | n | d ≤ 0 | ≤ 2 | ≤ 4 | ≤ 6 | ≤ 8 | ≤ 10 | ≤ 12 |\n|---|---|---|---|---|---|---|---|---|", planes.len());
    let _ = writeln!(o, "| random words | {} | {} |", random.len(), hist(&random));
    let describe = |o: &mut String, label: &str, imgs: &[&KeyImage]| {
        let rec = recurring_pairs(imgs);
        let mut seen = std::collections::BTreeSet::new();
        let (mut d_rec, mut d_single) = (Vec::new(), Vec::new());
        for i in imgs {
            for &(mm, id, _) in &i.passes {
                if seen.insert((mm, id)) {
                    let d =
                        plane_distance(&planes, packet_coded(id, Code::Parity) ^ mask(family(mm)));
                    if rec.contains_key(&(mm, id)) {
                        d_rec.push(d)
                    } else {
                        d_single.push(d)
                    }
                }
            }
        }
        let _ = writeln!(
            o,
            "| {label}: pairs on ≥ 2 images | {} | {} |",
            d_rec.len(),
            hist(&d_rec)
        );
        let _ = writeln!(
            o,
            "| {label}: other pairs | {} | {} |",
            d_single.len(),
            hist(&d_single)
        );
    };
    for (s, d) in tune.iter().enumerate() {
        let v: Vec<&KeyImage> = tune_all.iter().copied().filter(|i| i.set == s).collect();
        describe(&mut o, &format!("tuning {d}"), &v);
    }

    // Rule W: choose K and R on the halves of the tuning data.
    let odd: Vec<&KeyImage> = tune_all
        .iter()
        .copied()
        .filter(|i| i.image % 2 == 1)
        .collect();
    let (odd_events, _) = key_events(&odd, &Rule::None, None, false);
    let pats2 = error_patterns(2);
    let _ = writeln!(o, "\n## Rule W: choice of K and R (dictionary of the even tuning images, events of the odd ones: {odd_events})\n\n| K | R | Words | IDs excluded per member, mean | Odd-half image events removed |\n|---|---|---|---|---|");
    let mut best = (0usize, 0usize, 0u32);
    for k in [2usize, 3, 5] {
        let ws = read_words(half_words, k);
        for r in [1u32, 2] {
            let ids = near_ids(&ws, r, &pats2, threads);
            let (left, _) = key_events(&odd, &Rule::Pairs(&ids), None, false);
            let removed = odd_events - left;
            let _ = writeln!(
                o,
                "| {k} | {r} | {} | {:.1} | {removed} |",
                ws.len(),
                ids.iter().map(|s| s.len()).sum::<usize>() as f64 / m
            );
            if removed > best.0
                || (removed == best.0 && (k > best.1 || (k == best.1 && r < best.2)))
            {
                best = (removed, k, r);
            }
        }
    }
    let (_, kw, rw) = best;
    let wwords = read_words(all_words, kw);
    let wids = near_ids(&wwords, rw, &pats2, threads);
    let wcost: Vec<usize> = wids.iter().map(|s| s.len()).collect();
    let _ = writeln!(o, "\nChosen: K = {kw}, R = {rw}; with all tuning images {} words, IDs excluded per member: mean {:.1}, largest {}, member 0: {}, member 1: {}.\n", wwords.len(), wcost.iter().sum::<usize>() as f64 / m, wcost.iter().max().unwrap(), wcost[0], wcost[1]);

    // Rule P: choose D0 on all tuning data.
    let pats4 = error_patterns(4);
    let (tune_events, _) = key_events(&tune_all, &Rule::None, None, false);
    let _ = writeln!(o, "## Rule P: choice of D₀ (all tuning image events: {tune_events})\n\n| D₀ | IDs excluded per member, mean (share of 2³²) | largest | Tuning image events removed |\n|---|---|---|---|");
    let mut pids_by: Vec<Vec<std::collections::BTreeSet<u32>>> = Vec::new();
    let mut choice = (0u32, 0usize);
    for d0 in 0..=4u32 {
        let ids = near_ids(&planes, d0, &pats4, threads);
        let mean = ids.iter().map(|s| s.len()).sum::<usize>() as f64 / m;
        let (left, _) = key_events(&tune_all, &Rule::Pairs(&ids), None, false);
        let _ = writeln!(
            o,
            "| {d0} | {mean:.1} ({:.2e}) | {} | {} |",
            mean / 4_294_967_296.0,
            ids.iter().map(|s| s.len()).max().unwrap(),
            tune_events - left
        );
        if mean <= 4_294.967_296 && tune_events - left > choice.1 {
            choice = (d0, tune_events - left);
        }
        pids_by.push(ids);
    }
    let d0 = choice.0;
    let pids = &pids_by[d0 as usize];
    let _ = writeln!(o, "\nChosen: D₀ = {d0}.\n");

    let rules: [(&str, Rule); 5] = [
        ("none", Rule::None),
        ("W", Rule::Pairs(&wids)),
        ("P", Rule::Pairs(pids)),
        ("M", Rule::Members(&chosen_members)),
        ("T", Rule::Smooth(88)),
    ];
    let report = |o: &mut String, label: &str, imgs: &[&KeyImage], tests: bool| {
        let fair: f64 = imgs.iter().map(|i| i.fair).sum();
        let hyps: f64 = imgs.iter().map(|i| i.hyps as f64).sum();
        let _ = writeln!(o, "### {label}: {} images, fair-coin image events {:.2} (all members), {:.4} per member\n", imgs.len(), fair * m, fair);
        let _ = writeln!(o, "| Rule | Image events | Passes | P(≥ events) | Orientation 0 only: image events (expectation {:.2}) |\n|---|---|---|---|---|", fair * m / 8.0);
        for (name, rule) in &rules {
            let (e, p) = key_events(imgs, rule, None, false);
            let (e0, _) = key_events(imgs, rule, None, true);
            let _ = writeln!(
                o,
                "| {name} | {e} | {p} | {:.2e} | {e0} |",
                poisson_tail(e, fair * m)
            );
        }
        if tests {
            let e1 = imgs
                .iter()
                .filter(|i| {
                    i.passes
                        .iter()
                        .any(|&(mm, id, _)| pairs.contains_key(&(mm, id)))
                })
                .count();
            let mu1 = pairs.len() as f64 * hyps * 65.0 / 2f64.powi(64);
            let (e2, _) = key_events(imgs, &Rule::None, Some(&chosen_members), false);
            let mu2 = chosen_members.len() as f64 * fair;
            let xm = per_member(imgs);
            let _ = writeln!(
                o,
                "\nT1: images with a pass of S: {e1} (expectation {mu1:.2e}, P = {:.2e}). T2: image events of M*: {e2} (expectation {mu2:.3}, P = {:.2e}). T3: dispersion {:.1} over {} image events (P = {:.2e}, 10⁵ draws). Members with ≥ 2 image events: {}; most: {} (member {}).\n",
                poisson_tail(e1, mu1),
                poisson_tail(e2, mu2),
                dispersion(&xm),
                xm.iter().sum::<usize>(),
                dispersion_p(&xm, 100_000),
                xm.iter().filter(|&&v| v >= 2).count(),
                xm.iter().max().unwrap(),
                xm.iter().enumerate().max_by_key(|p| p.1).unwrap().0
            );
        }
        let rec = recurring_pairs(imgs);
        let _ = writeln!(
            o,
            "\nPairs passing on ≥ 2 images here: {}\n",
            if rec.is_empty() {
                "none".into()
            } else {
                rec.iter()
                    .map(|((mm, id), n)| {
                        format!(
                            "({mm}, {id:#010x}) on {n}{}",
                            if pairs.contains_key(&(*mm, *id)) {
                                " (in S)"
                            } else {
                                ""
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        );
    };
    let _ = writeln!(
        o,
        "## Tuning data under the rules (not a test: the rules were chosen on it)\n"
    );
    for (s, d) in tune.iter().enumerate() {
        let v: Vec<&KeyImage> = tune_all.iter().copied().filter(|i| i.set == s).collect();
        report(&mut o, &format!("tuning {d}"), &v, false);
    }
    if !eval.is_empty() {
        let eval_imgs = key_images(eval);
        let eval_all: Vec<&KeyImage> = eval_imgs.iter().collect();
        let _ = writeln!(o, "## Evaluation\n");
        for (s, d) in eval.iter().enumerate() {
            let v: Vec<&KeyImage> = eval_all.iter().copied().filter(|i| i.set == s).collect();
            report(&mut o, &format!("evaluation {d}"), &v, true);
            let a0: Vec<&KeyImage> = v
                .iter()
                .copied()
                .filter(|i| i.name.ends_with("-a0.0"))
                .collect();
            if !a0.is_empty() {
                let rest: Vec<&KeyImage> = v
                    .iter()
                    .copied()
                    .filter(|i| !i.name.ends_with("-a0.0"))
                    .collect();
                report(
                    &mut o,
                    &format!("evaluation {d}, angle 0 only (descriptive)"),
                    &a0,
                    false,
                );
                report(
                    &mut o,
                    &format!("evaluation {d}, other angles (descriptive)"),
                    &rest,
                    false,
                );
            }
        }
        let _ = writeln!(o, "## Patterns of the evaluation passes against half-planes\n\n| Patterns | n | d ≤ 0 | ≤ 2 | ≤ 4 | ≤ 6 | ≤ 8 | ≤ 10 | ≤ 12 |\n|---|---|---|---|---|---|---|---|---|");
        for (s, d) in eval.iter().enumerate() {
            let v: Vec<&KeyImage> = eval_all.iter().copied().filter(|i| i.set == s).collect();
            describe(&mut o, &format!("evaluation {d}"), &v);
        }
        let _ = writeln!(o, "\n## Every evaluation pass\n\n| Set | Image | Member | ID | Orientation | Excluded by (W, P, M, T) | Pattern distance to a half-plane | Pattern smoothness |\n|---|---|---|---|---|---|---|---|");
        for i in &eval_all {
            for &(mm, id, g) in &i.passes {
                let flags: String = rules[1..]
                    .iter()
                    .map(|(n, r)| if r.excludes(mm, id) { *n } else { "-" })
                    .collect::<Vec<_>>()
                    .join("");
                let pat = packet_coded(id, Code::Parity) ^ mask(family(mm));
                let _ = writeln!(
                    o,
                    "| {} | {} | {mm} | {id:#010x} | {g} | {flags} | {} | {} |",
                    eval[i.set],
                    i.name,
                    plane_distance(&planes, pat),
                    smoothness_in(SQUARE_TILE, pat)
                );
            }
        }
    }
    let mut lists = String::new();
    for (mm, ids) in wids.iter().enumerate() {
        for id in ids {
            let _ = writeln!(lists, "W {mm} {id}");
        }
    }
    for (mm, ids) in pids.iter().enumerate() {
        for id in ids {
            let _ = writeln!(lists, "P {mm} {id}");
        }
    }
    for mm in &chosen_members {
        let _ = writeln!(lists, "M {mm}");
    }
    std::fs::write(out.join("excluded.txt"), lists).unwrap();
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// `marked`: each member of `members` marks every PNG of `dir` with the next ID of its own
/// stream that rules W, P and T of `excluded` (`keys`' `excluded.txt`) do not exclude for it;
/// under none and JPEG 75 the mark is read by the same member with the search over the 8
/// orientations and with the tile as embedded only (level `M`'s own search); the decisions
/// without a rule and with each rule (passes of excluded pairs ignored) are compared.
fn marked(dir: &Path, out: &Path, excluded: &str, members: &[usize], threads: usize) {
    let started = Instant::now();
    std::fs::create_dir_all(out).unwrap();
    let (mut w, mut p, mut ms) = (
        vec![std::collections::BTreeSet::new(); FP_MEMBERS],
        vec![std::collections::BTreeSet::new(); FP_MEMBERS],
        Vec::new(),
    );
    for line in std::fs::read_to_string(excluded)
        .unwrap_or_else(|e| panic!("{excluded}: {e}"))
        .lines()
    {
        let f: Vec<&str> = line.split(' ').collect();
        let mm: usize = f[1].parse().unwrap();
        match f[0] {
            "W" => w[mm].insert(f[2].parse::<u32>().unwrap()),
            "P" => p[mm].insert(f[2].parse::<u32>().unwrap()),
            _ => {
                ms.push(mm);
                true
            }
        };
    }
    let rules: [(&str, Rule); 5] = [
        ("none", Rule::None),
        ("W", Rule::Pairs(&w)),
        ("P", Rule::Pairs(&p)),
        ("M", Rule::Members(&ms)),
        ("T", Rule::Smooth(88)),
    ];
    let files = png_list(dir);
    // IDs: member m's xorshift32 stream from `ID_SEED ⊕ (m + 1)`, skipping excluded IDs.
    let mut skipped = 0;
    let ids: Vec<Vec<u32>> = members
        .iter()
        .map(|&mm| {
            let mut x = ID_SEED ^ (mm as u32 + 1);
            (0..files.len())
                .map(|_| loop {
                    let id = xorshift(&mut x);
                    if rules[1..]
                        .iter()
                        .any(|(n, r)| *n != "M" && r.excludes(mm, id))
                    {
                        skipped += 1;
                    } else {
                        break id;
                    }
                })
                .collect()
        })
        .collect();
    let decoder = Decoder::new(Level::M.code(), Level::M.max_errors());
    let jobs: Vec<(usize, PathBuf)> = files.into_iter().enumerate().collect();
    // Per trial: (image, member index, condition, search, decision per rule).
    type Trial = (usize, usize, usize, usize, Vec<Decision>);
    let trials: Vec<Trial> = par_chunks(&jobs, threads, |chunk| {
        let mut v = Vec::new();
        for (i, f) in chunk {
            let base = image::open(f)
                .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                .to_rgb8();
            for (j, &mm) in members.iter().enumerate() {
                let mut img = base.clone();
                let (w0, h0) = (img.width() as usize, img.height() as usize);
                embed(
                    &key(family(mm)),
                    ids[j][*i],
                    SQUARE_TILE,
                    Level::M,
                    &mut img,
                    w0,
                    h0,
                );
                for (c, cond) in [Cond::None, Cond::Jpeg(75)].iter().enumerate() {
                    let t = cond.apply(&img);
                    let (w, h) = (t.width() as usize, t.height() as usize);
                    let plane = Level::M.pattern().channel.plane(t.as_raw(), 3);
                    let (hs, _) = shape_hyps(
                        &plane,
                        w,
                        h,
                        Level::M,
                        SQUARE_TILE,
                        &mut BTreeMap::new(),
                        None,
                        false,
                    );
                    let plain: Vec<Hyp> = hs
                        .iter()
                        .filter(|x| x.g == 0)
                        .map(|x| Hyp { z: x.z, ..*x })
                        .collect();
                    for (sidx, set) in [&hs, &plain].into_iter().enumerate() {
                        let (mut d, mut orients) = (Detection::empty(), Vec::new());
                        read_hyps(set, mask(family(mm)), &decoder, &mut d, &mut orients);
                        let decisions = rules
                            .iter()
                            .map(|(_, r)| {
                                let mut e = d.clone();
                                e.passing.retain(|x| !r.excludes(mm, x.id));
                                e.decide(0.0)
                            })
                            .collect();
                        v.push((*i, j, c, sidx, decisions));
                    }
                }
            }
        }
        v
    });
    let mut o = String::new();
    let _ = writeln!(o, "# Marked reads under the screening rules\n\n{} images of {}, members {:?}, conditions none and JPEG 75, level `M`, 8 × 8; {skipped} IDs of the streams skipped as excluded. Right / unknown / wrong / not detected; lost: read without the rule, not with it.\n", jobs.len(), dir.display(), members);
    let _ = writeln!(o, "| Member | Search | Rule | Trials | Right | Unknown | Wrong | Not detected | Lost | Changed |\n|---|---|---|---|---|---|---|---|---|---|");
    for (j, &mm) in members.iter().enumerate() {
        for (sidx, sname) in ["8 orientations", "as embedded"].iter().enumerate() {
            let ts: Vec<&Trial> = trials.iter().filter(|t| t.1 == j && t.3 == sidx).collect();
            for (r, (rname, _)) in rules.iter().enumerate() {
                let right = |t: &Trial, r: usize| t.4[r] == Decision::Detected(ids[j][t.0]);
                let count = |f: &dyn Fn(&Trial) -> bool| ts.iter().filter(|t| f(t)).count();
                let _ = writeln!(
                    o,
                    "| {mm} | {sname} | {rname} | {} | {} | {} | {} | {} | {} | {} |",
                    ts.len(),
                    count(&|t| right(t, r)),
                    count(&|t| t.4[r] == Decision::Unknown),
                    count(&|t| matches!(t.4[r], Decision::Detected(x) if x != ids[j][t.0])),
                    count(&|t| t.4[r] == Decision::NotDetected),
                    count(&|t| right(t, 0) && !right(t, r)),
                    count(&|t| t.4[r] != t.4[0])
                );
            }
        }
    }
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

// ---------------------------------------------------------------------------------------
// The number of formats: exact counts over the whole family

/// Shapes of `formats`: the set {8 × 8, 4 × 16, 2 × 32} and the transposes of its rectangles.
const COUNT_SHAPES: [Shape; 5] = [sh(8, 8), sh(4, 16), sh(2, 32), sh(16, 4), sh(32, 2)];
/// Configurations of `formats`: a name and the shapes (indices into [`COUNT_SHAPES`]), each
/// with all 256 family members.
const CONFIGS: [(&str, &[usize]); 5] = [
    ("256: 8×8", &[0]),
    ("512: 8×8, 4×16", &[0, 1]),
    ("768: 8×8, 4×16, 2×32", &[0, 1, 2]),
    ("768: 8×8, 4×16, 16×4 (a transposed pair)", &[0, 1, 3]),
    ("1,280: all five", &[0, 1, 2, 3, 4]),
];

/// One map from a reader of shape R to a mark of shape K, prepared to count the accepted IDs
/// for every pair of family members (reader `a`, mark `b`) at once. The accepted IDs are
/// those of [`gf2::aliases`] or [`Unanimous::count`]; both conditions are affine in the two
/// chip masks separately, so each is a lookup of `a`'s part xor `b`'s part.
struct FastMap {
    g: usize,
    dx: usize,
    dy: usize,
    aligned: bool,
    kind: FastKind,
}

// `Perm` is much larger than `Avg`. Boxing it waits until its effect on speed and memory is
// measured.
#[allow(clippy::large_enum_variant)]
enum FastKind {
    /// The read is the permutation `p`. An ID is accepted when `σ ⊕ v(a, b)` is in the span
    /// of the ID's map to the syndrome, for `σ` the syndrome of a correctable pattern and
    /// `v = s(apply(p, p₀ ⊕ g_b)) ⊕ s_lin(g_a)`; with `res` the residual modulo the span
    /// (linear), when `res(σ) = res(v_b) ⊕ res(v_a)`.
    Perm {
        p: Perm,
        span: Span,
        vb: Vec<u32>,
        rb: Vec<u32>,
        ra: Vec<u32>,
        sigs: std::collections::HashMap<u32, Vec<u32>>,
    },
    /// The read averages classes: [`Unanimous`]'s system is consistent exactly when the
    /// parities of its kernel combinations vanish, a linear function `κ` of the right-hand
    /// side, so when `κ_b ⊕ κ_a = κ(σ)`. `kt` counts the correctable `σ` per `κ(σ)`
    /// (`σ = 0` included); `weight` is `2^(32 − rank)`.
    Avg {
        kb: Vec<u128>,
        ka: Vec<u128>,
        kt: std::collections::HashMap<u128, u64>,
        weight: u64,
    },
}

impl FastMap {
    fn new(
        r: Shape,
        k: Shape,
        (g, dx, dy, c): (usize, usize, usize, [u64; 64]),
        a_rows: &[u32; 64],
        cols: &[u32; 64],
        masks: &[u64],
    ) -> FastMap {
        let p0 = packet_coded(0, Code::Parity);
        let va: Vec<u32> = masks.iter().map(|&m| s_lin(m)).collect();
        let aligned = r == k && g == 0 && (dx, dy) == (0, 0);
        let kind = match as_perm(&c) {
            Some(p) => {
                let span = id_span(&p);
                let res = |v: u32| span.reduce(v, 0).0;
                let vb: Vec<u32> = masks.iter().map(|&m| s(apply(&p, p0 ^ m))).collect();
                let rb = vb.iter().map(|&v| res(v)).collect();
                let ra = va.iter().map(|&v| res(v)).collect();
                let mut sigs: std::collections::HashMap<u32, Vec<u32>> =
                    std::collections::HashMap::new();
                for sig in std::iter::once(0).chain(cols.iter().copied()) {
                    sigs.entry(res(sig)).or_default().push(sig);
                }
                FastKind::Perm {
                    p,
                    span,
                    vb,
                    rb,
                    ra,
                    sigs,
                }
            }
            None => {
                let u = Unanimous::new(&c, a_rows);
                let n = u.pairs.len();
                let kappa = |x: u128| {
                    u.system
                        .kernel
                        .iter()
                        .enumerate()
                        .fold(0u128, |acc, (i, &kc)| {
                            acc | (((kc & x).count_ones() % 2) as u128) << i
                        })
                };
                let kb = masks
                    .iter()
                    .map(|&m| {
                        let base = p0 ^ m;
                        let mut rhs = 0u128;
                        for (i, &(j, root)) in u.pairs.iter().enumerate() {
                            rhs |= ((wbit(base, j) ^ wbit(base, root)) as u128) << i;
                        }
                        kappa(rhs | (s(apply(&u.rep, base)) as u128) << n)
                    })
                    .collect();
                let ka = va.iter().map(|&v| kappa((v as u128) << n)).collect();
                let mut kt = std::collections::HashMap::new();
                for sig in std::iter::once(0).chain(cols.iter().copied()) {
                    *kt.entry(kappa((sig as u128) << n)).or_insert(0) += 1;
                }
                FastKind::Avg {
                    kb,
                    ka,
                    kt,
                    weight: 1u64 << (32 - u.system.rank),
                }
            }
        };
        FastMap {
            g,
            dx,
            dy,
            aligned,
            kind,
        }
    }

    /// The IDs of mark member `b` that reader member `a` accepts within radius `t`, counted
    /// as [`gf2::aliases`] (times `2^(32 − rank)`) or [`Unanimous::count`] do.
    fn count(&self, a: usize, b: usize, t: u32) -> u64 {
        match &self.kind {
            FastKind::Perm {
                span, rb, ra, sigs, ..
            } => {
                let target = ra[a] ^ rb[b];
                let n = if t == 0 {
                    u64::from(target == 0)
                } else {
                    sigs.get(&target).map_or(0, |v| v.len() as u64)
                };
                n << (32 - span.rank())
            }
            FastKind::Avg { kb, ka, kt, weight } => {
                let x = kb[b] ^ ka[a];
                let n = if t == 0 {
                    u64::from(x == 0)
                } else {
                    kt.get(&x).copied().unwrap_or(0)
                };
                n * weight
            }
        }
    }

    /// Every ID counted by [`FastMap::count`] for a permutation, if there are at most
    /// `2^16` per accepted syndrome; `None` otherwise or for an averaging map.
    fn ids(&self, a: usize, b: usize, t: u32, va: &[u32]) -> Option<Vec<u32>> {
        let FastKind::Perm {
            span,
            vb,
            rb,
            ra,
            sigs,
            ..
        } = &self.kind
        else {
            return None;
        };
        let target = ra[a] ^ rb[b];
        let empty = Vec::new();
        let list: Vec<u32> = if t == 0 {
            if target == 0 {
                vec![0]
            } else {
                empty
            }
        } else {
            sigs.get(&target).cloned().unwrap_or(empty)
        };
        if list.is_empty() {
            return Some(Vec::new());
        }
        if span.kernel.len() > 16 {
            return None;
        }
        Some(
            list.into_iter()
                .flat_map(|sig| {
                    expand(
                        span,
                        span.solve(sig ^ vb[b] ^ va[a])
                            .expect("an accepted syndrome is in the span"),
                    )
                })
                .collect(),
        )
    }
}

/// The ID that reader chip mask `ga` reads (radius `t`) from the mark word `packet(id) ⊕ gb`
/// through the permutation `p`, if any.
fn read_through(p: &Perm, ga: u64, gb: u64, id: u32, t: u32, cols: &[u32; 64]) -> Option<u32> {
    nearest_packet(apply(p, packet_coded(id, Code::Parity) ^ gb) ^ ga, t, cols)
        .map(|w| (w >> 16) as u32)
}

/// (reader member, ID, turn, dx, dy, ID read).
type Example = (usize, u32, usize, usize, usize, u32);

/// Per mark format: sums of the accepted IDs per reader shape, radius and image group,
/// across formats (`[0]`) and for the format's own reader (`[1]`), with the smallest and
/// largest sum of one reader member; and per configuration, radius and scope (as embedded,
/// all turns) the distinct IDs that some other format's reader accepts.
struct MarkCounts {
    sums: Vec<[[[u64; 3]; 2]; 2]>,
    lo: Vec<[[u64; 3]; 2]>,
    hi: Vec<[[u64; 3]; 2]>,
    distinct: Vec<[[u64; 2]; 2]>,
    /// Accepted IDs that could not be listed (averaging maps or large kernels), across
    /// formats, per configuration, radius and scope: the distinct counts miss at most these.
    unlisted: Vec<[[u64; 2]; 2]>,
    /// One example per reader shape and axis-swapping turn across formats at `t = 1`:
    /// (reader member, ID, turn, dx, dy, ID read).
    examples: Vec<Vec<Example>>,
}

/// `formats`: the certain collisions of every configuration of [`CONFIGS`], exact over all
/// 2³² IDs and all 256 members of every shape. Writes OUT/summary.md and OUT/examples.tsv.
fn formats(out: &Path, threads: usize) {
    let started = Instant::now();
    std::fs::create_dir_all(out).unwrap();
    let cols = columns();
    let a_rows = id_rows();
    let masks: Vec<u64> = (0..FP_MEMBERS).map(|m| mask(family(m))).collect();
    let va: Vec<u32> = masks.iter().map(|&m| s_lin(m)).collect();
    let ns = COUNT_SHAPES.len();
    // per mark shape: per member b
    let mut all: Vec<Vec<MarkCounts>> = Vec::new();
    for &k in &COUNT_SHAPES {
        let prepared: Vec<Vec<FastMap>> = COUNT_SHAPES
            .iter()
            .map(|&r| {
                maps(r, k)
                    .into_iter()
                    .map(|m| FastMap::new(r, k, m, &a_rows, &cols, &masks))
                    .collect()
            })
            .collect();
        let bs: Vec<usize> = (0..FP_MEMBERS).collect();
        let res = par_chunks(&bs, threads, |chunk| {
            chunk
                .iter()
                .map(|&b| {
                    let mut mc = MarkCounts {
                        sums: vec![[[[0; 3]; 2]; 2]; ns],
                        lo: vec![[[u64::MAX; 3]; 2]; ns],
                        hi: vec![[[0; 3]; 2]; ns],
                        distinct: vec![[[0; 2]; 2]; CONFIGS.len()],
                        unlisted: vec![[[0; 2]; 2]; CONFIGS.len()],
                        examples: vec![Vec::new(); ns],
                    };
                    // Listed IDs across formats: (ID, reader shape, group), per radius.
                    let mut hits: [Vec<(u32, u8, u8)>; 2] = [Vec::new(), Vec::new()];
                    let mut unl = [[[0u64; 3]; 2]; 5];
                    for (ri, ms) in prepared.iter().enumerate() {
                        let r = COUNT_SHAPES[ri];
                        for a in 0..FP_MEMBERS {
                            let own = a == b && r == k;
                            let mut per = [[0u64; 3]; 2];
                            for m in ms {
                                if own && m.aligned {
                                    continue;
                                }
                                let gr = group(m.g);
                                for t in 0..2u32 {
                                    let mut n = m.count(a, b, t);
                                    if n == 0 {
                                        continue;
                                    }
                                    if own {
                                        if let FastKind::Perm { p, .. } = &m.kind {
                                            n -= own_reads(p, masks[a], t, &a_rows);
                                        }
                                        mc.sums[ri][1][t as usize][gr] += n;
                                        continue;
                                    }
                                    per[t as usize][gr] += n;
                                    match m.ids(a, b, t, &va) {
                                        Some(ids) => {
                                            if let (1, 2, FastKind::Perm { p, .. }) =
                                                (t, gr, &m.kind)
                                            {
                                                if mc.examples[ri].iter().all(|e| e.2 != m.g) {
                                                    let id = ids[0];
                                                    let read = read_through(
                                                        p, masks[a], masks[b], id, 1, &cols,
                                                    )
                                                    .expect("an accepted ID is read");
                                                    mc.examples[ri]
                                                        .push((a, id, m.g, m.dx, m.dy, read));
                                                }
                                            }
                                            hits[t as usize].extend(
                                                ids.into_iter().map(|id| (id, ri as u8, gr as u8)),
                                            );
                                        }
                                        None => unl[ri][t as usize][gr] += n,
                                    }
                                }
                            }
                            if !own {
                                // The same (t, gr) cell of several nested arrays.
                                #[allow(clippy::needless_range_loop)]
                                for t in 0..2 {
                                    for gr in 0..3 {
                                        mc.sums[ri][0][t][gr] += per[t][gr];
                                        mc.lo[ri][t][gr] = mc.lo[ri][t][gr].min(per[t][gr]);
                                        mc.hi[ri][t][gr] = mc.hi[ri][t][gr].max(per[t][gr]);
                                    }
                                }
                            }
                        }
                    }
                    let ki = COUNT_SHAPES.iter().position(|&x| x == k).unwrap();
                    for (ci, (_, shapes)) in CONFIGS.iter().enumerate() {
                        if !shapes.contains(&ki) {
                            continue;
                        }
                        for t in 0..2 {
                            for scope in 0..2 {
                                let mut v: Vec<u32> = hits[t]
                                    .iter()
                                    .filter(|h| {
                                        shapes.contains(&(h.1 as usize)) && (scope == 1 || h.2 == 0)
                                    })
                                    .map(|h| h.0)
                                    .collect();
                                v.sort_unstable();
                                v.dedup();
                                mc.distinct[ci][t][scope] = v.len() as u64;
                                mc.unlisted[ci][t][scope] = shapes
                                    .iter()
                                    .map(|&ri| {
                                        if scope == 0 {
                                            unl[ri][t][0]
                                        } else {
                                            unl[ri][t].iter().sum()
                                        }
                                    })
                                    .sum();
                            }
                        }
                    }
                    mc
                })
                .collect()
        });
        eprintln!(
            "mark {} done at {:.0} s",
            k.name(),
            started.elapsed().as_secs_f64()
        );
        all.push(res);
    }
    let mut o = String::new();
    let _ = writeln!(o, "# The number of formats: certain collisions, exact over all 2³² IDs\n\nShapes {}; all {FP_MEMBERS} family members of each; 512 maps per pair of shapes (8 turns and mirrors × 64 phases). An ID of a mark format counts for a reader format when the reader accepts it on every image through a map (a permutation of the tile, or an average whose classes are unanimous). Across formats: (R, a) ≠ (K, b). Own: the format's own reader (R = K, a = b) at a map other than the aligned tile, without the IDs it reads right.\n", COUNT_SHAPES.map(|s| s.name()).join(", "));
    let _ = writeln!(o, "## Per ordered pair of shapes: accepted IDs summed over all pairs of members (smallest–largest of one pair across formats)\n\n| Reader R | Mark K | t | {} | Own: {} |\n|---|---|---|---|---|---|---|---|---|", GROUPS.join(" | "), GROUPS.join(" | "));
    for (ki, &k) in COUNT_SHAPES.iter().enumerate() {
        for (ri, &r) in COUNT_SHAPES.iter().enumerate() {
            for t in 0..2 {
                let cells: Vec<String> = (0..3)
                    .map(|gr| {
                        let sum: u64 = all[ki].iter().map(|mc| mc.sums[ri][0][t][gr]).sum();
                        let lo = all[ki].iter().map(|mc| mc.lo[ri][t][gr]).min().unwrap();
                        let hi = all[ki].iter().map(|mc| mc.hi[ri][t][gr]).max().unwrap();
                        format!("{sum} ({lo}–{hi})")
                    })
                    .collect();
                let own: Vec<String> = (0..3)
                    .map(|gr| {
                        all[ki]
                            .iter()
                            .map(|mc| mc.sums[ri][1][t][gr])
                            .sum::<u64>()
                            .to_string()
                    })
                    .collect();
                let _ = writeln!(
                    o,
                    "| {} | {} | {t} | {} | {} |",
                    r.name(),
                    k.name(),
                    cells.join(" | "),
                    own.join(" | ")
                );
            }
        }
    }
    let _ = writeln!(o, "\n## Per configuration\n\nIncidences: (reader format, mark format, ID, map) across formats. Distinct: (mark format, ID) pairs that some other format's reader of the configuration accepts on every image; per format: their mean over the formats, and as a fraction of 2³². As embedded: the 64 phases of an image as embedded (searched by every level); all turns: also images turned or mirrored (or a reader that searches orientations). Own: the formats' own readers reading another ID of the same format. Unlisted: accepted IDs that were counted but not listed (they can only add to the distinct count; 0 means it is exact).\n\n| Configuration | Formats | t | Scope | Incidences across formats | Distinct (format, ID) | Per format | Fraction of the IDs | Own incidences | Unlisted |\n|---|---|---|---|---|---|---|---|---|---|");
    for (ci, (name, shapes)) in CONFIGS.iter().enumerate() {
        let f = shapes.len() * FP_MEMBERS;
        for t in 0..2 {
            for scope in 0..2 {
                let groups: &[usize] = if scope == 0 { &[0] } else { &[0, 1, 2] };
                let (mut inc, mut own, mut dist, mut unl) = (0u64, 0u64, 0u64, 0u64);
                for &ki in shapes.iter() {
                    for mc in &all[ki] {
                        for &ri in shapes.iter() {
                            inc += groups.iter().map(|&gr| mc.sums[ri][0][t][gr]).sum::<u64>();
                            own += groups.iter().map(|&gr| mc.sums[ri][1][t][gr]).sum::<u64>();
                        }
                        dist += mc.distinct[ci][t][scope];
                        unl += mc.unlisted[ci][t][scope];
                    }
                }
                let per = dist as f64 / f as f64;
                let _ = writeln!(o, "| {name} | {f} | {t} | {} | {inc} | {dist} | {per:.1} | {:.2e} | {own} | {unl} |", if scope == 0 { "as embedded" } else { "all turns" }, per / 4_294_967_296.0);
            }
        }
    }
    let mut ex =
        String::from("reader\treader_member\tmark\tmark_member\tid\tturn\tdx\tdy\tread_id\n");
    for (ki, &k) in COUNT_SHAPES.iter().enumerate() {
        for (b, mc) in all[ki].iter().enumerate() {
            for (ri, v) in mc.examples.iter().enumerate() {
                for &(a, id, g, dx, dy, read) in v {
                    let _ = writeln!(
                        ex,
                        "{}x{}\t{a}\t{}x{}\t{b}\t{id}\t{g}\t{dx}\t{dy}\t{read}",
                        COUNT_SHAPES[ri].w, COUNT_SHAPES[ri].h, k.w, k.h
                    );
                }
            }
        }
    }
    std::fs::write(out.join("examples.tsv"), ex).unwrap();
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// The shapes of the 768 set, embedded and read in `cross`.
const SET_SHAPES: [Shape; 3] = [sh(8, 8), sh(4, 16), sh(2, 32)];

/// The reads of one reader shape by all 256 members on one image, condition and mark.
struct CrossRow {
    /// Mark: shape index into [`SET_SHAPES`], member and ID; `None` for the unmarked image.
    mark: Option<(usize, usize, u32)>,
    reader: usize,
    decodable: usize,
    /// Fair-coin passes per member.
    fair: f64,
    /// Members with a pass other than the mark's own format reading its ID.
    events: usize,
    /// The mark's own format's decision, if it reads in this row.
    own: Option<Decision>,
    /// Every pass of an event: (member, ID).
    passes: Vec<(usize, u32)>,
}

/// `cross`: statistical misreads at level `M` (search over 8 orientations). Every PNG of DIR,
/// under none and JPEG 75, unmarked and with one mark of each shape of [`SET_SHAPES`]
/// (member and ID from a fixed stream), read by every member of every shape of the set.
fn cross(dir: &Path, out: &Path, threads: usize) {
    let started = Instant::now();
    std::fs::create_dir_all(out).unwrap();
    let level = Level::M;
    let decoder = Decoder::new(level.code(), level.max_errors());
    let files = png_list(dir);
    // Marks: per image and shape, a member and an ID, from a stream that no other run uses.
    let mut x = ID_SEED ^ 0x00c0_55ed;
    type Job = (usize, PathBuf, Vec<(usize, u32)>);
    let jobs: Vec<Job> = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                i,
                f.clone(),
                SET_SHAPES
                    .iter()
                    .map(|_| {
                        (
                            (xorshift(&mut x) % FP_MEMBERS as u32) as usize,
                            xorshift(&mut x),
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    let members: Vec<usize> = (0..FP_MEMBERS).collect();
    let conds = [Cond::None, Cond::Jpeg(75)];
    // Per row: (image, condition index, row).
    let rows: Vec<(usize, usize, CrossRow)> = par_chunks(&jobs, threads, |chunk| {
        let mut v = Vec::new();
        for (i, f, marks) in chunk {
            let img = image::open(f)
                .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                .to_rgb8();
            let (w0, h0) = (img.width() as usize, img.height() as usize);
            for mark in std::iter::once(None).chain(
                marks
                    .iter()
                    .enumerate()
                    .map(|(k, &(b, id))| Some((k, b, id))),
            ) {
                let mut marked = img.clone();
                if let Some((k, b, id)) = mark {
                    embed(
                        &key(family(b)),
                        id,
                        SET_SHAPES[k],
                        level,
                        &mut marked,
                        w0,
                        h0,
                    );
                }
                for (c, cond) in conds.iter().enumerate() {
                    let t = cond.apply(&marked);
                    let (w, h) = (t.width() as usize, t.height() as usize);
                    let plane = level.pattern().channel.plane(t.as_raw(), 3);
                    let mut cache = BTreeMap::new();
                    for (ri, &r) in SET_SHAPES.iter().enumerate() {
                        let (hs, _) = shape_hyps(&plane, w, h, level, r, &mut cache, None, false);
                        let (fair, _, _, _, passes) =
                            read_members(&hs, r, &members, level, &decoder);
                        let own_member = mark.filter(|m| m.0 == ri).map(|m| (m.1, m.2));
                        let passes: Vec<(usize, u32)> = passes
                            .iter()
                            .map(|p| (p.member, p.id))
                            .filter(|&(m, id)| own_member != Some((m, id)))
                            .collect();
                        let mut ev: Vec<usize> = passes.iter().map(|p| p.0).collect();
                        ev.dedup();
                        let own = own_member.map(|(b, _)| {
                            let (mut d, mut o) = (Detection::empty(), Vec::new());
                            read_hyps(&hs, mask(family(b)), &decoder, &mut d, &mut o);
                            d.decide(0.0)
                        });
                        v.push((
                            *i,
                            c,
                            CrossRow {
                                mark,
                                reader: ri,
                                decodable: hs.len(),
                                fair,
                                events: ev.len(),
                                own,
                                passes,
                            },
                        ));
                    }
                }
            }
            eprintln!("image {i} done at {:.0} s", started.elapsed().as_secs_f64());
        }
        v
    });
    let mut lines = String::new();
    for (i, c, r) in &rows {
        let _ = writeln!(
            lines,
            "{{\"image\":{i},\"cond\":\"{}\",\"mark\":{},\"reader\":\"{}\",\"decodable\":{},\"fair_coin\":{:e},\"events\":{},\"own\":{},\"passes\":[{}]}}",
            conds[*c].name(),
            r.mark.map_or("null".into(), |(k, b, id)| format!("{{\"shape\":\"{}\",\"member\":{b},\"id\":{id}}}", SET_SHAPES[k].name())),
            SET_SHAPES[r.reader].name(),
            r.decodable,
            r.fair,
            r.events,
            r.own.map_or("null".into(), |d| format!("{{\"result\":{}}}", decision_json(d))),
            r.passes.iter().map(|(mm, id)| format!("[{mm},{id}]")).collect::<Vec<_>>().join(",")
        );
    }
    std::fs::write(out.join("reads.jsonl"), lines).unwrap();
    let m = FP_MEMBERS as f64;
    // Reads and expectation of rows: every member but the mark's own format.
    let tally = |rs: &[&CrossRow]| -> (usize, f64, usize) {
        let reads = rs.len() * FP_MEMBERS - rs.iter().filter(|r| r.own.is_some()).count();
        let fair = rs
            .iter()
            .map(|r| r.fair * if r.own.is_some() { m - 1.0 } else { m })
            .sum();
        (reads, fair, rs.iter().map(|r| r.events).sum())
    };
    let mut o = String::new();
    let _ = writeln!(o, "# The number of formats: statistical misreads\n\nLevel M, search over 8 orientations, {} images of {}, conditions none and JPEG 75. A read is one member, image, condition, mark and reader shape. Event: a read with a passing hypothesis, except the mark's own format passing its ID. Expectation: the reads' fair-coin passes (union bound).\n", files.len(), dir.display());
    let _ = writeln!(o, "## Per mark and reader shape\n\n| Mark | Reader | Reads | Hypotheses per read, mean | Fair-coin expectation | Events | P(≥ events) |\n|---|---|---|---|---|---|---|");
    for k in std::iter::once(None).chain((0..SET_SHAPES.len()).map(Some)) {
        for (ri, reader) in SET_SHAPES.iter().enumerate() {
            let rs: Vec<&CrossRow> = rows
                .iter()
                .map(|x| &x.2)
                .filter(|r| r.mark.map(|mk| mk.0) == k && r.reader == ri)
                .collect();
            let (reads, fair, events) = tally(&rs);
            let hyp = rs.iter().map(|r| r.decodable as f64).sum::<f64>() / rs.len().max(1) as f64;
            let _ = writeln!(
                o,
                "| {} | {} | {reads} | {hyp:.0} | {fair:.2} | {events} | {:.3} |",
                k.map_or("none".into(), |k| SET_SHAPES[k].name()),
                reader.name(),
                poisson_at_least(events, fair)
            );
        }
    }
    let _ = writeln!(o, "\n## Per configuration\n\nReads whose reader shape (and, for marked images, mark shape) is in the configuration.\n\n| Configuration | Images | Reads | Fair-coin expectation | Events | P(≥ events) |\n|---|---|---|---|---|---|");
    for (name, shapes) in &CONFIGS[..3] {
        for marked in [false, true] {
            let rs: Vec<&CrossRow> = rows
                .iter()
                .map(|x| &x.2)
                .filter(|r| {
                    shapes.contains(&r.reader)
                        && r.mark
                            .map_or(!marked, |mk| marked && shapes.contains(&mk.0))
                })
                .collect();
            let (reads, fair, events) = tally(&rs);
            let _ = writeln!(
                o,
                "| {name} | {} | {reads} | {fair:.2} | {events} | {:.4} |",
                if marked { "marked" } else { "unmarked" },
                poisson_at_least(events, fair)
            );
        }
    }
    let _ = writeln!(o, "\n## The mark's own format\n\n| Mark | Reads | Right | Wrong | Unknown | Not detected |\n|---|---|---|---|---|---|");
    for (k, mark) in SET_SHAPES.iter().enumerate() {
        let ds: Vec<(Decision, u32)> = rows
            .iter()
            .filter_map(|x| match (x.2.own, x.2.mark) {
                (Some(d), Some((mk, _, id))) if mk == k => Some((d, id)),
                _ => None,
            })
            .collect();
        let right = ds
            .iter()
            .filter(|(d, id)| *d == Decision::Detected(*id))
            .count();
        let wrong = ds
            .iter()
            .filter(|(d, id)| matches!(d, Decision::Detected(x) if x != id))
            .count();
        let unk = ds.iter().filter(|(d, _)| *d == Decision::Unknown).count();
        let _ = writeln!(
            o,
            "| {} | {} | {right} | {wrong} | {unk} | {} |",
            mark.name(),
            ds.len(),
            ds.len() - right - wrong - unk
        );
    }
    let _ = writeln!(o, "\n## Every pass of an event\n\n| Image | Condition | Mark | Reader | Member | ID |\n|---|---|---|---|---|---|");
    for (i, c, r) in &rows {
        for &(mm, id) in &r.passes {
            let _ = writeln!(
                o,
                "| {} | {} | {} | {} | {mm} | {id:#010x} |",
                files[*i].file_stem().unwrap().to_string_lossy(),
                conds[*c].name(),
                r.mark.map_or("none".into(), |(k, b, _)| format!(
                    "{} member {b}",
                    SET_SHAPES[k].name()
                )),
                SET_SHAPES[r.reader].name()
            );
        }
    }
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

/// The image turned by `g` (4 to 7, the turns that swap the axes, in the convention of
/// [`turn`]: a pixel of the result is the pixel `turn(g, ·)` of `img`, up to a translation).
fn swap_turn(img: &RgbImage, g: usize) -> RgbImage {
    match g {
        4 => imageops::flip_horizontal(&imageops::rotate90(img)),
        5 => imageops::rotate270(img),
        6 => imageops::rotate90(img),
        _ => imageops::flip_vertical(&imageops::rotate90(img)),
    }
}

/// `turned`: IDs that `formats` lists as read alike under an axis-swapping turn, on images.
/// For each (reader, mark) of PAIRS (comma-separated `RxS:KxL`), PER lines of EXAMPLES with
/// different mark members, taking the four turns in turn: the mark is embedded at `M` in every PNG of DIR,
/// turned by each of the four axis-swapping turns, and read by the reader's member with the
/// search as embedded (level `M` as it is).
fn turned_reads(dir: &Path, out: &Path, examples: &str, pairs: &str, per: usize, threads: usize) {
    let started = Instant::now();
    std::fs::create_dir_all(out).unwrap();
    let level = Level::M;
    let chip = level.pattern().chip;
    let decoder = Decoder::new(level.code(), level.max_errors());
    let wanted: Vec<(Shape, Shape)> = pairs
        .split(',')
        .map(|p| {
            let (r, k) = p.split_once(':').expect("PAIRS: READER:MARK");
            (parse_shape(r), parse_shape(k))
        })
        .collect();
    // (reader, a, mark, b, id, turn, read id)
    type Triple = (Shape, usize, Shape, usize, u32, usize, u32);
    let mut triples: Vec<Triple> = Vec::new();
    for line in std::fs::read_to_string(examples)
        .unwrap_or_else(|e| panic!("{examples}: {e}"))
        .lines()
        .skip(1)
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (r, k) = (parse_shape(f[0]), parse_shape(f[2]));
        let (b, g): (usize, usize) = (f[3].parse().unwrap(), f[5].parse().unwrap());
        // Different mark members, the turns in turn.
        let n = triples.iter().filter(|t| (t.0, t.2) == (r, k)).count();
        if !wanted.contains(&(r, k))
            || n >= per
            || g != 4 + n % 4
            || triples.iter().any(|t| (t.0, t.2, t.3) == (r, k, b))
        {
            continue;
        }
        triples.push((
            r,
            f[1].parse().unwrap(),
            k,
            b,
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
            f[8].parse().unwrap(),
        ));
    }
    let files = png_list(dir);
    let read_plain = |img: &RgbImage, shape: Shape, member: usize| -> Decision {
        let (w, h) = (img.width() as usize, img.height() as usize);
        let plane = level.pattern().channel.plane(img.as_raw(), 3);
        let sums = phase_sums(
            &wiener(&plane, w, h, chip, shape, Window::Square),
            w,
            h,
            chip,
            shape,
        );
        let mut d = Detection::empty();
        read(
            &sums,
            &key(family(member)),
            &orientation(0, shape),
            0,
            &decoder,
            &mut d,
            &mut Vec::new(),
        );
        d.decide(0.0)
    };
    let jobs: Vec<(usize, PathBuf)> = files.iter().cloned().enumerate().collect();
    // Per (triple, image): the own reader on the image as embedded, then per turn 4..8.
    let res: Vec<(usize, Decision, [Decision; 4])> = par_chunks(&jobs, threads, |chunk| {
        let mut v = Vec::new();
        for (_, f) in chunk {
            let img = image::open(f)
                .unwrap_or_else(|e| panic!("{}: {e}", f.display()))
                .to_rgb8();
            let (w, h) = (img.width() as usize, img.height() as usize);
            for (ti, &(r, a, k, b, id, _, _)) in triples.iter().enumerate() {
                let mut marked = img.clone();
                embed(&key(family(b)), id, k, level, &mut marked, w, h);
                let own = read_plain(&marked, k, b);
                let turns = core::array::from_fn(|j| read_plain(&swap_turn(&marked, 4 + j), r, a));
                v.push((ti, own, turns));
            }
        }
        v
    });
    let mut o = String::new();
    let _ = writeln!(o, "# IDs read alike under a quarter turn, on images\n\nLevel M, search as embedded (1,024 hypotheses), {} images of {}. Per triple: the mark (shape K, member b, ID) embedded; its own reader on the image as embedded; the reader (shape R, member a) on the image under each axis-swapping turn g (the convention of `algebra`). Cells: reads of the predicted ID / other detections / unknown.\n", files.len(), dir.display());
    let _ = writeln!(o, "| Reader R | a | Mark K | b | ID | Predicted turn | Predicted ID | Own reader, right | g = 4 | g = 5 | g = 6 | g = 7 |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut totals: BTreeMap<(Shape, Shape), [usize; 5]> = BTreeMap::new();
    for (ti, &(r, a, k, b, id, g, read_id)) in triples.iter().enumerate() {
        let rs: Vec<_> = res.iter().filter(|x| x.0 == ti).collect();
        let own = rs.iter().filter(|x| x.1 == Decision::Detected(id)).count();
        let e = totals.entry((r, k)).or_default();
        e[4] += own;
        let cells: Vec<String> = (0..4)
            .map(|j| {
                let hit = rs
                    .iter()
                    .filter(|x| x.2[j] == Decision::Detected(read_id))
                    .count();
                let other = rs
                    .iter()
                    .filter(|x| matches!(x.2[j], Decision::Detected(y) if y != read_id))
                    .count();
                let unk = rs.iter().filter(|x| x.2[j] == Decision::Unknown).count();
                if 4 + j == g {
                    e[0] += hit;
                    e[1] += rs.len();
                } else {
                    e[2] += hit + other + unk;
                    e[3] += rs.len();
                }
                format!("{hit} / {other} / {unk}")
            })
            .collect();
        let _ = writeln!(
            o,
            "| {} | {a} | {} | {b} | {id:#010x} | {g} | {read_id:#010x} | {own} of {} | {} |",
            r.name(),
            k.name(),
            rs.len(),
            cells.join(" | ")
        );
    }
    let _ = writeln!(o, "\n| Reader R | Mark K | Predicted ID read under the predicted turn | Own reader, right (as embedded) | Any detection or unknown under the other turns |\n|---|---|---|---|---|");
    for ((r, k), e) in &totals {
        let _ = writeln!(
            o,
            "| {} | {} | {} of {} | {} of {} | {} of {} |",
            r.name(),
            k.name(),
            e[0],
            e[1],
            e[4],
            e[1],
            e[2],
            e[3]
        );
    }
    std::fs::write(out.join("summary.md"), &o).unwrap();
    print!("{o}");
    eprintln!("total {:.0} s", started.elapsed().as_secs_f64());
}

fn parse_level(s: &str) -> Level {
    match s {
        "L" => Level::L,
        "M" => Level::M,
        "H" => Level::H,
        other => panic!("LEVEL {other}: expected L, M or H"),
    }
}

fn parse_shape(s: &str) -> Shape {
    let (w, h) = s
        .split_once('x')
        .unwrap_or_else(|| panic!("SHAPE {s}: expected WxH"));
    let s = sh(w.parse().expect("a width"), h.parse().expect("a height"));
    assert_eq!(s.w * s.h, 64, "a shape has 64 positions");
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    match args.first().map(String::as_str) {
        Some("algebra") => {
            let sample = args
                .get(1)
                .map_or(1000, |s| s.parse().expect("SAMPLE: a count"));
            let threads = args
                .get(2)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            algebra(sample, threads);
        }
        Some("images") if args.len() >= 3 => {
            let ids = args.get(3).map_or(2, |s| s.parse().expect("IDS: a count"));
            let threads = args
                .get(4)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            let window = match args.get(5).map(String::as_str) {
                None | Some("tiles") => Window::Tiles,
                Some("square") => Window::Square,
                Some(other) => panic!("WINDOW {other}: expected tiles or square"),
            };
            let focus: Option<Vec<Shape>> =
                args.get(6).map(|s| s.split(',').map(parse_shape).collect());
            images(
                Path::new(&args[1]),
                Path::new(&args[2]),
                ids,
                threads,
                window,
                focus.as_deref(),
            );
        }
        Some("sync") if args.len() >= 3 => {
            let ids = args.get(3).map_or(2, |s| s.parse().expect("IDS: a count"));
            let threads = args
                .get(4)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            let frame = match args.get(5).map(String::as_str) {
                None | Some("stretch") => false,
                Some("frame") => true,
                Some(other) => panic!("MAPS {other}: expected stretch or frame"),
            };
            let focus: Option<Vec<Shape>> =
                args.get(6).map(|s| s.split(',').map(parse_shape).collect());
            sync_images(
                Path::new(&args[1]),
                Path::new(&args[2]),
                ids,
                threads,
                frame,
                focus.as_deref(),
            );
        }
        Some("rect") if args.len() >= 3 => {
            let ids = args.get(3).map_or(2, |s| s.parse().expect("IDS: a count"));
            let threads = args
                .get(4)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            let shapes: Vec<Shape> = args
                .get(5)
                .map_or(vec![sh(8, 8), sh(4, 16), sh(2, 32)], |s| {
                    s.split(',').map(parse_shape).collect()
                });
            rect(
                Path::new(&args[1]),
                Path::new(&args[2]),
                ids,
                threads,
                &shapes,
            );
        }
        Some("rect-summary") if args.len() >= 2 => {
            let shapes: Vec<Shape> = args
                .get(2)
                .map_or(vec![sh(8, 8), sh(4, 16), sh(2, 32)], |s| {
                    s.split(',').map(parse_shape).collect()
                });
            let out = Path::new(&args[1]);
            let reads = rect_load(out);
            let images = reads.iter().map(|r| r.image).max().map_or(0, |m| m + 1);
            let ids = reads
                .iter()
                .filter(|r| r.image == 0 && r.id.is_some())
                .map(|r| r.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let o = rect_summary(&reads, images, ids, &shapes);
            std::fs::write(out.join("summary.md"), &o).unwrap();
            print!("{o}");
        }
        Some("fp") if args.len() >= 4 => {
            let threads = args
                .get(4)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            let shapes: Vec<Shape> = args.get(5).map_or(IMAGE_SHAPES.to_vec(), |s| {
                s.split(',').map(parse_shape).collect()
            });
            fp(
                Path::new(&args[1]),
                Path::new(&args[2]),
                parse_level(&args[3]),
                threads,
                &shapes,
            );
        }
        Some("explain") if args.len() >= 8 => explain(&args[1..]),
        Some("words") if args.len() >= 4 => words(
            Path::new(&args[1]),
            args[2].parse().expect("THREADS: a count"),
            &args[3..],
        ),
        Some("keys") if args.len() >= 6 => {
            let list = |s: &String| -> Vec<String> {
                if s == "-" {
                    Vec::new()
                } else {
                    s.split(',').map(String::from).collect()
                }
            };
            let threads = args
                .get(6)
                .map_or(cores, |s| s.parse().expect("THREADS: a count"));
            keys(
                Path::new(&args[1]),
                &args[2],
                &args[3],
                &list(&args[4]),
                &list(&args[5]),
                threads,
            );
        }
        Some("marked") if args.len() >= 6 => {
            let members: Vec<usize> = args[4]
                .split(',')
                .map(|s| s.parse().expect("MEMBERS: numbers"))
                .collect();
            marked(
                Path::new(&args[1]),
                Path::new(&args[2]),
                &args[3],
                &members,
                args[5].parse().expect("THREADS: a count"),
            );
        }
        Some("formats") if args.len() >= 2 => formats(
            Path::new(&args[1]),
            args.get(2)
                .map_or(cores, |s| s.parse().expect("THREADS: a count")),
        ),
        Some("cross") if args.len() >= 3 => cross(
            Path::new(&args[1]),
            Path::new(&args[2]),
            args.get(3)
                .map_or(cores, |s| s.parse().expect("THREADS: a count")),
        ),
        Some("turned") if args.len() >= 7 => turned_reads(
            Path::new(&args[1]),
            Path::new(&args[2]),
            &args[3],
            &args[4],
            args[5].parse().expect("PER: a count"),
            args[6].parse().expect("THREADS: a count"),
        ),
        _ => {
            eprintln!("usage: rakkan-tiles algebra [SAMPLE] [THREADS] | rakkan-tiles images DIR OUT [IDS] [THREADS] [tiles|square] [SHAPES] | rakkan-tiles sync DIR OUT [IDS] [THREADS] [stretch|frame] [SHAPES] | rakkan-tiles rect DIR OUT [IDS] [THREADS] [SHAPES] | rakkan-tiles rect-summary OUT [SHAPES] | rakkan-tiles fp DIR OUT LEVEL [THREADS] [SHAPES] | rakkan-tiles explain FILE LEVEL MARK ID COND READER SEED [frame] | rakkan-tiles words OUT THREADS DIR... | rakkan-tiles keys OUT HALF_WORDS ALL_WORDS TUNE_FP EVAL_FP [THREADS] | rakkan-tiles marked DIR OUT EXCLUDED MEMBERS THREADS | rakkan-tiles formats OUT [THREADS] | rakkan-tiles cross DIR OUT [THREADS] | rakkan-tiles turned DIR OUT EXAMPLES PAIRS PER THREADS");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rakkan_detect::{internals::detect_coded, LevelDetector};
    use rakkan_embed::embed_level;

    /// The hand-written `xorshift` of this binary is the generated `xorshift32_step`, bit for
    /// bit: the first output from 1 (270369, worked out by hand), every state with one bit set
    /// or clear and the extremes, and 2^20 consecutive states of a seeded stream.
    #[test]
    fn xorshift_is_the_generated_step() {
        use rakkan_kernels::random::xorshift32::xorshift32_step;
        let mut x = 1;
        assert_eq!((xorshift(&mut x), x), (270_369, 270_369));
        let mut states = vec![0, 0x7FFF_FFFF, 0xFFFF_FFFE, u32::MAX];
        states.extend((0..32).flat_map(|i| [1u32 << i, !(1u32 << i)]));
        for s in states {
            let mut x = s;
            assert_eq!(xorshift(&mut x), xorshift32_step(s), "state {s:#010x}");
            assert_eq!(x, xorshift32_step(s), "state {s:#010x}");
        }
        let (mut x, mut y) = (0x2026_1217u32, 0x2026_1217u32);
        for i in 0..1 << 20 {
            y = xorshift32_step(y);
            assert_eq!(xorshift(&mut x), y, "step {i}");
        }
    }

    /// SplitMix64 noise around mid-grey (independent of the code under test).
    fn noisy(state: &mut u64, w: usize, h: usize, spread: u64) -> Vec<u8> {
        (0..w * h * 3)
            .map(|_| {
                *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = *state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                (128 - spread / 2 + (z ^ (z >> 31)) % spread) as u8
            })
            .collect()
    }

    /// At 8 × 8 the embedding, the prefilter and the search of this file are those of the
    /// library, bit for bit, at levels `L` and `M`.
    #[test]
    fn the_square_shape_is_the_library() {
        let mut state = 7u64;
        let (w, h) = (100, 76);
        for level in [Level::L, Level::M] {
            let k = key(family(1));
            let base = noisy(&mut state, w, h, 9);
            let (mut a, mut b) = (base.clone(), base.clone());
            embed_level(&k, 0x1234_5678, level, &mut a, w, h, 3);
            embed(&k, 0x1234_5678, SQUARE, level, &mut b, w, h);
            assert_eq!(a, b);
            let chip = level.pattern().chip;
            let plane = level.pattern().channel.plane(&a, 3);
            assert_eq!(
                wiener(&plane, w, h, chip, SQUARE, Window::Tiles),
                prefilter(&plane, w, h, chip, Prefilter::Wiener)
            );
            let decoder = Decoder::new(level.code(), level.max_errors());
            let want = detect_coded(&k, &plane, w, h, chip, Prefilter::Wiener, &decoder);
            let mut got = Detection::empty();
            let sums = phase_sums(
                &wiener(&plane, w, h, chip, SQUARE, Window::Tiles),
                w,
                h,
                chip,
                SQUARE,
            );
            read(
                &sums,
                &k,
                &orientation(0, SQUARE),
                0,
                &decoder,
                &mut got,
                &mut Vec::new(),
            );
            assert_eq!(got, want);
            assert_eq!(got, LevelDetector::new(level).detect(&k, &a, w, h, 3));
            assert!(!got.passing.is_empty());
        }
    }

    const SQUARE: Shape = sh(8, 8);

    /// The smoothness in a tile of any shape is the library's for 8 × 8, and is 64 + the
    /// vertical agreements for 1 × 64.
    #[test]
    fn smoothness_in_a_shape() {
        let mut x = 0x1234_5678_9abc_def0u64;
        for _ in 0..1000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            assert_eq!(
                smoothness_in(SQUARE, x),
                rakkan_detect::internals::smoothness(x)
            );
            assert_eq!(
                smoothness_in(sh(1, 64), x),
                64 + 64 - (x ^ x.rotate_left(1)).count_ones()
            );
        }
        assert_eq!(smoothness_in(sh(2, 32), 0), 128);
        assert_eq!(smoothness_in(sh(2, 32), 0x5555_5555_5555_5555), 64);
    }

    /// The key-free hypotheses read with a member's chips are the read with its key, for
    /// every shape and orientation (the 8 × 8 read is the library's, test above).
    #[test]
    fn hypotheses_read_with_chips_are_the_read_with_the_key() {
        let mut state = 3u64;
        let (w, h) = (288, 272);
        let px = noisy(&mut state, w, h, 9);
        let plane = Level::M.pattern().channel.plane(&px, 3);
        let decoder = Decoder::new(Level::M.code(), Level::M.max_errors());
        for &r in &IMAGE_SHAPES {
            let (hs, _) = shape_hyps(&plane, w, h, Level::M, r, &mut BTreeMap::new(), None, false);
            for m in [0usize, 1, 77] {
                let mut want = Detection::empty();
                for g in 0..8 {
                    let t = turned(g, r);
                    let sums = phase_sums(&wiener(&plane, w, h, 4, t, Window::Square), w, h, 4, t);
                    // The read of the earlier code, with the key's chip per bit.
                    for p in &sums {
                        if p.n < 2 {
                            continue;
                        }
                        let nf = p.n as f64;
                        let (mut bits, mut zs, mut ok) = (0u64, [0f64; 64], true);
                        // `k` is the bit: it also picks the orientation's position and the key's chip.
                        #[allow(clippy::needless_range_loop)]
                        for k in 0..64 {
                            let j = orientation(g, r)[k];
                            let mean = p.sum[j] / nf;
                            let sigma = (((p.sq[j] - p.sum[j] * mean) / (nf - 1.0)).max(0.0))
                                .sqrt()
                                / nf.sqrt();
                            let c = if rakkan_format::internals::key_chip(&key(family(m)), k) == 0 {
                                mean
                            } else {
                                -mean
                            };
                            if sigma == 0.0 || c == 0.0 {
                                ok = false;
                                break;
                            }
                            zs[k] = c / sigma;
                            if zs[k] < 0.0 {
                                bits |= 1 << (63 - k);
                            }
                        }
                        if ok {
                            want.decodable += 1;
                            want.syndrome_weights
                                [syndrome(bits, decoder.code()).count_ones() as usize] += 1;
                        }
                    }
                }
                let mut got = Detection::empty();
                read_hyps(&hs, mask(family(m)), &decoder, &mut got, &mut Vec::new());
                assert_eq!(
                    (got.decodable, got.syndrome_weights),
                    (want.decodable, want.syndrome_weights),
                    "{r:?} {m}"
                );
                assert!(got.decodable > 0, "{r:?}");
            }
        }
    }

    /// For the square, the permutation maps are exactly those of `gf2::perms`.
    #[test]
    fn the_square_maps_are_the_maps_of_gf2() {
        let mine: std::collections::BTreeSet<Perm> = maps(SQUARE, SQUARE)
            .iter()
            .map(|m| as_perm(&m.3).unwrap())
            .collect();
        let theirs: std::collections::BTreeSet<Perm> = gf2::perms().iter().map(|m| m.3).collect();
        assert_eq!(mine.len(), 512);
        assert_eq!(mine, theirs);
    }

    /// Different shapes with 64 positions never read each other as a permutation without
    /// swapping the axes, and transposed shapes read each other as one only with it.
    #[test]
    fn fast_counts_are_the_slow_counts() {
        let cols = columns();
        let a_rows = id_rows();
        let masks: Vec<u64> = (0..FP_MEMBERS).map(|m| mask(family(m))).collect();
        let va: Vec<u32> = masks.iter().map(|&m| s_lin(m)).collect();
        let members = [0usize, 1, 6, 200];
        let mut listed = 0;
        for (r, k) in [
            (sh(8, 8), sh(8, 8)),
            (sh(16, 4), sh(4, 16)),
            (sh(2, 32), sh(8, 8)),
            (sh(4, 16), sh(2, 32)),
        ] {
            for m in maps(r, k) {
                let c = m.3;
                let fast = FastMap::new(r, k, m, &a_rows, &cols, &masks);
                let perm = as_perm(&c).map(|p| (id_span(&p), p));
                let avg = perm.is_none().then(|| Unanimous::new(&c, &a_rows));
                for &a in &members {
                    for &b in &members {
                        for t in 0..2u32 {
                            let slow = match (&perm, &avg) {
                                (Some((span, p)), _) => {
                                    (aliases(span, p, masks[a], masks[b], t, &cols).len() as u64)
                                        << (32 - span.rank())
                                }
                                (_, Some(u)) => u.count(masks[a], masks[b], t, &cols),
                                _ => unreachable!(),
                            };
                            assert_eq!(
                                fast.count(a, b, t),
                                slow,
                                "{r:?} {k:?} map {:?} a {a} b {b} t {t}",
                                (m.0, m.1, m.2)
                            );
                            if let (Some(ids), Some((_, p))) = (fast.ids(a, b, t, &va), &perm) {
                                assert_eq!(ids.len() as u64, slow);
                                for &id in &ids {
                                    assert!(
                                        read_through(p, masks[a], masks[b], id, t, &cols).is_some()
                                    );
                                    listed += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(listed > 0);
        // The pair of members with the most IDs read alike at the shifted phases of 8 × 8
        // (tens of thousands, against hundreds for members 0–7): the same count both ways.
        let (r, k) = (sh(8, 8), sh(8, 8));
        let ms: Vec<_> = maps(r, k)
            .into_iter()
            .filter(|m| m.0 == 0 && (m.1, m.2) != (0, 0))
            .collect();
        let fast: Vec<FastMap> = ms
            .iter()
            .map(|&m| FastMap::new(r, k, m, &a_rows, &cols, &masks))
            .collect();
        let (mut best, mut at) = (0, (0, 0));
        for a in 0..FP_MEMBERS {
            for b in (0..FP_MEMBERS).filter(|&b| b != a) {
                let n: u64 = fast.iter().map(|f| f.count(a, b, 1)).sum();
                if n > best {
                    (best, at) = (n, (a, b));
                }
            }
        }
        let slow: u64 = ms
            .iter()
            .map(|m| {
                let p = as_perm(&m.3).unwrap();
                let span = id_span(&p);
                (aliases(&span, &p, masks[at.0], masks[at.1], 1, &cols).len() as u64)
                    << (32 - span.rank())
            })
            .sum();
        assert_eq!(best, slow);
        assert!(best > 60_000, "{best}");
    }

    #[test]
    fn swap_turns_follow_the_convention_of_turn() {
        let (w, h) = (5u32, 3u32);
        let img = RgbImage::from_fn(w, h, |x, y| image::Rgb([x as u8, y as u8, 0]));
        let at = |im: &RgbImage, x: i64, y: i64| im.get_pixel(x as u32, y as u32).0;
        for g in 4..8 {
            let out = swap_turn(&img, g);
            // The translation that takes `turn(g, 0, 0)` to the source of pixel (0, 0).
            let p0 = at(&out, 0, 0);
            let (tx, ty) = (p0[0] as i64, p0[1] as i64);
            for y in 0..out.height() as i64 {
                for x in 0..out.width() as i64 {
                    let (u, v) = turn(g, x, y);
                    assert_eq!(
                        at(&out, x, y),
                        at(&img, u + tx, v + ty),
                        "g {g} at ({x}, {y})"
                    );
                }
            }
        }
    }

    #[test]
    fn class_sizes_follow_the_periods() {
        let gcd = |a: usize, b: usize| {
            (1..=a.min(b))
                .rev()
                .find(|d| a.is_multiple_of(*d) && b.is_multiple_of(*d))
                .unwrap()
        };
        for &r in &SHAPES {
            for &k in &SHAPES {
                for (g, _, _, c) in maps(r, k) {
                    let kk = turned(g, k);
                    let m = (kk.w / gcd(r.w, kk.w)) * (kk.h / gcd(r.h, kk.h));
                    assert!(
                        c.iter().all(|x| x.count_ones() as usize == m),
                        "{r:?} {k:?} {g}"
                    );
                    assert_eq!(m == 1, kk == r);
                }
            }
        }
    }

    /// The unanimous count agrees with `gf2::aliases` on permutation maps, where both are
    /// exact; on an averaging map, a unanimous word reads as `apply(rep, w) ⊕ g_a` with no
    /// weak position, which is what the count's system assumes.
    #[test]
    fn unanimous_counts_agree() {
        let (cols, a) = (columns(), id_rows());
        let (ga, gb) = (mask(family(0)), mask(family(1)));
        for (g, dx, dy, c) in maps(sh(4, 16), sh(4, 16))
            .into_iter()
            .filter(|m| m.0 < 4)
            .step_by(37)
            .chain(
                maps(sh(16, 4), sh(4, 16))
                    .into_iter()
                    .filter(|m| m.0 >= 4)
                    .step_by(29),
            )
        {
            let p = as_perm(&c).unwrap_or_else(|| panic!("{g} {dx} {dy}"));
            let span = id_span(&p);
            for t in 0..2 {
                let want =
                    (aliases(&span, &p, ga, gb, t, &cols).len() as u64) << (32 - span.rank());
                assert_eq!(Unanimous::new(&c, &a).count(ga, gb, t, &cols), want);
            }
        }
        // A mirror of a 2-wide tile in x is a shift, so the format's own reader reads every
        // ID right through one map of the mirror, and through no map of the square's.
        let all = |s: Shape| {
            maps(s, s)
                .into_iter()
                .filter(|m| m.0 == 1)
                .map(|m| own_reads(&as_perm(&m.3).unwrap(), gb, 0, &a))
                .max()
                .unwrap()
        };
        assert_eq!(all(sh(2, 32)), 1 << 32);
        assert!(all(SQUARE) < 1 << 20);
        // An averaging map: a unanimous word is read as the count's system assumes.
        let c = classes(sh(8, 8), sh(4, 16), 0, 0, 0);
        let u = Unanimous::new(&c, &a);
        assert!(u.system.rank <= 32);
        let mut x = 99u32;
        for _ in 0..2000 {
            let id = xorshift(&mut x);
            let wb = packet_coded(id, Code::Parity) ^ gb;
            let unanimous = c.iter().all(|m| {
                (0..64)
                    .filter(|&j| m >> j & 1 == 1)
                    .map(|j| wbit(wb, j))
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    == 1
            });
            let (w, weak) = read_word(ga, wb, &c);
            if unanimous {
                assert_eq!(weak, 0);
                assert_eq!(w, apply(&u.rep, wb) ^ ga);
            }
        }
    }

    /// At 8 × 8 the level-`H` search of this file is the library's `detect_synced`, bit for
    /// bit, on a rotated image (estimated maps and the homography included); a 4 × 16 mark
    /// is read through the stretched estimate after the same rotation, which the plane as it
    /// is does not read.
    #[test]
    fn level_h_square_is_the_library_and_a_rectangle_is_synchronized() {
        let mut state = 5u64;
        let (w, h) = (256, 256);
        let sync = LevelDetector::new(Level::H).sync.unwrap();
        let decoder = Decoder::new(Level::H.code(), Level::H.max_errors());
        let k = key(family(1));
        for s in [SQUARE, sh(4, 16)] {
            let mut px = noisy(&mut state, w, h, 9);
            embed(&k, 0x0BAD_CAFE, s, Level::H, &mut px, w, h);
            let img = SyncCond::Rotate(3, false)
                .apply(&RgbImage::from_raw(w as u32, h as u32, px).unwrap());
            let (tw, th) = (img.width() as usize, img.height() as usize);
            let plane = Level::H.pattern().channel.plane(img.as_raw(), 3);
            // The square with the maps put in the tile's frame, which leaves them as they are.
            let sums = sync_sums(&plane, tw, th, 4, s, Window::Square, &sync, s == SQUARE);
            let got = sync_read(&sums, &k, s, &decoder);
            if s == SQUARE {
                // This file does not have the second reading of images that were scaled down.
                let mut library = LevelDetector::new(Level::H);
                library.sync = library.sync.map(|s| SyncParams { reread: false, ..s });
                assert_eq!(got, library.detect(&k, img.as_raw(), tw, th, 3));
            }
            assert!(sums.len() > 1, "{s:?}: no map estimated");
            assert_eq!(got.decide(0.0), Decision::Detected(0x0BAD_CAFE), "{s:?}");
            let mut plain = Detection::empty();
            read(
                &sums[0].1,
                &k,
                &orientation(0, s),
                0,
                &decoder,
                &mut plain,
                &mut Vec::new(),
            );
            assert_eq!(
                plain.decide(0.0),
                Decision::NotDetected,
                "{s:?}: the rotation is read without synchronization"
            );
        }
    }

    /// A rotated rectangle's map given in another basis of its lattice (as the library's
    /// reduction in the stretched plane gives it) is put back in the tile's frame, and a map
    /// already in it is returned bit for bit.
    #[test]
    fn tile_frame_restores_the_tiles_basis() {
        for (s, deg) in [
            (sh(4, 16), 10.0f64),
            (sh(2, 32), -3.0),
            (sh(16, 4), 20.0),
            (SQUARE, 5.0),
        ] {
            let b0 = ((s.w * 4) as f64, (s.h * 4) as f64);
            let (sn, cs) = deg.to_radians().sin_cos();
            let m = [1.02 * cs, -1.02 * sn, 1.02 * sn, 1.02 * cs];
            assert_eq!(tile_frame(m, b0), m, "{s:?}");
            // The same lattice with the basis (a, b + k a) or (a + k b, b).
            for (k, first) in [(1.0, true), (-2.0, true), (1.0, false), (3.0, false)] {
                let (a, b) = ((m[0] * b0.0, m[2] * b0.0), (m[1] * b0.1, m[3] * b0.1));
                let (a, b) = if first {
                    (a, (b.0 + k * a.0, b.1 + k * a.1))
                } else {
                    ((a.0 + k * b.0, a.1 + k * b.1), b)
                };
                let other = [a.0 / b0.0, b.0 / b0.1, a.1 / b0.0, b.1 / b0.1];
                let got = tile_frame(other, b0);
                assert!(
                    got.iter().zip(m).all(|(x, y)| (x - y).abs() < 1e-9),
                    "{s:?} {k} {first}: {got:?}"
                );
            }
        }
    }

    /// The stretch is a change of basis: a lattice `A B₀ Z²` (`B₀ = c · diag(w, h)`) seen on
    /// the plane stretched by the applied `S` (rounded sizes) is `8c · M' Z²` with
    /// `M' = S A S₀⁻¹`, built here from the stretched basis vectors themselves, and
    /// [`from_stretched`] returns `A`. With `S = S₀` an error `ε` in entry `c'` of `M'` comes
    /// back as `(h / w) ε` in entry `c`, and one in `b'` as `(w / h) ε` in `b`.
    #[test]
    fn stretched_maps_come_back_by_the_change_of_basis() {
        let chip = 4.0;
        for s in [sh(4, 16), sh(2, 32), sh(16, 4), sh(1, 64), SQUARE] {
            let (nx, ny) = stretch(s);
            let b0 = (s.w as f64 * chip, s.h as f64 * chip);
            for (width, height) in [(512usize, 512usize), (509, 381), (256, 255)] {
                let (sw, sh_) = (
                    ((width as f64 * nx).round() as usize).max(1),
                    ((height as f64 * ny).round() as usize).max(1),
                );
                let (ex, ey) = (sw as f64 / width as f64, sh_ as f64 / height as f64);
                for deg in [0.0f64, 3.0, -10.0, 20.0] {
                    let (sn, cs) = deg.to_radians().sin_cos();
                    // A rotation, a stretch in x and a shear.
                    let a = [1.1 * cs - 0.02 * sn, -sn, 1.1 * sn + 0.02 * cs, cs];
                    // The stretched images of the tile's basis vectors A B₀ e₁ and A B₀ e₂.
                    let (u, v) = (
                        (ex * a[0] * b0.0, ey * a[2] * b0.0),
                        (ex * a[1] * b0.1, ey * a[3] * b0.1),
                    );
                    let period = 8.0 * chip;
                    let m = [u.0 / period, v.0 / period, u.1 / period, v.1 / period];
                    let got = from_stretched(m, (nx, ny), (ex, ey));
                    assert!(
                        got.iter().zip(a).all(|(x, y)| (x - y).abs() < 1e-12),
                        "{s:?} {width}×{height} {deg}: {got:?}"
                    );
                }
            }
            let (eps, ratio) = (1e-3, s.h as f64 / s.w as f64);
            let base = from_stretched(IDENTITY, (nx, ny), (nx, ny));
            let dc = from_stretched([1.0, 0.0, eps, 1.0], (nx, ny), (nx, ny));
            let db = from_stretched([1.0, eps, 0.0, 1.0], (nx, ny), (nx, ny));
            assert!((dc[2] - base[2] - ratio * eps).abs() < 1e-15, "{s:?}");
            assert!((db[1] - base[1] - eps / ratio).abs() < 1e-15, "{s:?}");
        }
    }

    /// The direct estimate of a rectangular lattice finds the map of a rotated and of a
    /// stretched 2 × 32 and 4 × 16 mark on a noisy image to within 0.003 in every entry, where
    /// the stretched-plane estimate's error is multiplied by `h / w`; and it is the library's
    /// estimate for the square tile.
    #[test]
    fn the_direct_estimate_finds_a_rectangular_lattice() {
        let mut state = 7u64;
        let (w, h) = (320, 320);
        let sync = LevelDetector::new(Level::H).sync.unwrap();
        let k = key(family(1));
        for s in [sh(2, 32), sh(4, 16), SQUARE] {
            let mut px = noisy(&mut state, w, h, 9);
            embed(&k, 0x0BAD_CAFE, s, Level::H, &mut px, w, h);
            let img = RgbImage::from_raw(w as u32, h as u32, px).unwrap();
            for cond in [
                SyncCond::Rotate(5, false),
                SyncCond::Rotate(-15, false),
                SyncCond::Stretch(110, 100),
            ] {
                let t = cond.apply(&img);
                let (tw, th) = (t.width() as usize, t.height() as usize);
                let plane = Level::H.pattern().channel.plane(t.as_raw(), 3);
                let maps = rect_estimate(&plane, tw, th, 4, s, &sync);
                if s == SQUARE {
                    assert_eq!(
                        maps,
                        estimate(&plane, tw, th, 4, &sync)
                            .iter()
                            .map(|e| e.map)
                            .collect::<Vec<_>>()
                    );
                }
                let truth = cond.true_map().unwrap();
                let err = maps
                    .iter()
                    .map(|m| {
                        m.iter()
                            .zip(truth)
                            .fold(0.0f64, |a, (x, y)| a.max((x - y).abs()))
                    })
                    .fold(f64::INFINITY, f64::min);
                assert!(err < 0.003, "{s:?} {cond:?}: {maps:?}");
            }
        }
    }

    /// The McNemar test in logarithms is twice the binomial tail where that one is exact
    /// (small counts), and stays positive and below 1 for thousands of discordant trials.
    #[test]
    fn mcnemar_is_the_binomial_tail() {
        for (b, c) in [(0, 0), (1, 0), (5, 1), (3, 3), (12, 30), (40, 41)] {
            let want = (2.0 * binomial_at_least(b.max(c), b + c, 0.5)).min(1.0);
            assert!((mcnemar(b, c) - want).abs() < 1e-12, "{b} {c}");
        }
        let p = mcnemar(102, 0);
        assert!((p - 2.0 * 0.5f64.powi(102)).abs() < 1e-40 && p > 0.0);
        assert!(mcnemar(1100, 1000) > 0.0 && mcnemar(1100, 1000) < 0.05);
    }

    /// End to end: a 4 × 16 mark is read by its reader as embedded, and after a mirror, a
    /// half turn and a quarter turn by the search over orientations (the quarter turn through
    /// the transposed tile), at level `M`.
    #[test]
    fn a_rectangle_is_read_in_every_orientation() {
        let mut state = 11u64;
        let (w, h) = (192, 160);
        let s = sh(4, 16);
        let k = key(family(1));
        let mut px = noisy(&mut state, w, h, 9);
        embed(&k, 0xCAFE_F00D, s, Level::M, &mut px, w, h);
        let img = RgbImage::from_raw(w as u32, h as u32, px).unwrap();
        for cond in [Cond::None, Cond::Turn(1), Cond::Turn(3), Cond::Turn(5)] {
            let mut reads = Vec::new();
            read_all(
                &cond.apply(&img),
                Level::M,
                0,
                Some(0xCAFE_F00D),
                Some(s),
                0,
                Window::Tiles,
                None,
                &mut reads,
                &mut Times::new(),
            );
            let turns = reads
                .iter()
                .find(|r| r.reader == s && r.reader_seed == 1 && r.search == Search::Turns)
                .unwrap();
            assert_eq!(turns.decision, Decision::Detected(0xCAFE_F00D), "{cond:?}");
            let plain = reads
                .iter()
                .find(|r| r.reader == s && r.reader_seed == 1 && r.search == Search::Plain)
                .unwrap();
            assert_eq!(
                plain.decision == Decision::Detected(0xCAFE_F00D),
                matches!(cond, Cond::None),
                "{cond:?}"
            );
        }
    }

    /// `rect_points` with `L = [x, 0, 0, 1]` (`det L = x` exactly) and radius `2e-9`: the
    /// point (1, 0) when the determinant passes the check near its edge, nothing when it is
    /// rejected. A NaN determinant is rejected, but no input can tell whether the check or the
    /// loops reject it: the index bounds `(radius · |row| / NaN) as i64` are 0 (a NaN casts
    /// to 0), and the only index pair left, (0, 0), is skipped. So a check without the NaN
    /// test returns the same empty list.
    #[test]
    fn rect_points_rejects_a_nan_or_tiny_determinant() {
        let points = |x: f64| rect_points([x, 0.0, 0.0, 1.0], 2e-9);
        for x in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            1e-9,
            -1e-9,
            1e-9f64.next_down(),
        ] {
            assert_eq!(points(x), Vec::new(), "det {x:e}");
        }
        for x in [1e-9f64.next_up(), (-1e-9f64).next_down()] {
            assert_eq!(points(x), vec![(1.0, 0.0)], "det {x:e}");
        }
    }

    /// `rect_coverage` with `L = [x, 0, 0, 1]` and a spectrum whose every weight is positive:
    /// 1 when the determinant passes the check, 0 when it is rejected (NaN included).
    #[test]
    fn rect_coverage_rejects_a_nan_or_tiny_determinant() {
        let spectrum = Spectrum {
            nx: 16,
            ny: 16,
            weights: vec![1.0; 256],
        };
        let coverage = |x: f64| rect_coverage(&spectrum, [x, 0.0, 0.0, 1.0], sh(8, 8));
        for x in [f64::NAN, 0.0, 1e-12, -1e-12, 1e-12f64.next_down()] {
            assert_eq!(coverage(x), 0.0, "det {x:e}");
        }
        for x in [
            f64::INFINITY,
            f64::NEG_INFINITY,
            1e-12f64.next_up(),
            (-1e-12f64).next_down(),
            1.0,
        ] {
            assert_eq!(coverage(x), 1.0, "det {x:e}");
        }
    }

    /// An autocorrelation (lags up to 24) for `rect_refine` from `L = [8, 0, 0, 12]` with
    /// radius 18: `a` at the multiples (8, 0) and (16, 0) of the shorter vector, `b` at the
    /// lattice points (−8, 12), (0, 12) and (8, 12), and 0 elsewhere.
    fn rect_lattice(a: f64, b: f64) -> Autocorrelation {
        let lag = 24i64;
        let side = 2 * lag + 1;
        let mut values = vec![0.0; (side * side) as usize];
        let mut put = |x: i64, y: i64, v: f64| values[((y + lag) * side + x + lag) as usize] = v;
        put(8, 0, a);
        put(16, 0, a);
        for x in [-8, 0, 8] {
            put(x, 12, b);
        }
        Autocorrelation {
            max_lag: lag as usize,
            values,
        }
    }

    fn near_rect(l: Option<[f64; 4]>) -> bool {
        l.is_some_and(|l| {
            l.iter()
                .zip([8.0, 0.0, 0.0, 12.0])
                .all(|(x, y)| (x - y).abs() < 1e-9)
        })
    }

    /// The first check of `rect_refine`: the shorter vector's length `x` must be above 0.5
    /// (a NaN length is rejected). At the edge both sides give `None` (a vector this short
    /// fails the later checks too), so the accepted side is shown by a whole lattice. No input
    /// can tell whether this check rejects a NaN length: the length is NaN only when the
    /// vector is, then the multiples `1..=(rad / NaN) as i64` are none (a NaN casts to 0), the
    /// weight is 0 and the weight check returns `None` before the vector is used.
    #[test]
    fn rect_refine_rejects_a_nan_or_short_step() {
        let r = rect_lattice(1.0, 1.0);
        for x in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            0.5,
            0.5f64.next_down(),
            0.5f64.next_up(),
        ] {
            assert_eq!(
                rect_refine(&r, [x, 0.0, 0.0, 12.0], 18.0),
                None,
                "step {x:e}"
            );
        }
        assert!(near_rect(rect_refine(&r, [8.0, 0.0, 0.0, 12.0], 18.0)));
    }

    /// The second check: the weight `Σ w k²` of the shorter vector's peaks must be positive.
    /// NaN and −∞ peaks weigh 0; a +∞ peak passes it and makes the vector NaN, which then
    /// finds no peaks; the smallest positive peak is accepted. The weight is never NaN, so the
    /// check's NaN test cannot be reached: each term is `max(v, 0) · k²` with `k ≥ 1`, in
    /// `[0, ∞]` (`NaN.max(0) = 0`, and no `∞ · 0`), and a sum of such terms has no `∞ − ∞`.
    #[test]
    fn rect_refine_rejects_a_nan_or_zero_weight() {
        for a in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0] {
            assert_eq!(
                rect_refine(&rect_lattice(a, 1.0), [8.0, 0.0, 0.0, 12.0], 18.0),
                None,
                "peak {a:e}"
            );
        }
        for a in [0f64.next_up(), 1.0] {
            assert!(
                near_rect(rect_refine(
                    &rect_lattice(a, 1.0),
                    [8.0, 0.0, 0.0, 12.0],
                    18.0
                )),
                "peak {a:e}"
            );
        }
    }

    /// The third check: the normal matrix of the whole lattice is `diag(5 + 2b, 3b)`, so
    /// `det = (5 + 2b) 3b` against the floor `1e-12 (5 + 5b)²`. At `b = EDGE` the two are
    /// equal and the fit is rejected; one step above it is accepted. A +∞ peak makes the
    /// determinant NaN (`∞ · 0`), which is rejected.
    #[test]
    fn rect_refine_rejects_a_nan_or_tiny_determinant() {
        const EDGE: f64 = 1.6666666666711104e-12;
        // At run time, as in `rect_refine` (a constant `powi` may be folded differently).
        let e = std::hint::black_box(EDGE);
        let (s0, s3) = ((1.0 + 4.0 + e) + 0.0 + e, e + e + e);
        assert_eq!(
            det2([s0, 0.0, 0.0, s3]),
            1e-12 * (s0 + s3).powi(2),
            "the edge is exact"
        );
        for b in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            EDGE,
            EDGE.next_down(),
        ] {
            assert_eq!(
                rect_refine(&rect_lattice(1.0, b), [8.0, 0.0, 0.0, 12.0], 18.0),
                None,
                "peak {b:e}"
            );
        }
        for b in [EDGE.next_up(), 1.0] {
            assert!(
                near_rect(rect_refine(
                    &rect_lattice(1.0, b),
                    [8.0, 0.0, 0.0, 12.0],
                    18.0
                )),
                "peak {b:e}"
            );
        }
    }

    /// A NaN determinant on the last pass of the third check, where nothing after it would
    /// reject it (the collinearity and length checks are false for NaN): a fit that let it
    /// through would return the NaN basis. In the test above the NaN comes on the first pass
    /// and the next one finds no points, so it is also `None` without the check. Here, from
    /// `L = [8, 0, 0, 12]` with radius 18 (one radius of the whole lattice, two passes), the
    /// autocorrelation is 1 at (8, 0), (16, 0) and (−8, 11), (0, 11), (8, 11), `w` at (8, 10)
    /// and 0 elsewhere. The first pass looks for the point (1, 1) at (8, 12), whose 3 × 3
    /// misses (8, 10), and fits `L ≈ [8, 0, 0, 11]`; the second looks for it at (8, 11) and
    /// finds `w`. For `w = +∞` every entry of the normal matrix is infinite and its
    /// determinant `∞ · ∞ − ∞ · ∞` is NaN, which is rejected. For `w = 0` the fit is kept.
    #[test]
    fn rect_refine_rejects_a_nan_determinant_on_the_last_pass() {
        let fit = |w: f64| {
            let lag = 24i64;
            let side = 2 * lag + 1;
            let mut values = vec![0.0; (side * side) as usize];
            let mut put =
                |x: i64, y: i64, v: f64| values[((y + lag) * side + x + lag) as usize] = v;
            put(8, 0, 1.0);
            put(16, 0, 1.0);
            for x in [-8, 0, 8] {
                put(x, 11, 1.0);
            }
            put(8, 10, w);
            let r = Autocorrelation {
                max_lag: lag as usize,
                values,
            };
            rect_refine(&r, [8.0, 0.0, 0.0, 12.0], 18.0)
        };
        let l = fit(0.0).expect("kept without the infinite peak");
        assert!(
            l.iter()
                .zip([8.0, 0.0, 0.0, 11.0])
                .all(|(x, y)| (x - y).abs() < 1e-9),
            "{l:?}"
        );
        assert_eq!(fit(f64::INFINITY), None);
    }
}
