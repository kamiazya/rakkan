//! Keeping formats apart by construction: the algebra of
//! `docs/contributing/results/2026-12-04-format-separation.md`.
//!
//! usage: rakkan-separation [GENERATORS]
//!
//! For the parity code with the layout of every current format, it prints, as Markdown:
//!
//! 1. a family of seeds `rakkan-poc ⊕ span(d_1 … d_m)` (`m = GENERATORS`, default 8) in which
//!    every two members are at coset distance at least 8 and have masks of the same weight
//!    parity, found by a deterministic greedy search and checked for every one of the
//!    `2^m − 1` differences; and a partner difference of the other parity for its first 16;
//! 2. for the differences of the first 16 members, the weight distribution of the coset over
//!    all `2³²` IDs (an enumeration independent of the search), with the probability that
//!    independent bit errors turn a mark of one member into a valid word of another;
//! 3. for the first 16 members, the hashed seeds of `rakkan-seeds` and the two parity classes:
//!    the IDs of format B that a reader of format A accepts through each of the 63 shifts and
//!    448 turned or mirrored maps of the tile, and how many IDs an issuer would have to avoid;
//! 4. the same for formats whose seed also permutes the 64 positions of the tile (not
//!    implemented in the embedding or the detector; the hard-bit model only).
//!
//! Nothing here is used by the embedding or the detector, and no seed printed here is a
//! format.

mod gf2;

use gf2::{
    aliases, columns, combinations, coset_weight, ell, expand, id_span, mask, perms, s_lin, Low,
    Perm, Span,
};
use std::collections::{BTreeMap, BTreeSet};

/// The seed of `rakkan-poc`, the first member of the family.
const POC: u32 = 0xd597_6a94;
/// The hashed candidate seeds of `rakkan-seeds` (`docs/contributing/results/2026-12-03-format-seeds.md`).
const HASHED: [u32; 4] = [0x6f21_8026, 0x61ef_a313, 0x170e_251f, 0x27e0_0d5f];
/// The mask of a seed has odd weight exactly when `popcount(seed & PARITY)` is odd.
const PARITY: u32 = 0x250f_64d2;
/// Start of the xorshift32 stream that proposes generators.
const SEARCH_SEED: u32 = 0x2026_1204;

fn xorshift(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}

/// No error pattern of weight up to `4 + outer` has the syndrome of the mask of the seed
/// difference `d`: the two formats' valid words are more than `4 + outer` bits apart.
fn farther_than(low: &Low, cols: &[u32; 64], d: u32, outer: u32) -> bool {
    coset_weight(low, cols, s_lin(mask(d)), outer).is_none()
}

/// Seed differences `d_1 … d_m`, the first proposals of the stream from [`SEARCH_SEED`] that
/// keep, for every nonzero combination `d` of those taken so far: an even mask weight, a
/// coset distance above 7 (so at least 8), and a nonzero seed `POC ⊕ d`.
fn generators(low: &Low, cols: &[u32; 64], m: usize) -> Vec<u32> {
    let (mut x, mut gens, mut span) = (SEARCH_SEED, Vec::new(), vec![0u32]);
    while gens.len() < m {
        let d = xorshift(&mut x);
        if (d & PARITY).count_ones() % 2 == 1
            || !span
                .iter()
                .all(|&e| e ^ d != POC && farther_than(low, cols, e ^ d, 3))
        {
            continue;
        }
        let more: Vec<u32> = span.iter().map(|&e| e ^ d).collect();
        span.extend(more);
        gens.push(d);
    }
    gens
}

/// A difference of odd mask weight that is, combined with each of `span`, at coset distance
/// above 8 (so at least 9): the first such proposal of the stream after the generators.
fn odd_partner(low: &Low, cols: &[u32; 64], span: &[u32]) -> u32 {
    let mut x = !SEARCH_SEED;
    loop {
        let d = xorshift(&mut x);
        if (d & PARITY).count_ones() % 2 == 1
            && span
                .iter()
                .all(|&e| e ^ d != POC && farther_than(low, cols, e ^ d, 4))
        {
            return d;
        }
    }
}

/// How many of the `2³²` words `d ⊕ ℓ(id)` have each weight, by enumerating the IDs in
/// Gray-code order on 4 threads. Independent of [`coset_weight`].
fn weights(d: u64) -> [u64; 65] {
    let basis: Vec<u64> = (0..32).map(|j| ell(1 << j)).collect();
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4u32)
            .map(|top| {
                let basis = &basis;
                sc.spawn(move || {
                    let mut x = d
                        ^ (0..2)
                            .filter(|j| top >> j & 1 == 1)
                            .fold(0, |a, j| a ^ basis[30 + j]);
                    let mut hist = [0u64; 65];
                    hist[x.count_ones() as usize] += 1;
                    for i in 1u32..1 << 30 {
                        x ^= basis[i.trailing_zeros() as usize];
                        hist[x.count_ones() as usize] += 1;
                    }
                    hist
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().unwrap())
            .fold([0u64; 65], |a, h| core::array::from_fn(|w| a[w] + h[w]))
    })
}

