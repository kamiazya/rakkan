//! Second passing IDs at phases off the embedding, computed from the key and the ID alone:
//! the issuer-side model of `docs/contributing/results/2026-12-04-risky-ids.md`.
//!
//! usage:
//!   rakkan-phases sample N [SEED] [THREADS]   the risk of N IDs drawn from SEED (xorshift32),
//!                                             as Markdown: its distribution, the IDs an
//!                                             issuer would avoid at each threshold, cost
//!   rakkan-phases exact                       the IDs whose tile, shifted by whole chips, is
//!                                             read as another valid packet: all 2³² IDs
//!   rakkan-phases smooth                      the smoothness of every ID's sign pattern, all
//!                                             2³² IDs (the unmarked false positive)
//!   rakkan-phases structural [MEMBERS] [THREADS]
//!                                             the two structural criteria (a whole-chip
//!                                             shift read as another packet; smoothness at
//!                                             least 88) for each current format and MEMBERS
//!                                             (default 0,11,38), all 2³² IDs: each count,
//!                                             the overlap, the partner groups and negative
//!                                             controls (`docs/contributing/results/2026-12-12-structural-counts.md`)
//!   rakkan-phases id ID                       the phases of one ID with a nonzero risk or a
//!                                             whole-word phase, and its smoothness
//!   rakkan-phases stream EVAL_SEED COUNT MODE [THETA] [THREADS]
//!                                             COUNT IDs of the harness's stream from EVAL_SEED
//!                                             (`rakkan-eval --eval-seed`): MODE `avoid` skips
//!                                             the IDs an issuer avoids at THETA (risk at
//!                                             least THETA, or a whole-word phase), `risky`
//!                                             keeps only those; one ID per line, for
//!                                             `rakkan-eval --ids`; MODE `all` lists every
//!                                             ID with its risk (THETA ignored)
//!   rakkan-phases issue LEVEL EVAL_SEED COUNT T THETA [THREADS]
//!                                             COUNT IDs of the same stream that an issuer
//!                                             gives out under both rules of
//!                                             `docs/contributing/results/2026-12-04-smooth-packets.md`: the
//!                                             smoothness of the sign pattern below T (129:
//!                                             no limit), and at level M or H a risk below
//!                                             THETA and no whole-word phase, at L no shifted
//!                                             tile read as another packet (THETA `none`: no
//!                                             risk rule); one ID per line, for `--ids`
//!   rakkan-phases shifts [MAX_R] [THREADS] [MEMBERS]
//!                                             whole-chip maps (the 63 cyclic shifts of the
//!                                             tile, and all 511 maps with the turns and
//!                                             mirrors), all 2³² IDs: the IDs whose moved mark
//!                                             is within `r` bits of another ID's packet, for
//!                                             MEMBERS (default 0,11,38) at `r ≤ MAX_R`
//!                                             (default 2), both packet codes; at MAX_R ≤ 2
//!                                             also every family member (parity code) (`docs/contributing/results/2026-12-05-shift-codes.md`)
//!   rakkan-phases shift-sample N [SEED] [THREADS] [MEMBERS] [hits]
//!                                             the same at all 1,023 phases of `c = 4` (the
//!                                             model below), for N IDs drawn from SEED and
//!                                             MEMBERS (default 0,11,38): the whole model word, and
//!                                             the strong positions alone, within `r ≤ 2`; with `hits`, also
//!                                             every (member, ID) of the sub-chip, whole-word
//!                                             count at `r ≤ 2`
//!   rakkan-phases invariant [THREADS]         codes invariant under the tile's shifts: why
//!                                             the horizontal shifts of the packet code have
//!                                             low rank, the monomial ideals of the 8 × 8
//!                                             torus, a sample of other ideals, keys whose
//!                                             shifted copy stays far from such a code, and
//!                                             the cyclic codes of the 7 × 9 torus (length
//!                                             63) (`docs/contributing/results/2026-12-05-shift-invariant-formats.md`)
//!   rakkan-phases conflicts MAX_R MAPS MEMBERS OUT [--threads N] [--spot N] [--smooth]
//!                                             conflict graphs between IDs at whole-chip maps
//!                                             (MAPS `shifts`, `all` or both, comma-separated;
//!                                             MEMBERS a list or a range `A..B`), all 2³² IDs:
//!                                             components, exact `α` per component, bounds,
//!                                             and the plan's checks; component classes go to
//!                                             the directory OUT. `--spot N`: the completeness
//!                                             spot check on N IDs; `--smooth`: also without
//!                                             the IDs of smoothness at least 88
//!   rakkan-phases stream-bounds MAX_R MAPS MEMBER [THREADS] [--budget SECONDS]
//!                                             the same at a radius whose edges are not
//!                                             stored: degrees, Caro–Wei, a matching, and an
//!                                             independent set by leaf removal, checked
//!   rakkan-phases conflict-controls [THREADS] the negative controls NC1 and NC2 of the plan
//!                                             (`docs/contributing/results/2026-12-12-conflict-graph-plan.md`)
//!
//! **The model.** At chip size `c` the detector reads `(8c)²` phases. Phase `(dx, dy)`, taken
//! relative to the embedding, splits into a sub-chip offset `(qx, qy) = (dx mod c, dy mod c)`
//! and a tile phase `(dx / c, dy / c)` in chips. Each block the detector sums covers
//! `(c − qx)(c − qy)`, `qx (c − qy)`, `(c − qx) qy` and `qx qy` pixels of up to four
//! neighbouring chips, so position `k` reads `r_k = Σ w s_j` over their embedded signs
//! `s_j = (−1)^(b_j ⊕ g_j)`. The prefilter and the tile mean subtract the same amount from
//! every position, `S / 64` of the aligned amplitude with `S = Σ_j s_j`, so in units of
//! `A / 64` (and up to the prefilter's division by the local variance) the detector sees
//! `v_k = (−1)^(g_k) (64 r_k / c² − S)`, and reads bit `k` as 1 where `v_k < 0`. This gives
//! the model word `W` of the phase. Positions with `r_k = 0` (the chips cancel) or `v_k = 0`
//! are **weak**: their read bit is decided by the image and the noise, and the model takes
//! it as a fair coin. The others are **strong** and are read as `W` says.
//!
//! **The risk** of a phase is the expected number of IDs other than the embedded one that
//! pass there, per trial, under that model: an ID passes when its packet agrees with the
//! read word up to the decoder's radius `t`. With `m` weak positions whose syndrome columns
//! span a space `V` of rank `ρ`, the packets that agree with `W` on the strong positions
//! are `W ⊕ e` for the `2^(m − ρ)` patterns `e` on the weak positions with syndrome `s(W)`
//! (if `s(W) ∈ V`), and those that differ at one strong position `j` the same with
//! `s(W) ⊕ col_j`. A packet of the first kind passes with probability `(1 + m) 2⁻ᵐ` at
//! `t = 1` (`2⁻ᵐ` at `t = 0`), of the second kind with `2⁻ᵐ`; so the risk is
//! `2^(−ρ) ([s(W) ∈ V] (1 + m) + #{j strong : s(W) ⊕ col_j ∈ V})` at `t = 1`, minus the
//! embedded ID's own term. A phase with no weak position has risk 0 or at least 1: its
//! strong word is itself within `t` bits of another packet, and every trial reads it.
//! **The risk of an ID** is the sum over the phases other than the embedding's (`(8c)² − 1`),
//! the expected number of other-ID passes per trial if every phase is decodable. Under the
//! fair-coin model of the spec every phase would add `N_t · 2⁻³²`.
//!
//! **Whole-word phases.** The weak bits are not fair coins on every image: where the image
//! adds little at a weak position, the detector reads the sign of the tile-mean term, which
//! `W` holds there. A phase whose whole `W`, weak positions included, is within `t` bits of
//! another packet then passes with that ID at every such trial; the risk above does not see
//! it, so it is counted apart ([`whole_word_other`]).
//!
//! Nothing here is used by the embedding or the detector.

mod gf2;

use gf2::{
    aliases, apply, columns, combinations, expand, id_span, mask, nearest_packet, perms,
    phase_risk, Basis, Perm, Span,
};
use rakkan_detect::internals::{smoothness, syndrome};
use rakkan_format::{internals::packet_coded, Code, TILE};
use rakkan_kernels::random::xorshift32::xorshift32_step;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// The seed of `rakkan-poc`.
const POC: u32 = 0xd597_6a94;
/// Seed of the IDs drawn by `sample` when none is given; not an evaluation seed of any report.
const SAMPLE_SEED: u32 = 0x7215_0001;

fn packet(id: u32) -> u64 {
    packet_coded(id, Code::Parity)
}

fn bit(w: u64, k: usize) -> u64 {
    (w >> (63 - k)) & 1
}

/// The model word `W` and the weak positions (bit `63 − k` for position `k`) of phase
/// `(dx, dy)` for the packet `p` embedded with chip mask `g` at chip size `chip`. At a weak
/// position with `v_k ≠ 0`, `W` has the sign of the tile-mean term alone.
pub fn read_model(g: u64, p: u64, chip: usize, dx: usize, dy: usize) -> (u64, u64) {
    let s: [i32; 64] = core::array::from_fn(|j| if bit(p ^ g, j) == 0 { 1 } else { -1 });
    let total: i32 = s.iter().sum();
    let (qx, px, qy, py) = (dx % chip, dx / chip, dy % chip, dy / chip);
    let (wx, wy) = (
        [(chip - qx) as i32, qx as i32],
        [(chip - qy) as i32, qy as i32],
    );
    let (mut w, mut weak) = (0u64, 0u64);
    for v in 0..TILE {
        for u in 0..TILE {
            let k = u + TILE * v;
            let mut r = 0i32;
            for (a, &wa) in wx.iter().enumerate() {
                for (b, &wb) in wy.iter().enumerate() {
                    r += wa * wb * s[(px + u + a) % TILE + TILE * ((py + v + b) % TILE)];
                }
            }
            let sign = if bit(g, k) == 0 { 1 } else { -1 };
            let value = sign * (r * 64 / (chip * chip) as i32 - total);
            if r == 0 || value == 0 {
                weak |= 1 << (63 - k);
            }
            if value < 0 {
                w |= 1 << (63 - k);
            }
        }
    }
    (w, weak)
}

/// The ID other than the one with packet `own` whose packet is within radius `t` of the
/// whole model word `w`, weak positions included: what a phase reads when the image adds
/// nothing to the tile-mean term.
pub fn whole_word_other(w: u64, own: u64, t: u32, cols: &[u32; 64]) -> Option<u32> {
    let p = nearest_packet(w, t, cols)?;
    (p != own).then_some((p >> 16) as u32)
}

/// One ID's risk at a chip size and radius: the sum over the phases other than the
/// embedding's, the largest phase risk and its phase, and the phases whose whole model word
/// is within `t` of another packet ([`whole_word_other`]).
#[derive(Clone, Copy, Debug)]
pub struct Risk {
    pub sum: f64,
    pub max: f64,
    pub at: (usize, usize),
    pub whole: u32,
}

pub fn id_risk(g: u64, id: u32, chip: usize, t: u32, cols: &[u32; 64]) -> Risk {
    let p = packet(id);
    let n = TILE * chip;
    let mut r = Risk {
        sum: 0.0,
        max: 0.0,
        at: (0, 0),
        whole: 0,
    };
    for dy in 0..n {
        for dx in 0..n {
            if (dx, dy) == (0, 0) {
                continue;
            }
            let (w, weak) = read_model(g, p, chip, dx, dy);
            let x = phase_risk(w, weak, p, t, cols);
            r.sum += x;
            r.whole += u32::from(whole_word_other(w, p, t, cols).is_some());
            if x > r.max {
                r = Risk {
                    max: x,
                    at: (dx, dy),
                    ..r
                };
            }
        }
    }
    r
}

/// The IDs of the stream from `seed` (the harness's `Prng`: xorshift32, with 0 replaced).
fn stream(seed: u32) -> impl Iterator<Item = u32> {
    let mut x = if seed == 0 { 0x9E37_79B9 } else { seed };
    std::iter::repeat_with(move || {
        x = xorshift32_step(x);
        x
    })
}

