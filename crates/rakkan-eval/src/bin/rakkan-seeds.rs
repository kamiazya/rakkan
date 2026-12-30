//! Formats that differ only in their seed: the algebra of `docs/contributing/results/2026-12-03-format-seeds.md`.
//!
//! usage: rakkan-seeds [SAMPLES]
//!
//! For the parity code with the layout of every current format (one position per payload
//! bit, chips XORed onto the packet), it prints, as Markdown:
//!
//! 1. that the chip mask is a GF(2)-linear function of the seed, and the rank of the map
//!    from a seed difference to the syndrome of the mask difference (`Q`);
//! 2. the candidate seeds of a domain-separated derivation from format names, next to the
//!    seed of `rakkan-poc`;
//! 3. for every pair of those seeds, the syndrome of the mask difference and the distance
//!    between the two formats' sets of valid words (the weight of the lightest word in the
//!    coset), computed twice: by a meet-in-the-middle search over error patterns and by
//!    enumerating all `2³²` codewords in Gray-code order;
//! 4. for every pair (and every seed with itself), how many IDs of format B are accepted by a
//!    reader of format A when the tile is read shifted (63 phases) or turned or mirrored
//!    (448 maps), at radius 0 and 1, by Gaussian elimination; the shifts of low rank, and for
//!    a reader of `rakkan-poc` the seeds B for which they accept IDs;
//! 5. the exact numbers of seed differences at coset distance up to 3;
//! 6. for half-chip offsets (not permutations), the mean probability of a pass with the
//!    cancelled positions taken as fair coins;
//! 7. the distribution of the coset distance over `SAMPLES` (default 2000) random seed
//!    differences;
//! 8. two constructed seeds: one in the kernel of `Q` (the same marks as `rakkan-poc`) and one
//!    at coset distance 1 from it (also in the seed table and every table above).
//!
//! Nothing here is used by the embedding or the detector; the derivation is a candidate,
//! not a format.

mod gf2;

use core::num::NonZeroU32;
use gf2::{apply, brute_force, columns, coset_weight, ell, mask, perms, s, s_lin, Low, Perm, Span};
use rakkan_detect::internals::Decoder;
use rakkan_format::internals::{packet_coded, NAMESPACE};
use rakkan_format::Code;
use sha2::{Digest, Sha256};

/// Domain-separation tag of the candidate derivation.
const TAG: &str = "rakkan/format-seed/v1";
/// Format names of the candidate public seeds.
const NAMES: [&str; 4] = [
    "rakkan/parity/c1-blue/1",
    "rakkan/parity/c4-luma/1",
    "rakkan/parity/c1-blue/2",
    "rakkan/parity/c4-luma/2",
];

/// `SHA-256(TAG || 0x00 || u32_be(len(name)) || name)`, first 4 bytes big-endian. The name
/// is UTF-8 as given; a zero seed is an error.
fn candidate_seed(name: &str) -> Result<NonZeroU32, String> {
    let mut h = Sha256::new();
    h.update(TAG.as_bytes());
    h.update([0u8]);
    h.update((name.len() as u32).to_be_bytes());
    h.update(name.as_bytes());
    let d = h.finalize();
    NonZeroU32::new(u32::from_be_bytes([d[0], d[1], d[2], d[3]]))
        .ok_or(format!("{name}: zero seed"))
}

/// IDs of format B (mask `gb`) that a reader of format A (mask `ga`) accepts within radius
/// `t` (0 or 1) when it reads the tile through `p`; and the rank of the ID's map to the
/// syndrome.
fn accepted(p: &Perm, ga: u64, gb: u64, t: u32, cols: &[u32; 64]) -> (u64, usize) {
    let m: Vec<u32> = (0..32).map(|j| s_lin(apply(p, ell(1 << j)))).collect();
    let span = Span::new(&m);
    let v = s(apply(p, packet_coded(0, Code::Parity) ^ gb) ^ ga);
    let targets = std::iter::once(0).chain(if t >= 1 { cols.to_vec() } else { vec![] });
    let per = 1u64 << (32 - span.rank());
    let dec = Decoder::new(Code::Parity, t);
    let mut n = 0;
    for sig in targets {
        if let Some(id) = span.solve(sig ^ v) {
            // Checked on the detector's decoder: the read word of this ID passes, as another
            // word of B's packet.
            let read = apply(p, packet_coded(id, Code::Parity) ^ gb) ^ ga;
            assert!(
                dec.decode(read, &[1.0; 64]).is_some(),
                "the decoder accepts the solution"
            );
            n += 1;
        }
    }
    (n * per, span.rank())
}