/// The probability that independent bit errors of rate `p` turn a word into one of the
/// words counted in `hist` by their distance from it.
fn reached(hist: &[u64; 65], p: f64) -> f64 {
    (0..65)
        .map(|w| hist[w] as f64 * p.powi(w as i32) * (1.0 - p).powi(64 - w as i32))
        .sum()
}

/// A permutation of the 64 tile positions drawn from the seed (Fisher–Yates on a xorshift32
/// stream from the seed): bit `k` of the format is embedded at position `layout[k]`.
fn layout(seed: u32) -> Perm {
    let (mut x, mut p): (u32, Perm) = (seed, core::array::from_fn(|k| k));
    for i in (1..64).rev() {
        p.swap(
            i,
            ((xorshift(&mut x) as u64 * (i as u64 + 1)) >> 32) as usize,
        );
    }
    p
}

/// A reader with layout `la` whose tile is mapped by `pi` reads, as its bit `k`, the bit of
/// the format with layout `lb` that lies at position `pi[la[k]]`.
fn through(la: &Perm, pi: &Perm, lb: &Perm) -> Perm {
    let mut inv = [0usize; 64];
    for (j, &pos) in lb.iter().enumerate() {
        inv[pos] = j;
    }
    core::array::from_fn(|k| inv[pi[la[k]]])
}

/// Counts of accepted IDs over the maps of the tile for the ordered pairs `(a, b)` of
/// `pairs`, as one table row per radius: the aligned tile, the 63 shifts and the 448 turned
/// or mirrored maps (range of the sums per pair), and the largest count of one map.
fn alias_rows(label: &str, pairs: &[(u32, u32)], layouts: bool, cols: &[u32; 64]) {
    let ps = perms();
    let spans: Vec<Span> = ps.iter().map(|(_, _, _, p)| id_span(p)).collect();
    for t in [0, 1] {
        let (mut ids, mut shifts, mut turns, mut top) =
            (BTreeSet::new(), Vec::new(), Vec::new(), 0u64);
        for &(a, b) in pairs {
            let (ga, gb) = (mask(a), mask(b));
            let (mut sh, mut tu) = (0u64, 0u64);
            for (i, (sym, dx, dy, pi)) in ps.iter().enumerate() {
                let (n, rank) = if layouts {
                    let p = through(&layout(a), pi, &layout(b));
                    let span = id_span(&p);
                    (
                        aliases(&span, &p, ga, gb, t, cols).len() as u64,
                        span.rank(),
                    )
                } else {
                    (
                        aliases(&spans[i], pi, ga, gb, t, cols).len() as u64,
                        spans[i].rank(),
                    )
                };
                let n = n << (32 - rank);
                match (sym, dx, dy) {
                    (0, 0, 0) => {
                        ids.insert(n);
                    }
                    (0, _, _) => sh += n,
                    _ => tu += n,
                }
                if (*sym, *dx, *dy) != (0, 0, 0) {
                    top = top.max(n);
                }
            }
            shifts.push(sh);
            turns.push(tu);
        }
        let range = |v: &[u64]| format!("{}–{}", v.iter().min().unwrap(), v.iter().max().unwrap());
        let ids = ids
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(" or ");
        println!(
            "| {label} | {} | {t} | {ids} | {} | {} | {top} |",
            pairs.len(),
            range(&shifts),
            range(&turns)
        );
    }
}

const ROWS_HEAD: &str = "| Pairs (reader A, mark B) | Ordered pairs | t | Aligned tile | 63 shifts, per pair | 448 turned or mirrored maps, per pair | Largest count of one map |\n|---|---|---|---|---|---|---|";

fn cross(seeds: &[u32]) -> Vec<(u32, u32)> {
    seeds
        .iter()
        .flat_map(|&a| seeds.iter().filter(move |&&b| b != a).map(move |&b| (a, b)))
        .collect()
}

