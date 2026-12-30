//! GF(2) algebra of the parity packet, the chip mask and the maps of the tile, shared by the
//! research tools `rakkan-seeds` and `rakkan-separation`. Nothing here is used by the
//! embedding or the detector.

// Each tool uses a part of this module.
#![allow(dead_code)]

use core::num::NonZeroU32;
use rakkan_detect::internals::syndrome;
use rakkan_format::{internals::packet_coded, Code, Key};

/// The 64 chips of `seed` in packet order: chip `k` at bit `63 − k`. 0 for seed 0.
pub fn mask(seed: u32) -> u64 {
    NonZeroU32::new(seed).map_or(0, |s| {
        let k = Key::from_seed(s);
        (k.g0 as u64) << 32 | k.g1 as u64
    })
}

/// The syndrome of the parity code (head and CRC mismatch), and its linear part.
pub fn s(x: u64) -> u32 {
    syndrome(x, Code::Parity)
}
pub fn s_lin(x: u64) -> u32 {
    s(x) ^ s(0)
}

/// `ℓ(id) = packet(id) ⊕ packet(0)`: the linear part of the valid packets.
pub fn ell(id: u32) -> u64 {
    packet_coded(id, Code::Parity) ^ packet_coded(0, Code::Parity)
}

/// An XOR basis of the span of `u32` columns, each with the combination of inputs it is.
pub struct Span {
    pub rows: Vec<(u32, u32)>,
    /// Nonzero combinations of the columns that sum to 0.
    pub kernel: Vec<u32>,
}

impl Span {
    pub fn new(cols: &[u32]) -> Span {
        let mut sp = Span {
            rows: Vec::new(),
            kernel: Vec::new(),
        };
        for (j, &c) in cols.iter().enumerate() {
            let (v, combo) = sp.reduce(c, 1 << j);
            if v == 0 {
                sp.kernel.push(combo);
            } else {
                sp.rows.push((v, combo));
                sp.rows.sort_by_key(|r| core::cmp::Reverse(r.0));
            }
        }
        sp
    }
    /// Reduces `v` (with its combination) by the basis, highest bits first.
    pub fn reduce(&self, mut v: u32, mut combo: u32) -> (u32, u32) {
        for &(r, c) in &self.rows {
            if v ^ r < v {
                v ^= r;
                combo ^= c;
            }
        }
        (v, combo)
    }
    pub fn rank(&self) -> usize {
        self.rows.len()
    }
    /// Some `x` with `Σ x_j cols[j] = y`, if `y` is in the span.
    pub fn solve(&self, y: u32) -> Option<u32> {
        let (v, combo) = self.reduce(y, 0);
        (v == 0).then_some(combo)
    }
}

/// The syndrome change of flipping payload bit `k`, for every `k`.
pub fn columns() -> [u32; 64] {
    core::array::from_fn(|k| s_lin(1u64 << (63 - k)))
}

/// Open-addressing map from syndrome to the least weight of a pattern of weight ≤ 4 with it.
pub struct Low {
    pub keys: Vec<u32>,
    pub weights: Vec<u8>,
}

pub const EMPTY: u8 = u8::MAX;

impl Low {
    pub fn new(cols: &[u32; 64]) -> Low {
        let mut t = Low {
            keys: vec![0; 1 << 21],
            weights: vec![EMPTY; 1 << 21],
        };
        fn walk(t: &mut Low, cols: &[u32; 64], from: usize, left: u32, w: u8, s: u32) {
            t.insert(s, w);
            if left == 0 {
                return;
            }
            for k in from..64 {
                walk(t, cols, k + 1, left - 1, w + 1, s ^ cols[k]);
            }
        }
        walk(&mut t, cols, 0, 4, 0, 0);
        t
    }
    pub fn slot(&self, s: u32) -> usize {
        (s.wrapping_mul(0x9E37_79B1) >> 11) as usize
    }
    pub fn insert(&mut self, s: u32, w: u8) {
        let mut i = self.slot(s);
        loop {
            if self.weights[i] == EMPTY {
                self.keys[i] = s;
                self.weights[i] = w;
                return;
            }
            if self.keys[i] == s {
                self.weights[i] = self.weights[i].min(w);
                return;
            }
            i = (i + 1) & (self.keys.len() - 1);
        }
    }
    pub fn get(&self, s: u32) -> Option<u8> {
        let mut i = self.slot(s);
        loop {
            if self.weights[i] == EMPTY {
                return None;
            }
            if self.keys[i] == s {
                return Some(self.weights[i]);
            }
            i = (i + 1) & (self.keys.len() - 1);
        }
    }
}