fn main() {
    let samples: usize = std::env::args()
        .nth(1)
        .map_or(2000, |s| s.parse().expect("SAMPLES: a count"));
    let cols = columns();

    // 1. Linearity of the chips in the seed, and Q.
    let t_cols: Vec<u64> = (0..32).map(|j| mask(1 << j)).collect();
    let mut x = 0x2026_1203u32;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let linear = (0..10_000).all(|_| {
        let (a, b) = (next(), next());
        mask(a ^ b) == mask(a) ^ mask(b)
    });
    let q: Vec<u32> = t_cols.iter().map(|&g| s_lin(g)).collect();
    let q_span = Span::new(&q);
    // Rank of T: 64-bit columns, by the two 32-bit halves stacked.
    let t_rank = {
        let mut rows: Vec<u64> = Vec::new();
        for &c in &t_cols {
            let mut v = c;
            for &r in &rows {
                if v ^ r < v {
                    v ^= r;
                }
            }
            if v != 0 {
                rows.push(v);
                rows.sort_by(|a, b| b.cmp(a));
            }
        }
        rows.len()
    };
    let s_lin_linear = (0..10_000).all(|_| {
        let (a, b) = (
            (next() as u64) << 32 | next() as u64,
            (next() as u64) << 32 | next() as u64,
        );
        s_lin(a ^ b) == s_lin(a) ^ s_lin(b)
    });
    println!("# Format seeds: algebra\n");
    println!("- Chip mask linear in the seed (10,000 random pairs): {linear}; rank of T (64 × 32): {t_rank}");
    println!("- Syndrome linear part linear (10,000 random pairs): {s_lin_linear}");
    println!("- Rank of Q = S_lin ∘ T (32 × 32): {}", q_span.rank());
    for &k in &q_span.kernel {
        let (w, delta) = brute_force(mask(k));
        println!("- Kernel of Q: seed difference `{k:#010x}`, mask difference `{:#018x}`, coset distance {w}, ID shift `{delta:#010x}`", mask(k));
    }
    let parity: u32 = (0..32)
        .filter(|&j| mask(1 << j).count_ones() % 2 == 1)
        .fold(0, |a, j| a | 1 << j);
    println!("- Weight parity of the mask is the linear function `popcount(seed & {parity:#010x}) mod 2` of the seed");
    let even = (0..10_000).all(|_| {
        packet_coded(next(), Code::Parity)
            .count_ones()
            .is_multiple_of(2)
    });
    println!("- Every parity packet has even weight (10,000 random IDs; the generator has the factor x + 1): {even}");

    // 2. Seeds.
    let poc = rakkan_format::internals::seed_from_namespace(NAMESPACE)
        .unwrap()
        .get();
    let mut seeds: Vec<(String, u32)> = vec![(format!("{NAMESPACE} (legacy derivation)"), poc)];
    for n in NAMES {
        seeds.push((n.to_string(), candidate_seed(n).unwrap().get()));
    }
    // Two constructed seeds (section 6 below), not derived from names.
    for &k in &q_span.kernel {
        seeds.push(("constructed: rakkan-poc ⊕ kernel of Q".to_string(), poc ^ k));
    }
    if let Some(d) = (0..64).find_map(|k| q_span.solve(cols[k])) {
        seeds.push((
            "constructed: rakkan-poc ⊕ Q⁻¹(one bit)".to_string(),
            poc ^ d,
        ));
    }
    println!("\n## Seeds\n\nTag `{TAG}`; input `tag || 0x00 || u32_be(len) || name`.\n");
    println!("| Name | Seed | Mask G | Weight of G |");
    println!("|---|---|---|---|");
    for (n, sd) in &seeds {
        println!(
            "| `{n}` | `{sd:#010x}` | `{:#018x}` | {} |",
            mask(*sd),
            mask(*sd).count_ones()
        );
    }

    // 3. Pairs.
    let low = Low::new(&cols);
    println!("\n## Pairs: distance between the sets of valid words (aligned tile)\n");
    println!("| A | B | Δseed | S_lin(ΔG) | Coset distance (MITM) | (Gray, all 2³²) | ID shift δ at it | Read at t = 0 | t = 1 |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for i in 0..seeds.len() {
        for j in i + 1..seeds.len() {
            let (sa, sb) = (seeds[i].1, seeds[j].1);
            let dg = mask(sa) ^ mask(sb);
            let syn = s_lin(dg);
            assert_eq!(
                syn,
                q_span_apply(&q, sa ^ sb),
                "Q maps the seed difference to the syndrome"
            );
            let mitm = coset_weight(&low, &cols, syn, 7);
            let (bf, delta) = brute_force(dg);
            assert_eq!(mitm, Some(bf), "the two methods agree");
            println!(
                "| {} | {} | `{:#010x}` | `{syn:#010x}` | {bf} | {bf} | `{delta:#010x}` | {} | {} |",
                i, j, sa ^ sb, if bf == 0 { "yes" } else { "no" }, if bf <= 1 { "yes" } else { "no" }
            );
        }
    }
    println!("\n(A and B are row numbers of the seed table, from 0.)");

    // 4. Shifted and turned tiles.
    let ps = perms();
    println!("\n## IDs of B accepted by a reader of A through a map of the tile\n");
    println!("Counts of the 2³² IDs; ranks of the ID-to-syndrome map. Identity: 1 map; shifts: 63; symmetries × shifts: 448.\n");
    println!("| A | B | t | Identity | Shifts: IDs (sum) | Shifts: ranks | Symmetries: IDs (sum) | Symmetries: ranks |");
    println!("|---|---|---|---|---|---|---|---|");
    for i in 0..seeds.len() {
        for j in 0..seeds.len() {
            let (ga, gb) = (mask(seeds[i].1), mask(seeds[j].1));
            for t in [0, 1] {
                let (mut id_n, mut sh_n, mut sy_n) = (0u64, 0u64, 0u64);
                let (mut sh_r, mut sy_r) = (
                    std::collections::BTreeMap::new(),
                    std::collections::BTreeMap::new(),
                );
                for (sym, dx, dy, p) in &ps {
                    let (n, r) = accepted(p, ga, gb, t, &cols);
                    match (sym, dx, dy) {
                        (0, 0, 0) => id_n = n,
                        (0, _, _) => {
                            sh_n += n;
                            *sh_r.entry(r).or_insert(0) += 1;
                        }
                        _ => {
                            sy_n += n;
                            *sy_r.entry(r).or_insert(0) += 1;
                        }
                    }
                }
                let fmt = |m: &std::collections::BTreeMap<usize, usize>| {
                    m.iter()
                        .map(|(r, c)| format!("{r}×{c}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                println!(
                    "| {i} | {j} | {t} | {id_n} | {sh_n} | {} | {sy_n} | {} |",
                    fmt(&sh_r),
                    fmt(&sy_r)
                );
            }
        }
    }

    let low_rank: Vec<String> = ps
        .iter()
        .filter(|(sym, dx, dy, _)| *sym == 0 && (*dx, *dy) != (0, 0))
        .filter_map(|(_, dx, dy, p)| {
            let r = accepted(p, 0, 0, 0, &cols).1;
            (r < 29).then(|| format!("({dx}, {dy}): {r}"))
        })
        .collect();
    println!(
        "\nShifts whose ID-to-syndrome map has rank below 29 (dx, dy): rank: {}",
        low_rank.join("; ")
    );

    // Seeds B for which a low-rank shift of a reader of rakkan-poc accepts IDs of B at t = 0.
    println!("\nFor a reader of `{NAMESPACE}` and each shift whose map has rank r below 29: the seeds B (of 2³²) for which some ID of B \
is accepted at t = 0 through it, each then with 2^(32 − r) IDs.\n");
    println!("| Shift (dx, dy) | Rank r | Seeds B | IDs per such B |");
    println!("|---|---|---|---|");
    let ga = mask(poc);
    for (_, dx, dy, p) in ps
        .iter()
        .filter(|(sym, dx, dy, _)| *sym == 0 && (*dx, *dy) != (0, 0))
    {
        let w = Span::new(
            &(0..32)
                .map(|j| s_lin(apply(p, ell(1 << j))))
                .collect::<Vec<_>>(),
        );
        if w.rank() >= 29 {
            continue;
        }
        let n: Vec<u32> = (0..32)
            .map(|j| w.reduce(s_lin(apply(p, mask(1 << j))), 0).0)
            .collect();
        let v0 = w
            .reduce(s(apply(p, packet_coded(0, Code::Parity)) ^ ga), 0)
            .0;
        let ns = Span::new(&n);
        let seeds_b = if ns.solve(v0).is_some() {
            1u64 << (32 - ns.rank())
        } else {
            0
        };
        println!(
            "| ({dx}, {dy}) | {} | {seeds_b} | {} |",
            w.rank(),
            1u64 << (32 - w.rank())
        );
    }

    // Exact counts of seed differences at small coset distances: Q is 2-to-1 onto its image.
    println!(
        "\nNonzero seed differences (of 2³² − 1) whose coset distance is at most w, exactly: \
2 · (syndromes of weight-≤ w patterns in the image of Q) − 1.\n"
    );
    println!("| w | Syndromes of patterns of weight ≤ w | Of them in the image of Q | Seed differences |");
    println!("|---|---|---|---|");
    for wmax in 0..=3u8 {
        let syns: Vec<u32> = low
            .keys
            .iter()
            .zip(&low.weights)
            .filter(|(_, &w)| w <= wmax)
            .map(|(&k, _)| k)
            .collect();
        let inside = syns.iter().filter(|&&y| q_span.solve(y).is_some()).count();
        println!(
            "| {wmax} | {} | {inside} | {} |",
            syns.len(),
            2 * inside - 1
        );
    }

    // Half-chip offsets (chips of 2 or more pixels): a block straddles 2 (or 4) chips, whose
    // signs add; a position whose chips cancel is read as noise (a free bit).
    println!("\n## Half-chip offsets: probability that a reader of A accepts a mark of B\n");
    println!("A hypothesis whose sub-chip offset is half a chip reads each position as the sign of the sum of 2 neighbouring chips \
(along x or y) or 4 (both), at every one of the 64 shifts; positions where they cancel are free bits, taken as fair coins. \
Mean over {MIXED_IDS} random IDs of B of the probability that some of these 192 hypotheses passes, summed over them, against \
the fair-coin value 192 · N_t · 2⁻³².\n");
    println!("| A | B | t | Sum of probabilities | Fair-coin value | Ratio | Largest single probability |");
    println!("|---|---|---|---|---|---|---|");
    for i in 0..5 {
        for j in 0..5 {
            for t in [0, 1] {
                let (mut sum, mut top) = (0f64, 0f64);
                let mut x = 0x5eed_0000u32 ^ (i * 5 + j) as u32;
                for _ in 0..MIXED_IDS {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    for kind in 0..3 {
                        for dy in 0..8 {
                            for dx in 0..8 {
                                let p = mixed(
                                    mask(seeds[i].1),
                                    mask(seeds[j].1),
                                    x,
                                    dx,
                                    dy,
                                    kind,
                                    t,
                                    &cols,
                                );
                                sum += p;
                                top = top.max(p);
                            }
                        }
                    }
                }
                let mean = sum / MIXED_IDS as f64;
                let fair = 192.0 * if t == 0 { 1.0 } else { 65.0 } / 4_294_967_296.0;
                println!(
                    "| {i} | {j} | {t} | {mean:.3e} | {fair:.3e} | {:.1} | {top:.3e} |",
                    mean / fair
                );
            }
        }
    }
    let one = mixed(
        mask(seeds[0].1),
        mask(seeds[2].1),
        0x8120_5e14,
        5,
        6,
        1,
        1,
        &cols,
    );
    println!("\nSeed 2 marked with ID `0x81205e14`, read with seed 0 at radius 1 at chip shift (5, 6) and half a chip along y: {one:.3e}.");

    // 5. Random seed differences.
    let mut hist = [0usize; 12];
    let mut above = 0;
    for _ in 0..samples {
        let d = loop {
            let d = next();
            if d != 0 {
                break d;
            }
        };
        match coset_weight(&low, &cols, s_lin(mask(d)), 6) {
            Some(w) => hist[w as usize] += 1,
            None => above += 1,
        }
    }
    println!("\n## Coset distance of {samples} random nonzero seed differences (xorshift32 from 0x20261203)\n");
    println!("| Distance | Count |");
    println!("|---|---|");
    for (w, c) in hist.iter().enumerate().filter(|(_, c)| **c > 0) {
        println!("| {w} | {c} |");
    }
    if above > 0 {
        println!("| above 10 | {above} |");
    }

    // 6. Constructed seeds: the kernel of Q (the same set of valid words) and one at
    // coset distance 1 from rakkan-poc.
    println!("\n## Constructed seeds\n");
    for &k in &q_span.kernel {
        let (bf, delta) = brute_force(mask(poc) ^ mask(poc ^ k));
        println!("- Seed `{:#010x}` = `{poc:#010x}` ⊕ `{k:#010x}` (kernel of Q): coset distance {bf} from `{NAMESPACE}`, ID shift `{delta:#010x}`.", poc ^ k);
    }
    let (k, d) = (0..64)
        .find_map(|k| q_span.solve(cols[k]).map(|d| (k, d)))
        .expect("a single-bit syndrome in the image of Q");
    let bad = poc ^ d;
    let (bf, delta) = brute_force(mask(poc) ^ mask(bad));
    println!(
        "- Seed `{bad:#010x}` = `{poc:#010x}` ⊕ `{d:#010x}`: its mask differs from that of `{NAMESPACE}` by a packet difference \
         and payload bit {k}; coset distance {bf}, ID shift `{delta:#010x}`."
    );
}

/// Random IDs per pair in the half-chip table.
const MIXED_IDS: usize = 1000;

/// The probability that a reader of A (mask `ga`) at radius `t` accepts the mark of B (mask
/// `gb`) with `id`, read at chip shift `(dx, dy)` and half a chip along x (`kind` 0), y (1)
/// or both (2): each position reads the sign of the sum of its window of chips, and a zero
/// sum is a fair coin.
#[allow(clippy::too_many_arguments)]
fn mixed(
    ga: u64,
    gb: u64,
    id: u32,
    dx: usize,
    dy: usize,
    kind: usize,
    t: u32,
    cols: &[u32; 64],
) -> f64 {
    let word = packet_coded(id, Code::Parity) ^ gb;
    let sign = |k: usize| {
        if (word >> (63 - k)) & 1 == 1 {
            -1i32
        } else {
            1
        }
    };
    let window: &[(usize, usize)] = match kind {
        0 => &[(0, 0), (1, 0)],
        1 => &[(0, 0), (0, 1)],
        _ => &[(0, 0), (1, 0), (0, 1), (1, 1)],
    };
    let (mut read, mut free) = (0u64, Vec::new());
    // `k` is the tile position: it also gives (u, v) and the bit.
    #[allow(clippy::needless_range_loop)]
    for k in 0..64 {
        let (u, v) = (k % 8 + dx, k / 8 + dy);
        let sum: i32 = window
            .iter()
            .map(|&(a, b)| sign((u + a) % 8 + 8 * ((v + b) % 8)))
            .sum();
        if sum == 0 {
            free.push(cols[k]);
        } else if sum < 0 {
            read |= 1 << (63 - k);
        }
    }
    let span = Span::new(&free);
    let v = s(read ^ ga);
    let targets = std::iter::once(0).chain(if t >= 1 { cols.to_vec() } else { vec![] });
    let n = targets.filter(|&sig| span.solve(sig ^ v).is_some()).count();
    n as f64 / (1u64 << span.rank()) as f64
}

/// `Q · d` for a seed difference `d`.
fn q_span_apply(q: &[u32], d: u32) -> u32 {
    (0..32).filter(|j| d >> j & 1 == 1).fold(0, |a, j| a ^ q[j])
}