fn main() {
    let m: usize = std::env::args()
        .nth(1)
        .map_or(8, |s| s.parse().expect("GENERATORS: a count"));
    let cols = columns();
    let low = Low::new(&cols);

    // 1. The family.
    let gens = generators(&low, &cols, m);
    let span = combinations(&gens);
    println!("# Format separation: algebra\n\n## A family of seeds at coset distance at least 8\n");
    println!("Base seed `{POC:#010x}` (`rakkan-poc`); generators (seed differences), from the xorshift32 stream of `{SEARCH_SEED:#010x}`:\n");
    println!(
        "{}\n",
        gens.iter()
            .map(|g| format!("`{g:#010x}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut hist = BTreeMap::new();
    for &d in &span[1..] {
        assert!(
            (d & PARITY).count_ones().is_multiple_of(2)
                && d != POC
                && farther_than(&low, &cols, d, 3)
        );
        *hist
            .entry(coset_weight(&low, &cols, s_lin(mask(d)), 4))
            .or_insert(0usize) += 1;
    }
    println!("All {} nonzero combinations have an even mask weight and no error pattern of weight up to 7 with their syndrome.", span.len() - 1);
    println!(
        "Coset distance of the combinations (meet in the middle, exact up to 8): {}.\n",
        hist.iter()
            .map(|(w, c)| format!(
                "{}: {c}",
                w.map_or("10 or more".to_string(), |w| w.to_string())
            ))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let small = &span[..span.len().min(16)];
    let family: Vec<u32> = small.iter().map(|d| POC ^ d).collect();
    let partner = odd_partner(&low, &cols, small);
    let other: Vec<u32> = family.iter().map(|sd| sd ^ partner).collect();
    println!("| # | Seed | Mask G | Weight of G |\n|---|---|---|---|");
    for (j, sd) in family.iter().enumerate() {
        println!(
            "| {j} | `{sd:#010x}` | `{:#018x}` | {} |",
            mask(*sd),
            mask(*sd).count_ones()
        );
    }
    println!("\nPartner difference of the other parity: `{partner:#010x}` (every member ⊕ it is at coset distance above 8 from every member).");

    // 2. Weight distributions.
    println!("\n## Words of the coset by weight (all 2³² IDs)\n");
    println!("Probability that independent bit errors of rate p turn a mark of B into a word A accepts at the aligned tile, at radius 0: Σ N_w p^w (1 − p)^(64 − w).\n");
    println!("| Difference | Least weight | Words of weight 6 / 7 / 8 / 9 / 10 | p = 0.01 | p = 0.05 | p = 0.1 |\n|---|---|---|---|---|---|");
    let row = |name: String, mut h: [u64; 65]| {
        h[0] = 0; // the word itself (only for the difference 0)
        let least = (0..65).find(|&w| h[w] > 0).unwrap();
        println!(
            "| {name} | {least} | {} / {} / {} / {} / {} | {:.2e} | {:.2e} | {:.2e} |",
            h[6],
            h[7],
            h[8],
            h[9],
            h[10],
            reached(&h, 0.01),
            reached(&h, 0.05),
            reached(&h, 0.1)
        );
        least
    };
    row("0 (another ID of the same format)".to_string(), weights(0));
    for (j, &d) in small.iter().enumerate().skip(1) {
        let least = row(format!("member {j} (`{d:#010x}`)"), weights(mask(d)));
        assert!(least >= 8, "the enumeration agrees with the search");
    }
    let least = row(
        format!("partner (`{partner:#010x}`)"),
        weights(mask(partner)),
    );
    assert!(least >= 9);

    // 3. Shifted and turned tiles.
    println!("\n## IDs of B that a reader of A accepts through a map of the tile\n\nCounts of the 2³² IDs of B.\n\n{ROWS_HEAD}");
    let hashed: Vec<u32> = std::iter::once(POC).chain(HASHED).collect();
    let selves = |v: &[u32]| v.iter().map(|&a| (a, a)).collect::<Vec<_>>();
    alias_rows("hashed seeds, two formats", &cross(&hashed), false, &cols);
    alias_rows(
        "hashed seeds, a format with itself",
        &selves(&hashed),
        false,
        &cols,
    );
    alias_rows("family, two formats", &cross(&family), false, &cols);
    alias_rows(
        "family, a format with itself",
        &selves(&family),
        false,
        &cols,
    );
    let classes: Vec<(u32, u32)> = family
        .iter()
        .flat_map(|&a| other.iter().flat_map(move |&b| [(a, b), (b, a)]))
        .collect();
    alias_rows("family and its other parity class", &classes, false, &cols);

    // The IDs an issuer of B would avoid so that no reader of the family (B's own included)
    // accepts a shifted or turned tile at radius 0 (the same IDs at radius 1: equal parities).
    let ps = perms();
    let spans: Vec<Span> = ps.iter().map(|(_, _, _, p)| id_span(p)).collect();
    let mut avoid = Vec::new();
    for &b in &family {
        let mut ids = BTreeSet::new();
        for &a in &family {
            for (i, (_, _, _, pi)) in ps.iter().enumerate().skip(1) {
                let found = aliases(&spans[i], pi, mask(a), mask(b), 0, &cols);
                // Words of even weight have their syndromes in a space of dimension 31, so a
                // map of rank 31 always has a solution when the masks' parities agree.
                assert!(
                    spans[i].rank() < 31 || found.len() == 1,
                    "a map of rank 31 accepts exactly 2 IDs"
                );
                for id in found {
                    assert!(
                        spans[i].rank() >= 20,
                        "a low-rank map accepts a family of IDs; not listed one by one"
                    );
                    ids.extend(expand(&spans[i], id));
                }
            }
        }
        avoid.push(ids.len());
    }
    println!("\nIDs of one format that some reader of the 16 (its own included) accepts through one of the 511 maps, at radius 0 or 1: {}–{} of 2³² per format.", avoid.iter().min().unwrap(), avoid.iter().max().unwrap());
    let ranks = spans[1..].iter().fold(BTreeMap::new(), |mut h, sp| {
        *h.entry(sp.rank()).or_insert(0usize) += 1;
        h
    });
    println!(
        "Rank of the ID-to-syndrome map over the 511 maps (rank: maps): {}.",
        ranks
            .iter()
            .map(|(r, c)| format!("{r}: {c}"))
            .collect::<Vec<_>>()
            .join(", ")
    );

    // 4. Seed-dependent layouts.
    println!("\n## Formats whose seed also permutes the positions of the tile\n\n{ROWS_HEAD}");
    let few = &family[..family.len().min(8)];
    alias_rows("permuted layouts, two formats", &cross(few), true, &cols);
    alias_rows(
        "permuted layouts, a format with itself",
        &selves(few),
        true,
        &cols,
    );
    let other_few: Vec<(u32, u32)> = few
        .iter()
        .flat_map(|&a| {
            other[..few.len()]
                .iter()
                .flat_map(move |&b| [(a, b), (b, a)])
        })
        .collect();
    alias_rows(
        "permuted layouts, masks of different parity",
        &other_few,
        true,
        &cols,
    );
    let (mut x, mut hist, mut read) = (SEARCH_SEED, BTreeMap::new(), [0usize; 2]);
    let identity: Perm = core::array::from_fn(|k| k);
    const RANDOM: usize = 10_000;
    for _ in 0..RANDOM {
        let (a, b) = (xorshift(&mut x), xorshift(&mut x));
        let p = through(&layout(a), &identity, &layout(b));
        let sp = id_span(&p);
        *hist.entry(sp.rank()).or_insert(0usize) += 1;
        for t in [0, 1] {
            read[t] += usize::from(!aliases(&sp, &p, mask(a), mask(b), t as u32, &cols).is_empty());
        }
    }
    println!("\n{RANDOM} random pairs of seeds with permuted layouts, aligned tile: rank of the ID-to-syndrome map (rank: pairs): {}; pairs with an accepted ID at radius 0: {}, at radius 1: {}.", hist.iter().map(|(r, c)| format!("{r}: {c}")).collect::<Vec<_>>().join(", "), read[0], read[1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::num::NonZeroU32;
    use gf2::apply;
    use rakkan_detect::{Decision, LevelDetector};
    use rakkan_embed::embed_level;
    use rakkan_format::{internals::packet_coded, Code, Key, Level};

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

    /// The family of `docs/contributing/results/2026-12-04-format-separation.md`: the search is deterministic,
    /// and every one of the 255 differences keeps the two formats' valid words at least 8
    /// bits apart, with masks of equal weight parity and no zero seed.
    #[test]
    fn the_family_is_pinned_and_its_members_are_far_apart() {
        let cols = columns();
        let low = Low::new(&cols);
        let gens = generators(&low, &cols, 8);
        assert_eq!(gens, FAMILY);
        let span = combinations(&gens);
        assert_eq!(
            span.iter().collect::<BTreeSet<_>>().len(),
            256,
            "the generators are independent"
        );
        for &d in &span[1..] {
            assert_eq!((d & PARITY).count_ones() % 2, 0);
            assert_eq!(
                mask(d).count_ones() % 2,
                0,
                "the mask difference has even weight"
            );
            assert_ne!(d, POC);
            assert!(
                coset_weight(&low, &cols, s_lin(mask(d)), 3).is_none(),
                "{d:#010x}"
            );
        }
        // The check has teeth: the kernel difference and a distance-1 difference fail it.
        assert_eq!(
            coset_weight(&low, &cols, s_lin(mask(0xcf3f_755e)), 3),
            Some(0)
        );
        assert_eq!(
            coset_weight(&low, &cols, s_lin(mask(POC ^ 0x9211_f34d)), 3),
            Some(1)
        );
    }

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

    /// SplitMix64, to draw the image noise (independent of the code under test).
    fn noisy_image(state: &mut u64, n: usize) -> Vec<u8> {
        (0..n * n * 3)
            .map(|_| {
                *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = *state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                120 + ((z ^ (z >> 31)) % 3) as u8
            })
            .collect()
    }

    /// One of the 8 symmetries of the square with side `n`, as in `gf2::perms`.
    fn sym(t: usize, n: usize, u: usize, v: usize) -> (usize, usize) {
        let f = n - 1;
        [
            (u, v),
            (f - u, v),
            (u, f - v),
            (f - u, f - v),
            (v, u),
            (f - v, u),
            (v, f - u),
            (f - v, f - u),
        ][t]
    }

    /// The algebra's shifted and turned aliases are what the detector does, end to end: an ID
    /// of format B that the algebra says a reader of A accepts through a map of the tile is
    /// embedded at level `L`, the image is turned or mirrored, and the detector with A's key
    /// reports the predicted wrong ID at the predicted phase. B's own reader reads the right
    /// ID from the image as embedded (so comparing the two readers gives two IDs), and
    /// nothing from a turned or mirrored image.
    #[test]
    fn predicted_aliases_of_shifted_and_turned_tiles_are_read_by_the_detector() {
        let cols = columns();
        let (sa, sb) = (POC, POC ^ FAMILY[0]);
        let (ka, kb) = (
            Key::from_seed(NonZeroU32::new(sa).unwrap()),
            Key::from_seed(NonZeroU32::new(sb).unwrap()),
        );
        let l = LevelDetector::new(Level::L);
        let (n, mut state, mut seen) = (128, 0x5eed_0210u64, [0; 8]);
        // `t` is the turn: it also picks the symmetry.
        #[allow(clippy::needless_range_loop)]
        for t in 0..8 {
            // The first two phases of each turn that have an alias (not the tile as embedded).
            for (dx, dy) in (usize::from(t == 0)..64).map(|ph| (ph % 8, ph / 8)) {
                if seen[t] == 2 {
                    break;
                }
                // The detector's bit (u, v) at phase (dx, dy) is the pixel (dx + u, dy + v) of
                // the turned image, which is the pixel `sym` of the image as embedded.
                let p: Perm = core::array::from_fn(|k| {
                    let (x, y) = sym(t, n, dx + k % 8, dy + k / 8);
                    x % 8 + 8 * (y % 8)
                });
                let Some(&id) = aliases(&id_span(&p), &p, mask(sa), mask(sb), 0, &cols).first()
                else {
                    continue;
                };
                seen[t] += 1;
                let wrong = ((apply(&p, packet_coded(id, Code::Parity) ^ mask(sb)) ^ mask(sa))
                    >> 16) as u32;
                let mut img = noisy_image(&mut state, n);
                embed_level(&kb, id, Level::L, &mut img, n, n, 3);
                assert_eq!(
                    l.detect(&kb, &img, n, n, 3).0.decide(0.0),
                    Decision::Detected(id),
                    "B reads its own mark"
                );
                let mut turned = vec![0u8; img.len()];
                for y in 0..n {
                    for x in 0..n {
                        let (ox, oy) = sym(t, n, x, y);
                        turned[(y * n + x) * 3..][..3]
                            .copy_from_slice(&img[(oy * n + ox) * 3..][..3]);
                    }
                }
                let d = l.detect(&ka, &turned, n, n, 3).0;
                assert!(
                    d.passing
                        .iter()
                        .any(|h| (h.dx, h.dy, h.id) == (dx, dy, wrong)),
                    "map {t} phase ({dx}, {dy}): {:?}",
                    d.passing
                );
                assert_eq!(
                    d.decide(0.0),
                    Decision::Detected(wrong),
                    "map {t} phase ({dx}, {dy})"
                );
                if t != 0 {
                    assert_eq!(
                        l.detect(&kb, &turned, n, n, 3).0.decide(0.0),
                        Decision::NotDetected,
                        "map {t}: B's reader does not turn the tile"
                    );
                }
            }
        }
        assert_eq!(
            seen, [2; 8],
            "two shifts of the image as embedded, and two phases of every turn and mirror"
        );
    }
}