/// `f` over `ids` on `threads` threads, in order.
fn par_map<T: Send>(ids: &[u32], threads: usize, f: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let chunk = ids.len().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = ids
            .chunks(chunk)
            .map(|c| sc.spawn(|| c.iter().map(|&id| f(id)).collect::<Vec<T>>()))
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// Wilson 95 % interval of a proportion `k / n`.
fn wilson(k: usize, n: usize) -> (f64, f64) {
    let (z, n, p) = (1.96f64, n as f64, k as f64 / n as f64);
    let c = (p + z * z / (2.0 * n)) / (1.0 + z * z / n);
    let h = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / (1.0 + z * z / n);
    ((c - h).max(0.0), (c + h).min(1.0))
}

/// The fair-coin expectation of other-ID passes per trial over the phases off the embedding.
fn fair(chip: usize, t: u32) -> f64 {
    let n = (TILE * chip).pow(2) - 1;
    n as f64 * if t >= 1 { 65.0 } else { 1.0 } / 4_294_967_296.0
}

const THETAS: [f64; 8] = [1.0, 1e-2, 1e-3, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6];

fn sample(n: usize, seed: u32, threads: usize) {
    let (g, cols) = (mask(POC), columns());
    let ids: Vec<u32> = stream(seed).take(n).collect();
    println!("# Risk of {n} IDs drawn from the xorshift32 stream of `{seed:#010x}`\n");
    for (name, chip, t) in [("L", 1, 0), ("M and H", 4, 1)] {
        let start = Instant::now();
        let risks = par_map(&ids, threads, |id| id_risk(g, id, chip, t, &cols));
        let secs = start.elapsed().as_secs_f64();
        let total: f64 = risks.iter().map(|r| r.sum).sum();
        let mut sums: Vec<f64> = risks.iter().map(|r| r.sum).collect();
        sums.sort_by(|a, b| b.total_cmp(a));
        let top = |q: f64| {
            sums[..((n as f64 * q).ceil() as usize).max(1)]
                .iter()
                .sum::<f64>()
                / total
        };
        println!(
            "## Level {name} (`c = {chip}`, `t = {t}`, {} phases off the embedding)\n",
            (TILE * chip).pow(2) - 1
        );
        println!(
            "- Time: {secs:.1} s on {threads} threads, {:.2} ms of one thread per ID.",
            secs * threads as f64 / n as f64 * 1e3
        );
        println!(
            "- Mean risk per trial {:.3e}; fair-coin value {:.3e}; ratio {:.3}. Share of the total carried by the riskiest 0.1 % / 1 % / 10 % of IDs: {:.2} / {:.2} / {:.2}.",
            total / n as f64,
            fair(chip, t),
            total / n as f64 / fair(chip, t),
            top(0.001),
            top(0.01),
            top(0.1)
        );
        let certain = risks.iter().filter(|r| r.max >= 1.0).count();
        let (lo, hi) = wilson(certain, n);
        println!(
            "- IDs with a phase of risk at least 1 (a strong word within `t` bits of another packet, read at every trial): {certain} ({:.2e}, 95 % interval {lo:.2e}–{hi:.2e}).\n",
            certain as f64 / n as f64
        );
        let listed: Vec<String> = ids
            .iter()
            .zip(&risks)
            .filter(|(_, r)| r.max >= 1.0)
            .take(8)
            .map(|(id, r)| format!("{id} at {:?}", r.at))
            .collect();
        if !listed.is_empty() {
            println!("  The first of them: {}.\n", listed.join(", "));
        }
        let whole = risks.iter().filter(|r| r.whole > 0).count();
        let (lo, hi) = wilson(whole, n);
        println!(
            "- IDs with a phase whose whole model word (weak positions at the sign of the tile-mean term) is within `t` bits of another packet: {whole} ({:.2e}, 95 % interval {lo:.2e}–{hi:.2e}); such phases: {} in all.\n",
            whole as f64 / n as f64,
            risks.iter().map(|r| r.whole as u64).sum::<u64>()
        );
        println!("An issuer avoids an ID when its risk is at least θ or it has such a phase.\n");
        println!("| θ | IDs with risk at least θ | IDs avoided | Fraction avoided (95 % interval) | Share of the total risk removed | Mean risk of the rest, against the fair-coin value |\n|---|---|---|---|---|---|");
        for theta in THETAS {
            let by_risk = risks.iter().filter(|r| r.sum >= theta).count();
            let avoided = |r: &&Risk| r.sum >= theta || r.whole > 0;
            let k = risks.iter().filter(avoided).count();
            let removed: f64 = risks.iter().filter(avoided).map(|r| r.sum).sum();
            let (lo, hi) = wilson(k, n);
            let rest = if k < n {
                (total - removed) / (n - k) as f64 / fair(chip, t)
            } else {
                f64::NAN
            };
            println!("| {theta:.0e} | {by_risk} | {k} | {:.2e} ({lo:.2e}–{hi:.2e}) | {:.3} | {rest:.3} |", k as f64 / n as f64, removed / total);
        }
        // Both rules: the smooth sign patterns as well (`docs/contributing/results/2026-12-04-smooth-packets.md`).
        let smooth: Vec<u32> = ids.iter().map(|&id| smoothness(packet(id) ^ g)).collect();
        println!("\nIDs avoided with a smoothness at least T as well:\n\n| T | θ | IDs avoided | Fraction avoided (95 % interval) |\n|---|---|---|---|");
        for t_min in [129, 92, 88, 84] {
            for theta in [f64::INFINITY, 1e-3, 1e-4] {
                let k = risks
                    .iter()
                    .zip(&smooth)
                    .filter(|(r, &e)| {
                        e >= t_min || r.sum >= theta || (theta.is_finite() && r.whole > 0)
                    })
                    .count();
                let (lo, hi) = wilson(k, n);
                println!(
                    "| {t_min} | {theta:.0e} | {k} | {:.2e} ({lo:.2e}–{hi:.2e}) |",
                    k as f64 / n as f64
                );
            }
        }
        if chip > 1 {
            // Per sub-chip offset: mean weak positions and mean risk against fair coins.
            let classes = par_map(&ids[..n.min(2000)], threads, |id| {
                let p = packet(id);
                let mut c = [[0f64; 3]; 16];
                for dy in 0..TILE * chip {
                    for dx in 0..TILE * chip {
                        if (dx, dy) == (0, 0) {
                            continue;
                        }
                        let (w, weak) = read_model(g, p, chip, dx, dy);
                        let e = &mut c[dx % chip + chip * (dy % chip)];
                        e[0] += 1.0;
                        e[1] += weak.count_ones() as f64;
                        e[2] += phase_risk(w, weak, p, t, &cols);
                    }
                }
                c
            });
            println!("\nPer sub-chip offset, over the first {} IDs:\n\n| Offset | Mean weak positions | Mean risk per phase, against `65 · 2⁻³²` |\n|---|---|---|", n.min(2000));
            for q in 0..chip * chip {
                let (a, b, c) = classes.iter().fold((0.0, 0.0, 0.0), |acc, cl| {
                    (acc.0 + cl[q][0], acc.1 + cl[q][1], acc.2 + cl[q][2])
                });
                println!(
                    "| ({}, {}) | {:.2} | {:.3} |",
                    q % chip,
                    q / chip,
                    b / a,
                    c / a / (65.0 / 4_294_967_296.0)
                );
            }
        }
        println!();
    }
}

/// Every ID whose tile shifted by whole chips (one of the 63 shifts) is read within radius
/// `t` as the packet of another ID: by the algebra of `rakkan-separation`, all 2³² IDs.
fn exact() {
    let (g, cols) = (mask(POC), columns());
    println!(
        "# IDs whose tile, shifted by whole chips, reads as another valid packet (all 2³² IDs)\n"
    );
    println!("| Radius `t` | Level | IDs | Fraction |\n|---|---|---|---|");
    let mut listed = Vec::new();
    for (t, level) in [
        (0, "L (all its phases)"),
        (1, "M and H (the 63 phases at sub-chip offset (0, 0))"),
    ] {
        let mut ids = BTreeSet::new();
        for (sym, _, _, pi) in perms().iter().skip(1).take(63) {
            assert_eq!(*sym, 0);
            let span: Span = id_span(pi);
            for id in aliases(&span, pi, g, g, t, &cols) {
                ids.extend(expand(&span, id));
            }
        }
        // The model of this file, independently: every ID the algebra finds has a phase of
        // risk at least 1, unless its shifted tile reads as its own packet (not a second ID).
        let before = ids.len();
        ids.retain(|&id| {
            let r = id_risk(g, id, 1, t, &cols).max;
            assert!(
                r == 0.0 || r >= 1.0,
                "ID {id}: a whole-chip shift has no weak position"
            );
            r >= 1.0
        });
        println!(
            "| {t} | {level} | {} | {:.2e} |",
            ids.len(),
            ids.len() as f64 / 4_294_967_296.0
        );
        if before > ids.len() {
            println!(
                "| | (read as their own packet, not counted) | {} | |",
                before - ids.len()
            );
        }
        listed.push(ids);
    }
    assert_eq!(
        listed[0], listed[1],
        "no shifted tile is one bit from a packet: shifts keep the weight parity"
    );
    let smooth: Vec<u32> = listed[0]
        .iter()
        .map(|&id| smoothness(packet(id) ^ g))
        .collect();
    for t_min in [84, 88, 92] {
        println!(
            "\nOf them, with a smoothness at least {t_min}: {}",
            smooth.iter().filter(|&&e| e >= t_min).count()
        );
    }
    println!(
        "\nLargest smoothness among them: {}",
        smooth.iter().max().unwrap_or(&0)
    );
    let maps = moved_maps(Code::Parity);
    let shifts: Vec<&Moved> = maps.iter().filter(|m| m.sym == 0).collect();
    let f = shift_fails(Code::Parity, g, &shifts, &layers(Code::Parity, 0), 0);
    assert!(
        f.reads.keys().eq(listed[0].iter()),
        "moved_reads and aliases give the same IDs"
    );
    let (closed, symmetric, groups) = partner_groups(&f.reads, |y| y);
    println!(
        "\nPartner groups (`x → y`, `y` the ID read): {}; closed: {closed}; symmetric: {symmetric}",
        groups_text(&groups)
    );
    let pairs: Vec<String> = f
        .reads
        .iter()
        .filter_map(|(&x, ys)| {
            ys.iter()
                .find(|&&(_, _, y)| x < y)
                .map(|&(dx, dy, y)| format!("{x} {y} ({dx}, {dy})"))
        })
        .collect();
    println!(
        "\nEach ID with a larger partner, the partner and the shift: {}",
        pairs.join("; ")
    );
    println!(
        "\nThe IDs: {}",
        listed[0]
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}

fn one(id: u32) {
    let (g, cols) = (mask(POC), columns());
    let p = packet(id);
    println!(
        "ID {id}, packet {p:#018x}, smoothness of its sign pattern {}",
        smoothness(p ^ g)
    );
    for (chip, t) in [(1, 0), (4, 1)] {
        let r = id_risk(g, id, chip, t, &cols);
        println!(
            "c = {chip}, t = {t}: risk {:.3e} (fair coins {:.3e}), largest {:.3e} at {:?}",
            r.sum,
            fair(chip, t),
            r.max,
            r.at
        );
        let mut rows = Vec::new();
        for dy in 0..TILE * chip {
            for dx in 0..TILE * chip {
                let (w, weak) = read_model(g, p, chip, dx, dy);
                let x = phase_risk(w, weak, p, t, &cols);
                if (dx, dy) == (0, 0) {
                    continue;
                }
                if let Some(other) = whole_word_other(w, p, t, &cols) {
                    println!("  phase ({dx}, {dy}): the whole model word reads ID {other} ({} weak positions)", weak.count_ones());
                }
                if x > 0.0 {
                    rows.push((x, dx, dy, weak.count_ones()));
                }
            }
        }
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (x, dx, dy, m) in rows.iter().take(10) {
            println!("  phase ({dx}, {dy}): risk {x:.3e}, weak positions {m}");
        }
    }
}

/// `Some(true)`: the IDs with risk at least `theta`; `Some(false)`: those below; `None`:
/// every ID, each with its risk, largest phase risk and that phase.
fn select(seed: u32, count: usize, keep: Option<bool>, theta: f64, threads: usize) {
    let (g, cols) = (mask(POC), columns());
    let (mut out, mut ids) = (Vec::new(), stream(seed));
    let mut seen = 0usize;
    while out.len() < count {
        let batch: Vec<u32> = ids
            .by_ref()
            .take(if keep.is_none() { count } else { 4096 })
            .collect();
        seen += batch.len();
        let r = par_map(&batch, threads, |id| id_risk(g, id, 4, 1, &cols));
        out.extend(
            batch
                .iter()
                .copied()
                .zip(r)
                .filter(|(_, r)| keep.is_none_or(|k| (r.sum >= theta || r.whole > 0) == k)),
        );
    }
    out.truncate(count);
    match keep {
        None => {
            println!("# The first {count} IDs of the stream from {seed:#010x}: ID, risk at level M, largest phase risk, its phase, whole-word phases");
            for (id, r) in out {
                println!(
                    "{id} {:.6e} {:.6e} {} {} {}",
                    r.sum, r.max, r.at.0, r.at.1, r.whole
                );
            }
        }
        Some(k) => {
            let rel = if k {
                format!("with risk at level M at least {theta:e} or a whole-word phase")
            } else {
                format!("with risk at level M below {theta:e} and no whole-word phase")
            };
            println!(
                "# {} IDs of the stream from {seed:#010x} {rel} (of the first {seen} drawn)",
                out.len()
            );
            for (id, _) in out {
                println!("{id}");
            }
        }
    }
}

/// The first `count` IDs of the stream from `seed` that an issuer gives out under both rules:
/// smoothness below `t_min`, and no risk (level `L`: `chip` 1, no shifted tile read as another
/// packet; `M` and `H`: risk below `theta` and no whole-word phase). `theta` `None`: no risk
/// rule.
fn issue(
    chip: usize,
    t: u32,
    seed: u32,
    count: usize,
    t_min: u32,
    theta: Option<f64>,
    threads: usize,
) {
    let (g, cols) = (mask(POC), columns());
    let (mut out, mut ids) = (Vec::new(), stream(seed));
    let (mut seen, mut smooth, mut risky) = (0usize, 0usize, 0usize);
    while out.len() < count {
        let batch: Vec<u32> = ids.by_ref().take(4096).collect();
        seen += batch.len();
        let kept: Vec<u32> = batch
            .into_iter()
            .filter(|&id| smoothness(packet(id) ^ g) < t_min)
            .collect();
        smooth += 4096 - kept.len();
        let ok = par_map(&kept, threads, |id| {
            theta.is_none_or(|theta| {
                let r = id_risk(g, id, chip, t, &cols);
                if chip == 1 {
                    r.max == 0.0
                } else {
                    r.sum < theta && r.whole == 0
                }
            })
        });
        risky += ok.iter().filter(|&&o| !o).count();
        out.extend(
            kept.into_iter()
                .zip(ok)
                .filter(|&(_, o)| o)
                .map(|(id, _)| id),
        );
    }
    out.truncate(count);
    let rule = match theta {
        None => "no risk rule".to_string(),
        Some(_) if chip == 1 => "no shifted tile read as another packet (level L)".to_string(),
        Some(theta) => format!("risk at level M below {theta:e} and no whole-word phase"),
    };
    println!(
        "# {} IDs of the stream from {seed:#010x} with smoothness below {t_min} and {rule}; of the first {seen} drawn, {smooth} had a smooth sign pattern and {risky} more a risk",
        out.len()
    );
    for id in out {
        println!("{id}");
    }
}

/// The smoothness of `packet_coded(id, code) ⊕ g` for every one of the 2³² IDs, in Gray-code
/// order over 16 blocks on `threads` threads: its histogram and the IDs at or above
/// `list_from`.
fn smooth_all(g: u64, code: Code, list_from: u32, threads: usize) -> ([u64; 129], Vec<u32>) {
    let p0 = packet_coded(0, code);
    let basis: Vec<u64> = (0..32).map(|j| packet_coded(1 << j, code) ^ p0).collect();
    let blocks: Vec<u32> = (0..16).collect();
    let parts = par_map(&blocks, threads, |top| {
        let mut id = top << 28;
        let mut x = packet_coded(id, code) ^ g;
        let (mut hist, mut listed) = ([0u64; 129], Vec::new());
        for i in 0u32..1 << 28 {
            if i > 0 {
                let j = i.trailing_zeros() as usize;
                x ^= basis[j];
                id ^= 1 << j;
            }
            let e = smoothness(x);
            hist[e as usize] += 1;
            if e >= list_from {
                listed.push(id);
            }
        }
        // The packets are affine in the ID: the walk ends on the word computed directly.
        assert_eq!(x, packet_coded(id, code) ^ g, "Gray-code walk of {code:?}");
        (hist, listed)
    });
    parts
        .into_iter()
        .fold(([0u64; 129], Vec::new()), |(a, mut l), (h, m)| {
            l.extend(m);
            (core::array::from_fn(|e| a[e] + h[e]), l)
        })
}

fn smooth() {
    let (hist, mut listed) = smooth_all(mask(POC), Code::Parity, 100, 3);
    listed.sort_unstable();
    println!("# Smoothness of the sign pattern `packet(id) ⊕ g` over all 2³² IDs\n");
    println!("| Smoothness at least | IDs | Fraction |\n|---|---|---|");
    for e in [76u32, 80, 84, 88, 92, 96, 100, 104, 108] {
        let n: u64 = hist[e as usize..].iter().sum();
        println!("| {e} | {n} | {:.2e} |", n as f64 / 4_294_967_296.0);
    }
    let top = (0..129).rev().find(|&e| hist[e] > 0).unwrap();
    println!(
        "\nLargest smoothness: {top}. Histogram (smoothness: IDs): {}.",
        (0..129)
            .filter(|&e| hist[e] > 0)
            .map(|e| format!("{e}: {}", hist[e]))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "IDs at 100 or more: {}",
        listed
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}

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

/// The seed of family member `n`.
fn member(n: usize) -> u32 {
    (0..8)
        .filter(|k| n >> k & 1 == 1)
        .fold(POC, |a, k| a ^ FAMILY[k])
}

/// The linear part of the syndrome of `code` (the module `gf2` fixes the parity code).
fn syn_lin(x: u64, code: Code) -> u32 {
    syndrome(x, code) ^ syndrome(0, code)
}

/// The error patterns of weight `r` with their linear syndromes, for every `r ≤ max_r`.
fn layers(code: Code, max_r: usize) -> Vec<Vec<(u64, u32)>> {
    fn walk(out: &mut Vec<Vec<(u64, u32)>>, code: Code, from: usize, r: usize, e: u64) {
        out[r].push((e, syn_lin(e, code)));
        if r + 1 < out.len() {
            for k in from..64 {
                walk(out, code, k + 1, r + 1, e | 1 << (63 - k));
            }
        }
    }
    let mut out = vec![Vec::new(); max_r + 1];
    walk(&mut out, code, 0, 0, 0);
    out
}

/// A whole-chip map other than the identity: the turn or mirror `sym` (0: none) followed by
/// the cyclic shift `(dx, dy)` in chips, with the span of `A_σ x = s_lin(σ ℓ(x))`.
struct Moved {
    sym: usize,
    dx: usize,
    dy: usize,
    perm: Perm,
    span: Span,
}

fn moved_maps(code: Code) -> Vec<Moved> {
    let p0 = packet_coded(0, code);
    perms()
        .into_iter()
        .skip(1)
        .map(|(sym, dx, dy, perm)| {
            let cols: Vec<u32> = (0..32)
                .map(|j| syn_lin(apply(&perm, packet_coded(1 << j, code) ^ p0), code))
                .collect();
            Moved {
                sym,
                dx,
                dy,
                span: Span::new(&cols),
                perm,
            }
        })
        .collect()
}

/// Calls `f(map, x, e, other)` for every map `σ` of `maps`, pattern `e` of `layer` and ID `x`
/// whose mark `m = packet(x) ⊕ g`, moved by `σ` and unmasked, `σ(m) ⊕ g`, is a packet `⊕ e`;
/// `other` is false when that packet is `x`'s own. These IDs are the solutions of
/// `A_σ x = s_lin((I ⊕ σ)(packet(0) ⊕ g)) ⊕ s_lin(e)`; every one is checked by computing the
/// read word.
fn moved_reads(
    code: Code,
    g: u64,
    maps: &[&Moved],
    layer: &[(u64, u32)],
    mut f: impl FnMut(&Moved, u32, u64, bool),
) {
    let m0 = packet_coded(0, code) ^ g;
    for mv in maps {
        let c = syn_lin(apply(&mv.perm, m0) ^ m0, code);
        let kernel = combinations(&mv.span.kernel);
        for &(e, se) in layer {
            if let Some(x0) = mv.span.solve(c ^ se) {
                for &k in &kernel {
                    let x = x0 ^ k;
                    let read = apply(&mv.perm, packet_coded(x, code) ^ g) ^ g ^ e;
                    assert_eq!(syndrome(read, code), 0, "the algebra of moved_reads");
                    f(mv, x, e, (read >> 16) as u32 != x);
                }
            }
        }
    }
}

/// A set of IDs: one bit per ID (512 MiB), shared between threads.
struct IdSet(Vec<AtomicU64>);

impl IdSet {
    fn new() -> IdSet {
        IdSet((0..1usize << 26).map(|_| AtomicU64::new(0)).collect())
    }
    fn insert(&self, x: u32) {
        self.0[(x >> 6) as usize].fetch_or(1 << (x & 63), Ordering::Relaxed);
    }
    fn len(&self) -> u64 {
        self.0
            .iter()
            .map(|w| w.load(Ordering::Relaxed).count_ones() as u64)
            .sum()
    }
    fn clear(&self) {
        self.0.iter().for_each(|w| w.store(0, Ordering::Relaxed));
    }
}

/// The failures of the shift criterion for one code, key and radius `t`: every ID `x` whose
/// mark, moved by one of `shifts` and unmasked, is within `t` bits of another ID's packet,
/// with the shifts `(dx, dy)` and the IDs `y` read; and apart, the IDs read within `t` bits of
/// their own packet, which are not failures.
struct ShiftFails {
    reads: BTreeMap<u32, BTreeSet<(usize, usize, u32)>>,
    own: BTreeSet<u32>,
}

fn shift_fails(
    code: Code,
    g: u64,
    shifts: &[&Moved],
    layers: &[Vec<(u64, u32)>],
    t: usize,
) -> ShiftFails {
    let mut out = ShiftFails {
        reads: BTreeMap::new(),
        own: BTreeSet::new(),
    };
    for layer in &layers[..=t] {
        moved_reads(code, g, shifts, layer, |mv, x, e, other| {
            if other {
                let y = ((apply(&mv.perm, packet_coded(x, code) ^ g) ^ g ^ e) >> 16) as u32;
                out.reads.entry(x).or_default().insert((mv.dx, mv.dy, y));
            } else {
                out.own.insert(x);
            }
        });
    }
    out
}

/// The partner relation `x → partner(y)` over the failures `reads`: whether every partner is
/// itself a failure (closed), whether every `x → y` has some `y → x` (symmetric), and the
/// sizes of the connected components as size: count.
fn partner_groups(
    reads: &BTreeMap<u32, BTreeSet<(usize, usize, u32)>>,
    partner: impl Fn(u32) -> u32,
) -> (bool, bool, BTreeMap<usize, usize>) {
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let ids: Vec<u32> = reads.keys().copied().collect();
    let mut parent: Vec<usize> = (0..ids.len()).collect();
    let (mut closed, mut symmetric) = (true, true);
    for (i, (&x, ys)) in reads.iter().enumerate() {
        for &(_, _, y) in ys {
            let y = partner(y);
            match ids.binary_search(&y) {
                Err(_) => closed = false,
                Ok(j) => {
                    symmetric &= reads[&y].iter().any(|&(_, _, z)| partner(z) == x);
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    parent[a] = b;
                }
            }
        }
    }
    let mut size: HashMap<usize, usize> = HashMap::new();
    for i in 0..ids.len() {
        *size.entry(root(&mut parent, i)).or_insert(0) += 1;
    }
    let mut groups = BTreeMap::new();
    for &s in size.values() {
        *groups.entry(s).or_insert(0) += 1;
    }
    (closed, symmetric, groups)
}

fn groups_text(groups: &BTreeMap<usize, usize>) -> String {
    if groups.is_empty() {
        return "none".into();
    }
    groups
        .iter()
        .map(|(s, n)| format!("{n} of size {s}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The two structural criteria of `docs/reference/valid-id-space.md`, counted over all 2³² IDs
/// for the current formats and `members`: `rakkan-phases structural`
/// (`docs/contributing/results/2026-12-12-structural-counts.md`).
fn structural(members: &[usize], threads: usize) {
    const T: u32 = 88;
    let radii = [
        (Code::Parity, 0usize, "`L`"),
        (Code::Parity, 1, "`M`, `H`"),
        (Code::Plain, 0, "plain (legacy)"),
    ];
    println!("# Structural criteria: exact counts over all 2³² IDs\n");
    println!("Shift: some of the 63 whole-chip shifts reads the mark within `t` bits of another ID's packet. Smoothness: `smoothness(p(x) ⊕ g) ≥ {T}`. Partner groups: the connected components of `x → y`, `y` the ID read.\n");
    println!("| Code | Level | `t` | Member | Shift fails | Smoothness fails | Both | Either | Partner groups | Closed | Symmetric |\n|---|---|---|---|---|---|---|---|---|---|---|");
    let mut controls = Vec::new();
    let start = Instant::now();
    for code in [Code::Parity, Code::Plain] {
        let maps = moved_maps(code);
        let shifts: Vec<&Moved> = maps.iter().filter(|m| m.sym == 0).collect();
        assert_eq!(shifts.len(), 63);
        let lay = layers(code, 1);
        for &n in members {
            let g = mask(member(n));
            let (hist, listed) = smooth_all(g, code, T, threads);
            let smooth: u64 = hist[T as usize..].iter().sum();
            assert_eq!(listed.len() as u64, smooth, "the histogram and the list");
            let listed: BTreeSet<u32> = listed.into_iter().collect();
            for &(_, t, level) in radii.iter().filter(|r| r.0 == code) {
                let f = shift_fails(code, g, &shifts, &lay, t);
                let both = f.reads.keys().filter(|x| listed.contains(x)).count();
                let direct = f
                    .reads
                    .keys()
                    .filter(|&&x| smoothness(packet_coded(x, code) ^ g) >= T)
                    .count();
                assert_eq!(both, direct, "the overlap, by the list and directly");
                let (closed, symmetric, groups) = partner_groups(&f.reads, |y| y);
                let either = f.reads.len() as u64 + smooth - both as u64;
                println!("| {} | {level} | {t} | {n} | {} | {smooth} | {both} | {either} | {} | {closed} | {symmetric} |", code.name(), f.reads.len(), groups_text(&groups));

                // Negative controls: each breaks one part of a criterion.
                let verdict = |a: u64, b: u64| {
                    if a == b {
                        format!("{a} → {b}, WITHOUT POWER")
                    } else {
                        format!("{a} → {b}")
                    }
                };
                let at = |t: u32| hist[t as usize..].iter().sum::<u64>();
                // `popcount(x ⊕ π x)` is even for a permutation `π`, so every smoothness is even
                // and the threshold 87 counts what 88 does; 86 is the nearest that can differ.
                let odd: u64 = hist.iter().skip(1).step_by(2).sum();
                let with_own = f
                    .reads
                    .keys()
                    .chain(f.own.iter())
                    .collect::<BTreeSet<_>>()
                    .len() as u64;
                let wrong = shift_fails(code, mask(member(n ^ 1)), &shifts, &lay, t);
                let wrong_text = if wrong.reads.keys().eq(f.reads.keys()) {
                    "same set, WITHOUT POWER".to_string()
                } else {
                    format!(
                        "{} IDs, {} shared",
                        wrong.reads.len(),
                        wrong
                            .reads
                            .keys()
                            .filter(|x| f.reads.contains_key(x))
                            .count()
                    )
                };
                let mut per: BTreeMap<(usize, usize), usize> = BTreeMap::new();
                for ys in f.reads.values() {
                    for s in ys
                        .iter()
                        .map(|&(dx, dy, _)| (dx, dy))
                        .collect::<BTreeSet<_>>()
                    {
                        *per.entry(s).or_insert(0) += 1;
                    }
                }
                let top = per
                    .iter()
                    .max_by_key(|&(s, c)| (*c, std::cmp::Reverse(*s)))
                    .map(|(s, _)| *s);
                let without_top = f
                    .reads
                    .values()
                    .filter(|ys| ys.iter().any(|&(dx, dy, _)| Some((dx, dy)) != top))
                    .count() as u64;
                let (broken_closed, _, _) = partner_groups(&f.reads, |y| y ^ 1);
                controls.push(format!(
                    "| {} | {t} | {n} | {} ({odd} odd values) | {} | {} | {wrong_text} | {} | {} |",
                    code.name(),
                    verdict(smooth, at(T - 1)),
                    verdict(smooth, at(T - 2)),
                    verdict(f.reads.len() as u64, with_own),
                    top.map_or("none, WITHOUT POWER".into(), |(dx, dy)| format!(
                        "({dx}, {dy}): {}",
                        verdict(f.reads.len() as u64, without_top)
                    )),
                    if f.reads.is_empty() {
                        "no failures, WITHOUT POWER".to_string()
                    } else if broken_closed {
                        "closed, WITHOUT POWER".into()
                    } else {
                        "not closed".into()
                    },
                ));
            }
        }
    }
    println!("\n## Negative controls\n");
    println!("Each column breaks one part of a criterion; the count must change. `WITHOUT POWER` marks a control that did not change it.\n");
    println!("| Code | `t` | Member | `T` 88 → 87 | `T` 88 → 86 | Own reads counted | Key of member `n ⊕ 1` | Most frequent shift left out | Partner `y ⊕ 1` |\n|---|---|---|---|---|---|---|---|---|");
    for c in controls {
        println!("{c}");
    }
    eprintln!(
        "{:.0} s on {threads} threads",
        start.elapsed().as_secs_f64()
    );
}

fn median(mut v: Vec<u64>) -> u64 {
    v.sort_unstable();
    v[v.len() / 2]
}

/// Whole-chip maps, all 2³² IDs: `rakkan-phases shifts` (module documentation).
fn shifts(max_r: usize, threads: usize, members: &[usize]) {
    let codes = [Code::Parity, Code::Plain];
    let maps: Vec<Vec<Moved>> = codes.iter().map(|&c| moved_maps(c)).collect();
    let layers: Vec<Vec<Vec<(u64, u32)>>> =
        codes.iter().map(|&c| layers(c, max_r.max(2))).collect();
    println!("# Moved marks read as another packet: whole-chip maps, all 2³² IDs\n");
    println!("Rank of `A_σ` (32 at most) over the maps, as rank: maps.\n");
    println!("| Code | 63 shifts | 448 maps with a turn or mirror |\n|---|---|---|");
    for (ci, code) in codes.iter().enumerate() {
        let hist = |shift: bool| {
            let mut h = std::collections::BTreeMap::new();
            for m in maps[ci].iter().filter(|m| (m.sym == 0) == shift) {
                *h.entry(m.span.rank()).or_insert(0) += 1;
            }
            h.iter()
                .map(|(r, n)| format!("{r}: {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!("| {} | {} | {} |", code.name(), hist(true), hist(false));
    }
    println!("\nPattern syndromes up to each radius (distinct values; the fair-coin count of IDs per map):\n");
    for (ci, code) in codes.iter().enumerate() {
        let mut seen = BTreeSet::new();
        let row: Vec<String> = layers[ci]
            .iter()
            .enumerate()
            .map(|(r, l)| {
                seen.extend(l.iter().map(|&(_, s)| s));
                format!("r ≤ {r}: {}", seen.len())
            })
            .collect();
        println!("- {}: {}", code.name(), row.join(", "));
    }

    // Per shift, member 0, parity code: the solutions at r ≤ 0 and r ≤ 2 against the
    // fair-coin count (one per pattern syndrome).
    println!("\n## Per shift: member 0, parity code\n\nSolutions `x` (other ID) per shift; the fair-coin count per map is 1 at `r ≤ 0` and 2,081 at `r ≤ 2`.\n");
    println!("| Shift `(dx, dy)` | Rank of `A_σ` | r ≤ 0 | r ≤ 2 |\n|---|---|---|---|");
    for mv in maps[0].iter().filter(|m| m.sym == 0) {
        let mut n = [0u64; 3];
        for r in 0..=2 {
            moved_reads(
                Code::Parity,
                mask(member(0)),
                &[mv],
                &layers[0][r],
                |_, _, _, other| n[r] += u64::from(other),
            );
        }
        println!(
            "| ({}, {}) | {} | {} | {} |",
            mv.dx,
            mv.dy,
            mv.span.rank(),
            n[0],
            n[0] + n[1] + n[2]
        );
    }
    if max_r > 2 {
        return shifts_far(max_r, threads, members, &codes, &maps, &layers);
    }

    // Every member, parity code, r ≤ 2.
    let start = Instant::now();
    let pmaps: Vec<&Moved> = maps[0].iter().collect();
    let every: Vec<u32> = (0..256).collect();
    let rows = par_map(&every, threads, |n| {
        let g = mask(member(n as usize));
        // [shifts, all maps] × [other, own] × r = 0, 1, 2 (cumulative).
        let mut sets: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); 4];
        let mut counts = [[0u64; 3]; 4];
        for r in 0..=2 {
            moved_reads(Code::Parity, g, &pmaps, &layers[0][r], |mv, x, _, other| {
                let o = usize::from(!other);
                if mv.sym == 0 {
                    sets[o].insert(x);
                }
                sets[2 + o].insert(x);
            });
            for i in 0..4 {
                counts[i][r] = sets[i].len() as u64;
            }
        }
        counts
    });
    println!(
        "\n## Every family member, parity code, `r ≤ 2` ({:.0} s on {threads} threads)\n",
        start.elapsed().as_secs_f64()
    );
    println!("IDs with some map reading their mark within `r` bits of another ID's packet (own: of their own packet).\n");
    println!("| Members | Maps | r ≤ 0 | r ≤ 1 | r ≤ 2 | own, r ≤ 2 |\n|---|---|---|---|---|---|");
    for (name, sel) in [
        ("member 0", vec![0usize]),
        ("member 11", vec![11]),
        ("member 38", vec![38]),
        ("all 256: min / median / max", (0..256).collect()),
    ] {
        for (mi, maps_name) in [(0usize, "63 shifts"), (2, "511 maps")] {
            let col = |i: usize, r: usize| -> String {
                let v: Vec<u64> = sel.iter().map(|&n| rows[n][i][r]).collect();
                if v.len() == 1 {
                    v[0].to_string()
                } else {
                    format!(
                        "{} / {} / {}",
                        v.iter().min().unwrap(),
                        median(v.clone()),
                        v.iter().max().unwrap()
                    )
                }
            };
            println!(
                "| {name} | {maps_name} | {} | {} | {} | {} |",
                col(mi, 0),
                col(mi, 1),
                col(mi, 2),
                col(mi + 1, 2)
            );
        }
    }
    let by = |i: usize, r: usize| -> String {
        let mut v: Vec<(u64, usize)> = rows.iter().enumerate().map(|(n, c)| (c[i][r], n)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v.iter()
            .take(5)
            .map(|(c, n)| format!("{n} ({c})"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    println!(
        "\nMost IDs, shifts, r ≤ 0: {}. r ≤ 2: {}.",
        by(0, 0),
        by(0, 2)
    );
    println!(
        "Most IDs, 511 maps, r ≤ 0: {}. r ≤ 2: {}.",
        by(2, 0),
        by(2, 2)
    );

    shifts_far(max_r, threads, members, &codes, &maps, &layers);
}

/// `members`, both codes, every radius up to `max_r`, in one set of all IDs.
fn shifts_far(
    max_r: usize,
    threads: usize,
    members: &[usize],
    codes: &[Code],
    maps: &[Vec<Moved>],
    layers: &[Vec<Vec<(u64, u32)>>],
) {
    let set = IdSet::new();
    for (ci, code) in codes.iter().enumerate() {
        println!("\n## Code {}, `r ≤ {max_r}`\n", code.name());
        println!(
            "| Member | Maps | {} | own, r ≤ {max_r} | Time |\n|---|---|{}---|---|",
            (0..=max_r)
                .map(|r| format!("r ≤ {r}"))
                .collect::<Vec<_>>()
                .join(" | "),
            "---|".repeat(max_r + 1)
        );
        for &n in members {
            let g = mask(member(n));
            for (shift_only, maps_name) in [(true, "63 shifts"), (false, "511 maps")] {
                let start = Instant::now();
                set.clear();
                let sel: Vec<&Moved> = maps[ci]
                    .iter()
                    .filter(|m| !shift_only || m.sym == 0)
                    .collect();
                let chunk = sel.len().div_ceil(threads.max(1));
                let mut counts = Vec::new();
                let own = std::sync::Mutex::new(BTreeSet::new());
                for layer in &layers[ci][..=max_r] {
                    std::thread::scope(|sc| {
                        for part in sel.chunks(chunk) {
                            let (set, own) = (&set, &own);
                            sc.spawn(move || {
                                let mut mine = Vec::new();
                                moved_reads(*code, g, part, layer, |_, x, _, other| {
                                    if other {
                                        set.insert(x)
                                    } else {
                                        mine.push(x)
                                    }
                                });
                                own.lock().unwrap().extend(mine);
                            });
                        }
                    });
                    counts.push(set.len());
                }
                println!(
                    "| {n} | {maps_name} | {} | {} | {:.0} s |",
                    counts
                        .iter()
                        .map(u64::to_string)
                        .collect::<Vec<_>>()
                        .join(" | "),
                    own.lock().unwrap().len(),
                    start.elapsed().as_secs_f64()
                );
            }
        }
    }
}

/// Bit of the flags of [`sample_flags`]: whole-chip or sub-chip phase, whole word or strong
/// positions, radius.
fn flag(sub: usize, strong: usize, r: usize) -> u32 {
    1 << (sub * 6 + strong * 3 + r)
}

/// For one ID with mask `g` at `c = 4`, over the 1,023 phases off the embedding: whether some
/// phase's model word is within `r ≤ 2` of another ID's packet, the whole word (weak positions
/// at the sign of the tile-mean term) or the strong positions alone (weak positions free).
/// `ball` maps the syndrome of every pattern of weight at most 2 to the pattern.
fn sample_flags(g: u64, id: u32, ball: &HashMap<u32, u64>, cols: &[u32; 64]) -> u32 {
    let own = packet(id);
    let mut flags = 0;
    for dy in 0..TILE * 4 {
        for dx in 0..TILE * 4 {
            if (dx, dy) == (0, 0) {
                continue;
            }
            let sub = usize::from(dx % 4 != 0 || dy % 4 != 0);
            let (w, weak) = read_model(g, own, 4, dx, dy);
            let s0 = syndrome(w, Code::Parity);
            if let Some(&e) = ball.get(&s0) {
                if (w ^ e) != own {
                    for r in e.count_ones() as usize..3 {
                        flags |= flag(sub, 0, r);
                    }
                }
            }
            // Strong positions: the packets W ⊕ e ⊕ f, e of weight ≤ r on strong positions, f
            // on weak positions; for each e there are 2^(m − ρ) if s(W) ⊕ s_lin(e) lies in the
            // span V of the weak columns, none otherwise.
            let (mut basis, mut rank) = (Basis::new(), 0u32);
            for k in (0..64).filter(|&k| bit(weak, k) == 1) {
                rank += u32::from(basis.insert(cols[k]));
            }
            let free = weak.count_ones() - rank;
            let big = basis.reduce(s0);
            let mut rs: Vec<u32> = (0..64)
                .filter(|&k| bit(weak, k) == 0)
                .map(|k| basis.reduce(cols[k]))
                .collect();
            rs.sort_unstable();
            let count =
                |v: u32| (rs.partition_point(|&x| x <= v) - rs.partition_point(|&x| x < v)) as u64;
            let c0 = u64::from(big == 0);
            let c1 = count(big);
            let c2 = (rs.iter().map(|&a| count(a ^ big)).sum::<u64>()
                - if big == 0 { rs.len() as u64 } else { 0 })
                / 2;
            let d_own = ((own ^ w) & !weak).count_ones() as usize;
            let mut cum = 0;
            for (r, c) in [c0, c1, c2].into_iter().enumerate() {
                cum += c;
                let packets = if cum == 0 {
                    0
                } else if free >= 1 {
                    2
                } else {
                    cum
                };
                if packets > u64::from(d_own <= r) {
                    flags |= flag(sub, 1, r);
                }
            }
        }
    }
    flags
}

fn shift_sample(n: usize, seed: u32, threads: usize, members: &[usize], hits: bool) {
    let mut listed: Vec<(usize, u32)> = Vec::new();
    let cols = columns();
    let ball: HashMap<u32, u64> = layers(Code::Parity, 2)
        .into_iter()
        .flatten()
        .map(|(e, s)| (s, e))
        .collect();
    assert_eq!(
        ball.len(),
        2081,
        "patterns of weight ≤ 2 have distinct syndromes"
    );
    let ids: Vec<u32> = stream(seed).take(n).collect();
    println!("# Phases of `c = 4` read within `r` bits of another packet: {n} IDs from the xorshift32 stream of `{seed:#010x}`\n");
    let fair = |r: usize, phases: f64| phases * [1.0, 65.0, 2081.0][r] / 4_294_967_296.0;
    println!("Fraction of IDs with such a phase, 95 % interval in brackets. Fair coins: a uniform word at each phase. Whole-chip phases: 63, sub-chip: 960.\n");
    println!("| Member | Phases | Word | r ≤ 0 | r ≤ 1 | r ≤ 2 |\n|---|---|---|---|---|---|");
    for &m in members {
        let g = mask(member(m));
        let start = Instant::now();
        let flags = par_map(&ids, threads, |id| sample_flags(g, id, &ball, &cols));
        let secs = start.elapsed().as_secs_f64();
        if hits {
            listed.extend(
                ids.iter()
                    .zip(&flags)
                    .filter(|&(_, &f)| f & flag(1, 0, 2) != 0)
                    .map(|(&id, _)| (m, id)),
            );
        }
        for (sub, phases) in [(0usize, "whole-chip"), (1, "sub-chip"), (2, "all")] {
            for (strong, word) in [(0usize, "whole"), (1, "strong")] {
                let cells: Vec<String> = (0..3)
                    .map(|r| {
                        let hit = |f: u32| match sub {
                            2 => f & (flag(0, strong, r) | flag(1, strong, r)) != 0,
                            s => f & flag(s, strong, r) != 0,
                        };
                        let k = flags.iter().filter(|&&f| hit(f)).count();
                        let (lo, hi) = wilson(k, n);
                        format!("{k} ({:.1e}; {lo:.1e}–{hi:.1e})", k as f64 / n as f64)
                    })
                    .collect();
                println!("| {m} | {phases} | {word} | {} |", cells.join(" | "));
            }
        }
        eprintln!(
            "member {m}: {secs:.0} s, {:.2} ms of one thread per ID",
            secs * threads as f64 / n as f64 * 1e3
        );
    }
    println!(
        "\nFair-coin fraction per ID (all 1,023 phases): r ≤ 0 {:.1e}, r ≤ 1 {:.1e}, r ≤ 2 {:.1e}.",
        fair(0, 1023.0),
        fair(1, 1023.0),
        fair(2, 1023.0)
    );
    if hits {
        println!("\n## Hits: sub-chip phases, whole word, r ≤ 2\n\n| Member | ID |\n|---|---|");
        for (m, id) in listed {
            println!("| {m} | {id} |");
        }
    }
}

// ---- Shift-invariant codes: `rakkan-phases invariant` (docs/contributing/results/2026-12-05-shift-invariant-formats.md) ----

/// A binary linear code as an echelon basis, leading bits distinct and descending. `reduce`
/// is a linear projection whose value is a canonical representative of the coset.
#[derive(Clone)]
struct Lin(Vec<u64>);

impl Lin {
    fn new() -> Lin {
        Lin(Vec::new())
    }
    fn reduce(&self, mut w: u64) -> u64 {
        for &r in &self.0 {
            if w & (1 << (63 - r.leading_zeros())) != 0 {
                w ^= r;
            }
        }
        w
    }
    fn insert(&mut self, w: u64) -> bool {
        let w = self.reduce(w);
        if w == 0 {
            return false;
        }
        let at = self
            .0
            .partition_point(|&r| r.leading_zeros() < w.leading_zeros());
        self.0.insert(at, w);
        true
    }
    fn dim(&self) -> usize {
        self.0.len()
    }
}

/// Every pattern of weight at most `max_w` on the positions `0..n` (bit `i` for position
/// `i`), lightest first.
fn patterns(n: usize, max_w: usize) -> Vec<u64> {
    let mut out = vec![0u64];
    let mut layer = vec![(0u64, 0usize)];
    for _ in 0..max_w {
        let mut next = Vec::new();
        for &(e, from) in &layer {
            for i in from..n {
                next.push((e | 1 << i, i + 1));
            }
        }
        out.extend(next.iter().map(|p| p.0));
        layer = next;
    }
    out
}

/// The coset representatives of the patterns of `pats`, each with its least weight.
fn low_cosets(k: &Lin, pats: &[u64]) -> HashMap<u64, u32> {
    let mut t = HashMap::with_capacity(pats.len());
    for &e in pats {
        t.entry(k.reduce(e)).or_insert(e.count_ones());
    }
    t
}

/// The minimum distance of `k` if it is at most `2 · max_w` (`None` above), from collisions
/// of the coset representatives of the patterns of weight `≤ max_w`: a lightest codeword
/// `c = e₁ ⊕ e₂` with both halves of weight `≤ max_w` makes them collide.
fn min_distance(k: &Lin, n: usize, max_w: usize) -> Option<u32> {
    let mut t: HashMap<u64, u64> = HashMap::new();
    let mut best = u32::MAX;
    for e in patterns(n, max_w) {
        match t.entry(k.reduce(e)) {
            std::collections::hash_map::Entry::Occupied(o) => {
                best = best.min((e ^ *o.get()).count_ones())
            }
            std::collections::hash_map::Entry::Vacant(v) => {
                v.insert(e);
            }
        }
    }
    (best != u32::MAX).then_some(best)
}

/// The tile word of `(x + 1)^i (y + 1)^j` on the 8 × 8 torus (position `u + 8v` at bit
/// `63 − u − 8v`): by Lucas's theorem its ones are the `(u, v)` with `u ⊆ i`, `v ⊆ j` bitwise.
fn monomial(i: usize, j: usize) -> u64 {
    (0..64)
        .filter(|k| (k % 8) & !i == 0 && (k / 8) & !j == 0)
        .fold(0, |w, k| w | 1 << (63 - k))
}

/// `2^(popcount i + popcount j)`, the weight of [`monomial`] `(i, j)`.
fn mono_weight(i: usize, j: usize) -> u32 {
    1 << (i.count_ones() + j.count_ones())
}

/// The least weight of the monomials `(i', j')` with `i' ≥ i`, `j' ≥ j`: the minimum distance
/// of the ideal generated by `a^i b^j` (section B; it is monotone, unlike [`mono_weight`]).
fn mono_d(i: usize, j: usize) -> u32 {
    (i..8)
        .flat_map(|i2| (j..8).map(move |j2| mono_weight(i2, j2)))
        .min()
        .unwrap()
}

/// The span of the monomials of the cells in `cells`, an ideal when `cells` is an upper set.
fn monomial_code(cells: impl Iterator<Item = (usize, usize)>) -> Lin {
    let mut k = Lin::new();
    for (i, j) in cells {
        assert!(k.insert(monomial(i, j)));
    }
    k
}

/// The ideal generated by `gens` on the 8 × 8 torus: the span of all their cyclic shifts.
fn ideal88(gens: &[u64], maps: &[(usize, usize, usize, Perm)]) -> Lin {
    let mut k = Lin::new();
    for &g in gens {
        for m in maps.iter().filter(|m| m.0 == 0) {
            k.insert(apply(&m.3, g));
        }
    }
    k
}

/// The fraction of uniform keys `g` for which `(I ⊕ σ) g` lies within `r` of the code `k`,
/// exactly: `g ↦ reduce((I ⊕ σ) g)` is linear, so its value is uniform on its image `V`, and the
/// fraction is the share of `V` taken by the cosets of weight `≤ r`.
fn key_fail(
    k: &Lin,
    n: usize,
    sigma: impl Fn(u64) -> u64,
    low: &HashMap<u64, u32>,
    r: u32,
) -> (usize, f64) {
    let mut image = Lin::new();
    for i in 0..n {
        image.insert(k.reduce((1u64 << i) ^ sigma(1 << i)));
    }
    let hits = low
        .iter()
        .filter(|&(&s, &w)| w <= r && image.reduce(s) == 0)
        .count();
    (image.dim(), hits as f64 / 2f64.powi(image.dim() as i32))
}

/// The irreducible factors of a binary polynomial (bit `i` for `x^i`), by trial division.
fn factor(mut p: u64) -> Vec<u64> {
    let divide = |p: u64, f: u64| -> (u64, u64) {
        let (mut r, mut q) = (p, 0u64);
        let df = 63 - f.leading_zeros();
        while r != 0 && 63 - r.leading_zeros() >= df {
            let s = 63 - r.leading_zeros() - df;
            q |= 1 << s;
            r ^= f << s;
        }
        (q, r)
    };
    let mut out = Vec::new();
    let mut f = 2u64;
    while p.leading_zeros() < 63 {
        if 2 * (63 - f.leading_zeros()) > 63 - p.leading_zeros() {
            out.push(p);
            break;
        }
        let (q, r) = divide(p, f);
        if r == 0 {
            out.push(f);
            p = q;
        } else {
            f += 1;
        }
    }
    out
}

/// Multiplication in GF(64) modulo `x⁶ + x + 1`; `α = 2` is primitive.
fn gf64_mul(a: u8, b: u8) -> u8 {
    let (mut a, mut r) = (a as u16, 0u16);
    for i in 0..6 {
        if b >> i & 1 == 1 {
            r ^= a;
        }
        a <<= 1;
        if a & 0x40 != 0 {
            a ^= 0x43;
        }
    }
    r as u8
}

fn gf64_pow(a: u8, e: usize) -> u8 {
    (0..e).fold(1, |r, _| gf64_mul(r, a))
}

/// A binary polynomial at a point of GF(64).
fn gf64_eval(p: u64, x: u8) -> u8 {
    (0..64)
        .rev()
        .fold(0, |r, i| gf64_mul(r, x) ^ (p >> i & 1) as u8)
}

fn clmul(a: u64, b: u64) -> u64 {
    (0..64)
        .filter(|i| b >> i & 1 == 1)
        .fold(0, |r, i| r ^ a << i)
}

/// The cyclotomic cosets of 2 modulo 63.
fn cosets63() -> Vec<Vec<usize>> {
    let mut seen = [false; 63];
    let mut out = Vec::new();
    for c in 0..63 {
        if !seen[c] {
            let mut v = Vec::new();
            let mut j = c;
            while !seen[j] {
                seen[j] = true;
                v.push(j);
                j = 2 * j % 63;
            }
            out.push(v);
        }
    }
    out
}

/// The minimal polynomial of `α^c` for the coset `cos`.
fn min_poly(cos: &[usize]) -> u64 {
    let mut p: Vec<u8> = vec![1];
    for &j in cos {
        let root = gf64_pow(2, j);
        let mut q = vec![0u8; p.len() + 1];
        for (i, &c) in p.iter().enumerate() {
            q[i + 1] ^= c;
            q[i] ^= gf64_mul(c, root);
        }
        p = q;
    }
    p.iter().enumerate().fold(0, |w, (i, &c)| {
        assert!(c <= 1, "a minimal polynomial is binary");
        w | (c as u64) << i
    })
}

const M63: u64 = (1 << 63) - 1;

fn rot63(w: u64, r: usize) -> u64 {
    let r = r % 63;
    if r == 0 {
        w
    } else {
        ((w << r) | (w >> (63 - r))) & M63
    }
}

/// The cyclic code of length 63 generated by `gen`.
fn cyclic63(gen: u64) -> Lin {
    let deg = 63 - gen.leading_zeros() as usize;
    let mut k = Lin::new();
    for j in 0..63 - deg {
        k.insert(gen << j);
    }
    k
}

/// The BCH bound of a zero set: one more than the longest run `a, a + b, …` in it, over the
/// steps `b` prime to 63.
fn bch_bound(zeros: &[bool; 63]) -> usize {
    let mut best = 0;
    for b in (1..63).filter(|b| b % 3 != 0 && b % 7 != 0) {
        for a in 0..63 {
            let run = (0..63).take_while(|i| zeros[(a + i * b) % 63]).count();
            best = best.max(run);
        }
    }
    best + 1
}

/// Positions of the 8 × 8 tile in the columns `cols`.
fn column_mask(cols: impl Iterator<Item = usize> + Clone) -> u64 {
    (0..8)
        .flat_map(|v| cols.clone().map(move |u| 1u64 << (63 - u - 8 * v)))
        .fold(0, |a, b| a | b)
}

fn invariant(threads: usize) {
    let maps = perms();
    let shift = |dx: usize, dy: usize| &maps[dy * 8 + dx].3;
    println!(
        "# Shift-invariant codes on the tile, and the rank of the shifts of the packet code\n"
    );

    // A. Why the horizontal shifts have low rank.
    println!("## A. Ranks of `A_σ` and the columns that wrap\n");
    for (name, p) in [
        ("C (CRC-16/CCITT)", 0x1_1021u64),
        ("G (parity, 0x13D65)", 0x1_3D65),
    ] {
        let f: Vec<String> = factor(p)
            .iter()
            .map(|f| format!("{f:#x} (deg {})", 63 - f.leading_zeros()))
            .collect();
        println!("- factors of {name}: {}", f.join(" · "));
    }
    println!("\n| Shift | rank `A_σ` | rank on cols `0..s` | kernel ⊆ by cols `0..s` | rank on cols `s..8` | kernel ⊆ by cols `s..8` |\n|---|---|---|---|---|---|");
    let ell = |x: u32| gf2::ell(x);
    let rank_kernel = |m: u64, p: &Perm| -> (usize, bool) {
        // The IDs whose packet difference is zero on the mask, and whether each maps into L.
        let mut sp: Vec<(u64, u32)> = Vec::new();
        let mut kernel = Vec::new();
        for j in 0..32 {
            let (mut v, mut c) = (ell(1 << j) & m, 1u32 << j);
            for &(r, rc) in &sp {
                if v ^ r < v {
                    v ^= r;
                    c ^= rc;
                }
            }
            if v == 0 {
                kernel.push(c);
            } else {
                sp.push((v, c));
                sp.sort_by_key(|r| std::cmp::Reverse(r.0));
            }
        }
        (
            sp.len(),
            kernel.iter().all(|&x| gf2::s_lin(apply(p, ell(x))) == 0),
        )
    };
    for (dx, dy) in (1..8).map(|s| (s, 0)).chain((1..8).map(|s| (0, s))) {
        let p = shift(dx, dy);
        let rank = id_span(p).rank();
        if dy == 0 {
            let (r1, k1) = rank_kernel(column_mask(0..dx), p);
            let (r2, k2) = rank_kernel(column_mask(dx..8), p);
            println!("| ({dx}, {dy}) | {rank} | {r1} | {k1} | {r2} | {k2} |");
        } else {
            println!("| ({dx}, {dy}) | {rank} | | | | |");
        }
    }

    // B. Monomial ideals on the 8 × 8 torus.
    println!("\n## B. Monomial ideals of GF(2)[x, y] / (x⁸ − 1, y⁸ − 1)\n");
    let mut best: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    let mut count = 0;
    // An upper set is given by its staircase: row j starts at h[j], h non-increasing in j.
    fn stairs(j: usize, max: usize, h: &mut [usize; 8], f: &mut impl FnMut(&[usize; 8])) {
        if j == 8 {
            f(h);
            return;
        }
        for v in 0..=max {
            h[j] = v;
            stairs(j + 1, v, h, f);
        }
    }
    let mut frontier: HashMap<u32, [usize; 8]> = HashMap::new();
    stairs(0, 8, &mut [0; 8], &mut |h| {
        count += 1;
        let dim: usize = h.iter().map(|&s| 8 - s).sum();
        let d = (0..8)
            .flat_map(|j| (h[j]..8).map(move |i| mono_weight(i, j)))
            .min()
            .unwrap_or(0);
        if dim > 0 {
            let e = best.entry(d).or_insert(0);
            if dim > *e {
                *e = dim;
                frontier.insert(d, *h);
            }
        }
    });
    println!("{count} monomial ideals (upper sets of the 8 × 8 grid of `a^i b^j`, `a = x + 1`, `b = y + 1`). The largest dimension for each minimum distance `min 2^(popcount i + popcount j)` over the set (derived):\n");
    println!("| d (formula) | largest dim | rows `j`: first `i` | d (search, exact ≤ 8) | invariant under the 512 maps |\n|---|---|---|---|---|");
    let check_code = |k: &Lin| -> (String, bool) {
        let d = min_distance(k, 64, 4).map_or("> 8".to_string(), |d| d.to_string());
        let inv =
            k.0.iter()
                .all(|&w| maps.iter().all(|m| k.reduce(apply(&m.3, w)) == 0));
        (d, inv)
    };
    for (&d, &dim) in &best {
        let h = frontier[&d];
        let k = monomial_code((0..8).flat_map(|j| (h[j]..8).map(move |i| (i, j))));
        assert_eq!(k.dim(), dim);
        let (ds, inv) = if dim >= 8 {
            check_code(&k)
        } else {
            ("-".into(), true)
        };
        println!("| {d} | {dim} | {h:?} | {ds} | {inv} |");
    }
    let even = monomial_code((1..8).flat_map(|j| (1..8).map(move |i| (i, j))));
    let (ds, inv) = check_code(&even);
    println!(
        "| even rows and columns, `(a b)` | {} | | {ds} | {inv} |",
        even.dim()
    );

    // C. A sample of other ideals.
    println!("\n## C. A sample of ideals with 1 to 3 random generators (not exhaustive)\n");
    let k35 = monomial_code(
        (0..8)
            .flat_map(|j| (0..8).map(move |i| (i, j)))
            .filter(|&(i, j)| mono_d(i, j) >= 8),
    );
    assert_eq!(k35.dim(), 35);
    let mut state = 0x7215_0006u64;
    let mut rnd = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut jobs: Vec<Vec<u64>> = Vec::new();
    for _ in 0..3000 {
        // Generators: random sums of monomials of total degree at least `lo`.
        let lo = 2 + (rnd() % 7) as usize;
        let gens: Vec<u64> = (0..1 + rnd() % 3)
            .map(|_| {
                (0..64)
                    .filter(|c| c % 8 + c / 8 >= lo)
                    .filter(|_| rnd() & 1 == 1)
                    .fold(0, |w, c| w ^ monomial(c % 8, c / 8))
            })
            .collect();
        jobs.push(gens);
    }
    let extra: Vec<u64> = (0..1000).map(|_| rnd()).collect();
    let results: Vec<(usize, Option<u32>)> = std::thread::scope(|sc| {
        let chunks: Vec<_> = jobs.chunks(jobs.len().div_ceil(threads)).collect();
        let hs: Vec<_> = chunks
            .into_iter()
            .map(|ch| {
                let maps = &maps;
                sc.spawn(move || {
                    ch.iter()
                        .map(|gens| {
                            let k = ideal88(gens, maps);
                            let d = if k.dim() >= 32 && k.dim() < 64 {
                                min_distance(&k, 64, 4)
                            } else {
                                None
                            };
                            (k.dim(), d)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut by_dim: std::collections::BTreeMap<usize, (usize, u32)> =
        std::collections::BTreeMap::new();
    for &(dim, d) in &results {
        if (32..64).contains(&dim) {
            let e = by_dim.entry(dim).or_insert((0, 0));
            e.0 += 1;
            e.1 = e.1.max(d.unwrap_or(99));
        }
    }
    println!("{} ideals drawn; those of dimension 32 to 63, with the largest distance seen (99: none ≤ 8, not seen):\n", results.len());
    println!("| dim | ideals | largest d |\n|---|---|---|");
    for (dim, (n, d)) in &by_dim {
        println!("| {dim} | {n} | {d} |");
    }
    // The largest ideal of distance 8 in the sample, kept for section D.
    let (bi, &(bdim, _)) = results
        .iter()
        .enumerate()
        .filter(|r| r.1 .1 == Some(8))
        .max_by_key(|r| (r.1 .0, std::cmp::Reverse(r.0)))
        .expect("an ideal of distance 8");
    let kbest = ideal88(&jobs[bi], &maps);
    let dihedral = kbest
        .0
        .iter()
        .all(|&w| maps.iter().all(|m| kbest.reduce(apply(&m.3, w)) == 0));
    let gens: Vec<String> = jobs[bi].iter().map(|g| format!("{g:#018x}")).collect();
    println!("\nThe largest of distance 8: dim {bdim}, generated by {} (bit `63 − u − 8v` for position `(u, v)`); invariant under the 8 turns and mirrors as well: {dihedral}.", gens.join(", "));
    // The [64, 35, 8] ideal plus one more even word: does any keep distance 8?
    let mut ext: std::collections::BTreeMap<usize, (usize, u32)> =
        std::collections::BTreeMap::new();
    for &f in &extra {
        let f = if f.count_ones() % 2 == 1 { f ^ 1 } else { f };
        let mut gens: Vec<u64> = k35.0.clone();
        gens.push(f);
        let k = ideal88(&gens, &maps);
        if k.dim() > 35 && k.dim() < 64 {
            let d = min_distance(&k, 64, 4).unwrap_or(99);
            let e = ext.entry(k.dim()).or_insert((0, 0));
            e.0 += 1;
            e.1 = e.1.max(d);
        }
    }
    println!("\nThe ideal `[64, 35, 8]` plus the ideal of one random even word ({} draws), by dimension: (count, largest d): {ext:?}", extra.len());

    // D. The key condition for invariant codes on 8 × 8.
    println!("\n## D. Keys whose shifted copy stays far from an invariant code `K` (8 × 8)\n");
    println!("Exact fraction of uniform keys with `d((I ⊕ σ) g, K) ≤ r`, summed over the maps (a union bound), and measured over the 256 family members and 10⁵ keys of a xorshift32 stream (`0x72150007`, two words per key). A key passes when no map other than the identity leaves `(I ⊕ σ) g` within `r` of `K`.\n");
    println!("| K | maps | r | Σ exact fraction | worst map (dim of image, fraction) | family passing | stream passing |\n|---|---|---|---|---|---|---|");
    let pats4 = patterns(64, 4);
    let mut keys: Vec<u64> = Vec::new();
    let mut x = 0x7215_0007u32;
    for _ in 0..100_000 {
        let mut w = 0u64;
        for _ in 0..2 {
            x = xorshift32_step(x);
            w = w << 32 | x as u64;
        }
        keys.push(w);
    }
    let family: Vec<u64> = (0..256).map(|m| mask(member(m))).collect();
    let k55 = monomial_code(
        (0..8)
            .flat_map(|j| (0..8).map(move |i| (i, j)))
            .filter(|&(i, j)| mono_d(i, j) >= 4),
    );
    let best_name = format!("[64, {bdim}, 8] (section C)");
    for (name, k) in [
        ("[64, 35, 8]", &k35),
        (best_name.as_str(), &kbest),
        ("[64, 55, 4]", &k55),
        ("[64, 49, 4] even rows/cols", &even),
    ] {
        // Code representatives of weight ≤ 4 (for coset weights in place of distances).
        let pats: &[u64] = if k.dim() > 40 { &pats4[..2081] } else { &pats4 };
        let low = low_cosets(k, pats);
        // The bound needs `σ(K) = K`; with turns and mirrors only for codes invariant under them.
        let dihedral =
            k.0.iter()
                .all(|&w| maps.iter().all(|m| k.reduce(apply(&m.3, w)) == 0));
        for (mname, sel) in [("63 shifts", 1usize), ("511 maps", 2)]
            .into_iter()
            .filter(|m| dihedral || m.1 == 1)
        {
            let ms: Vec<&Perm> = maps
                .iter()
                .skip(1)
                .filter(|m| sel == 2 || m.0 == 0)
                .map(|m| &m.3)
                .collect();
            for r in [2u32, 4] {
                if k.dim() > 40 && r == 4 {
                    continue;
                }
                let per: Vec<(usize, f64)> = ms
                    .iter()
                    .map(|p| key_fail(k, 64, |w| apply(p, w), &low, r))
                    .collect();
                let sum: f64 = per.iter().map(|p| p.1).sum();
                let worst = per
                    .iter()
                    .cloned()
                    .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
                let pass = |g: &u64| {
                    ms.iter()
                        .all(|p| low.get(&k.reduce(g ^ apply(p, *g))).is_none_or(|&w| w > r))
                };
                let fam = family.iter().filter(|g| pass(g)).count();
                let st = keys.iter().filter(|g| pass(g)).count();
                println!("| {name} | {mname} | {r} | {sum:.3e} | {}, {:.3e} | {fam} / 256 | {st} / 100000 |", worst.0, worst.1);
            }
        }
    }
    // Words of K with a period (fixed by a shift of order 2), and the orbit count bound.
    for (name, k) in [
        ("[64, 35, 8]", &k35),
        (best_name.as_str(), &kbest),
        ("[64, 55, 4]", &k55),
    ] {
        let dims: Vec<usize> = [(4, 0), (0, 4), (4, 4)]
            .iter()
            .map(|&(dx, dy)| {
                // dim(K ∩ ker(I ⊕ σ)) = dim K − rank((I ⊕ σ) K)
                let mut sub = Lin::new();
                for &w in &k.0 {
                    sub.insert(w ^ apply(shift(dx, dy), w));
                }
                k.dim() - sub.dim()
            })
            .collect();
        println!("\n{name}: dimension of the codewords fixed by the shifts (4,0), (0,4), (4,4) : {dims:?}; free orbits at most 2^{} / 64 = 2^{}", k.dim(), k.dim() as i32 - 6);
    }

    // E. Length 63: the 7 × 9 (or 9 × 7) torus is the cyclic group of order 63.
    println!("\n## E. The 7 × 9 torus: cyclic codes of length 63\n");
    let cos = cosets63();
    let polys: Vec<u64> = cos.iter().map(|c| min_poly(c)).collect();
    println!(
        "{} cyclotomic cosets, sizes {:?}.\n",
        cos.len(),
        cos.iter().map(Vec::len).collect::<Vec<_>>()
    );
    let subsets: Vec<u32> = (0u32..1 << cos.len())
        .filter(|s| {
            let z: usize = (0..cos.len())
                .filter(|i| s >> i & 1 == 1)
                .map(|i| cos[i].len())
                .sum();
            (63 - z) >= 32 && (63 - z) <= 45
        })
        .collect();
    let rows: Vec<(usize, u32, Option<u32>, usize)> = std::thread::scope(|sc| {
        let chunks: Vec<_> = subsets.chunks(subsets.len().div_ceil(threads)).collect();
        let hs: Vec<_> = chunks
            .into_iter()
            .map(|ch| {
                let (cos, polys) = (&cos, &polys);
                sc.spawn(move || {
                    ch.iter()
                        .map(|&s| {
                            let gen = (0..cos.len())
                                .filter(|i| s >> i & 1 == 1)
                                .fold(1u64, |g, i| clmul(g, polys[i]));
                            let k = cyclic63(gen);
                            let mut zeros = [false; 63];
                            (0..cos.len())
                                .filter(|i| s >> i & 1 == 1)
                                .for_each(|i| cos[i].iter().for_each(|&j| zeros[j] = true));
                            (k.dim(), s, min_distance(&k, 63, 4), bch_bound(&zeros))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("{} cyclic codes of dimension 32 to 45. Per dimension: the largest distance found (exact if ≤ 8; else `≥ 9`, with the largest BCH bound among those):\n", rows.len());
    println!("| dim | codes | largest exact d ≤ 8 | codes with d ≥ 9 | largest BCH bound among them |\n|---|---|---|---|---|");
    for dim in 32..=45 {
        let r: Vec<_> = rows.iter().filter(|r| r.0 == dim).collect();
        if r.is_empty() {
            continue;
        }
        let exact = r.iter().filter_map(|r| r.2).max().unwrap_or(0);
        let big: Vec<_> = r.iter().filter(|r| r.2.is_none()).collect();
        println!(
            "| {dim} | {} | {exact} | {} | {} |",
            r.len(),
            big.len(),
            big.iter().map(|r| r.3).max().unwrap_or(0)
        );
    }
    // The BCH codes: zeros the cosets of 1, 3, 5, 7 (d ≥ 9), and also 9 (d ≥ 11).
    let coset_of = |c: usize| cos.iter().position(|v| v.contains(&c)).unwrap();
    for (name, zs) in [
        ("[63, 39] BCH, zeros α^1..α^8", vec![1, 3, 5, 7]),
        ("[63, 36] BCH, zeros α^1..α^10", vec![1, 3, 5, 7, 9]),
    ] {
        let gen = zs.iter().fold(1u64, |g, &c| clmul(g, polys[coset_of(c)]));
        let k = cyclic63(gen);
        let d5 = min_distance(&k, 63, 5);
        let neg = zs.iter().all(|&c| {
            zs.iter()
                .any(|&c2| cos[coset_of(c2)].contains(&((63 - c) % 63)))
        });
        let low = low_cosets(&k, &patterns(63, 2));
        let shifts63: Vec<usize> = (1..63).collect();
        let per: Vec<(usize, f64)> = shifts63
            .iter()
            .map(|&r| key_fail(&k, 63, |w| rot63(w, r), &low, 2))
            .collect();
        let sum: f64 = per.iter().map(|p| p.1).sum();
        let fam = family
            .iter()
            .filter(|&&g| {
                shifts63.iter().all(|&r| {
                    low.get(&k.reduce((g >> 1) ^ rot63(g >> 1, r)))
                        .is_none_or(|&w| w > 2)
                })
            })
            .count();
        println!(
            "\n{name}: dim {}, d {} (search to 10), zero set closed under negation (half-turn and mirror invariant): {neg}; keys within 2 of K under some shift: Σ exact {sum:.2e}; family members (first 63 chips) passing all 62 shifts: {fam} / 256",
            k.dim(),
            d5.map_or("> 10".to_string(), |d| d.to_string())
        );
    }
    // The shift-recovering encoding of the 2009 construction on [63, 39, 9]: c = gen (q m + 1),
    // q the minimal polynomial of β = α^11, so c(β) / gen(β) = 1 and a shift x^r gives β^r.
    let gen = [1, 3, 5, 7]
        .iter()
        .fold(1u64, |g, &c| clmul(g, polys[coset_of(c)]));
    let q = polys[coset_of(11)];
    let beta = gf64_pow(2, 11);
    let gb = gf64_eval(gen, beta);
    assert_ne!(gb, 0);
    let mut ok = 0;
    for _ in 0..10_000 {
        let m = rnd() & ((1 << 33) - 1);
        let r = (rnd() % 63) as usize;
        let c = clmul(gen, clmul(q, m) ^ 1);
        assert!(c <= M63);
        let w = rot63(c, r);
        let v = gf64_eval(w, beta);
        let found = (0..63)
            .find(|&s| gf64_mul(gf64_pow(beta, s), gb) == v)
            .unwrap();
        if found == r && rot63(w, 63 - found) == c {
            ok += 1;
        }
    }
    println!("\nShift recovery (2009 form) on [63, 39, 9] with 33 message bits: {ok} of 10000 random (message, shift) pairs recovered the shift and the word.");
}

// Conflict graphs between IDs at whole-chip maps, over all 2³² IDs without visiting them:
// `rakkan-phases conflicts`, `stream-bounds` and `conflict-controls`, the research commands of
// `docs/contributing/results/2026-12-12-conflict-graph-plan.md` (section 7.6). `x` and `y`
// conflict at radius `r` through a map `σ` when `d(σ(m(x)), m(y)) ≤ r`, `m(x) = p(x) ⊕ g`.

/// A whole-chip map prepared for the enumeration of conflicts under one key: the solutions
/// `x` of `A_σ x = c ⊕ s_lin(e)` (as in [`moved_reads`]) and, linearly, the ID `y` that the
/// moved read `σ(m(x)) ⊕ g ⊕ e` is the packet of.
struct ConflictMap<'a> {
    mv: &'a Moved,
    /// Every combination of the kernel of `A_σ`, and the ID bits of `σ ℓ(k)` for each.
    kernel: Vec<u32>,
    kernel_y: Vec<u32>,
    /// The ID bits of `σ ℓ(x)`, by the bytes of `x`.
    by_byte: [[u32; 256]; 4],
    /// `s_lin((I ⊕ σ)(p(0) ⊕ g))` and the ID bits of `σ(p(0) ⊕ g) ⊕ g`.
    c: u32,
    k: u32,
    /// The index of `σ⁻¹` in the same list.
    inverse: usize,
}

fn conflict_maps<'a>(maps: &[&'a Moved], g: u64) -> Vec<ConflictMap<'a>> {
    let p0 = packet(0);
    let ell = |x: u32| packet(x) ^ p0;
    let idbits = |w: u64| (w >> 16) as u32;
    let index: HashMap<Perm, usize> = maps.iter().enumerate().map(|(i, m)| (m.perm, i)).collect();
    maps.iter()
        .map(|&mv| {
            let col: Vec<u32> = (0..32)
                .map(|j| idbits(apply(&mv.perm, ell(1 << j))))
                .collect();
            let lin = |x: u32| {
                (0..32)
                    .filter(|j| x >> j & 1 == 1)
                    .fold(0, |a, j| a ^ col[j])
            };
            let kernel = combinations(&mv.span.kernel);
            let kernel_y = kernel.iter().map(|&k| lin(k)).collect();
            let by_byte =
                core::array::from_fn(|b| core::array::from_fn(|v| lin((v as u32) << (8 * b))));
            let m0 = p0 ^ g;
            let mut inv = [0usize; 64];
            for k in 0..64 {
                inv[mv.perm[k]] = k;
            }
            // usize::MAX: the set is not closed under inverses (negative control NC2).
            let inverse = index.get(&inv).copied().unwrap_or(usize::MAX);
            ConflictMap {
                mv,
                kernel,
                kernel_y,
                by_byte,
                c: syn_lin(apply(&mv.perm, m0) ^ m0, Code::Parity),
                k: idbits(apply(&mv.perm, m0) ^ g),
                inverse,
            }
        })
        .collect()
}

/// The maps of `set` (`shifts`: the 63 cyclic shifts; `all`: the 511 maps) among `maps`.
fn map_set<'a>(maps: &'a [Moved], set: &str) -> Vec<&'a Moved> {
    match set {
        "shifts" => maps.iter().filter(|m| m.sym == 0).collect(),
        "all" => maps.iter().collect(),
        _ => panic!("MAPS: shifts or all"),
    }
}

/// Calls `f(pattern, its linear syndrome)` for every pattern of weight `w` whose first set
/// position is `first` (for `w = 0`: the zero pattern, when `first` is 0).
fn each_pattern(cols: &[u32; 64], w: usize, first: usize, f: &mut impl FnMut(u64, u32)) {
    fn rec(
        cols: &[u32; 64],
        from: usize,
        left: usize,
        e: u64,
        s: u32,
        f: &mut impl FnMut(u64, u32),
    ) {
        if left == 0 {
            return f(e, s);
        }
        for k in from..=64 - left {
            rec(cols, k + 1, left - 1, e | 1 << (63 - k), s ^ cols[k], f);
        }
    }
    if w == 0 {
        if first == 0 {
            f(0, 0);
        }
    } else if first + w <= 64 {
        rec(cols, first + 1, w - 1, 1 << (63 - first), cols[first], f);
    }
}

/// Every solution `(x, y)` of the maps `sel` (indices into `cm`) at the pattern weights
/// `weights`, on `threads` threads: `f(state, map, x, y, e)` with `y` the ID read (`y = x`
/// for an own read). Each thread starts from `init()`; the states are returned.
fn enumerate<S: Send>(
    cm: &[ConflictMap],
    sel: &[usize],
    weights: &[usize],
    threads: usize,
    init: impl Fn() -> S + Sync,
    f: impl Fn(&mut S, usize, u32, u32, u64) + Sync,
) -> Vec<S> {
    let cols: [u32; 64] = core::array::from_fn(|k| syn_lin(1 << (63 - k), Code::Parity));
    let tasks: Vec<(usize, usize, usize)> = sel
        .iter()
        .flat_map(|&m| {
            weights.iter().flat_map(move |&w| {
                (0..if w == 0 { 1 } else { 64 }).map(move |first| (m, w, first))
            })
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads.max(1))
            .map(|_| {
                sc.spawn(|| {
                    let mut st = init();
                    while let Some(&(m, w, first)) = tasks.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        let c = &cm[m];
                        each_pattern(&cols, w, first, &mut |e, se| {
                            if let Some(x0) = c.mv.span.solve(c.c ^ se) {
                                let y0 = c
                                    .by_byte
                                    .iter()
                                    .enumerate()
                                    .fold(c.k ^ (e >> 16) as u32, |a, (b, t)| {
                                        a ^ t[(x0 >> (8 * b) & 255) as usize]
                                    });
                                for (&kx, &ky) in c.kernel.iter().zip(&c.kernel_y) {
                                    f(&mut st, m, x0 ^ kx, y0 ^ ky, e);
                                }
                            }
                        });
                    }
                    st
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// The moved read of `x` through `cm`'s map under mask `g` with pattern `e`, computed
/// directly: it must be the packet of `y`.
fn check_read(c: &ConflictMap, g: u64, x: u32, y: u32, e: u64) {
    let read = apply(&c.mv.perm, packet(x) ^ g) ^ g ^ e;
    assert!(
        syndrome(read, Code::Parity) == 0 && (read >> 16) as u32 == y,
        "the algebra of conflicts: x {x} y {y} e {e:#x}"
    );
}

/// The undirected edge `{x, y}` as one number, the smaller ID high.
fn edge_key(x: u32, y: u32) -> u64 {
    (x.min(y) as u64) << 32 | x.max(y) as u64
}

/// One bit per ID, not shared (512 MiB, allocated lazily).
struct Bits(Vec<u64>);

impl Bits {
    fn new() -> Bits {
        Bits(vec![0; 1 << 26])
    }
    fn get(&self, x: u32) -> bool {
        self.0[(x >> 6) as usize] >> (x & 63) & 1 == 1
    }
    fn set(&mut self, x: u32) {
        self.0[(x >> 6) as usize] |= 1 << (x & 63);
    }
}

/// An exact maximum independent set of a graph of at most 64 vertices (`adj[v]`: the
/// neighbours of `v` as bits) within `cand`: branch and bound, taking a vertex of degree 0 or
/// 1 in `cand` without branching (some maximum set contains it).
fn max_independent(adj: &[u64], cand: u64) -> u64 {
    fn rec(adj: &[u64], mut cand: u64, mut taken: u64, best: &mut u64) {
        loop {
            if cand == 0 {
                if taken.count_ones() > best.count_ones() {
                    *best = taken;
                }
                return;
            }
            if taken.count_ones() + cand.count_ones() <= best.count_ones() {
                return;
            }
            let mut low = None;
            let mut high = (0u32, 0usize);
            let mut c = cand;
            while c != 0 {
                let v = c.trailing_zeros() as usize;
                c &= c - 1;
                let d = (adj[v] & cand).count_ones();
                if d <= 1 {
                    low = Some(v);
                    break;
                }
                if d > high.0 {
                    high = (d, v);
                }
            }
            match low {
                Some(v) => {
                    taken |= 1 << v;
                    cand &= !(adj[v] | 1 << v);
                }
                None => {
                    let v = high.1;
                    rec(adj, cand & !(adj[v] | 1 << v), taken | 1 << v, best);
                    cand &= !(1 << v);
                }
            }
        }
    }
    let mut best = 0;
    rec(adj, cand, 0, &mut best);
    best
}

/// The canonical form of a graph of `k ≤ 8` vertices: the least upper-triangle adjacency
/// word over all relabellings.
fn canonical(k: usize, edges: &[(usize, usize)]) -> u64 {
    let pair = |a: usize, b: usize| {
        let (a, b) = (a.min(b), a.max(b));
        b * (b - 1) / 2 + a
    };
    let mut perm: Vec<usize> = (0..k).collect();
    // Heap's algorithm over the k! relabellings.
    let mut c = vec![0usize; k];
    let mut i = 0;
    let eval = |p: &[usize]| {
        edges
            .iter()
            .fold(0u64, |a, &(u, v)| a | 1 << pair(p[u], p[v]))
    };
    let mut best = eval(&perm);
    while i < k {
        if c[i] < i {
            if i % 2 == 0 {
                perm.swap(0, i);
            } else {
                perm.swap(c[i], i);
            }
            best = best.min(eval(&perm));
            c[i] += 1;
            i = 0;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    best
}

/// The edges of a component between its local vertex numbers.
type LocalEdges = Vec<(usize, usize)>;

/// The structure of a conflict graph given by its sorted, distinct edges.
#[derive(Default, PartialEq, Debug)]
struct Analysis {
    non_isolated: u64,
    edges: u64,
    /// Component size: number of components.
    sizes: BTreeMap<usize, u64>,
    /// `N − α`: the IDs that a maximum independent set leaves out, all of them non-isolated.
    deficiency: u64,
    /// A greedy maximal matching in edge order (`N − ν` is an upper bound on `α`).
    matching: u64,
    /// Components of at most 8 IDs by canonical form: (size, form) → (count, `α`, edges);
    /// larger ones one by one.
    classes: BTreeMap<(usize, u64), (u64, u32, LocalEdges)>,
    large: Vec<(usize, u32, LocalEdges)>,
    /// The IDs a maximum independent set leaves out (when asked for).
    removed: Vec<u32>,
    /// The IDs of the largest components of at least 4 IDs (three at most).
    largest: Vec<Vec<u32>>,
}

fn analyse(edges: &[u64], keep_removed: bool) -> Analysis {
    let mut a = Analysis {
        edges: edges.len() as u64,
        ..Analysis::default()
    };
    let (mut once, mut twice) = (Bits::new(), Bits::new());
    for &e in edges {
        for v in [(e >> 32) as u32, e as u32] {
            if once.get(v) {
                twice.set(v);
            } else {
                once.set(v);
            }
        }
    }
    // A component that is a single edge has both ends of degree 1; every other edge goes to
    // the rest, which is split into components.
    let mut rest = Vec::new();
    let mut pairs = 0u64;
    for &e in edges {
        if twice.get((e >> 32) as u32) || twice.get(e as u32) {
            rest.push(e);
        } else {
            pairs += 1;
            if keep_removed {
                a.removed.push(e as u32);
            }
        }
    }
    drop((once, twice));
    let mut verts: Vec<u32> = rest
        .iter()
        .flat_map(|&e| [(e >> 32) as u32, e as u32])
        .collect();
    verts.sort_unstable();
    verts.dedup();
    a.non_isolated = 2 * pairs + verts.len() as u64;
    a.matching = pairs;
    a.deficiency = pairs;
    if pairs > 0 {
        a.sizes.insert(2, pairs);
    }
    let idx = |v: u32| verts.binary_search(&v).unwrap() as u32;
    let mut parent: Vec<u32> = (0..verts.len() as u32).collect();
    fn root(p: &mut [u32], mut i: u32) -> u32 {
        while p[i as usize] != i {
            p[i as usize] = p[p[i as usize] as usize];
            i = p[i as usize];
        }
        i
    }
    let mut matched = vec![false; verts.len()];
    for &e in &rest {
        let (i, j) = (idx((e >> 32) as u32), idx(e as u32));
        if !matched[i as usize] && !matched[j as usize] {
            matched[i as usize] = true;
            matched[j as usize] = true;
            a.matching += 1;
        }
        let (i, j) = (root(&mut parent, i), root(&mut parent, j));
        parent[i as usize] = j;
    }
    drop(matched);
    let mut by_root: Vec<(u32, u32)> = (0..rest.len())
        .map(|i| (root(&mut parent, idx((rest[i] >> 32) as u32)), i as u32))
        .collect();
    drop(parent);
    by_root.sort_unstable();
    for group in by_root.chunk_by(|a, b| a.0 == b.0) {
        let group: Vec<u64> = group.iter().map(|&(_, i)| rest[i as usize]).collect();
        let mut ids: Vec<u32> = group
            .iter()
            .flat_map(|&e| [(e >> 32) as u32, e as u32])
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let k = ids.len();
        let local: Vec<(usize, usize)> = group
            .iter()
            .map(|&e| {
                (
                    ids.binary_search(&((e >> 32) as u32)).unwrap(),
                    ids.binary_search(&(e as u32)).unwrap(),
                )
            })
            .collect();
        *a.sizes.entry(k).or_insert(0) += 1;
        if k >= 4 {
            a.largest.push(ids.clone());
            a.largest.sort_by_key(|c| std::cmp::Reverse(c.len()));
            a.largest.truncate(3);
        }
        assert!(
            k <= 64,
            "a component of {k} IDs: beyond the exact solver of this tool"
        );
        let mut adj = vec![0u64; k];
        for &(u, v) in &local {
            adj[u] |= 1 << v;
            adj[v] |= 1 << u;
        }
        let best = max_independent(&adj, if k == 64 { u64::MAX } else { (1 << k) - 1 });
        let alpha = best.count_ones();
        a.deficiency += (k as u32 - alpha) as u64;
        if keep_removed {
            a.removed
                .extend((0..k).filter(|&v| best >> v & 1 == 0).map(|v| ids[v]));
        }
        if k <= 8 {
            let entry = a
                .classes
                .entry((k, canonical(k, &local)))
                .or_insert((0, alpha, local));
            assert_eq!(entry.1, alpha, "isomorphic components with different α");
            entry.0 += 1;
        } else {
            a.large.push((k, alpha, local));
        }
    }
    a
}

/// `{x, y}` → `{h(x), h(y)}` for a bijection `h` of the IDs, in place, sorted again
/// (negative control NC5).
fn relabel(edges: &mut [u64]) {
    let h = |x: u32| (x ^ 0x5bd1_e995).wrapping_mul(0x2c1b_3c6d).rotate_left(13) ^ 0x7215_0009;
    edges
        .iter_mut()
        .for_each(|e| *e = edge_key(h((*e >> 32) as u32), h(*e as u32)));
    edges.sort_unstable();
}

fn sizes_text(sizes: &BTreeMap<usize, u64>) -> String {
    sizes
        .iter()
        .map(|(k, n)| format!("{k}: {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The floor of `log₂(2³² − d)`.
fn bits_of(d: u64) -> u32 {
    63 - ((1u64 << 32) - d).leading_zeros()
}

/// The classes of components (for the solvers outside this tool): one line per canonical
/// class of at most 8 IDs and per larger component, with its count, `α` and edges.
fn write_classes(path: &std::path::Path, a: &Analysis) {
    use std::io::Write;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("OUT"));
    if let Some(&n) = a.sizes.get(&2) {
        writeln!(f, "k 2 count {n} alpha 1 edges 0-1").unwrap();
    }
    for ((k, _), (n, alpha, local)) in &a.classes {
        writeln!(
            f,
            "k {k} count {n} alpha {alpha} edges {}",
            local
                .iter()
                .map(|(u, v)| format!("{u}-{v}"))
                .collect::<Vec<_>>()
                .join(" ")
        )
        .unwrap();
    }
    for (k, alpha, local) in &a.large {
        writeln!(
            f,
            "k {k} count 1 alpha {alpha} edges {}",
            local
                .iter()
                .map(|(u, v)| format!("{u}-{v}"))
                .collect::<Vec<_>>()
                .join(" ")
        )
        .unwrap();
    }
}

/// The edges of one member and map set at radius `max_r`, through one map of each inverse
/// pair (an edge found through `σ` from `x` is found through `σ⁻¹` from `y`; a self-inverse
/// map keeps the arcs with `x < y`), every solution checked by its read word. Odd patterns
/// are enumerated as well and must have no solution (NC4); their count is returned.
fn edges_one_per_pair(cm: &[ConflictMap], g: u64, max_r: usize, threads: usize) -> (Vec<u64>, u64) {
    assert!(
        cm.iter().all(|c| c.inverse != usize::MAX),
        "the map set is closed under inverses"
    );
    let sel: Vec<usize> = (0..cm.len()).filter(|&i| cm[i].inverse >= i).collect();
    let odd: Vec<usize> = (1..=max_r).step_by(2).collect();
    let even: Vec<usize> = (0..=max_r).step_by(2).collect();
    let odd_hits: u64 = enumerate(cm, &sel, &odd, threads, || 0u64, |n, _, _, _, _| *n += 1)
        .iter()
        .sum();
    let keep = |m: usize, x: u32, y: u32| x != y && (cm[m].inverse != m || x < y);
    let total: usize = enumerate(
        cm,
        &sel,
        &even,
        threads,
        || 0usize,
        |n, m, x, y, _| *n += usize::from(keep(m, x, y)),
    )
    .iter()
    .sum();
    let out = std::sync::Mutex::new(Vec::with_capacity(total));
    enumerate(
        cm,
        &sel,
        &even,
        threads,
        Vec::new,
        |buf: &mut Vec<u64>, m, x, y, e| {
            check_read(&cm[m], g, x, y, e);
            if keep(m, x, y) {
                buf.push(edge_key(x, y));
                if buf.len() >= 1 << 20 {
                    out.lock().unwrap().append(buf);
                }
            }
        },
    )
    .into_iter()
    .for_each(|mut b| out.lock().unwrap().append(&mut b));
    let mut out = out.into_inner().unwrap();
    out.sort_unstable();
    out.dedup();
    (out, odd_hits)
}

struct Options {
    threads: usize,
    spot: usize,
    smooth: bool,
}

/// `rakkan-phases conflicts MAX_R MAPS MEMBERS OUT`: for each member and map set, the
/// conflict graph at every radius up to `MAX_R` (at `MAX_R ≤ 2`) or at `MAX_R` alone: its
/// components, exact `α` per component, bounds, and the checks of the plan's section 7.4.
fn conflicts(max_r: usize, sets: &[String], members: &[usize], out: &std::path::Path, o: &Options) {
    std::fs::create_dir_all(out).expect("OUT");
    let all = moved_maps(Code::Parity);
    println!("# Conflict graphs at whole-chip maps, all 2³² IDs, `r ≤ {max_r}`\n");
    println!("Edges `{{x, y}}`: some map `σ` of the set has `d(σ(m(x)), m(y)) ≤ r`, `y ≠ x`. `N − α` from exact `α` per component. Open: `N − |non-isolated|`. Bounds: `N − |E|` (lower), `N − ν` with a greedy maximal matching `ν` (upper).\n");
    println!("| Member | Maps | `r ≤` | Hits | Non-isolated | Edges | Own-read IDs | Components (size: count) | `N − α` | `(N − α)` / non-isolated | `N − \\|E\\|`, `N − ν` | `b` open, registry | Checks |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut notes = Vec::new();
    // For NC3 (section 7.3): member 0's maximum independent set and the edges of members 0
    // and 11 with the maps they are found through, at the largest radius ≤ 2, shifts.
    type Nc3 = (Vec<u64>, HashMap<u64, BTreeSet<usize>>, Vec<u32>);
    let mut nc3: HashMap<usize, Nc3> = HashMap::new();
    for set in sets {
        let maps = map_set(&all, set);
        for &n in members {
            let start = Instant::now();
            let g = mask(member(n));
            let cm = conflict_maps(&maps, g);
            let mut rows: Vec<(usize, Vec<u64>, u64, u64)> = Vec::new(); // (r, edges, hits, own IDs)
            let mut checks = Vec::new();
            if max_r <= 2 {
                // Every map: the arcs with their weights, to check the symmetry.
                let sel: Vec<usize> = (0..cm.len()).collect();
                let weights: Vec<usize> = (0..=max_r).collect();
                let parts = enumerate(
                    &cm,
                    &sel,
                    &weights,
                    o.threads,
                    || (Vec::new(), 0u64),
                    |st: &mut (Vec<(u32, u32, u16, u8)>, u64), m, x, y, e| {
                        check_read(&cm[m], g, x, y, e);
                        st.1 += 1;
                        st.0.push((x, y, m as u16, e.count_ones() as u8));
                    },
                );
                let hits_total: u64 = parts.iter().map(|p| p.1).sum();
                let arcs: Vec<(u32, u32, u16, u8)> = parts.into_iter().flat_map(|p| p.0).collect();
                assert!(
                    arcs.iter().all(|a| a.3 % 2 == 0),
                    "NC4: a solution at an odd pattern"
                );
                checks.push("NC4 odd 0".to_string());
                // Symmetry: the least weight of x → y equals that of y → x.
                let mut least: HashMap<(u32, u32), u8> = HashMap::new();
                for &(x, y, _, w) in arcs.iter().filter(|a| a.0 != a.1) {
                    let v = least.entry((x, y)).or_insert(w);
                    *v = (*v).min(w);
                }
                let symmetric = least
                    .iter()
                    .all(|(&(x, y), &w)| least.get(&(y, x)) == Some(&w));
                assert!(symmetric, "member {n} {set}: an arc without its reverse");
                checks.push("symmetric".into());
                for r in 0..=max_r {
                    let mut e: Vec<u64> = least
                        .iter()
                        .filter(|&(_, &w)| w as usize <= r)
                        .map(|(&(x, y), _)| edge_key(x, y))
                        .collect();
                    e.sort_unstable();
                    e.dedup();
                    let hits = arcs.iter().filter(|a| a.3 as usize <= r).count() as u64;
                    let own = arcs
                        .iter()
                        .filter(|a| a.3 as usize <= r && a.0 == a.1)
                        .map(|a| a.0)
                        .collect::<BTreeSet<_>>()
                        .len() as u64;
                    rows.push((r, e, hits, own));
                }
                assert_eq!(hits_total, arcs.len() as u64);
                // The enumeration used at larger radii gives the same edges.
                let (pair_edges, odd) = edges_one_per_pair(&cm, g, max_r, o.threads);
                assert_eq!(odd, 0, "NC4");
                assert_eq!(
                    pair_edges, rows[max_r].1,
                    "member {n} {set}: one map per inverse pair against every map"
                );
                checks.push("one map per inverse pair: same edges".into());
                if set == "shifts" && (n == 0 || n == 11) {
                    let mut via: HashMap<u64, BTreeSet<usize>> = HashMap::new();
                    for &(x, y, m, _) in arcs.iter().filter(|a| a.0 != a.1) {
                        via.entry(edge_key(x, y))
                            .or_default()
                            .insert(cm[m as usize].mv.span.rank());
                    }
                    nc3.insert(n, (rows[max_r].1.clone(), via, Vec::new()));
                }
            } else {
                let (e, odd) = edges_one_per_pair(&cm, g, max_r, o.threads);
                assert_eq!(odd, 0, "NC4");
                checks.push("NC4 odd 0".into());
                rows.push((max_r, e, 0, 0));
            }
            let smooth_ids = o
                .smooth
                .then(|| smooth_all(g, Code::Parity, 88, o.threads).1);
            for (r, mut e, hits, own) in rows {
                let a = analyse(&e, set == "shifts" && n == 0 && r == max_r && max_r <= 2);
                assert!(
                    a.matching <= a.deficiency && a.deficiency <= a.edges,
                    "N − |E| ≤ α ≤ N − ν"
                );
                let mut c = checks.clone();
                if r == max_r && o.spot > 0 {
                    c.push(spot_check(&cm, g, &e, r, o.spot));
                }
                if let Some(v) = nc3.get_mut(&n) {
                    if set == "shifts" && r == max_r && n == 0 {
                        v.2 = a.removed.clone();
                    }
                }
                write_classes(&out.join(format!("classes-m{n}-{set}-r{r}.txt")), &a);
                for c in &a.largest {
                    notes.push(format!(
                        "- Member {n}, {set}, `r ≤ {r}`: a component of {} IDs: {}.",
                        c.len(),
                        c.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
                    ));
                }
                if let Some(listed) = &smooth_ids {
                    let smooth: std::collections::HashSet<u32> = listed.iter().copied().collect();
                    let kept: Vec<u64> = e
                        .iter()
                        .copied()
                        .filter(|&k| {
                            !smooth.contains(&((k >> 32) as u32)) && !smooth.contains(&(k as u32))
                        })
                        .collect();
                    let s = analyse(&kept, false);
                    let mut ends: Vec<u32> = e
                        .iter()
                        .flat_map(|&k| [(k >> 32) as u32, k as u32])
                        .collect();
                    ends.sort_unstable();
                    ends.dedup();
                    let both = listed
                        .iter()
                        .filter(|x| ends.binary_search(x).is_ok())
                        .count() as u64;
                    notes.push(format!(
                        "- Member {n}, {set}, `r ≤ {r}`, smoothness ≥ 88 removed ({} IDs, {both} of them non-isolated): registry `cap = α(G − smooth) = N − {}`, open `cap = N − {}`.",
                        listed.len(),
                        listed.len() as u64 + s.deficiency,
                        a.non_isolated + listed.len() as u64 - both
                    ));
                }
                // NC5: the same graph under a bijection of the IDs (in place: the edges are
                // not needed afterwards).
                relabel(&mut e);
                let b = analyse(&e, false);
                drop(e);
                assert!(
                    b.sizes == a.sizes
                        && b.deficiency == a.deficiency
                        && b.non_isolated == a.non_isolated
                        && b.edges == a.edges,
                    "NC5: relabelling changed the components or α"
                );
                c.push("NC5 unchanged".into());
                println!(
                    "| {n} | {set} ({}) | {r} | {} | {} | {} | {} | {} | {} | {:.4} | `N − {}`, `N − {}` | {}, {} | {} |",
                    maps.len(),
                    if max_r <= 2 { hits.to_string() } else { "—".into() },
                    a.non_isolated,
                    a.edges,
                    if max_r <= 2 { own.to_string() } else { "—".into() },
                    sizes_text(&a.sizes),
                    a.deficiency,
                    if a.non_isolated > 0 { a.deficiency as f64 / a.non_isolated as f64 } else { f64::NAN },
                    a.edges,
                    a.matching,
                    bits_of(a.non_isolated),
                    bits_of(a.deficiency),
                    c.join("; ")
                );
            }
            eprintln!(
                "member {n} {set} r ≤ {max_r}: {:.1} s",
                start.elapsed().as_secs_f64()
            );
        }
    }
    if let (Some(m0), Some(m11)) = (nc3.get(&0), nc3.get(&11)) {
        // NC3 (i): member 0's maximum independent set under member 11's key.
        let removed: std::collections::HashSet<u32> = m0.2.iter().copied().collect();
        let inside = m11
            .0
            .iter()
            .filter(|&&k| !removed.contains(&((k >> 32) as u32)) && !removed.contains(&(k as u32)))
            .count();
        notes.push(format!(
            "- NC3 (i): member 0's maximum independent set (all IDs but {}) holds {inside} of member 11's {} edges ({:.4}).",
            removed.len(),
            m11.0.len(),
            inside as f64 / m11.0.len() as f64
        ));
        // NC3 (ii): the overlap of the edge sets, by the rank of the maps an edge of member 0
        // is found through.
        let e11: std::collections::HashSet<u64> = m11.0.iter().copied().collect();
        let shared = m0.0.iter().filter(|k| e11.contains(k)).count();
        notes.push(format!(
            "- NC3 (ii): `|E₀ ∩ E₁₁| / |E₀|` = {shared} / {} = {:.4}.",
            m0.0.len(),
            shared as f64 / m0.0.len() as f64
        ));
        let mut by_rank: BTreeMap<usize, (u64, u64)> = BTreeMap::new();
        for k in &m0.0 {
            for &rank in &m0.1[k] {
                let v = by_rank.entry(rank).or_insert((0, 0));
                v.0 += 1;
                v.1 += u64::from(e11.contains(k));
            }
        }
        notes.push(format!("  By the rank of `A_σ` (rank: shared / edges of member 0 found through such a map): {}.", by_rank.iter().map(|(r, (a, b))| format!("{r}: {b} / {a}")).collect::<Vec<_>>().join(", ")));
    }
    if !notes.is_empty() {
        println!("\n{}", notes.join("\n"));
    }
}

/// The completeness spot check of the plan's section 7.4: for `count` IDs of the stream
/// `0x7215_0008`, every map's moved read is decoded by the [`rakkan_detect::internals::Decoder`] at
/// radius `r`; every other ID it names must be an edge.
fn spot_check(cm: &[ConflictMap], g: u64, edges: &[u64], r: usize, count: usize) -> String {
    let decoder = rakkan_detect::internals::Decoder::new(Code::Parity, r as u32);
    let z = [1.0; 64];
    let ids: Vec<u32> = stream(0x7215_0008).take(count).collect();
    let res = par_map(&ids, 4, |x| {
        let (mut hits, mut missing) = (0u64, 0u64);
        for c in cm {
            let w = apply(&c.mv.perm, packet(x) ^ g) ^ g;
            match decoder.decode(w, &z) {
                Some((p, _)) if (p >> 16) as u32 != x => {
                    hits += 1;
                    missing +=
                        u64::from(edges.binary_search(&edge_key(x, (p >> 16) as u32)).is_err());
                }
                _ => {}
            }
        }
        (hits, missing)
    });
    let (hits, missing) = res.iter().fold((0, 0), |a, r| (a.0 + r.0, a.1 + r.1));
    assert_eq!(
        missing, 0,
        "spot check: a decoded conflict missing from the edges"
    );
    format!("spot check {count} IDs: {hits} decoded other IDs, {missing} missing")
}

/// One bit per ID, shared between threads (512 MiB).
struct AtomicBits(Vec<AtomicU64>);

impl AtomicBits {
    fn new() -> AtomicBits {
        AtomicBits((0..1usize << 26).map(|_| AtomicU64::new(0)).collect())
    }
    fn get(&self, x: u32) -> bool {
        self.0[(x >> 6) as usize].load(Ordering::Relaxed) >> (x & 63) & 1 == 1
    }
    /// Sets the bit and returns whether it was set before.
    fn set(&self, x: u32) -> bool {
        self.0[(x >> 6) as usize].fetch_or(1 << (x & 63), Ordering::Relaxed) >> (x & 63) & 1 == 1
    }
    fn unset(&self, x: u32) {
        self.0[(x >> 6) as usize].fetch_and(!(1 << (x & 63)), Ordering::Relaxed);
    }
    fn count(&self) -> u64 {
        self.0
            .iter()
            .map(|w| w.load(Ordering::Relaxed).count_ones() as u64)
            .sum()
    }
    fn clear(&self) {
        self.0.iter().for_each(|w| w.store(0, Ordering::Relaxed));
    }
}

/// `rakkan-phases stream-bounds MAX_R MAPS MEMBER`: bounds on `α` at a radius whose edges are
/// not stored, by passes over the enumeration (section 5.2 of the plan). Pass 1 counts the
/// degrees (with multiplicity: an edge found through two maps counts twice, so each degree is
/// an upper bound) for Caro–Wei and the open mode. Then
/// rounds of leaf removal (Karp–Sipser): a pass counts the degrees among the IDs still in
/// play, the IDs of degree 0 join the set, and a second pass takes every ID of degree 1 into
/// the set and removes its neighbour (of an edge whose ends both have degree 1, the smaller
/// ID is taken); each removed ID and its leaf form a matching, for `N − ν`. Rounds stop when
/// none is taken, when no ID is left, or before the time
/// budget would run out; then every ID still in play joins the set except the larger end of
/// each edge among them. A last pass through every map of the set (not one per inverse pair)
/// checks each read word directly and that no edge has both ends in the set.
fn stream_bounds(max_r: usize, set: &str, n: usize, threads: usize, budget: f64) {
    let start = Instant::now();
    let all = moved_maps(Code::Parity);
    let maps = map_set(&all, set);
    let g = mask(member(n));
    let cm = conflict_maps(&maps, g);
    assert!(cm.iter().all(|c| c.inverse != usize::MAX));
    let sel: Vec<usize> = (0..cm.len()).filter(|&i| cm[i].inverse >= i).collect();
    let even: Vec<usize> = (0..=max_r).step_by(2).collect();
    let odd: Vec<usize> = (1..=max_r).step_by(2).collect();
    let keep = |m: usize, x: u32, y: u32| x != y && (cm[m].inverse != m || x < y);
    let n_ids = 1u64 << 32;
    let log2 = |v: u64| (v as f64).log2();
    println!("# Streaming bounds: member {n}, {set} ({} maps, {} enumerated, one per inverse pair), `r ≤ {max_r}`\n", maps.len(), sel.len());
    let deg: Vec<std::sync::atomic::AtomicU8> = (0..n_ids)
        .map(|_| std::sync::atomic::AtomicU8::new(0))
        .collect();
    let (alive, in_set, mark_a, mark_b) = (
        AtomicBits::new(),
        AtomicBits::new(),
        AtomicBits::new(),
        AtomicBits::new(),
    );
    let bump = |x: u32| {
        let _ =
            deg[x as usize].try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1));
    };
    let lap = |what: &str, t: Instant| {
        let s = t.elapsed().as_secs_f64();
        eprintln!(
            "{what}: {s:.0} s (total {:.0} s)",
            start.elapsed().as_secs_f64()
        );
        s
    };

    // Pass 1: degrees with multiplicity, and the odd patterns.
    let t = Instant::now();
    let odd_hits: u64 = enumerate(&cm, &sel, &odd, threads, || 0u64, |c, _, _, _, _| *c += 1)
        .iter()
        .sum();
    assert_eq!(odd_hits, 0, "NC4: a solution at an odd pattern");
    let arcs: u64 = enumerate(
        &cm,
        &sel,
        &even,
        threads,
        || 0u64,
        |c, m, x, y, _| {
            if keep(m, x, y) {
                *c += 1;
                bump(x);
                bump(y);
            }
        },
    )
    .iter()
    .sum();
    let pass = lap("pass 1", t);
    let mut hist = [0u64; 256];
    let mut caro_wei = 0f64;
    for d in &deg {
        let d = d.load(Ordering::Relaxed);
        hist[d as usize] += 1;
    }
    for (d, &c) in hist.iter().enumerate() {
        caro_wei += c as f64 / (1 + d) as f64;
    }
    let non_isolated = n_ids - hist[0];
    let degree_sum: u64 = hist.iter().enumerate().map(|(d, &c)| d as u64 * c).sum();
    println!("- Pass 1: {arcs} edges found (with multiplicity), odd patterns: {odd_hits} solutions (NC4).");
    println!(
        "- Non-isolated IDs: {non_isolated}. Open mode `cap = N − {non_isolated}` = {} = 2^{:.3}.",
        n_ids - non_isolated,
        log2(n_ids - non_isolated)
    );
    println!(
        "- Degrees with multiplicity (upper bounds on the degrees): mean {:.4}, largest {}, {} IDs at the cap 255. Histogram (degree: IDs): {}.",
        degree_sum as f64 / n_ids as f64,
        (0..256).rev().find(|&d| hist[d] > 0).unwrap(),
        hist[255],
        hist.iter().enumerate().filter(|(_, &c)| c > 0).map(|(d, c)| format!("{d}: {c}")).collect::<Vec<_>>().join(", ")
    );
    println!("- Caro–Wei `Σ 1/(1 + d)` with these degrees (lower bound on `α`): {caro_wei:.0} = 2^{:.4}. Turán `N / (1 + d̄)`: 2^{:.4}.", caro_wei.log2(), (n_ids as f64 / (1.0 + degree_sum as f64 / n_ids as f64)).log2());

    // Rounds of leaf removal.
    for x in 0..n_ids {
        if deg[x as usize].load(Ordering::Relaxed) == 0 {
            in_set.set(x as u32);
        } else {
            alive.set(x as u32);
        }
    }
    println!("\n| Round | Isolated taken | Leaves taken | Neighbours removed | In the set | Still in play |\n|---|---|---|---|---|---|");
    let mut round = 0;
    let mut first = true;
    let mut stopped = "no ID left";
    // Each ID removed in a round is the only neighbour of a leaf taken in that round, and a
    // leaf has one neighbour: the pairs form a matching, whose size bounds `α` from above.
    let mut matching = 0u64;
    loop {
        let t = Instant::now();
        let mut isolated = 0;
        if !first {
            // Degrees among the IDs in play.
            deg.iter().for_each(|d| d.store(0, Ordering::Relaxed));
            enumerate(
                &cm,
                &sel,
                &even,
                threads,
                || (),
                |_, m, x, y, _| {
                    if keep(m, x, y) && alive.get(x) && alive.get(y) {
                        bump(x);
                        bump(y);
                    }
                },
            );
            for x in 0..n_ids {
                let x = x as u32;
                if alive.get(x) && deg[x as usize].load(Ordering::Relaxed) == 0 {
                    alive.unset(x);
                    in_set.set(x);
                    isolated += 1;
                }
            }
        }
        let degree_pass = t.elapsed().as_secs_f64();
        first = false;
        round += 1;
        mark_a.clear();
        mark_b.clear();
        // mark_a: taken; mark_b: removed.
        enumerate(
            &cm,
            &sel,
            &even,
            threads,
            || (),
            |_, m, x, y, _| {
                if keep(m, x, y) && alive.get(x) && alive.get(y) {
                    let (dx, dy) = (
                        deg[x as usize].load(Ordering::Relaxed),
                        deg[y as usize].load(Ordering::Relaxed),
                    );
                    if dx == 1 && dy == 1 {
                        mark_a.set(x.min(y));
                        mark_b.set(x.max(y));
                    } else if dx == 1 {
                        mark_a.set(x);
                        mark_b.set(y);
                    } else if dy == 1 {
                        mark_a.set(y);
                        mark_b.set(x);
                    }
                }
            },
        );
        let (mut taken, mut removed) = (0u64, 0u64);
        for w in 0..1usize << 26 {
            let (a, b) = (
                mark_a.0[w].load(Ordering::Relaxed),
                mark_b.0[w].load(Ordering::Relaxed),
            );
            assert_eq!(a & b, 0, "an ID both taken and removed");
            taken += a.count_ones() as u64;
            removed += b.count_ones() as u64;
            in_set.0[w].fetch_or(a, Ordering::Relaxed);
            alive.0[w].fetch_and(!(a | b), Ordering::Relaxed);
        }
        matching += removed;
        let left = alive.count();
        let secs = t.elapsed().as_secs_f64();
        println!(
            "| {round} | {isolated} | {taken} | {removed} | {} | {left} |",
            in_set.count()
        );
        eprintln!(
            "round {round}: degree pass {degree_pass:.0} s, round {secs:.0} s, total {:.0} s",
            start.elapsed().as_secs_f64()
        );
        if left == 0 {
            break;
        }
        if taken == 0 && isolated == 0 {
            stopped = "no leaf left";
            break;
        }
        // Two passes per round, then the clean-up and the check (about three passes).
        if start.elapsed().as_secs_f64() + secs.max(2.0 * pass) + 4.0 * pass > budget {
            stopped = "time budget";
            break;
        }
    }
    drop(deg);
    let left = alive.count();
    // Clean-up: the IDs still in play, without the larger end of each edge among them.
    mark_a.clear();
    if left > 0 {
        enumerate(
            &cm,
            &sel,
            &even,
            threads,
            || (),
            |_, m, x, y, _| {
                if keep(m, x, y) && alive.get(x) && alive.get(y) {
                    mark_a.set(x.max(y));
                }
            },
        );
    }
    let mut cleanup = 0u64;
    for w in 0..1usize << 26 {
        let add = alive.0[w].load(Ordering::Relaxed) & !mark_a.0[w].load(Ordering::Relaxed);
        cleanup += add.count_ones() as u64;
        in_set.0[w].fetch_or(add, Ordering::Relaxed);
    }
    let size = in_set.count();
    println!("\nRounds stopped: {stopped}. {left} IDs still in play; {cleanup} of them joined the set in the clean-up.");

    // The check: every map, every read word computed directly, no edge inside the set.
    let t = Instant::now();
    let all_maps: Vec<usize> = (0..cm.len()).collect();
    let check = enumerate(
        &cm,
        &all_maps,
        &even,
        threads,
        || (0u64, 0u64),
        |c: &mut (u64, u64), m, x, y, e| {
            check_read(&cm[m], g, x, y, e);
            if x != y {
                c.0 += 1;
                c.1 += u64::from(in_set.get(x) && in_set.get(y));
            }
        },
    );
    let (arcs_all, inside) = check.iter().fold((0, 0), |a, c| (a.0 + c.0, a.1 + c.1));
    lap("check", t);
    assert_eq!(inside, 0, "an edge inside the independent set");
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for w in &in_set.0 {
        h.update(w.load(Ordering::Relaxed).to_le_bytes());
    }
    let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    println!("- Check: {arcs_all} arcs through all {} maps, each read word computed directly; arcs with both ends in the set: {inside}.", maps.len());
    println!("- Independent set, checked: {size} IDs = 2^{:.4} ({:.4} N); `{}` 2³¹. Set bitmap SHA-256 (bit `x mod 64` of little-endian word `x / 64`): `{digest}`.", log2(size), size as f64 / n_ids as f64, if size > 1 << 31 { ">" } else { "≤" });
    println!("- Matching from the leaf removal (each removed ID with the leaf that removed it; edges checked by their read word above): ν = {matching}, so `α ≤ N − ν`.");
    println!("- Registry mode: `α ∈ [{size}, N − {matching}]` = [2^{:.4}, 2^{:.4}]; open mode `cap = N − {non_isolated}`.", log2(size), log2(n_ids - matching));
    eprintln!(
        "total {:.0} s on {threads} threads",
        start.elapsed().as_secs_f64()
    );
}

/// `rakkan-phases conflict-controls`: the negative controls NC1 and NC2 of the plan's section
/// 7.3 for member 0.
fn conflict_controls(threads: usize) {
    let all = moved_maps(Code::Parity);
    let shifts = map_set(&all, "shifts");
    println!("# Negative controls NC1 and NC2: member 0\n");
    // NC1: the key ignored, `d(σ(p(x)), p(y))`: the enumeration with mask 0.
    for (name, g) in [
        ("the key of member 0 (the relation)", mask(member(0))),
        ("no key (NC1: `d(σ(p(x)), p(y))`)", 0),
    ] {
        let cm = conflict_maps(&shifts, g);
        let sel: Vec<usize> = (0..cm.len()).collect();
        let set = AtomicBits::new();
        enumerate(
            &cm,
            &sel,
            &[0],
            threads,
            || (),
            |_, _, x, y, _| {
                if x != y {
                    set.set(x);
                }
            },
        );
        println!(
            "- 63 shifts, `r = 0`, {name}: {} non-isolated IDs.",
            set.count()
        );
    }
    // NC2: the shifts with dx ∈ {1, 2, 3}, not closed under inverses.
    let part: Vec<&Moved> = shifts
        .iter()
        .copied()
        .filter(|m| (1..=3).contains(&m.dx))
        .collect();
    let cm = conflict_maps(&part, mask(member(0)));
    let sel: Vec<usize> = (0..cm.len()).collect();
    for r in [0usize, 2] {
        let weights: Vec<usize> = (0..=r).collect();
        let arcs: BTreeSet<(u32, u32)> = enumerate(
            &cm,
            &sel,
            &weights,
            threads,
            Vec::new,
            |v: &mut Vec<(u32, u32)>, _, x, y, _| {
                if x != y {
                    v.push((x, y));
                }
            },
        )
        .into_iter()
        .flatten()
        .collect();
        let pairs: BTreeSet<u64> = arcs.iter().map(|&(x, y)| edge_key(x, y)).collect();
        let both = pairs
            .iter()
            .filter(|&&k| {
                arcs.contains(&((k >> 32) as u32, k as u32))
                    && arcs.contains(&(k as u32, (k >> 32) as u32))
            })
            .count();
        println!("- NC2, {} shifts with `dx ∈ {{1, 2, 3}}`, `r ≤ {r}`: {} arcs, {} pairs, {both} reciprocated, {} not reciprocated.", part.len(), arcs.len(), pairs.len(), pairs.len() - both);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| -> Option<u64> {
        args.get(i).map(|s| {
            s.strip_prefix("0x")
                .map_or_else(|| s.parse(), |h| u64::from_str_radix(h, 16))
                .expect("a number")
        })
    };
    let threads = |i: usize| num(i).map_or(4, |n| n as usize);
    match args.first().map(String::as_str) {
        Some("sample") => sample(
            num(1).expect("N") as usize,
            num(2).map_or(SAMPLE_SEED, |s| s as u32),
            threads(3),
        ),
        Some("exact") => exact(),
        Some("smooth") => smooth(),
        Some("structural") => {
            let members: Vec<usize> = args.get(1).map_or(vec![0, 11, 38], |m| {
                m.split(',')
                    .map(|n| n.parse().expect("MEMBERS: numbers"))
                    .collect()
            });
            structural(&members, threads(2))
        }
        Some("id") => one(num(1).expect("ID") as u32),
        Some("shifts") => {
            let members: Vec<usize> = args.get(3).map_or(vec![0, 11, 38], |m| {
                m.split(',')
                    .map(|n| n.parse().expect("MEMBERS: numbers"))
                    .collect()
            });
            shifts(num(1).map_or(2, |r| r as usize), threads(2), &members)
        }
        Some("invariant") => invariant(threads(1)),
        Some("shift-sample") => {
            let members: Vec<usize> = args.get(4).map_or(vec![0, 11, 38], |m| {
                m.split(',')
                    .map(|n| n.parse().expect("MEMBERS: numbers"))
                    .collect()
            });
            shift_sample(
                num(1).expect("N") as usize,
                num(2).map_or(0x7215_0005, |s| s as u32),
                threads(3),
                &members,
                args.get(5).is_some_and(|a| a == "hits"),
            )
        }
        Some("conflicts") => {
            let flag = |name: &str| {
                args.iter()
                    .position(|a| a == name)
                    .map(|i| args[i + 1].parse().expect("a number"))
            };
            let o = Options {
                threads: flag("--threads").unwrap_or(4),
                spot: flag("--spot").unwrap_or(0),
                smooth: args.iter().any(|a| a == "--smooth"),
            };
            let sets: Vec<String> = args
                .get(2)
                .expect("MAPS")
                .split(',')
                .map(String::from)
                .collect();
            let members: Vec<usize> = match args.get(3).expect("MEMBERS").split_once("..") {
                Some((a, b)) => {
                    (a.parse().expect("MEMBERS")..=b.parse().expect("MEMBERS")).collect()
                }
                None => args[3]
                    .split(',')
                    .map(|n| n.parse().expect("MEMBERS: numbers"))
                    .collect(),
            };
            conflicts(
                num(1).expect("MAX_R") as usize,
                &sets,
                &members,
                std::path::Path::new(args.get(4).expect("OUT")),
                &o,
            )
        }
        Some("stream-bounds") => {
            let budget = args
                .iter()
                .position(|a| a == "--budget")
                .map_or(3.5 * 3600.0, |i| {
                    args[i + 1].parse().expect("--budget SECONDS")
                });
            stream_bounds(
                num(1).expect("MAX_R") as usize,
                args.get(2).expect("MAPS"),
                num(3).expect("MEMBER") as usize,
                threads(4),
                budget,
            )
        }
        Some("conflict-controls") => conflict_controls(threads(1)),
        Some("stream") => {
            let keep = match args.get(3).map(String::as_str) {
                Some("risky") => Some(true),
                Some("avoid") => Some(false),
                Some("all") => None,
                _ => panic!("MODE: avoid, risky or all"),
            };
            let theta: f64 = args
                .get(4)
                .map_or(0.0, |t| t.parse().expect("THETA: a number"));
            select(
                num(1).expect("EVAL_SEED") as u32,
                num(2).expect("COUNT") as usize,
                keep,
                theta,
                threads(5),
            );
        }
        Some("issue") => {
            let (chip, t) = match args.get(1).map(String::as_str) {
                Some("L") => (1, 0),
                Some("M" | "H") => (4, 1),
                _ => panic!("LEVEL: L, M or H"),
            };
            let theta = match args.get(5).map(String::as_str) {
                Some("none") => None,
                Some(x) => Some(x.parse().expect("THETA: a number or none")),
                None => panic!("THETA: a number or none"),
            };
            issue(
                chip,
                t,
                num(2).expect("EVAL_SEED") as u32,
                num(3).expect("COUNT") as usize,
                num(4).expect("T") as u32,
                theta,
                threads(6),
            );
        }
        _ => {
            eprintln!(
                "usage: rakkan-phases sample N [SEED] [THREADS] | exact | smooth | id ID | stream EVAL_SEED COUNT avoid|risky|all [THETA] [THREADS] | issue L|M|H EVAL_SEED COUNT T THETA|none [THREADS] | structural [MEMBERS] [THREADS] | shifts [MAX_R] [THREADS] [MEMBERS] | shift-sample N [SEED] [THREADS] [MEMBERS] [hits] | invariant [THREADS] | conflicts MAX_R MAPS MEMBERS OUT [--threads N] [--spot N] [--smooth] | stream-bounds MAX_R MAPS MEMBER [THREADS] [--budget SECONDS] | conflict-controls [THREADS]"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rakkan_detect::internals::Decoder;

    /// SplitMix64, to draw test inputs (independent of the code under test).
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// The risk formula against brute force: for strong words and weak sets drawn at random
    /// (up to 12 weak positions), every assignment of the weak bits is decoded by the level's
    /// decoder, and the passes of other IDs are averaged.
    #[test]
    fn phase_risk_equals_the_average_over_the_weak_bits() {
        let cols = columns();
        let mut state = 0x7215_0002u64;
        for t in [0, 1] {
            let dec = Decoder::new(Code::Parity, t);
            for trial in 0..300 {
                let own = packet(next(&mut state) as u32);
                // Half the words near a packet, so that the risk is often nonzero.
                let w = if trial % 2 == 0 {
                    packet(next(&mut state) as u32) ^ 1 << (next(&mut state) % 64)
                } else {
                    next(&mut state)
                };
                let mut weak = 0u64;
                for _ in 0..next(&mut state) % 13 {
                    weak |= 1 << (next(&mut state) % 64);
                }
                let positions: Vec<usize> = (0..64).filter(|&b| weak >> b & 1 == 1).collect();
                let mut passes = 0u64;
                for a in 0u64..1 << positions.len() {
                    let mut r = w & !weak;
                    for (i, &b) in positions.iter().enumerate() {
                        r |= (a >> i & 1) << b;
                    }
                    if let Some((p, _)) = dec.decode(r, &[1.0; 64]) {
                        passes += u64::from(p != own);
                    }
                }
                let brute = passes as f64 / (1u64 << positions.len()) as f64;
                assert_eq!(
                    phase_risk(w, weak, own, t, &cols),
                    brute,
                    "t {t} trial {trial}"
                );
            }
        }
    }

    /// The model against the detector, end to end: ID 1035856394 (found by `sample`) has a
    /// phase a quarter chip away, (23, 29), without weak positions whose strong word is one
    /// bit from another packet. Embedded at level `M`, the detector reads that other ID at
    /// that phase besides the embedded one, so the decision is `unknown`.
    #[test]
    fn a_phase_of_risk_one_is_read_by_the_detector() {
        use rakkan_detect::{Decision, LevelDetector};
        use rakkan_format::{Key, Level};
        let (g, cols, id, (dx, dy)) = (mask(POC), columns(), 1_035_856_394u32, (23, 29));
        let (w, weak) = read_model(g, packet(id), 4, dx, dy);
        assert_eq!(weak, 0);
        assert_eq!(phase_risk(w, weak, packet(id), 1, &cols), 1.0);
        let (other, _) = Decoder::new(Code::Parity, 1)
            .decode(w, &[1.0; 64])
            .expect("one bit from a packet");
        let other = (other >> 16) as u32;
        assert_ne!(other, id);
        let (n, mut state) = (256, 0x7215_0004u64);
        let mut img: Vec<u8> = (0..n * n * 3)
            .map(|_| 120 + (next(&mut state) % 3) as u8)
            .collect();
        rakkan_embed::embed_level(&Key::poc(), id, Level::M, &mut img, n, n, 3);
        let d = LevelDetector::new(Level::M).detect(&Key::poc(), &img, n, n, 3);
        assert!(
            d.passing
                .iter()
                .any(|p| (p.dx, p.dy) == (0, 0) && p.id == id),
            "{:?}",
            d.passing
        );
        assert!(
            d.passing
                .iter()
                .any(|p| (p.dx, p.dy, p.id) == (dx, dy, other)),
            "{:?}",
            d.passing
        );
        assert_eq!(d.decide(0.0), Decision::Unknown);
    }

    /// The shift criterion against a separate implementation: the level's decoder
    /// (`rakkan_detect::internals::Decoder`) on every shift of the mark, for the failures the algebra
    /// finds (at most 5,000), the IDs it finds read as their own packet, and 20,000 random IDs,
    /// members 0 and 11, both codes at their radii. Radius 2 (parity) is added because only
    /// there are own reads and nonzero error patterns met: at radius 1 every distance is even,
    /// so the patterns of weight 1 never solve. An ID fails exactly when some shift decodes to
    /// another ID's packet, and to the ID the algebra names.
    #[test]
    fn shift_fails_agree_with_the_decoder() {
        let mut state = 0x7215_0012u64;
        let z = [1.0; 64];
        for (code, t) in [
            (Code::Parity, 0usize),
            (Code::Parity, 1),
            (Code::Parity, 2),
            (Code::Plain, 0),
        ] {
            let maps = moved_maps(code);
            let shifts: Vec<&Moved> = maps.iter().filter(|m| m.sym == 0).collect();
            let (lay, decoder) = (layers(code, 2), Decoder::new(code, t as u32));
            for n in [0usize, 11] {
                let g = mask(member(n));
                let f = shift_fails(code, g, &shifts, &lay, t);
                assert!(
                    !f.reads.is_empty(),
                    "{code:?} t = {t} member {n}: the sample has failures"
                );
                let step = f.reads.len().div_ceil(5_000);
                let own = f.own.iter().copied();
                let sample: Vec<u32> = f
                    .reads
                    .keys()
                    .copied()
                    .step_by(step)
                    .chain(own)
                    .chain((0..20_000).map(|_| next(&mut state) as u32))
                    .collect();
                for x in sample {
                    let mut read = BTreeSet::new();
                    for mv in &shifts {
                        let word = apply(&mv.perm, packet_coded(x, code) ^ g) ^ g;
                        if let Some((p, _)) = decoder.decode(word, &z) {
                            if (p >> 16) as u32 != x {
                                read.insert((mv.dx, mv.dy, (p >> 16) as u32));
                            }
                        }
                    }
                    assert_eq!(
                        f.reads.get(&x).cloned().unwrap_or_default(),
                        read,
                        "{code:?} t = {t} member {n} ID {x}"
                    );
                }
            }
        }
    }

    /// The partner groups of a small relation built by hand: two pairs, a triangle, and an
    /// arc leaving the set.
    #[test]
    fn partner_groups_of_a_relation_by_hand() {
        let rel = |arcs: &[(u32, u32)]| {
            let mut m: BTreeMap<u32, BTreeSet<(usize, usize, u32)>> = BTreeMap::new();
            for &(x, y) in arcs {
                m.entry(x).or_default().insert((1, 0, y));
            }
            m
        };
        let pairs = rel(&[(1, 2), (2, 1), (5, 9), (9, 5)]);
        assert_eq!(
            partner_groups(&pairs, |y| y),
            (true, true, BTreeMap::from([(2, 2)]))
        );
        let triangle = rel(&[(1, 2), (2, 3), (3, 1)]);
        assert_eq!(
            partner_groups(&triangle, |y| y),
            (true, false, BTreeMap::from([(3, 1)]))
        );
        let leaving = rel(&[(1, 2), (2, 1), (4, 7)]);
        assert_eq!(
            partner_groups(&leaving, |y| y),
            (false, true, BTreeMap::from([(1, 1), (2, 1)]))
        );
        // The broken partner of the negative control: 1 ⊕ 1 = 0 is not a failure.
        assert!(!partner_groups(&pairs, |y| y ^ 1).0);
    }

    /// The algebra of `shifts` against direct computation. (0) Packet differences have even
    /// weight, under both codes. (1) The affine identity it solves,
    /// `s(σ(m) ⊕ g) = A_σ x ⊕ s_lin((I ⊕ σ)(packet(0) ⊕ g))`, on random IDs, maps, members
    /// and both codes; with it, the solutions of `Span::solve` and its kernel are every ID.
    /// (2) At `r ≤ 0`, member 0, the 63 shifts give the 102 IDs of `exact` (the earlier
    /// exhaustive count, by `aliases`). (3) Every solution at `r ≤ 2`, read by the model of
    /// `c = 4` at the whole-chip phase of its shift, has no weak position, and its whole word is
    /// `wt(e)` bits from the packet that the algebra names, the nearest one.
    #[test]
    fn moved_reads_agree_with_the_aliases_and_the_model() {
        let mut state = 0x7215_0006u64;
        for code in [Code::Parity, Code::Plain] {
            let maps = moved_maps(code);
            let p0 = packet_coded(0, code);
            // Every packet difference has even weight (a basis of them does), so every
            // distance from a moved read to a packet is even, and no `A_σ` has full rank.
            assert!(
                (0..32).all(|j| (packet_coded(1 << j, code) ^ p0)
                    .count_ones()
                    .is_multiple_of(2)),
                "{code:?}"
            );
            assert!(maps.iter().all(|m| m.span.rank() <= 31));
            for _ in 0..500 {
                let mv = &maps[next(&mut state) as usize % maps.len()];
                let (x, g) = (
                    next(&mut state) as u32,
                    mask(member(next(&mut state) as usize % 256)),
                );
                let a = (0..32).filter(|j| x >> j & 1 == 1).fold(0, |s, j| {
                    s ^ syn_lin(apply(&mv.perm, packet_coded(1 << j, code) ^ p0), code)
                });
                let m0 = p0 ^ g;
                let rhs = a ^ syn_lin(apply(&mv.perm, m0) ^ m0, code);
                assert_eq!(
                    syndrome(apply(&mv.perm, packet_coded(x, code) ^ g) ^ g, code),
                    rhs,
                    "{code:?}"
                );
            }
        }
        let (g, maps, cols) = (mask(member(0)), moved_maps(Code::Parity), columns());
        let shifts: Vec<&Moved> = maps.iter().filter(|m| m.sym == 0).collect();
        let layers = layers(Code::Parity, 2);
        let mut at_zero = BTreeSet::new();
        moved_reads(Code::Parity, g, &shifts, &layers[0], |_, x, _, other| {
            if other {
                at_zero.insert(x);
            }
        });
        let mut by_aliases = BTreeSet::new();
        for (_, _, _, pi) in perms().iter().skip(1).take(63) {
            let span = id_span(pi);
            for id in aliases(&span, pi, g, g, 0, &cols) {
                by_aliases.extend(
                    expand(&span, id)
                        .into_iter()
                        .filter(|&x| apply(pi, packet(x) ^ g) ^ g != packet(x)),
                );
            }
        }
        assert_eq!(at_zero.len(), 102);
        assert_eq!(at_zero, by_aliases);
        let mut checked = 0;
        for layer in &layers {
            moved_reads(Code::Parity, g, &shifts, layer, |mv, x, e, other| {
                let (w, weak) = read_model(g, packet(x), 4, 4 * mv.dx, 4 * mv.dy);
                assert_eq!(weak, 0);
                assert_eq!(w ^ e, apply(&mv.perm, packet(x) ^ g) ^ g ^ e);
                assert_eq!(nearest_packet(w, 1, &cols).is_some(), e.count_ones() <= 1);
                assert_eq!(((w ^ e) >> 16) as u32 != x, other);
                checked += 1;
            });
        }
        assert!(checked > 63 * 2000, "{checked}");
    }

    /// The enumeration of the conflict commands against [`moved_reads`]: for two members and
    /// maps of several ranks with and without a turn or mirror, the same solutions `(x, e)` at
    /// `r ≤ 2`, and the ID that the fast linear form names is that of the read word.
    #[test]
    fn conflict_enumeration_agrees_with_moved_reads() {
        let all = moved_maps(Code::Parity);
        let lay = layers(Code::Parity, 2);
        let picked: Vec<&Moved> = all
            .iter()
            .filter(|m| m.span.rank() >= 29)
            .step_by(37)
            .collect();
        assert!(picked.iter().any(|m| m.sym == 0) && picked.iter().any(|m| m.sym != 0));
        for n in [0usize, 11] {
            let g = mask(member(n));
            for mv in &picked {
                let cm = conflict_maps(&[*mv], g);
                let fast: BTreeSet<(u32, u32, u64)> = enumerate(
                    &cm,
                    &[0],
                    &[0, 1, 2],
                    2,
                    Vec::new,
                    |v: &mut Vec<(u32, u32, u64)>, _, x, y, e| v.push((x, y, e)),
                )
                .into_iter()
                .flatten()
                .collect();
                let mut slow = BTreeSet::new();
                for layer in &lay {
                    moved_reads(Code::Parity, g, &[mv], layer, |_, x, e, _| {
                        let read = apply(&mv.perm, packet(x) ^ g) ^ g ^ e;
                        slow.insert((x, (read >> 16) as u32, e));
                    });
                }
                assert_eq!(
                    fast, slow,
                    "member {n} map ({}, {}, {})",
                    mv.sym, mv.dx, mv.dy
                );
                for &(x, y, e) in &fast {
                    check_read(&cm[0], g, x, y, e);
                }
            }
        }
    }

    /// The exact maximum independent set against every subset, on random graphs of up to 12
    /// vertices; the canonical form is unchanged by relabelling and tells a path of three
    /// from a triangle.
    #[test]
    fn max_independent_and_canonical_forms_by_brute_force() {
        let mut state = 0x7215_0013u64;
        for _ in 0..300 {
            let k = 1 + next(&mut state) as usize % 12;
            let density = next(&mut state) % 100;
            let mut adj = vec![0u64; k];
            let mut edges = Vec::new();
            for u in 0..k {
                for v in u + 1..k {
                    if next(&mut state) % 100 < density {
                        adj[u] |= 1 << v;
                        adj[v] |= 1 << u;
                        edges.push((u, v));
                    }
                }
            }
            let best = max_independent(&adj, (1 << k) - 1);
            assert!(
                (0..k).all(|v| best >> v & 1 == 0 || adj[v] & best == 0),
                "independent"
            );
            let brute = (0u64..1 << k)
                .filter(|&s| (0..k).all(|v| s >> v & 1 == 0 || adj[v] & s == 0))
                .map(|s| s.count_ones())
                .max()
                .unwrap();
            assert_eq!(best.count_ones(), brute);
            if k <= 7 {
                let mut p: Vec<usize> = (0..k).collect();
                for i in (1..k).rev() {
                    p.swap(i, next(&mut state) as usize % (i + 1));
                }
                let moved: Vec<(usize, usize)> = edges.iter().map(|&(u, v)| (p[u], p[v])).collect();
                assert_eq!(canonical(k, &edges), canonical(k, &moved));
            }
        }
        assert_ne!(
            canonical(3, &[(0, 1), (1, 2)]),
            canonical(3, &[(0, 1), (1, 2), (0, 2)])
        );
        assert_eq!(
            canonical(3, &[(0, 1), (1, 2)]),
            canonical(3, &[(0, 2), (2, 1)])
        );
    }

    /// The analysis of a graph built by hand: two pairs, a path of three, a triangle and a
    /// star of five, with IDs spread over the whole range.
    #[test]
    fn analysis_of_a_graph_by_hand() {
        let big = |i: u32| i.wrapping_mul(0x9E37_79B9);
        let pairs = [
            (1, 2),
            (3, 4),
            (10, 11),
            (11, 12),
            (20, 21),
            (21, 22),
            (20, 22),
            (30, 31),
            (30, 32),
            (30, 33),
            (30, 34),
        ];
        let mut edges: Vec<u64> = pairs
            .iter()
            .map(|&(x, y)| edge_key(big(x), big(y)))
            .collect();
        edges.sort_unstable();
        let a = analyse(&edges, true);
        assert_eq!(a.non_isolated, 4 + 3 + 3 + 5);
        assert_eq!(a.edges, 11);
        assert_eq!(a.sizes, BTreeMap::from([(2, 2), (3, 2), (5, 1)]));
        // α: 1 + 1 + 2 + 1 + 4.
        assert_eq!(a.deficiency, 15 - 9);
        assert_eq!(a.removed.len(), 6);
        let removed: BTreeSet<u32> = a.removed.iter().copied().collect();
        assert!(
            pairs
                .iter()
                .all(|&(x, y)| removed.contains(&big(x)) || removed.contains(&big(y))),
            "the rest is independent"
        );
        assert_eq!(a.classes.len(), 3);
        let mut moved = edges.clone();
        relabel(&mut moved);
        assert_eq!(analyse(&moved, false).sizes, a.sizes);
        assert!(a.matching <= a.deficiency);
    }

    #[test]
    fn smoothness_counts_equal_neighbours_on_the_torus() {
        let g = mask(POC);
        for k in 0..64 {
            assert_eq!(
                bit(g, k),
                rakkan_format::internals::key_chip(&rakkan_format::Key::poc(), k) as u64,
                "the mask is the key's chips"
            );
        }
        let mut state = 0x7215_0003u64;
        for _ in 0..1000 {
            let x = next(&mut state);
            let direct: u32 = (0..64)
                .map(|k: usize| {
                    let (u, v) = (k % 8, k / 8);
                    u32::from(bit(x, k) == bit(x, (u + 1) % 8 + 8 * v))
                        + u32::from(bit(x, k) == bit(x, u + 8 * ((v + 1) % 8)))
                })
                .sum();
            assert_eq!(smoothness(x), direct);
        }
        assert_eq!(
            (
                smoothness(0),
                smoothness(!0),
                smoothness(0xFF00_FF00_FF00_FF00)
            ),
            (128, 128, 64)
        );
        // The unmarked false positive of the report.
        assert_eq!(smoothness(packet(3_990_249_066) ^ g), 98);
    }

    /// The tools of `invariant` against independent computations: `min_distance` against
    /// enumeration of all codewords of small random codes; the `[64, 35, 8]` monomial ideal is
    /// invariant under the 512 maps with distance 8; the horizontal shift by one chip maps a
    /// packet difference into the code exactly when its column 0 is zero (section A).
    #[test]
    fn invariant_codes_and_the_column_that_wraps() {
        let mut state = 11u64;
        for n in [63usize, 64] {
            for _ in 0..20 {
                let mut k = Lin::new();
                let mask = if n == 64 { u64::MAX } else { M63 };
                while k.dim() < 12 {
                    k.insert(next(&mut state) & mask & next(&mut state));
                }
                let brute = (1u32..1 << 12)
                    .map(|c| {
                        (0..12)
                            .filter(|i| c >> i & 1 == 1)
                            .fold(0, |w, i| w ^ k.0[i])
                            .count_ones()
                    })
                    .min()
                    .unwrap();
                assert_eq!(min_distance(&k, n, 4), (brute <= 8).then_some(brute));
            }
        }
        let k35 = monomial_code(
            (0..8)
                .flat_map(|j| (0..8).map(move |i| (i, j)))
                .filter(|&(i, j)| mono_d(i, j) >= 8),
        );
        assert_eq!(k35.dim(), 35);
        assert_eq!(min_distance(&k35, 64, 4), Some(8));
        assert!(k35
            .0
            .iter()
            .all(|&w| perms().iter().all(|m| k35.reduce(apply(&m.3, w)) == 0)));
        let p = &perms()[1].3; // shift (1, 0)
        let col0 = column_mask(0..1);
        for _ in 0..2000 {
            let x = next(&mut state) as u32;
            let into = gf2::s_lin(apply(p, gf2::ell(x))) == 0;
            assert_eq!(into, gf2::ell(x) & col0 == 0, "ID {x:#x}");
        }
        // The IDs whose packet difference is zero on column 0: a space of dimension 24, all
        // mapped into the code.
        let mut rows: Vec<(u64, u32)> = Vec::new();
        let mut kernel = Vec::new();
        for j in 0..32 {
            let (mut v, mut c) = (gf2::ell(1 << j) & col0, 1u32 << j);
            for &(r, rc) in &rows {
                if v ^ r < v {
                    v ^= r;
                    c ^= rc;
                }
            }
            if v == 0 {
                kernel.push(c);
            } else {
                rows.push((v, c));
                rows.sort_by_key(|r| std::cmp::Reverse(r.0));
            }
        }
        assert_eq!(kernel.len(), 24);
        assert!(kernel
            .iter()
            .all(|&x| gf2::s_lin(apply(p, gf2::ell(x))) == 0));
    }
}