/// The least weight of a pattern with syndrome `target`, exact up to `4 + max_outer`; `None`
/// above. A lightest pattern of weight `W` splits into `W − 4` outer bits and 4 looked up.
pub fn coset_weight(low: &Low, cols: &[u32; 64], target: u32, max_outer: u32) -> Option<u32> {
    let mut best = u32::MAX;
    for j in 0..=max_outer {
        fn outer(
            low: &Low,
            cols: &[u32; 64],
            from: usize,
            left: u32,
            s: u32,
            j: u32,
            best: &mut u32,
        ) {
            if left == 0 {
                if let Some(w) = low.get(s) {
                    *best = (*best).min(j + w as u32);
                }
                return;
            }
            for k in from..64 {
                outer(low, cols, k + 1, left - 1, s ^ cols[k], j, best);
            }
        }
        outer(low, cols, 0, j, target, j, &mut best);
        if best <= j + 4 {
            return Some(best);
        }
    }
    None
}

/// The least `popcount(d ⊕ ℓ(id))` over all `2³²` IDs, and an ID that reaches it, by
/// enumerating the IDs in Gray-code order on 4 threads. Independent of [`coset_weight`].
pub fn brute_force(d: u64) -> (u32, u32) {
    let basis: Vec<u64> = (0..32).map(|j| ell(1 << j)).collect();
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4u32)
            .map(|top| {
                let basis = &basis;
                sc.spawn(move || {
                    // IDs whose two top bits are `top`, the 30 low bits in Gray order.
                    let mut id = top << 30;
                    let mut x = d
                        ^ (0..32)
                            .filter(|j| id >> j & 1 == 1)
                            .fold(0, |a, j| a ^ basis[j]);
                    let mut best = (x.count_ones(), id);
                    for i in 1u32..1 << 30 {
                        let j = i.trailing_zeros() as usize;
                        x ^= basis[j];
                        id ^= 1 << j;
                        let w = x.count_ones();
                        if w < best.0 {
                            best = (w, id);
                        }
                    }
                    best
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).min().unwrap()
    })
}

/// A map of the 64 tile positions: `r_k = w_{π(k)}`.
pub type Perm = [usize; 64];

/// The 8 symmetries of the square tile (identity first), each followed by every one of the
/// 64 cyclic shifts: 512 maps, the identity first.
pub fn perms() -> Vec<(usize, usize, usize, Perm)> {
    let sym = |t: usize, u: usize, v: usize| -> (usize, usize) {
        match t {
            0 => (u, v),
            1 => (7 - u, v),
            2 => (u, 7 - v),
            3 => (7 - u, 7 - v),
            4 => (v, u),
            5 => (7 - v, u),
            6 => (v, 7 - u),
            _ => (7 - v, 7 - u),
        }
    };
    let mut out = Vec::new();
    for t in 0..8 {
        for dy in 0..8 {
            for dx in 0..8 {
                let p: Perm = core::array::from_fn(|k| {
                    let (u, v) = sym(t, k % 8, k / 8);
                    (u + dx) % 8 + 8 * ((v + dy) % 8)
                });
                out.push((t, dx, dy, p));
            }
        }
    }
    out
}

pub fn apply(p: &Perm, w: u64) -> u64 {
    (0..64).fold(0, |r, k| r | ((w >> (63 - p[k])) & 1) << (63 - k))
}

/// All `2^m` combinations of `gens`, combination `j` at index `j`.
pub fn combinations(gens: &[u32]) -> Vec<u32> {
    (0..1u32 << gens.len())
        .map(|j| {
            gens.iter()
                .enumerate()
                .filter(|(i, _)| j >> i & 1 == 1)
                .fold(0, |a, (_, &g)| a ^ g)
        })
        .collect()
}

