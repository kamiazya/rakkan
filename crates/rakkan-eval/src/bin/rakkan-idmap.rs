//! Reversible maps from logical IDs to issuable physical IDs: the prototype of
//! `docs/contributing/results/2026-12-12-id-mapping.md`.
//!
//! usage: rakkan-idmap [REPEATS]
//!
//! A physical ID is a 32-bit word that is embedded. The issuable IDs are those that a
//! profile's per-ID criteria do not exclude (for example the 102 IDs of level `L` that read as
//! another ID): in the terms of `docs/reference/valid-id-space.md`, the evidence-supported set
//! `E(Π, ℓ)`. This program compares three ways to number `E` with logical IDs
//! `0, 1, …, |E| − 1`:
//!
//! 1. **stream**: the way the research tool `rakkan-tiles marked` issues: the `n`-th issuable
//!    ID of a seeded xorshift32 stream (rejection sampling). The inverse replays the stream.
//! 2. **rank**: the `n`-th issuable ID in increasing order, from the sorted table of excluded
//!    IDs (enumerative rank/unrank). Both directions are a binary search in the table.
//! 3. **rank + walk**: rank, then a keyed permutation of the 32-bit words restricted to the
//!    issuable IDs by cycle walking, meant to keep consecutive logical IDs from giving
//!    neighbouring physical IDs (not measured).
//!
//! It prints, as Markdown, the cost of each direction for excluded sets of the sizes the
//! results report. The excluded sets here are drawn uniformly at random: the real sets for the
//! risk thresholds have not been computed (see the report). Nothing here is used by the
//! embedding, the detector or any issuer, and the permutation is not a cipher.

use std::time::Instant;

/// A universe of `2^bits` physical IDs minus a sorted table of excluded ones.
struct Table {
    bits: u32,
    excluded: Vec<u32>,
}

impl Table {
    fn new(bits: u32, mut excluded: Vec<u32>) -> Table {
        assert!((1..=32).contains(&bits));
        excluded.sort_unstable();
        excluded.dedup();
        assert!(
            excluded.last().is_none_or(|&e| u64::from(e) < 1 << bits),
            "excluded ID outside the universe"
        );
        Table { bits, excluded }
    }

    fn mask(&self) -> u32 {
        (((1u64 << self.bits) - 1) & u64::from(u32::MAX)) as u32
    }

    /// `|E|`, the number of issuable IDs: the largest logical domain any injective map can have.
    fn size(&self) -> u64 {
        (1u64 << self.bits) - self.excluded.len() as u64
    }

    fn issuable(&self, p: u32) -> bool {
        p <= self.mask() && self.excluded.binary_search(&p).is_err()
    }

    /// The `l`-th issuable ID in increasing order; `None` once the IDs are used up.
    fn unrank(&self, l: u64) -> Option<u32> {
        if l >= self.size() {
            return None;
        }
        // `e_i − i` is the number of issuable IDs below `e_i`, nondecreasing in `i`; the
        // excluded IDs below the answer are exactly those with `e_i − i ≤ l`.
        let (mut lo, mut hi) = (0, self.excluded.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if u64::from(self.excluded[mid]) - mid as u64 <= l {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Some((l + lo as u64) as u32)
    }

    /// The logical ID of an issuable `p`; `None` for an excluded or out-of-range `p`.
    fn rank(&self, p: u32) -> Option<u64> {
        if p > self.mask() {
            return None;
        }
        match self.excluded.binary_search(&p) {
            Ok(_) => None,
            Err(k) => Some(u64::from(p) - k as u64),
        }
    }
}

/// A keyed permutation of the `bits`-bit words: a xorshift step, then XOR with the key.
/// Invertible, not a cipher; it stands in for a keyed format-preserving permutation.
struct Perm {
    bits: u32,
    key: u32,
    shifts: (u32, u32, u32),
}

impl Perm {
    fn new(bits: u32, key: u32) -> Perm {
        let shifts = if bits == 32 {
            (13, 17, 5)
        } else {
            (
                bits.div_ceil(3).max(1),
                (bits / 2).max(1),
                (bits / 5).max(1),
            )
        };
        Perm {
            bits,
            key: key & mask_of(bits),
            shifts,
        }
    }

    fn forward(&self, mut x: u32) -> u32 {
        let m = mask_of(self.bits);
        let (a, b, c) = self.shifts;
        x ^= shl(x, a) & m;
        x ^= x >> b;
        x ^= shl(x, c) & m;
        x ^ self.key
    }

    fn backward(&self, y: u32) -> u32 {
        let m = mask_of(self.bits);
        let (a, b, c) = self.shifts;
        let mut x = y ^ self.key;
        x = undo(x, |t| shl(t, c) & m, self.bits);
        x = undo(x, |t| t >> b, self.bits);
        undo(x, |t| shl(t, a) & m, self.bits)
    }
}

fn mask_of(bits: u32) -> u32 {
    (((1u64 << bits) - 1) & u64::from(u32::MAX)) as u32
}

fn shl(x: u32, s: u32) -> u32 {
    x.checked_shl(s).unwrap_or(0)
}

/// Inverts `y = x ^ f(x)` for a shift `f` by fixed-point iteration (`bits` rounds suffice).
fn undo(y: u32, f: impl Fn(u32) -> u32, bits: u32) -> u32 {
    let mut x = y;
    for _ in 0..bits {
        x = y ^ f(x);
    }
    x
}

/// Cycle walking: apply `step` until the result is issuable. From an issuable ID it ends,
/// since the cycle of the permutation through it returns to it; the restriction is then a
/// permutation of the issuable IDs (Black and Rogaway, CT-RSA 2002). Returns the ID and
/// the number of steps.
fn walk(t: &Table, p: u32, step: impl Fn(u32) -> u32) -> (u32, u32) {
    let (mut q, mut n) = (step(p), 1);
    while !t.issuable(q) {
        q = step(q);
        n += 1;
    }
    (q, n)
}

/// Logical to physical by rank, then walk.
fn encode(t: &Table, perm: &Perm, l: u64) -> Option<u32> {
    t.unrank(l).map(|p| walk(t, p, |x| perm.forward(x)).0)
}

/// Physical to logical, the inverse of `encode`.
fn decode(t: &Table, perm: &Perm, p: u32) -> Option<u64> {
    if !t.issuable(p) {
        return None;
    }
    t.rank(walk(t, p, |x| perm.backward(x)).0)
}

fn xorshift(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}

/// The first `n` issuable IDs of the xorshift32 stream from `seed` (as `rakkan-tiles marked` issues).
fn stream_issue(t: &Table, seed: u32, n: usize) -> Vec<u32> {
    let mut x = seed;
    (0..n)
        .map(|_| loop {
            let id = xorshift(&mut x);
            if t.issuable(id) {
                break id;
            }
        })
        .collect()
}

/// The index of `p` among the issuable IDs of the stream, replaying at most `limit` draws.
fn stream_index(t: &Table, seed: u32, p: u32, limit: u64) -> Option<u64> {
    let (mut x, mut i) = (seed, 0);
    for _ in 0..limit {
        let id = xorshift(&mut x);
        if id == p {
            return t.issuable(p).then_some(i);
        }
        if t.issuable(id) {
            i += 1;
        }
    }
    None
}

fn splitmix(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// `n` distinct uniformly random IDs of `bits` bits.
fn random_excluded(bits: u32, n: usize, seed: u64) -> Vec<u32> {
    let mut s = seed;
    let mut v = Vec::with_capacity(n);
    while v.len() < n {
        v.extend((v.len()..n).map(|_| (splitmix(&mut s) as u32) & mask_of(bits)));
        v.sort_unstable();
        v.dedup();
    }
    v
}

fn ns(started: Instant, ops: u64) -> f64 {
    started.elapsed().as_nanos() as f64 / ops as f64
}

fn main() {
    let repeats: usize = std::env::args()
        .nth(1)
        .map_or(3, |a| a.parse().expect("REPEATS"));
    const OPS: u64 = 1_000_000;
    let two32 = (1u64 << 32) as f64;
    // Sizes of the excluded sets in `2026-12-04-smooth-packets.md`: at L the 102 IDs alone and
    // with T = 88 (both exhaustive counts); at M and H, T = 88 with θ = 1e-3 or 1e-4 (sample
    // estimates of the fraction, as counts over 2^32).
    let cases: [(&str, usize); 5] = [
        ("none", 0),
        ("L: the 102 IDs", 102),
        ("L: T = 88 and the 102 IDs", 177_589),
        ("M, H: T = 88, θ = 1e-3", (1.99e-4 * two32).round() as usize),
        ("M, H: T = 88, θ = 1e-4", (4.80e-3 * two32).round() as usize),
    ];
    println!("# Logical to physical ID maps\n");
    println!("{OPS} operations per cell, {repeats} repeats; excluded sets drawn uniformly at random (seed 0x38).\n");
    println!("| excluded set | size | bits lost | table bytes | unrank ns | rank ns | walk steps (mean) | rank+walk ns | walk inverse + rank ns | stream: draws per issue | stream inverse at index 10^6, ms |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for (name, n) in cases {
        let t = Table::new(32, random_excluded(32, n, 0x38));
        let perm = Perm::new(32, 0x2026_1212);
        let lost = -(t.size() as f64 / two32).log2() + 0.0;
        for r in 0..repeats {
            let mut s = 0x1000 + r as u64;
            let ls: Vec<u64> = (0..OPS).map(|_| splitmix(&mut s) % t.size()).collect();
            let started = Instant::now();
            let ps: Vec<u32> = ls.iter().map(|&l| t.unrank(l).unwrap()).collect();
            let unrank_ns = ns(started, OPS);
            let started = Instant::now();
            let back: u64 = ps.iter().map(|&p| t.rank(p).unwrap()).sum();
            let rank_ns = ns(started, OPS);
            assert_eq!(back, ls.iter().sum::<u64>());
            let steps: u64 = ps
                .iter()
                .map(|&p| u64::from(walk(&t, p, |x| perm.forward(x)).1))
                .sum();
            let started = Instant::now();
            let qs: Vec<u32> = ls.iter().map(|&l| encode(&t, &perm, l).unwrap()).collect();
            let enc_ns = ns(started, OPS);
            let started = Instant::now();
            let back: u64 = qs.iter().map(|&q| decode(&t, &perm, q).unwrap()).sum();
            let dec_ns = ns(started, OPS);
            assert_eq!(back, ls.iter().sum::<u64>());
            let mut x = 0x2026_1205u32;
            let draws = (0..OPS).filter(|_| t.issuable(xorshift(&mut x))).count();
            let issued = stream_issue(&t, 0x2026_1205, 1_000_001);
            let started = Instant::now();
            let i = stream_index(&t, 0x2026_1205, issued[1_000_000], u64::MAX).unwrap();
            let inv_ms = started.elapsed().as_secs_f64() * 1e3;
            assert_eq!(i, 1_000_000);
            println!(
                "| {name} (repeat {r}) | {} | {lost:.2e} | {} | {unrank_ns:.1} | {rank_ns:.1} | {:.6} | {enc_ns:.1} | {dec_ns:.1} | {:.6} | {inv_ms:.2} |",
                t.excluded.len(),
                t.excluded.len() * 4,
                steps as f64 / OPS as f64,
                OPS as f64 / draws as f64,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Small universes, every ID checked; the oracle is the issuable IDs listed by a filter.
    fn small_tables() -> Vec<Table> {
        let bits = 10;
        let all: Vec<u32> = (0..1 << bits).collect();
        let mut v = vec![
            Table::new(bits, vec![]),
            Table::new(bits, vec![0]),
            Table::new(bits, vec![(1 << bits) - 1]),
            Table::new(bits, (0..1 << bits).filter(|&x| x != 517).collect()),
            Table::new(bits, all.clone()),
            Table::new(bits, (0..100).collect()),
        ];
        for (n, seed) in [(1, 1), (7, 2), (102, 3), (512, 4), (1000, 5)] {
            v.push(Table::new(bits, random_excluded(bits, n, seed)));
        }
        v.push(Table::new(1, vec![1]));
        v.push(Table::new(3, vec![2, 3, 5]));
        v
    }

    fn oracle(t: &Table) -> Vec<u32> {
        (0..=t.mask())
            .filter(|p| t.excluded.binary_search(p).is_err())
            .collect()
    }

    #[test]
    fn rank_and_unrank_round_trip_on_every_id() {
        for t in small_tables() {
            let adm = oracle(&t);
            assert_eq!(adm.len() as u64, t.size());
            for (l, &p) in adm.iter().enumerate() {
                assert_eq!(
                    t.unrank(l as u64),
                    Some(p),
                    "unrank, bits {} excluded {}",
                    t.bits,
                    t.excluded.len()
                );
                assert_eq!(t.rank(p), Some(l as u64));
            }
            for p in 0..=t.mask() {
                assert_eq!(t.rank(p).is_some(), t.issuable(p));
            }
            // Exhaustion: no logical ID beyond the size has a physical ID.
            assert_eq!(t.unrank(t.size()), None);
            assert_eq!(t.unrank(u64::MAX), None);
        }
    }

    #[test]
    fn the_permutation_is_inverted_on_every_word() {
        for bits in [1, 2, 3, 5, 10, 16] {
            for key in [0, 1, 0xdead_beef] {
                let perm = Perm::new(bits, key);
                let mut seen = vec![false; 1 << bits];
                for x in 0..=mask_of(bits) {
                    let y = perm.forward(x);
                    assert!(y <= mask_of(bits));
                    assert!(!seen[y as usize], "not injective, bits {bits}");
                    seen[y as usize] = true;
                    assert_eq!(perm.backward(y), x);
                }
            }
        }
        let perm = Perm::new(32, 0x2026_1212);
        let mut s = 7;
        for _ in 0..100_000 {
            let x = splitmix(&mut s) as u32;
            assert_eq!(perm.backward(perm.forward(x)), x);
        }
    }

    #[test]
    fn rank_and_walk_is_a_bijection_onto_the_issuable_ids() {
        for t in small_tables() {
            let perm = Perm::new(t.bits, 0x38);
            let adm = oracle(&t);
            let mut image: Vec<u32> = (0..t.size())
                .map(|l| encode(&t, &perm, l).unwrap())
                .collect();
            for (l, &q) in image.iter().enumerate() {
                assert_eq!(decode(&t, &perm, q), Some(l as u64));
            }
            image.sort_unstable();
            assert_eq!(image, adm, "image is not the issuable set");
            assert_eq!(encode(&t, &perm, t.size()), None);
            for &e in &t.excluded {
                assert_eq!(decode(&t, &perm, e), None);
            }
        }
    }

    #[test]
    fn full_width_round_trip_on_a_sample() {
        let t = Table::new(32, random_excluded(32, 100_000, 9));
        let perm = Perm::new(32, 0x2026_1212);
        let mut s = 11;
        for l in [0, 1, t.size() - 1]
            .into_iter()
            .chain((0..100_000).map(|_| splitmix(&mut s) % t.size()))
        {
            let p = t.unrank(l).unwrap();
            assert!(t.issuable(p));
            assert_eq!(t.rank(p), Some(l));
            let q = encode(&t, &perm, l).unwrap();
            assert!(t.issuable(q));
            assert_eq!(decode(&t, &perm, q), Some(l));
        }
        assert_eq!(t.unrank(t.size()), None);
        let full = Table::new(32, vec![]);
        assert_eq!(full.size(), 1 << 32);
        assert_eq!(full.unrank((1 << 32) - 1), Some(u32::MAX));
        assert_eq!(full.rank(u32::MAX), Some((1 << 32) - 1));
    }

    #[test]
    fn the_stream_is_inverted_by_replay() {
        let t = Table::new(32, random_excluded(32, 1_000_000, 13));
        let issued = stream_issue(&t, 0x2026_1205, 10_000);
        let mut sorted = issued.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), issued.len());
        for (i, &p) in issued.iter().enumerate() {
            assert!(t.issuable(p));
            assert_eq!(stream_index(&t, 0x2026_1205, p, u64::MAX), Some(i as u64));
        }
    }

    /// Negative control: "use the logical ID, and step to the next issuable ID when it is
    /// excluded" is not injective as soon as one ID is excluded, which the checks above would
    /// catch if it were used as `unrank`.
    #[test]
    fn skipping_forward_collides() {
        let t = Table::new(10, vec![5]);
        let skip = |l: u32| (l..).find(|&p| t.issuable(p)).unwrap();
        assert_eq!(skip(5), skip(6));
        assert_ne!(t.unrank(5), t.unrank(6));
    }
}