/// The IDs of format B (mask `gb`) that a reader of format A (mask `ga`) accepts within
/// radius `t` (0 or 1) when its bit `k` reads B's bit `p[k]`: one solution per accepted
/// syndrome; every one stands for `2^(32 − rank)` IDs, itself plus the kernel of `span`,
/// the span of the ID's map to the syndrome through `p`.
pub fn aliases(span: &Span, p: &Perm, ga: u64, gb: u64, t: u32, cols: &[u32; 64]) -> Vec<u32> {
    let v = s(apply(p, packet_coded(0, Code::Parity) ^ gb) ^ ga);
    let singles = if t >= 1 { &cols[..] } else { &[] };
    std::iter::once(0)
        .chain(singles.iter().copied())
        .filter_map(|sig| span.solve(sig ^ v))
        .collect()
}

/// The span of the map from B's ID to the syndrome A reads through `p`.
pub fn id_span(p: &Perm) -> Span {
    Span::new(
        &(0..32)
            .map(|j| s_lin(apply(p, ell(1 << j))))
            .collect::<Vec<_>>(),
    )
}

/// Every ID a solution of [`aliases`] stands for.
pub fn expand(span: &Span, id: u32) -> Vec<u32> {
    combinations(&span.kernel)
        .into_iter()
        .map(|k| id ^ k)
        .collect()
}

/// An XOR basis indexed by leading bit.
pub struct Basis([u32; 32]);

impl Basis {
    pub fn new() -> Basis {
        Basis([0; 32])
    }
    pub fn reduce(&self, mut v: u32) -> u32 {
        while v != 0 {
            let lead = 31 - v.leading_zeros() as usize;
            if self.0[lead] == 0 {
                return v;
            }
            v ^= self.0[lead];
        }
        0
    }
    /// Adds `v`; true if it raised the rank.
    pub fn insert(&mut self, v: u32) -> bool {
        let v = self.reduce(v);
        if v == 0 {
            return false;
        }
        self.0[31 - v.leading_zeros() as usize] = v;
        true
    }
}

/// The expected number of packets that pass at radius `t` (0 or 1) when the read word's
/// strong positions read `w` and its `weak` ones (bit `63 − k` for position `k`) are fair
/// coins: `2^(−ρ) ([s(W) ∈ V] (1 + m) + #{j strong : s(W) ⊕ col_j ∈ V})` at `t = 1`, with `V`
/// the span of the `m` weak columns and `ρ` its rank (the model of `rakkan-phases`).
pub fn phase_passes(w: u64, weak: u64, t: u32, cols: &[u32; 64]) -> f64 {
    let (mut basis, mut rank) = (Basis::new(), 0);
    let m = weak.count_ones();
    for k in (0..64).filter(|&k| (weak >> (63 - k)) & 1 == 1) {
        rank += i32::from(basis.insert(cols[k]));
    }
    let s0 = s(w);
    let mut n = 0u64;
    if basis.reduce(s0) == 0 {
        n += if t >= 1 { 1 + m as u64 } else { 1 };
    }
    if t >= 1 {
        n += (0..64)
            .filter(|&k| (weak >> (63 - k)) & 1 == 0 && basis.reduce(s0 ^ cols[k]) == 0)
            .count() as u64;
    }
    n as f64 * 2f64.powi(-rank)
}

/// The risk of one phase (the module doc of `rakkan-phases`): the expected number of IDs
/// other than the one with packet `own` that pass at radius `t` (0 or 1) when the strong
/// positions read `w` and the `weak` ones are fair coins.
pub fn phase_risk(w: u64, weak: u64, own: u64, t: u32, cols: &[u32; 64]) -> f64 {
    let m = weak.count_ones();
    let d = (own ^ w) & !weak;
    let own_term = match (d.count_ones(), t) {
        (0, 0) => 1.0,
        (0, _) => 1.0 + m as f64,
        (1, 1..) => 1.0,
        _ => 0.0,
    } * 2f64.powi(-(m as i32));
    phase_passes(w, weak, t, cols) - own_term
}

/// The packet within radius `t` (0 or 1) of the whole word `w`, if there is one.
pub fn nearest_packet(w: u64, t: u32, cols: &[u32; 64]) -> Option<u64> {
    let s0 = s(w);
    Some(if s0 == 0 {
        w
    } else {
        w ^ 1 << (63 - (0..64).find(|&k| t >= 1 && cols[k] == s0)?)
    })
}
