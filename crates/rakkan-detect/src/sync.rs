//! Synchronization against linear distortions (`docs/reference/specification.md`, section 15): the
//! tile lattice is estimated from the autocorrelation of the prefiltered plane, the plane
//! is resampled to undo the estimated 2 × 2 map, and the phase search of the detector runs
//! on the result.
//!
//! Everything here is hand-written `f64` code, including the FFT.

use crate::internals::{prefilter, Decoder, Prefilter};
use crate::{detect_values, search, Detection};
use rakkan_format::{Code, Key, TILE};

/// The map `[a, b, c, d]` that leaves the plane as it is.
pub const IDENTITY: [f64; 4] = [1.0, 0.0, 0.0, 1.0];

/// Parameters of the synchronization (`docs/reference/specification.md`, section 15).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sync {
    /// Estimated maps tried besides the identity (at most this many).
    pub candidates: usize,
    /// Each reduced lattice basis vector must have a length in
    /// `[min_scale, max_scale] · 8c`, and the determinant of the map must lie in
    /// `[min_scale², max_scale²]`.
    pub min_scale: f64,
    pub max_scale: f64,
    /// The estimate uses the central `window × window` pixels at most.
    pub window: usize,
    /// A map is kept only if its score is at least this fraction of the best score
    /// (counting a map near the identity). This drops lattices that hold only part of the
    /// best one's points, such as a half-period shift of every other row (score about half).
    pub min_relative_score: f64,
    /// A map is kept only if its score is at least this (and at least `min_relative_score`
    /// times the best). The default 0 adds nothing to the relative floor, which is never
    /// below 0; with [`Whiten`], the maps that noise yields on images without a lattice in
    /// range score near 0.01, and a floor of 0.015 (level `H`) drops them.
    pub min_score: f64,
    /// Spectral whitening of the autocorrelation; `None` (the default) keeps the plain
    /// power spectrum of section 15.
    pub whiten: Option<Whiten>,
    /// With `n ≥ 2`, also estimate the lattice in an `n × n` grid of windows, fit a
    /// homography to the local maps (see `estimate_homography`) and search under it as one
    /// more map. 0 (the default) fits none; level `H` uses 3.
    pub windows: usize,
    /// Prefer the densest lattice: also refine the index-2 superlattices of every refined
    /// map, and of those, once more (in `lattices`), and drop a refined map whose lattice
    /// is a sublattice (of index 2 or more) of another refined map that scores at least
    /// `min_relative_score` times as much (see `drop_sublattices`). Every point of a
    /// sublattice is a peak of the full lattice, so both score alike; with a scale range
    /// down to 0.5, the tile lattice of a halved image has sublattices of the tile's own
    /// size in range, and its own basis peaks need not be among the [`PEAKS`] highest. Off
    /// (the default) keeps the estimate of section 15.
    pub dense: bool,
    /// Order the maps that pass the floors of step 7 by their `harmonic_coverage` (the
    /// share of the tile's harmonics, the points of the reciprocal lattice, that carry
    /// power above the whitening's floor), best first, instead of by their score; the
    /// floors, the reserved place of the default range and the windows are unchanged. The
    /// coverage comes from the same power spectrum as the score, so it only reorders what
    /// the score accepts and is not counted as separate evidence. Off (the default).
    pub harmonic: bool,
    /// Also refine the lattices that most of the autocorrelation's peaks vote for (see
    /// `vote_bases`), besides the pairs of the [`PEAKS`] highest peaks; they are scored and
    /// selected like the others. The homography from windows does not use it. Off (the
    /// default).
    pub vote: bool,
    /// Read an image that was scaled down a second time: under a map that scales by less
    /// than [`CORE_MIN_SCALE`] (the square root of its determinant; for the homography, at
    /// the centre), the phases of the same resampled plane are also searched after the
    /// prefilter as at chip size 1, a window of 8 × 8 pixels at any chip size, without
    /// correcting a bit. The first reading stays as it is. Off (the default); level `H` has
    /// it on (`docs/contributing/results/2027-01-02-second-reading.md`).
    pub reread: bool,
}

impl Sync {
    /// The most searches of all phases one image can get: those with the decoder of the
    /// detection (the identity, [`Sync::candidates`] maps and the homography), and those of
    /// [`Sync::reread`], which correct nothing.
    pub fn searches(&self) -> (usize, usize) {
        let maps = self.candidates + usize::from(self.windows > 0);
        (1 + maps, if self.reread { maps } else { 0 })
    }
}

impl Default for Sync {
    fn default() -> Sync {
        Sync {
            candidates: 2,
            min_scale: 0.8,
            max_scale: 1.25,
            window: 512,
            min_relative_score: 0.75,
            min_score: 0.0,
            whiten: None,
            windows: 0,
            dense: false,
            harmonic: false,
            vote: false,
            reread: false,
        }
    }
}

/// Clipped spectral whitening (`docs/contributing/results/2026-12-01-sync-periodic.md`): before the inverse
/// transform, each bin of the power spectrum is divided by the mean power of the ring of
/// bins around it (the `(2 · radius + 1)²` square without its central 3 × 3, wrapping
/// around), and its weight becomes that ratio minus `floor`, at least 0 and at most `cap`.
/// Periodic content puts its power into a few lines far above their neighbourhood, the tile
/// into many lines above it; after clipping every line weighs at most `cap` and the
/// background, near ratio 1, weighs almost nothing, so the lattice with more lines, the
/// tile's, makes the higher autocorrelation peaks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whiten {
    pub radius: usize,
    pub floor: f64,
    pub cap: f64,
}

/// The whitening measured in `docs/contributing/results/2026-12-01-sync-periodic.md`: a ring out to 6 bins,
/// floor 3, cap 20.
pub(crate) const WHITEN: Whiten = Whiten {
    radius: 6,
    floor: 3.0,
    cap: 20.0,
};

/// The absolute score floor used with [`WHITEN`] in `docs/contributing/results/2026-12-01-sync-periodic.md`.
pub(crate) const MIN_SCORE: f64 = 0.015;

/// The smallest scale of level `H`'s synchronization (`docs/contributing/results/2026-12-02-scale-default.md`):
/// it reaches downscales to 50 % (with a margin for the refinement's error) without a scale
/// search, together with [`Sync::dense`]. The upper end stays 1.25.
pub(crate) const WIDE_MIN_SCALE: f64 = 0.45;

/// A map estimated from the lattice and the mean normalized autocorrelation at its lattice
/// points (1 for a pattern that is exactly periodic on it and carries all the variance).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    /// `[a, b, c, d]`: a point `(x, y)` of the undistorted image, relative to its centre,
    /// lies at `(a x + b y, c x + d y)` relative to the centre of the given plane.
    pub map: [f64; 4],
    pub score: f64,
}

// ---------------------------------------------------------------------------------------
// FFT

/// In-place radix-2 FFT of the complex sequence `(re, im)`, whose length must be a power of
/// two. The forward transform is `X_k = Σ_j x_j e^{−2πi jk / n}`; the inverse uses `+` and
/// divides by `n`. Twiddle factors are computed once per call with `sin_cos`, not by
/// recurrence.
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert_eq!(im.len(), n, "real and imaginary parts differ in length");
    assert!(n.is_power_of_two(), "the length must be a power of two");
    let one_lane = |v: &[f64]| -> Vec<[f64; 1]> { v.iter().map(|&v| [v]).collect() };
    let (mut lr, mut li) = (one_lane(re), one_lane(im));
    fft_lanes(&mut lr, &mut li, &twiddles(n, inverse), inverse);
    re.copy_from_slice(lr.as_flattened());
    im.copy_from_slice(li.as_flattened());
}

/// Lines that [`fft2`] transforms together.
const LANES: usize = 8;

/// The twiddle factors of [`fft`] for length `n`.
fn twiddles(n: usize, inverse: bool) -> Vec<(f64, f64)> {
    let sign = if inverse { 1.0 } else { -1.0 };
    (0..n / 2)
        .map(|k| {
            let (s, c) = (sign * 2.0 * core::f64::consts::PI * k as f64 / n as f64).sin_cos();
            (c, s)
        })
        .collect()
}

/// [`fft`] of `N` sequences at once, element `i` of every sequence in `re[i]` and `im[i]`.
/// Every sequence goes through the same operations in the same order whatever `N` is, so it
/// gets the same bits. `w` is [`twiddles`] of the length and direction.
fn fft_lanes<const N: usize>(
    re: &mut [[f64; N]],
    im: &mut [[f64; N]],
    w: &[(f64, f64)],
    inverse: bool,
) {
    let n = re.len();
    if n < 2 {
        return;
    }
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let step = n / len;
        for (re, im) in re.chunks_exact_mut(len).zip(im.chunks_exact_mut(len)) {
            let ((ra, rb), (ia, ib)) = (re.split_at_mut(half), im.split_at_mut(half));
            for (k, ((ra, rb), (ia, ib))) in
                (ra.iter_mut().zip(rb).zip(ia.iter_mut().zip(ib))).enumerate()
            {
                let (c, s) = w[k * step];
                for l in 0..N {
                    let tr = rb[l] * c - ib[l] * s;
                    let ti = rb[l] * s + ib[l] * c;
                    rb[l] = ra[l] - tr;
                    ib[l] = ia[l] - ti;
                    ra[l] += tr;
                    ia[l] += ti;
                }
            }
        }
        len *= 2;
    }
    if inverse {
        let f = 1.0 / n as f64;
        re.iter_mut().flatten().for_each(|v| *v *= f);
        im.iter_mut().flatten().for_each(|v| *v *= f);
    }
}

/// [`fft`] of an `nx × ny` row-major array: the rows in `rows`, then the columns for which
/// `column` holds. The caller leaves out only rows that are all `+0.0` (their transform is
/// `+0.0` too) and columns that it does not read.
fn fft2(
    re: &mut [f64],
    im: &mut [f64],
    nx: usize,
    ny: usize,
    inverse: bool,
    rows: core::ops::Range<usize>,
    column: impl Fn(usize) -> bool,
) {
    let zero = [0f64; LANES];
    let (mut br, mut bi) = (vec![zero; nx], vec![zero; nx]);
    let w = twiddles(nx, inverse);
    for y0 in rows.clone().step_by(LANES) {
        let lanes = LANES.min(rows.end - y0);
        for l in 0..lanes {
            let r = (y0 + l) * nx..(y0 + l + 1) * nx;
            for (b, v) in br.iter_mut().zip(&re[r.clone()]) {
                b[l] = *v;
            }
            for (b, v) in bi.iter_mut().zip(&im[r]) {
                b[l] = *v;
            }
        }
        fft_lanes(&mut br, &mut bi, &w, inverse);
        for l in 0..lanes {
            let r = (y0 + l) * nx..(y0 + l + 1) * nx;
            for (b, v) in br.iter().zip(&mut re[r.clone()]) {
                *v = b[l];
            }
            for (b, v) in bi.iter().zip(&mut im[r]) {
                *v = b[l];
            }
        }
    }
    let (mut br, mut bi) = (vec![zero; ny], vec![zero; ny]);
    let w = twiddles(ny, inverse);
    let columns: Vec<usize> = (0..nx).filter(|&x| column(x)).collect();
    for xs in columns.chunks(LANES) {
        for y in 0..ny {
            for (l, x) in xs.iter().enumerate() {
                br[y][l] = re[y * nx + x];
                bi[y][l] = im[y * nx + x];
            }
        }
        fft_lanes(&mut br, &mut bi, &w, inverse);
        for y in 0..ny {
            for (l, x) in xs.iter().enumerate() {
                re[y * nx + x] = br[y][l];
                im[y * nx + x] = bi[y][l];
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Autocorrelation

/// The normalized autocorrelation of a plane for lags `(dx, dy)` with `|dx|, |dy| ≤ max_lag`.
#[derive(Debug, Clone, PartialEq)]
pub struct Autocorrelation {
    pub max_lag: usize,
    /// `(2 · max_lag + 1)²` values, row-major, lag `(−max_lag, −max_lag)` first.
    pub values: Vec<f64>,
}

impl Autocorrelation {
    /// The value at an integer lag, or `None` outside the computed range.
    pub fn at(&self, dx: i64, dy: i64) -> Option<f64> {
        let l = self.max_lag as i64;
        (dx.abs() <= l && dy.abs() <= l)
            .then(|| self.values[((dy + l) * (2 * l + 1) + dx + l) as usize])
    }

    /// Bilinear interpolation between integer lags; `None` outside the computed range.
    fn interpolate(&self, x: f64, y: f64) -> Option<f64> {
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let v = |dx, dy| self.at(x0 + dx, y0 + dy);
        let top = v(0, 0)? * (1.0 - fx) + v(1, 0)? * fx;
        let bottom = v(0, 1)? * (1.0 - fx) + v(1, 1)? * fx;
        Some(top * (1.0 - fy) + bottom * fy)
    }

    /// The largest value among the integer lags next to `q` (the 3 × 3 around its rounding),
    /// refined to sub-pixel precision by a parabola through the maximum and its two
    /// neighbours along each axis (the offset clamped to ±0.5). `None` if the 3 × 3 or a
    /// neighbour of its maximum is outside the computed range.
    pub fn peak_near(&self, q: (f64, f64)) -> Option<((f64, f64), f64)> {
        let (qx, qy) = (q.0.round() as i64, q.1.round() as i64);
        let mut best: Option<(i64, i64, f64)> = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let v = self.at(qx + dx, qy + dy)?;
                if best.is_none_or(|b| v > b.2) {
                    best = Some((qx + dx, qy + dy, v));
                }
            }
        }
        let (bx, by, v0) = best?;
        let offset = |m: f64, p: f64| {
            let denom = m - 2.0 * v0 + p;
            if denom < 0.0 {
                ((m - p) / (2.0 * denom)).clamp(-0.5, 0.5)
            } else {
                0.0
            }
        };
        let ox = offset(self.at(bx - 1, by)?, self.at(bx + 1, by)?);
        let oy = offset(self.at(bx, by - 1)?, self.at(bx, by + 1)?);
        Some(((bx as f64 + ox, by as f64 + oy), v0))
    }
}

/// The autocorrelation `R(L) = Σ_p x(p) x(p + L) / overlap(L)` of `values` (a `width ×
/// height` plane, row-major) after subtracting its mean, divided by `R(0)`, for lags up to
/// `max_lag` along each axis. `overlap(L) = (width − |L_x|) (height − |L_y|)` is the number
/// of products in the sum. Computed with a zero-padded FFT of size at least
/// `(width + max_lag) × (height + max_lag)`, so there is no wrap-around. `None` if the plane
/// is constant.
pub fn autocorrelation(
    values: &[f64],
    width: usize,
    height: usize,
    max_lag: usize,
) -> Option<Autocorrelation> {
    autocorrelation_with(values, width, height, max_lag, None)
}

/// [`autocorrelation`], with the power spectrum whitened by `whiten` if it is given.
fn autocorrelation_with(
    values: &[f64],
    width: usize,
    height: usize,
    max_lag: usize,
    whiten: Option<Whiten>,
) -> Option<Autocorrelation> {
    autocorrelation_spectrum(values, width, height, max_lag, whiten, false).map(|(r, _)| r)
}

/// The weights of the whitened power spectrum that [`harmonic_coverage`] reads: `nx × ny`
/// bins, row-major, bin `(kx, ky)` at frequency `(kx / nx, ky / ny)` cycles per pixel
/// (wrapping around).
#[derive(Debug, Clone, PartialEq)]
pub struct Spectrum {
    pub nx: usize,
    pub ny: usize,
    pub weights: Vec<f64>,
}

/// [`autocorrelation_with`], also returning the whitened power spectrum if `keep` is set
/// (whitened with `whiten`, or with [`WHITEN`] if that is `None`; the autocorrelation itself
/// is whitened only with `whiten`).
fn autocorrelation_spectrum(
    values: &[f64],
    width: usize,
    height: usize,
    max_lag: usize,
    whiten: Option<Whiten>,
    keep: bool,
) -> Option<(Autocorrelation, Option<Spectrum>)> {
    assert_eq!(
        Some(values.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    assert!(
        max_lag < width && max_lag < height,
        "the lag must be smaller than the image"
    );
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let (nx, ny) = (
        (width + max_lag).next_power_of_two(),
        (height + max_lag).next_power_of_two(),
    );
    let mut re = vec![0f64; nx * ny];
    let mut im = vec![0f64; nx * ny];
    for y in 0..height {
        for x in 0..width {
            re[y * nx + x] = values[y * width + x] - mean;
        }
    }
    // The rows below the plane are zero.
    fft2(&mut re, &mut im, nx, ny, false, 0..height, |_| true);
    for (r, i) in re.iter_mut().zip(&im) {
        *r = *r * *r + *i * *i;
    }
    // The power is real. Whitening holds two more arrays of this size, so the imaginary part
    // makes room for them and is made anew for the way back.
    drop(im);
    let mut spectrum = None;
    if keep && whiten.is_none() {
        let mut weights = re.clone();
        whiten_power(&mut weights, nx, ny, WHITEN);
        spectrum = Some(Spectrum { nx, ny, weights });
    }
    if let Some(w) = whiten {
        whiten_power(&mut re, nx, ny, w);
        if keep {
            spectrum = Some(Spectrum {
                nx,
                ny,
                weights: re.clone(),
            });
        }
    }
    let mut im = vec![0f64; nx * ny];
    // Only the columns of the lags `|dx| ≤ max_lag` are read.
    fft2(&mut re, &mut im, nx, ny, true, 0..ny, |x| {
        x <= max_lag || x >= nx - max_lag
    });
    let l = max_lag as i64;
    let side = 2 * max_lag + 1;
    let mut out = Vec::with_capacity(side * side);
    for dy in -l..=l {
        for dx in -l..=l {
            let raw =
                re[dy.rem_euclid(ny as i64) as usize * nx + dx.rem_euclid(nx as i64) as usize];
            let overlap = ((width as i64 - dx.abs()) * (height as i64 - dy.abs())) as f64;
            out.push(raw / overlap);
        }
    }
    let zero = out[max_lag * side + max_lag];
    if zero <= 0.0 {
        return None;
    }
    out.iter_mut().for_each(|v| *v /= zero);
    Some((
        Autocorrelation {
            max_lag,
            values: out,
        },
        spectrum,
    ))
}

/// The weights of [`Whiten`] in place of the `nx × ny` power spectrum `power`: each bin's
/// ratio to the mean of its ring (indices wrapping around), minus `floor`, clamped to
/// `[0, cap]`; a bin whose ring has no power becomes 0. Box sums are separable running sums,
/// rows first, in a fixed order.
fn whiten_power(power: &mut [f64], nx: usize, ny: usize, w: Whiten) {
    let r = w.radius.clamp(2, (nx.min(ny) - 1) / 2);
    // Sums of `line` over `[i − r, i + r]` (wrapping), passed to `put` with `i`.
    let line_sums = |line: &[f64], r: usize, put: &mut dyn FnMut(usize, f64)| {
        let len = line.len();
        let mut sum: f64 = (0..=2 * r).map(|k| line[(k + len - r) % len]).sum();
        for i in 0..len {
            put(i, sum);
            sum += line[(i + r + 1) % len] - line[(i + len - r) % len];
        }
    };
    let box_sums = |src: &[f64], r: usize| -> Vec<f64> {
        let mut out = vec![0f64; src.len()];
        for (src, out) in src.chunks_exact(nx).zip(out.chunks_exact_mut(nx)) {
            line_sums(src, r, &mut |x, sum| out[x] = sum);
        }
        let mut column = vec![0f64; ny];
        for x in 0..nx {
            for (y, v) in column.iter_mut().enumerate() {
                *v = out[y * nx + x];
            }
            line_sums(&column, r, &mut |y, sum| out[y * nx + x] = sum);
        }
        out
    };
    let outer = box_sums(power, r);
    let inner = box_sums(power, 1);
    let n = ((2 * r + 1) * (2 * r + 1) - 9) as f64;
    for ((p, o), i) in power.iter_mut().zip(&outer).zip(&inner) {
        let mean = (o - i) / n;
        *p = if mean > 0.0 {
            (*p / mean - w.floor).clamp(0.0, w.cap)
        } else {
            0.0
        };
    }
}

// ---------------------------------------------------------------------------------------
// Lattice

fn det(m: [f64; 4]) -> f64 {
    m[0] * m[3] - m[1] * m[2]
}

/// Lagrange (Gauss) reduction of a basis of a plane lattice: on return `|a| ≤ |b|` and
/// `|a · b| ≤ |a|² / 2`, so `a` is a shortest nonzero vector and `b` a shortest one
/// independent of it.
fn reduce(mut a: (f64, f64), mut b: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let norm = |v: (f64, f64)| v.0 * v.0 + v.1 * v.1;
    for _ in 0..64 {
        if norm(a) > norm(b) {
            core::mem::swap(&mut a, &mut b);
        }
        let m = ((a.0 * b.0 + a.1 * b.1) / norm(a)).round();
        if m == 0.0 {
            break;
        }
        b = (b.0 - m * a.0, b.1 - m * a.1);
    }
    (a, b)
}

/// The map whose columns are the basis vectors `a / period` and `b / period`, choosing
/// among the eight bases `(±a, ±b)` and `(±b, ±a)` of the same lattice the one with a
/// positive determinant that is nearest to a rotation-free, scale-free identity: the
/// smallest `‖M / √det M − I‖`. For a map within 45° of a scaled identity this undoes the
/// ambiguity of the square tile's symmetry.
fn orient(a: (f64, f64), b: (f64, f64), period: f64) -> [f64; 4] {
    let mut best: Option<(f64, [f64; 4])> = None;
    for (u, v) in [(a, b), (b, a)] {
        for (su, sv) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let m = [
                su * u.0 / period,
                sv * v.0 / period,
                su * u.1 / period,
                sv * v.1 / period,
            ];
            let d = det(m);
            if d <= 0.0 {
                continue;
            }
            let s = d.sqrt();
            let dist = (m[0] / s - 1.0).powi(2)
                + (m[1] / s).powi(2)
                + (m[2] / s).powi(2)
                + (m[3] / s - 1.0).powi(2);
            if best.is_none_or(|(b, _)| dist < b) {
                best = Some((dist, m));
            }
        }
    }
    best.expect("a basis of two independent vectors has a positive orientation")
        .1
}

/// Lattice points `n ≠ 0` with `n_y > 0` or `n_y = 0 < n_x` (one of each pair `±n`), whose
/// image `period · M n` lies within `radius`.
fn lattice_points(m: [f64; 4], period: f64, radius: f64) -> Vec<(f64, f64)> {
    let s = det(m).abs().sqrt().max(1e-9);
    let reach = (radius / (period * s) * 2.0).ceil() as i64 + 1;
    let mut points = Vec::new();
    for j in 0..=reach {
        for i in -reach..=reach {
            if j == 0 && i <= 0 {
                continue;
            }
            let (x, y) = (
                period * (m[0] * i as f64 + m[1] * j as f64),
                period * (m[2] * i as f64 + m[3] * j as f64),
            );
            if x * x + y * y <= radius * radius {
                points.push((i as f64, j as f64));
            }
        }
    }
    points
}

/// Refines `m` by weighted least squares on the sub-pixel peaks near its lattice points:
/// `period · M = (Σ w p nᵀ)(Σ w n nᵀ)⁻¹`, `w` the peak value (at least 0). The radius grows
/// in steps of one period, so that each step predicts the next peaks to within the 3 × 3
/// search of [`Autocorrelation::peak_near`].
///
/// `None` if the normal equations are singular, or if a pass would start from a map whose
/// scale `√|det M|` is not at least `collapsed`: when several lattice points find the same
/// peak, the fitted map shrinks towards 0, and the lattice points within a radius grow as
/// `1 / |det M|`.
fn refine(
    r: &Autocorrelation,
    mut m: [f64; 4],
    period: f64,
    max_radius: f64,
    collapsed: f64,
) -> Option<[f64; 4]> {
    let mut radius = 1.5 * period * det(m).abs().sqrt();
    loop {
        for _ in 0..2 {
            // Rejected unless at least, so also when the scale is NaN.
            let scale = det(m).abs().sqrt();
            if scale
                .partial_cmp(&collapsed)
                .is_none_or(core::cmp::Ordering::is_lt)
            {
                return None;
            }
            let (mut snn, mut spn) = ([0f64; 4], [0f64; 4]);
            for (i, j) in lattice_points(m, period, radius) {
                let q = (
                    period * (m[0] * i + m[1] * j),
                    period * (m[2] * i + m[3] * j),
                );
                let Some(((px, py), v)) = r.peak_near(q) else {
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
            let d = det(snn);
            // Rejected unless greater, so also when either side is NaN.
            let floor = 1e-12 * (snn[0] + snn[3]).powi(2);
            if d.partial_cmp(&floor) != Some(core::cmp::Ordering::Greater) {
                return None;
            }
            let inv = [snn[3] / d, -snn[1] / d, -snn[2] / d, snn[0] / d];
            m = [
                (spn[0] * inv[0] + spn[1] * inv[2]) / period,
                (spn[0] * inv[1] + spn[1] * inv[3]) / period,
                (spn[2] * inv[0] + spn[3] * inv[2]) / period,
                (spn[2] * inv[1] + spn[3] * inv[3]) / period,
            ];
        }
        if radius >= max_radius {
            return Some(m);
        }
        radius = (radius + period).min(max_radius);
    }
}

/// The mean of `r` at the lattice points of `m` within `radius` (bilinear between lags).
fn lattice_score(r: &Autocorrelation, m: [f64; 4], period: f64, radius: f64) -> f64 {
    let pts = lattice_points(m, period, radius);
    let values: Vec<f64> = pts
        .iter()
        .filter_map(|&(i, j)| {
            r.interpolate(
                period * (m[0] * i + m[1] * j),
                period * (m[2] * i + m[3] * j),
            )
        })
        .collect();
    if values.is_empty() {
        f64::NEG_INFINITY
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

/// Peaks considered for the coarse basis.
const PEAKS: usize = 8;

/// The lower end of the scale range of section 15 (`Sync::default`). With a wider range, the
/// peaks are chosen apart above and below it (see [`lattices`]), and the windows of
/// [`estimate_homography`] keep to it unless the reference map is a sublattice of a denser one.
pub const CORE_MIN_SCALE: f64 = 0.8;
/// The refinement gives up a map whose scale falls below this share of `min_scale`: it bounds
/// the lattice points to visit. A map in range did not pass below 0.7 of `min_scale` in the
/// images measured (kamiazya/rakkan#129).
const COLLAPSED: f64 = 0.25;
/// Two maps closer than this in every entry count as the same.
const SAME_MAP: f64 = 2e-3;

/// What the estimate of [`estimate`] looked at: the autocorrelation of the window, the
/// peaks it took the coarse bases from, and every refined map in range, best score first,
/// before the relative-score floor, the deduplication and the limit of `sync.candidates`.
/// For diagnosis (`docs/contributing/results/2026-12-01-sync-periodic.md`); [`estimate`] selects from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattices {
    pub autocorrelation: Autocorrelation,
    /// The tile period `8c` in pixels.
    pub period: f64,
    /// The radius of the lattice points used by the refinement and the score.
    radius: f64,
    /// `(value, dx, dy)` of the [`PEAKS`] highest local maxima in the annulus of lengths
    /// `[min_scale, max_scale] · 8c` ± 1 pixel, highest first.
    pub peaks: Vec<(f64, i64, i64)>,
    /// Every refined map in range, best score first.
    pub found: Vec<Estimate>,
    /// The whitened power spectrum, kept only with [`Sync::harmonic`].
    pub spectrum: Option<Spectrum>,
}

impl Lattices {
    /// The score of [`estimate`] for an arbitrary map: the mean autocorrelation at its
    /// lattice points up to the radius of the refinement.
    pub fn score(&self, m: [f64; 4]) -> f64 {
        lattice_score(&self.autocorrelation, m, self.period, self.radius)
    }

    /// The autocorrelation peaks next to the two basis vectors `8c · M e₁` and `8c · M e₂`
    /// (the largest lag in the 3 × 3 around each), as `((x, y), value)`.
    pub fn basis_peaks(&self, m: [f64; 4]) -> [Option<((f64, f64), f64)>; 2] {
        let p = self.period;
        [
            self.autocorrelation.peak_near((p * m[0], p * m[2])),
            self.autocorrelation.peak_near((p * m[1], p * m[3])),
        ]
    }
}

/// Steps 1 to 3 of [`estimate`]: `None` if the window is too small for the lags, no
/// candidate is asked for, or the window is constant.
pub fn lattices(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    sync: &Sync,
) -> Option<Lattices> {
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    correlate(plane, width, height, chip, sync).map(|c| c.search(sync))
}

/// Step 1 of [`estimate`] on one window: all that [`Correlated::search`] reads. It depends on
/// `sync.max_scale`, `window`, `whiten` and `harmonic`, not on `min_scale`, `dense` or `vote`,
/// so searches that differ only in the latter share it.
struct Correlated {
    r: Autocorrelation,
    spectrum: Option<Spectrum>,
    period: f64,
    max_lag: usize,
}

fn correlate(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    sync: &Sync,
) -> Option<Correlated> {
    let period = (TILE * chip) as f64;
    let (ww, wh) = (width.min(sync.window), height.min(sync.window));
    let max_lag = (ww.min(wh) / 3).max((1.5 * sync.max_scale * period).ceil() as usize + 2);
    if max_lag + 2 >= ww.min(wh) || sync.candidates == 0 {
        return None;
    }
    let (x0, y0) = ((width - ww) / 2, (height - wh) / 2);
    let window: Vec<u8> = (0..wh)
        .flat_map(|y| plane[(y0 + y) * width + x0..][..ww].iter().copied())
        .collect();
    let filtered = prefilter(&window, ww, wh, chip, Prefilter::Wiener);
    let (r, spectrum) =
        autocorrelation_spectrum(&filtered, ww, wh, max_lag, sync.whiten, sync.harmonic)?;
    Some(Correlated {
        r,
        spectrum,
        period,
        max_lag,
    })
}

impl Correlated {
    /// Steps 2 and 3 of [`estimate`], with the correlation moved into the result.
    fn search(self, sync: &Sync) -> Lattices {
        let (peaks, found) = search_lattices(&self.r, self.period, self.max_lag, sync);
        Lattices {
            autocorrelation: self.r,
            period: self.period,
            radius: self.max_lag as f64 - 2.0,
            peaks,
            found,
            spectrum: self.spectrum,
        }
    }

    /// The refined maps of [`Correlated::search`], after the densest-lattice rule if
    /// `sync.dense` is set.
    fn maps(&self, sync: &Sync) -> Vec<Estimate> {
        let found = search_lattices(&self.r, self.period, self.max_lag, sync).1;
        if sync.dense {
            drop_sublattices(found, sync.min_relative_score)
        } else {
            found
        }
    }
}

/// The peaks and the refined maps of [`Lattices`].
#[allow(clippy::type_complexity)]
fn search_lattices(
    r: &Autocorrelation,
    period: f64,
    max_lag: usize,
    sync: &Sync,
) -> (Vec<(f64, i64, i64)>, Vec<Estimate>) {
    let (lo, hi) = (sync.min_scale * period - 1.0, sync.max_scale * period + 1.0);
    let l = max_lag as i64 - 1;
    let mut peaks: Vec<(f64, i64, i64)> = Vec::new();
    for dy in 0..=l {
        for dx in -l..=l {
            if dy == 0 && dx <= 0 {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f64).sqrt();
            if dist < lo || dist > hi {
                continue;
            }
            let v = r.at(dx, dy).expect("within the range");
            let local_max = (-1..=1)
                .flat_map(|j| (-1..=1).map(move |i| (i, j)))
                .filter(|&(i, j)| (i, j) != (0, 0))
                .all(|(i, j)| r.at(dx + i, dy + j).is_some_and(|n| v > n));
            if local_max {
                peaks.push((v, dx, dy));
            }
        }
    }
    peaks.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let vectors: Vec<(f64, i64, i64)> = if sync.vote {
        peaks.iter().take(VOTE_VECTORS).copied().collect()
    } else {
        Vec::new()
    };
    // Below the range of section 15 the peaks are chosen apart: the PEAKS highest within
    // [CORE_MIN_SCALE, max_scale], exactly those of that range, and the PEAKS highest below
    // it, so that short lags of the content cannot crowd out the tile's own peaks (results
    // file 2026-12-02-scale-default: rotations of 3° lost on a real image without this).
    let core_lo = CORE_MIN_SCALE.max(sync.min_scale) * period - 1.0;
    let (core, below): (Vec<_>, Vec<_>) = peaks
        .into_iter()
        .partition(|&(_, dx, dy)| ((dx * dx + dy * dy) as f64).sqrt() >= core_lo);
    let mut peaks: Vec<(f64, i64, i64)> = core.into_iter().take(PEAKS).collect();
    peaks.extend(below.into_iter().take(PEAKS));

    let radius = max_lag as f64 - 2.0;
    let (s_lo, s_hi) = (sync.min_scale, sync.max_scale);
    let collapsed = COLLAPSED * s_lo;
    let mut found: Vec<Estimate> = Vec::new();
    let mut coarse_maps: Vec<[f64; 4]> = Vec::new();
    for i in 0..peaks.len() {
        for j in i + 1..peaks.len() {
            let a = (peaks[i].1 as f64, peaks[i].2 as f64);
            let b = (peaks[j].1 as f64, peaks[j].2 as f64);
            if (a.0 * b.1 - a.1 * b.0).abs() < 0.5 * (a.0.hypot(a.1) * b.0.hypot(b.1)) {
                continue; // nearly collinear: no lattice, or a poorly conditioned one
            }
            let (a, b) = reduce(a, b);
            let coarse = orient(a, b, period);
            if sync.vote {
                coarse_maps.push(coarse);
            }
            let Some(m) = refine(r, coarse, period, radius, collapsed) else {
                continue;
            };
            if !in_scale_range(m, s_lo, s_hi) {
                continue;
            }
            found.push(Estimate {
                map: m,
                score: lattice_score(r, m, period, radius),
            });
        }
    }
    if sync.vote {
        // The lattices most of the peaks vote for, among those not already refined above.
        let points = local_maxima(r, lo, radius);
        let voted = vote_bases(&vectors, &points, period, lo, radius);
        for coarse in voted
            .into_iter()
            .filter(|c| !coarse_maps.iter().any(|d| near_coarse(*c, *d)))
            .take(VOTED)
        {
            let Some(m) = refine(r, coarse, period, radius, collapsed) else {
                continue;
            };
            if in_scale_range(m, s_lo, s_hi) && !found.iter().any(|e| same_map(e.map, m)) {
                found.push(Estimate {
                    map: m,
                    score: lattice_score(r, m, period, radius),
                });
            }
        }
    }
    if sync.dense {
        // The peaks of a lattice scaled down to about 0.5 crowd the annulus, and the 8 highest
        // may all lie on sublattices of it; its index-2 superlattices, twice, reach it.
        let mut queue: Vec<[f64; 4]> = found.iter().map(|e| e.map).collect();
        for _ in 0..2 {
            let mut next = Vec::new();
            for m in queue {
                let (b1, b2) = ((m[0], m[2]), (m[1], m[3]));
                let half = |v: (f64, f64)| (v.0 / 2.0, v.1 / 2.0);
                let mid = half((b1.0 + b2.0, b1.1 + b2.1));
                for (u, v) in [(half(b1), b2), (b1, half(b2)), (mid, b2)] {
                    let (u, v) = reduce((u.0 * period, u.1 * period), (v.0 * period, v.1 * period));
                    let Some(m) = refine(r, orient(u, v, period), period, radius, collapsed) else {
                        continue;
                    };
                    if in_scale_range(m, s_lo, s_hi) && !found.iter().any(|e| same_map(e.map, m)) {
                        found.push(Estimate {
                            map: m,
                            score: lattice_score(r, m, period, radius),
                        });
                        next.push(m);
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
    (peaks, found)
}

/// Annulus peaks whose pairs [`vote_bases`] considers (with [`Sync::vote`]).
const VOTE_VECTORS: usize = 32;
/// Local maxima of the autocorrelation that vote (the highest, with a positive value).
const VOTE_POINTS: usize = 256;
/// Voted lattices refined besides the pairs of the [`PEAKS`] highest peaks.
const VOTED: usize = 8;
/// Fewest votes a lattice needs.
const MIN_VOTES: usize = 3;

/// The local maxima (above all 8 neighbours, with a value above 0) of `r` at lags of
/// length within `[lo, radius]`, one of each pair `±L`, the [`VOTE_POINTS`] highest, as
/// `(value, dx, dy)`.
fn local_maxima(r: &Autocorrelation, lo: f64, radius: f64) -> Vec<(f64, i64, i64)> {
    let l = r.max_lag as i64 - 1;
    let mut points = Vec::new();
    for dy in 0..=l {
        for dx in -l..=l {
            if dy == 0 && dx <= 0 {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f64).sqrt();
            if dist < lo || dist > radius {
                continue;
            }
            let v = r.at(dx, dy).expect("within the range");
            let local_max = v > 0.0
                && (-1..=1)
                    .flat_map(|j| (-1..=1).map(move |i| (i, j)))
                    .filter(|&(i, j)| (i, j) != (0, 0))
                    .all(|(i, j)| r.at(dx + i, dy + j).is_some_and(|n| v > n));
            if local_max {
                points.push((v, dx, dy));
            }
        }
    }
    points.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    points.truncate(VOTE_POINTS);
    points
}

/// Peak voting for lattice bases (a Hough accumulator over the bases that pairs of annulus
/// peaks span). Every pair of `vectors` that is not nearly collinear spans a lattice
/// (reduced and oriented as in [`lattices`]); each of `points` votes for it if it lies within
/// `1 + |n|∞ / 4` pixels of a lattice point `n ≠ 0`. A lattice's share of votes is its votes
/// over its lattice points (one of each pair `±n`) with length in `[lo, radius]`. Returns the
/// coarse maps of the lattices with at least [`MIN_VOTES`] votes, by share, then votes,
/// then the order of the pairs, each lattice once. The heights of the peaks are not used:
/// a lattice of many moderate peaks (the tile's) can outvote one of a few high ones.
pub fn vote_bases(
    vectors: &[(f64, i64, i64)],
    points: &[(f64, i64, i64)],
    period: f64,
    lo: f64,
    radius: f64,
) -> Vec<[f64; 4]> {
    let mut ranked: Vec<(f64, usize, usize, [f64; 4])> = Vec::new();
    for i in 0..vectors.len() {
        for j in i + 1..vectors.len() {
            let a = (vectors[i].1 as f64, vectors[i].2 as f64);
            let b = (vectors[j].1 as f64, vectors[j].2 as f64);
            if (a.0 * b.1 - a.1 * b.0).abs() < 0.5 * (a.0.hypot(a.1) * b.0.hypot(b.1)) {
                continue;
            }
            let (a, b) = reduce(a, b);
            let coarse = orient(a, b, period);
            if ranked.iter().any(|r| near_coarse(r.3, coarse)) {
                continue;
            }
            let basis = [
                period * coarse[0],
                period * coarse[1],
                period * coarse[2],
                period * coarse[3],
            ];
            let d = det(basis);
            let inv = [basis[3] / d, -basis[1] / d, -basis[2] / d, basis[0] / d];
            let votes = points
                .iter()
                .filter(|&&(_, x, y)| {
                    let (x, y) = (x as f64, y as f64);
                    let (n1, n2) = (
                        (inv[0] * x + inv[1] * y).round(),
                        (inv[2] * x + inv[3] * y).round(),
                    );
                    let (ex, ey) = (
                        x - basis[0] * n1 - basis[1] * n2,
                        y - basis[2] * n1 - basis[3] * n2,
                    );
                    (n1, n2) != (0.0, 0.0) && ex.hypot(ey) <= 1.0 + n1.abs().max(n2.abs()) / 4.0
                })
                .count();
            if votes < MIN_VOTES {
                continue;
            }
            let reach = (radius / d.abs().sqrt() * 2.0).ceil() as i64 + 1;
            let mut count = 0usize;
            for n2 in -reach..=reach {
                for n1 in -reach..=reach {
                    let (x, y) = (
                        basis[0] * n1 as f64 + basis[1] * n2 as f64,
                        basis[2] * n1 as f64 + basis[3] * n2 as f64,
                    );
                    let len = x.hypot(y);
                    if (n1, n2) != (0, 0) && len >= lo && len <= radius {
                        count += 1;
                    }
                }
            }
            let share = votes as f64 / (count / 2).max(1) as f64;
            ranked.push((share, votes, ranked.len(), coarse));
        }
    }
    ranked.sort_by(|p, q| q.0.total_cmp(&p.0).then(q.1.cmp(&p.1)).then(p.2.cmp(&q.2)));
    ranked.into_iter().map(|r| r.3).collect()
}

/// Two coarse maps (from integer peaks) of the same basis.
fn near_coarse(p: [f64; 4], q: [f64; 4]) -> bool {
    p.iter().zip(&q).all(|(x, y)| (x - y).abs() < 0.02)
}

/// The share of the tile's harmonics that carry power in `spectrum` under the map `m`: the
/// points `f = M⁻ᵀ n / period` of the reciprocal lattice, for `n ≠ 0` with `|n|∞ <`
/// [`TILE`] (inside the first zero of the chip, one of each pair `±n`), whose nearest bin
/// has a positive whitened weight. The tile puts power into all of them; a periodic texture
/// with a lattice of its own into its few lines, so its lattice covers few of its harmonics.
pub fn harmonic_coverage(spectrum: &Spectrum, m: [f64; 4], period: f64) -> f64 {
    let d = det(m);
    if d.is_nan() || d.abs() <= 1e-12 {
        return 0.0;
    }
    let g = [m[3] / d, -m[2] / d, -m[1] / d, m[0] / d];
    let top = TILE as i64 - 1;
    let (nx, ny) = (spectrum.nx as i64, spectrum.ny as i64);
    let (mut hit, mut all) = (0usize, 0usize);
    for j in 0..=top {
        for i in -top..=top {
            if j == 0 && i <= 0 {
                continue;
            }
            let (i, j) = (i as f64, j as f64);
            let (fx, fy) = (
                (g[0] * i + g[1] * j) / period,
                (g[2] * i + g[3] * j) / period,
            );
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

/// Estimates up to `sync.candidates` maps from the tile lattice of `plane` (`width ×
/// height`, row-major), best first, leaving out maps within [`SAME_MAP`] of the identity
/// (which [`detect_synced`] always tries).
///
/// 1. The central `window × window` pixels (at most) are filtered with
///    [`Prefilter::Wiener`] and their [`autocorrelation`] is taken up to a lag of a third of
///    the window side (at least `1.5 · max_scale · 8c + 2`).
/// 2. The [`PEAKS`] highest local maxima (above their eight neighbours) whose distance from
///    lag 0 is within `[min_scale, max_scale] · 8c` ± 1 pixel, one of each pair `±L`.
/// 3. Every pair of them spans a lattice; it is reduced ([`reduce`]), oriented ([`orient`]),
///    refined ([`refine`]) and kept if its reduced basis lengths and determinant are within
///    the scale range. Its score is the mean autocorrelation at its lattice points.
/// 4. Maps are sorted by score; those below `min_relative_score` times the best score or
///    below `min_score`, and those within [`SAME_MAP`] of a better one, are dropped; with a
///    range below [`CORE_MIN_SCALE`], one place is kept for the best map of the range of
///    section 15 ([`select`]).
pub fn estimate(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    sync: &Sync,
) -> Vec<Estimate> {
    let Some(mut lat) = lattices(plane, width, height, chip, sync) else {
        return Vec::new();
    };
    if sync.dense {
        lat.found = drop_sublattices(lat.found, sync.min_relative_score);
    }
    match (&lat.spectrum, sync.harmonic) {
        (Some(s), true) => select_by(
            &lat.found,
            sync,
            Some(&|m| harmonic_coverage(s, m, lat.period)),
        ),
        _ => select(&lat.found, sync),
    }
}

/// Step 4 of [`estimate`] on `found` (best score first): up to `sync.candidates` maps above
/// the floors, without the identity and repeats. If the range goes below
/// [`CORE_MIN_SCALE`] and none of them is in `[CORE_MIN_SCALE, max_scale]`, the first map of
/// `found` in that range that the same floors, taken over that range alone, would select
/// takes the last place (or a free one), so that a map the range of section 15 would search
/// first is still searched.
fn select(found: &[Estimate], sync: &Sync) -> Vec<Estimate> {
    select_by(found, sync, None)
}

/// [`select`], with the maps that pass the floors ordered by `order` (highest first, ties in
/// the order of `found`) before the places are filled, if it is given ([`Sync::harmonic`]).
fn select_by(
    found: &[Estimate],
    sync: &Sync,
    order: Option<&dyn Fn([f64; 4]) -> f64>,
) -> Vec<Estimate> {
    let floor = found
        .first()
        .map_or(0.0, |e| sync.min_relative_score * e.score.max(0.0))
        .max(sync.min_score);
    let mut eligible: Vec<Estimate> = found
        .iter()
        .take_while(|e| e.score >= floor)
        .copied()
        .collect();
    if let Some(key) = order {
        let mut keyed: Vec<(f64, usize, Estimate)> = eligible
            .iter()
            .enumerate()
            .map(|(i, e)| (key(e.map), i, *e))
            .collect();
        keyed.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        eligible = keyed.into_iter().map(|k| k.2).collect();
    }
    let mut out: Vec<Estimate> = Vec::new();
    for e in eligible {
        if !same_map(e.map, IDENTITY)
            && !out.iter().any(|o| same_map(o.map, e.map))
            && out.len() < sync.candidates
        {
            out.push(e);
        }
    }
    // With a range below that of section 15, one of the places is kept for the best map of
    // that range, as its own floors would select it: a periodic texture with a period below
    // 0.8 times the tile's can outscore the tile and, in two nearby estimates, take every
    // place (results file 2026-12-02-scale-default-periodic).
    if sync.min_scale < CORE_MIN_SCALE {
        let core = |m: [f64; 4]| in_scale_range(m, CORE_MIN_SCALE, sync.max_scale);
        if !out.iter().any(|o| core(o.map)) {
            let mut old = found.iter().filter(|e| core(e.map)).peekable();
            let floor = old
                .peek()
                .map_or(0.0, |e| sync.min_relative_score * e.score.max(0.0))
                .max(sync.min_score);
            let reserved = old.take_while(|e| e.score >= floor).find(|e| {
                !same_map(e.map, IDENTITY) && !out.iter().any(|o| same_map(o.map, e.map))
            });
            if let Some(&e) = reserved {
                if out.len() == sync.candidates {
                    out.pop();
                }
                out.push(e);
            }
        }
    }
    out
}

/// Both reduced basis lengths of `m` and `√det m` within `[lo, hi]` (the range check of
/// [`lattices`]).
fn in_scale_range(m: [f64; 4], lo: f64, hi: f64) -> bool {
    let (u, v) = reduce((m[0], m[2]), (m[1], m[3]));
    let in_range = |len: f64| len >= lo && len <= hi;
    let d = det(m);
    in_range(u.0.hypot(u.1)) && in_range(v.0.hypot(v.1)) && d >= lo * lo && d <= hi * hi
}

/// Largest distance of an entry of `B⁻¹ A` from an integer for which [`drop_sublattices`]
/// takes the lattice of `A` to be a sublattice of that of `B`.
const SUBLATTICE_TOLERANCE: f64 = 0.05;

/// `Some((det A / det B, whether the integer matrix is ±I))` if `B⁻¹ A` is within
/// [`SUBLATTICE_TOLERANCE`] of an integer matrix.
fn sublattice_index(a: [f64; 4], b: [f64; 4]) -> Option<(f64, bool)> {
    let d = det(b);
    if d.abs() < 1e-12 {
        return None;
    }
    let inv = [b[3] / d, -b[1] / d, -b[2] / d, b[0] / d];
    let n = [
        inv[0] * a[0] + inv[1] * a[2],
        inv[0] * a[1] + inv[1] * a[3],
        inv[2] * a[0] + inv[3] * a[2],
        inv[2] * a[1] + inv[3] * a[3],
    ];
    let unit =
        n.map(f64::round) == [1.0, 0.0, 0.0, 1.0] || n.map(f64::round) == [-1.0, 0.0, 0.0, -1.0];
    n.iter()
        .all(|v| (v - v.round()).abs() <= SUBLATTICE_TOLERANCE)
        .then(|| (det(a) / d, unit))
}

/// Whether [`drop_sublattices`] drops `a` for `b` because `a`'s lattice is a proper sublattice
/// of `b`'s.
fn dropped_as_sublattice(a: &Estimate, b: &Estimate, min_relative: f64) -> bool {
    sublattice_index(a.map, b.map).is_some_and(|(q, _)| q >= 1.5)
        && b.score >= min_relative * a.score.max(0.0)
}

/// `found` (best score first) without the maps whose lattice is a sublattice of another
/// map's in `found`: map `A` is dropped for `B` if `B⁻¹ A` is within
/// [`SUBLATTICE_TOLERANCE`] of an integer matrix and either `det A / det B ≥ 1.5` (a proper
/// sublattice) and `B` scores at least `min_relative` times as much, or `det A / det B` is
/// within 0.1 of 1 and the integer matrix is not ±I (the same lattice in another basis) and
/// `B` comes before `A`. The order of the rest is kept.
pub fn drop_sublattices(found: Vec<Estimate>, min_relative: f64) -> Vec<Estimate> {
    let dropped = |i: usize, a: &Estimate| {
        found
            .iter()
            .enumerate()
            .any(|(j, b)| match sublattice_index(a.map, b.map) {
                Some((r, _)) if r >= 1.5 => b.score >= min_relative * a.score.max(0.0),
                // Another basis of the same lattice; two nearby estimates of one basis (`B⁻¹ A`
                // near ±I) are both kept.
                Some((r, unit)) => j < i && !unit && (r.abs() - 1.0).abs() < 0.1,
                None => false,
            })
    };
    found
        .iter()
        .enumerate()
        .filter(|&(i, a)| !dropped(i, a))
        .map(|(_, a)| *a)
        .collect()
}

/// Two maps within [`SAME_MAP`] of each other in every entry.
pub fn same_map(p: [f64; 4], q: [f64; 4]) -> bool {
    p.iter().zip(&q).all(|(x, y)| (x - y).abs() < SAME_MAP)
}

// ---------------------------------------------------------------------------------------
// Undoing the map

/// Resamples `plane` (`width × height`) to undo `map`: output pixel centre `q`, relative to
/// the output centre, samples the plane bilinearly at `map · q` relative to the plane's
/// centre, and the result is rounded to 8 bits. The output is the largest rectangle, of the
/// plane's aspect at scale `1 / √det`, whose corners map inside the plane; samples within
/// half a pixel of the edge take the edge value. Returns it with its width and height.
pub fn warp(plane: &[u8], width: usize, height: usize, map: [f64; 4]) -> (Vec<u8>, usize, usize) {
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    let d = det(map);
    assert!(
        d > 0.0 && d.is_finite(),
        "the map must preserve orientation"
    );
    let s = d.sqrt();
    let (cx, cy) = (width as f64 / 2.0, height as f64 / 2.0);
    let (ax, ay) = (cx / s, cy / s);
    let mut t: f64 = 1.0;
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (px, py) = (
            map[0] * sx * ax + map[1] * sy * ay,
            map[2] * sx * ax + map[3] * sy * ay,
        );
        if px != 0.0 {
            t = t.min(cx / px.abs());
        }
        if py != 0.0 {
            t = t.min(cy / py.abs());
        }
    }
    let (ow, oh) = (
        (2.0 * t * ax).floor() as usize,
        (2.0 * t * ay).floor() as usize,
    );
    let mut out = Vec::with_capacity(ow * oh);
    let (ocx, ocy) = (ow as f64 / 2.0, oh as f64 / 2.0);
    let sample = |x: f64, y: f64| -> f64 {
        let x = x.clamp(0.0, (width - 1) as f64);
        let y = y.clamp(0.0, (height - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let p = |x: usize, y: usize| plane[y * width + x] as f64;
        let top = p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx;
        let bottom = p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx;
        top * (1.0 - fy) + bottom * fy
    };
    for y in 0..oh {
        let qy = y as f64 + 0.5 - ocy;
        for x in 0..ow {
            let qx = x as f64 + 0.5 - ocx;
            let (px, py) = (
                cx + map[0] * qx + map[1] * qy,
                cy + map[2] * qx + map[3] * qy,
            );
            out.push(sample(px - 0.5, py - 0.5).round() as u8);
        }
    }
    (out, ow, oh)
}

/// The largest score-weighted RMS difference between the local maps and the fitted
/// homography's Jacobians that [`estimate_homography`] accepts.
pub(crate) const MAX_FIT_RMS: f64 = 0.01;

/// A plane homography fixing the centre: a point `x` of the undistorted image, relative to
/// its centre, lies at `A x / (1 + gᵀ x)` relative to the centre of the given plane. Its
/// Jacobian at the centre is `A`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Homography {
    /// `[a, b, c, d]`, row-major, as [`Estimate::map`].
    pub a: [f64; 4],
    pub g: [f64; 2],
}

impl Homography {
    /// The undistorted point that lands at `y` (relative to the plane centre):
    /// `x = (A − y gᵀ)⁻¹ y`; `None` where that matrix is singular.
    fn source(&self, y: (f64, f64)) -> Option<(f64, f64)> {
        let [a, b, c, d] = self.a;
        let m = [
            a - y.0 * self.g[0],
            b - y.0 * self.g[1],
            c - y.1 * self.g[0],
            d - y.1 * self.g[1],
        ];
        let det = m[0] * m[3] - m[1] * m[2];
        if det.abs() < 1e-12 {
            return None;
        }
        Some((
            (m[3] * y.0 - m[1] * y.1) / det,
            (m[0] * y.1 - m[2] * y.0) / det,
        ))
    }

    /// The Jacobian of the map at the undistorted point that lands at `y`:
    /// `(A − y gᵀ) / (1 + gᵀ x)`.
    fn jacobian_at(&self, y: (f64, f64)) -> Option<[f64; 4]> {
        let x = self.source(y)?;
        let s = 1.0 + self.g[0] * x.0 + self.g[1] * x.1;
        if s <= 0.0 {
            return None;
        }
        let [a, b, c, d] = self.a;
        Some([
            (a - y.0 * self.g[0]) / s,
            (b - y.0 * self.g[1]) / s,
            (c - y.1 * self.g[0]) / s,
            (d - y.1 * self.g[1]) / s,
        ])
    }

    /// The image of the undistorted point `x` (relative to the centres); `None` behind the
    /// horizon (`1 + gᵀ x ≤ 0`).
    fn apply(&self, x: (f64, f64)) -> Option<(f64, f64)> {
        let s = 1.0 + self.g[0] * x.0 + self.g[1] * x.1;
        if s <= 0.0 {
            return None;
        }
        let [a, b, c, d] = self.a;
        Some(((a * x.0 + b * x.1) / s, (c * x.0 + d * x.1) / s))
    }
}

/// The local lattice maps of an `n × n` grid of windows and the homography fitted to them
/// (spec section 15, "Perspective").
///
/// Windows of side `⌊2 · min(W, H) / (n + 1)⌋`, overlapping by half, cover the plane. In each,
/// the lattice is estimated as in [`estimate`] (steps 1 to 6, with `sync`'s whitening, but
/// without its window limit or candidate count), and among the refined maps with a score
/// of at least `sync.min_score` and `sync.min_relative_score` of the window's best, the
/// one nearest (Frobenius norm) to the best map of the whole plane is kept. A window
/// centred at `y_i` (relative to the plane centre) with map `J_i` constrains the
/// homography's Jacobian there. `A` and `g` minimize `Σ s_i ‖J(y_i) − J_i‖²`, with `s_i`
/// the window's score, by Gauss–Newton from `A` = the whole plane's map and `g = 0`
/// (at most 20 iterations, numerical derivatives, stopping when a step does not lower the
/// residual). The fit needs at least 3 windows; it is rejected if the score-weighted RMS of
/// the residual entries exceeds 0.01 (the local maps do not agree on one
/// homography) or if its `√det A` leaves `[min_scale, max_scale]`.
/// With a `min_scale` below [`CORE_MIN_SCALE`], the map of the whole plane and those of the
/// windows come from the range above it, unless that range yields none or the image is reduced
/// (the rule at the start of the body).
/// Returns the local maps `(y_i, J_i, s_i)` and the fit that was taken, or those of the last one
/// tried.
#[allow(clippy::type_complexity)]
pub fn estimate_homography(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    sync: &Sync,
) -> (Vec<((f64, f64), [f64; 4], f64)>, Option<Homography>) {
    // The windows and their reference are estimated without the peak voting of
    // [`Sync::vote`]: on a window of a quarter of the area the voted lattices of the content
    // can replace a window's map and spoil the fit, and the homography then fits as it does without the voting
    // (a real keystone with JPEG was lost with the voting in the windows, results file
    // 2026-12-03-lattice-scoring).
    let sync = &Sync {
        vote: false,
        ..*sync
    };
    let n = sync.windows;
    let mut local = Vec::new();
    if n < 2 {
        return (local, None);
    }
    // The reference and the windows' range are those of section 15 whenever that range yields
    // a map, so that a wider range leaves the homography of such images as it was: a window
    // of a quarter of the area has fewer tile periods, and a lattice of the content at a small
    // scale, as the reference or as a window's map, spoils the fit (a keystone was lost on a
    // real image). The full range (after the densest-lattice choice) gives them in two cases
    // only: when the default range yields no map, and when its best map is a sublattice of the
    // full range's best one, as on a reduced image, and that fit is accepted at a scale below
    // `CORE_MIN_SCALE`. Content with a lattice at half the tile's size can pass for a reduced
    // image (results file 2026-12-31-downscaled-perspective).
    let narrow = Sync {
        min_scale: sync.min_scale.max(CORE_MIN_SCALE),
        dense: false,
        ..*sync
    };
    let Some(whole) = correlate(plane, width, height, chip, sync) else {
        return (local, None);
    };
    let best = |s: &Sync| whole.maps(s).first().copied();
    let core = best(&narrow);
    let full = if narrow == *sync { None } else { best(sync) };
    let mut fits: Vec<(Estimate, Sync)> = Vec::new();
    match (core, full) {
        (Some(r), Some(f)) => {
            if dropped_as_sublattice(&r, &f, sync.min_relative_score) {
                fits.push((f, *sync));
            }
            fits.push((r, narrow));
        }
        (Some(r), None) => fits.push((r, narrow)),
        (None, Some(f)) => fits.push((f, *sync)),
        (None, None) => return (local, None),
    }
    drop(whole);
    // Each window is correlated once and read for every fit, so that only one correlation is
    // held at a time.
    let mut locals = vec![Vec::new(); fits.len()];
    for_each_window(plane, width, height, chip, sync, |centre, c| {
        for ((reference, windowed), local) in fits.iter().zip(&mut locals) {
            if let Some(e) = nearest_map(c, reference, windowed) {
                local.push((centre, e.map, e.score));
            }
        }
    });
    // A fit of the full range is taken before that of the default range only at a scale below
    // it: at a larger one the default range is the one made for the image, and the fit from a
    // lattice of the content, although near, can miss a weak mark.
    let tried_first = |i: usize| i + 1 < fits.len();
    for (i, ((reference, windowed), l)) in fits.iter().zip(locals).enumerate() {
        let fit = fit_homography(&l, reference, windowed)
            .filter(|h| !tried_first(i) || det(h.a).sqrt() < CORE_MIN_SCALE);
        local = l;
        if fit.is_some() {
            return (local, fit);
        }
    }
    (local, None)
}

/// Calls `read` for each of the `n × n` windows of [`estimate_homography`] that has a
/// correlation, with its centre relative to the plane centre.
fn for_each_window(
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    sync: &Sync,
    mut read: impl FnMut((f64, f64), &Correlated),
) {
    let n = sync.windows;
    let side = 2 * width.min(height) / (n + 1);
    let step = |extent: usize| {
        if n > 1 {
            (extent - side) as f64 / (n - 1) as f64
        } else {
            0.0
        }
    };
    let (sx, sy) = (step(width), step(height));
    for j in 0..n {
        for i in 0..n {
            let (x0, y0) = (
                (i as f64 * sx).round() as usize,
                (j as f64 * sy).round() as usize,
            );
            let mut sub = Vec::with_capacity(side * side);
            for y in y0..y0 + side {
                sub.extend_from_slice(&plane[y * width + x0..y * width + x0 + side]);
            }
            let window = Sync {
                window: side,
                ..*sync
            };
            if let Some(c) = correlate(&sub, side, side, chip, &window) {
                let centre = (
                    x0 as f64 + side as f64 / 2.0 - width as f64 / 2.0,
                    y0 as f64 + side as f64 / 2.0 - height as f64 / 2.0,
                );
                read(centre, &c);
            }
        }
    }
}

/// The map of one window in the range of `sync` that is nearest to `reference`, among those
/// above the score floors.
fn nearest_map(c: &Correlated, reference: &Estimate, sync: &Sync) -> Option<Estimate> {
    let found = c.maps(sync);
    let floor = found
        .first()
        .map_or(0.0, |e| sync.min_relative_score * e.score.max(0.0))
        .max(sync.min_score);
    found
        .into_iter()
        .filter(|e| e.score >= floor)
        .min_by(|p, q| {
            frobenius(p.map, reference.map)
                .total_cmp(&frobenius(q.map, reference.map))
                .then(q.score.total_cmp(&p.score))
        })
}

/// The homography fitted to the local maps `(y_i, J_i, s_i)`, from `reference` (see
/// [`estimate_homography`]).
fn fit_homography(
    local: &[((f64, f64), [f64; 4], f64)],
    reference: &Estimate,
    sync: &Sync,
) -> Option<Homography> {
    if local.len() < 3 {
        return None;
    }
    let residuals = |h: &Homography| -> Option<Vec<f64>> {
        let mut r = Vec::with_capacity(4 * local.len());
        for &(y, m, w) in local {
            let j = h.jacobian_at(y)?;
            r.extend((0..4).map(|k| w.sqrt() * (j[k] - m[k])));
        }
        Some(r)
    };
    let unpack = |p: &[f64; 6]| Homography {
        a: [p[0], p[1], p[2], p[3]],
        g: [p[4], p[5]],
    };
    let mut p = [
        reference.map[0],
        reference.map[1],
        reference.map[2],
        reference.map[3],
        0.0,
        0.0,
    ];
    let mut r = residuals(&unpack(&p))?;
    for _ in 0..20 {
        // Columns of the Jacobian of the residuals, by forward differences.
        let mut cols = Vec::with_capacity(6);
        for k in 0..6 {
            let eps = if k < 4 { 1e-6 } else { 1e-9 };
            let mut q = p;
            q[k] += eps;
            let rq = residuals(&unpack(&q))?;
            cols.push(
                rq.iter()
                    .zip(&r)
                    .map(|(a, b)| (a - b) / eps)
                    .collect::<Vec<f64>>(),
            );
        }
        // Normal equations (JᵀJ) δ = −Jᵀ r, scaled per column for conditioning.
        let scale: Vec<f64> = cols
            .iter()
            .map(|c| c.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-300))
            .collect();
        let mut m = [[0f64; 7]; 6];
        for a in 0..6 {
            for b in 0..6 {
                m[a][b] = cols[a]
                    .iter()
                    .zip(&cols[b])
                    .map(|(x, y)| x * y)
                    .sum::<f64>()
                    / (scale[a] * scale[b]);
            }
            m[a][6] = -cols[a].iter().zip(&r).map(|(x, y)| x * y).sum::<f64>() / scale[a];
        }
        let delta = solve6(m)?;
        let mut q = p;
        for k in 0..6 {
            q[k] += delta[k] / scale[k];
        }
        let rq = residuals(&unpack(&q))?;
        let (old, new) = (
            r.iter().map(|v| v * v).sum::<f64>(),
            rq.iter().map(|v| v * v).sum::<f64>(),
        );
        // A step that does not lower the residual ends the iteration at the last point.
        if new >= old {
            break;
        }
        p = q;
        r = rq;
    }
    let h = unpack(&p);
    let s = det(h.a).max(0.0).sqrt();
    let weight: f64 = local.iter().map(|l| l.2).sum();
    let rms = (r.iter().map(|v| v * v).sum::<f64>() / (4.0 * weight)).sqrt();
    let ok = rms <= MAX_FIT_RMS
        && s >= sync.min_scale
        && s <= sync.max_scale
        && h.a.iter().chain(&h.g).all(|v| v.is_finite());
    ok.then_some(h)
}

fn frobenius(p: [f64; 4], q: [f64; 4]) -> f64 {
    (0..4).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt()
}

/// Gaussian elimination with partial pivoting on a 6 × 7 augmented matrix.
fn solve6(mut m: [[f64; 7]; 6]) -> Option<[f64; 6]> {
    for c in 0..6 {
        let piv = (c..6).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))?;
        if m[piv][c].abs() < 1e-12 {
            return None;
        }
        m.swap(c, piv);
        for r in 0..6 {
            if r != c {
                let f = m[r][c] / m[c][c];
                // Row `r` −= f · row `c`: two rows of one matrix, column by column.
                #[allow(clippy::needless_range_loop)]
                for k in c..7 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    Some(core::array::from_fn(|k| m[k][6] / m[k][k]))
}

/// [`warp`] under a homography: output pixel centre `q`, relative to the output centre,
/// samples the plane bilinearly at `H q` relative to the plane centre. The output is the
/// largest rectangle of the plane's aspect at scale `1 / √det A` whose corners all map inside
/// the plane (found by bisection on its size); a projective map takes the rectangle to the
/// convex quadrilateral of its corners' images, so every sample is then inside. `None` if
/// no rectangle of at least 2 × 2 pixels fits.
pub fn warp_homography(
    plane: &[u8],
    width: usize,
    height: usize,
    h: &Homography,
) -> Option<(Vec<u8>, usize, usize)> {
    assert_eq!(
        Some(plane.len()),
        width.checked_mul(height),
        "buffer size does not match the image"
    );
    let d = det(h.a);
    if !(d > 0.0 && d.is_finite()) {
        return None;
    }
    let (cx, cy) = (width as f64 / 2.0, height as f64 / 2.0);
    let (ax, ay) = (cx / d.sqrt(), cy / d.sqrt());
    let fits = |t: f64| {
        [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .iter()
            .all(|&(sx, sy)| {
                h.apply((sx * t * ax, sy * t * ay))
                    .is_some_and(|(px, py)| px.abs() <= cx && py.abs() <= cy)
            })
    };
    let (mut lo, mut hi) = (0.0f64, 1.5f64);
    for _ in 0..50 {
        let mid = (lo + hi) / 2.0;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (ow, oh) = (
        (2.0 * lo * ax).floor() as usize,
        (2.0 * lo * ay).floor() as usize,
    );
    if ow < 2 || oh < 2 {
        return None;
    }
    let (ocx, ocy) = (ow as f64 / 2.0, oh as f64 / 2.0);
    let mut out = Vec::with_capacity(ow * oh);
    for y in 0..oh {
        let qy = y as f64 + 0.5 - ocy;
        for x in 0..ow {
            let qx = x as f64 + 0.5 - ocx;
            let (px, py) = h.apply((qx, qy))?;
            let (sx, sy) = (
                (cx + px - 0.5).clamp(0.0, (width - 1) as f64),
                (cy + py - 0.5).clamp(0.0, (height - 1) as f64),
            );
            let (x0, y0) = (sx.floor() as usize, sy.floor() as usize);
            let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
            let (fx, fy) = (sx - x0 as f64, sy - y0 as f64);
            let v = |x: usize, y: usize| plane[y * width + x] as f64;
            let top = v(x0, y0) * (1.0 - fx) + v(x1, y0) * fx;
            let bottom = v(x0, y1) * (1.0 - fx) + v(x1, y1) * fx;
            out.push((top * (1.0 - fy) + bottom * fy).round() as u8);
        }
    }
    Some((out, ow, oh))
}

/// The detection of [`crate::internals::detect_prefiltered`] (or [`crate::internals::detect_coded`] with a
/// decoder) under the identity and the maps of [`estimate`].
///
/// For each map the plane is resampled with [`warp`] (the identity uses it as it is), and
/// all `(8 · chip)²` phases are searched there, twice under a map that [`Sync::reread`]
/// applies to. Counts are summed over the searches and each passing hypothesis records its
/// map, so [`Detection::decide`] applies unchanged to all of them, at most the sum of
/// [`Sync::searches`] times `(8 · chip)²`. Returns the detection and the estimates.
#[allow(clippy::too_many_arguments)]
pub fn detect_synced(
    key: &Key,
    plane: &[u8],
    width: usize,
    height: usize,
    chip: usize,
    filter: Prefilter,
    decoder: Option<&Decoder>,
    sync: &Sync,
) -> (Detection, Vec<Estimate>) {
    let estimates = estimate(plane, width, height, chip, sync);
    let mut d = Detection::empty();
    let exact = sync
        .reread
        .then(|| Decoder::new(decoder.map_or(Code::Plain, Decoder::code), 0));
    let mut run = |p: &[u8], w: usize, h: usize, map: [f64; 4]| {
        let found = search(key, p, w, h, chip, filter, decoder);
        d.absorb(found, |p| crate::Passing { map, ..p });
        if let Some(exact) = exact.as_ref().filter(|_| det(map).sqrt() < CORE_MIN_SCALE) {
            let values = prefilter(p, w, h, 1, filter);
            let found = detect_values(key, &values, w, h, chip, Some(exact));
            d.absorb(found, |p| crate::Passing { map, ..p });
        }
    };
    run(plane, width, height, IDENTITY);
    for map in estimates.iter().map(|e| e.map) {
        if map == IDENTITY {
            run(plane, width, height, map);
        } else {
            let (warped, w, h) = warp(plane, width, height, map);
            run(&warped, w, h, map);
        }
    }
    if let (_, Some(h)) = estimate_homography(plane, width, height, chip, sync) {
        if let Some((warped, w, hh)) = warp_homography(plane, width, height, &h) {
            // Recorded by the homography's Jacobian at the centre, `A`.
            run(&warped, w, hh, h.a);
        }
    }
    (d, estimates)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64, used only to draw test inputs.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn fft_matches_a_direct_dft_and_inverts() {
        let mut rng = Rng(0x5eed_0f0f);
        for n in [1usize, 2, 4, 8, 64] {
            let x: Vec<(f64, f64)> = (0..n)
                .map(|_| (rng.unit() - 0.5, rng.unit() - 0.5))
                .collect();
            let (mut re, mut im): (Vec<f64>, Vec<f64>) = x.iter().copied().unzip();
            fft(&mut re, &mut im, false);
            for k in 0..n {
                let (mut sr, mut si) = (0.0, 0.0);
                for (j, &(a, b)) in x.iter().enumerate() {
                    let t = -2.0 * core::f64::consts::PI * (j * k) as f64 / n as f64;
                    sr += a * t.cos() - b * t.sin();
                    si += a * t.sin() + b * t.cos();
                }
                assert!(
                    (re[k] - sr).abs() < 1e-9 && (im[k] - si).abs() < 1e-9,
                    "n {n} k {k}"
                );
            }
            fft(&mut re, &mut im, true);
            for (j, &(a, b)) in x.iter().enumerate() {
                assert!(
                    (re[j] - a).abs() < 1e-12 && (im[j] - b).abs() < 1e-12,
                    "n {n} j {j}"
                );
            }
        }
    }

    /// The butterflies of [`fft`] written out for one line, to pin the bits: a fused
    /// multiply-add or another order of the operations would change them.
    fn fft_of_one_line(re: &mut [f64], im: &mut [f64], inverse: bool) {
        let n = re.len();
        let bits = n.trailing_zeros();
        for i in 1..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let sign = if inverse { 1.0 } else { -1.0 };
        let mut len = 2;
        while len <= n {
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let angle = sign * 2.0 * core::f64::consts::PI * (k * (n / len)) as f64;
                    let (s, c) = (angle / n as f64).sin_cos();
                    let (a, b) = (start + k, start + k + len / 2);
                    let tr = re[b] * c - im[b] * s;
                    let ti = re[b] * s + im[b] * c;
                    (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                    (re[a], im[a]) = (re[a] + tr, im[a] + ti);
                }
            }
            len *= 2;
        }
        if inverse {
            let f = 1.0 / n as f64;
            re.iter_mut().chain(im).for_each(|v| *v *= f);
        }
    }

    /// [`fft2`] against [`fft_of_one_line`] of every row and then of every column, in every
    /// bit: with a number of rows and of columns that does not fill the last lanes, rows of
    /// zeros left out and columns that are not read left out.
    #[test]
    fn fft2_gets_the_bits_of_one_line_at_a_time() {
        let mut rng = Rng(0x5eed_f2f2);
        let bits = |v: &[f64]| v.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        for (nx, ny, rows) in [(1, 1, 1), (2, 16, 11), (4, 32, 32), (32, 8, 5), (64, 16, 9)] {
            for inverse in [false, true] {
                let mut plane = || -> Vec<f64> {
                    (0..nx * ny)
                        .map(|i| if i < rows * nx { rng.unit() - 0.5 } else { 0.0 })
                        .collect()
                };
                let (re, im) = (plane(), plane());
                let (mut want_re, mut want_im) = (re.clone(), im.clone());
                for y in 0..ny {
                    let r = y * nx..(y + 1) * nx;
                    fft_of_one_line(&mut want_re[r.clone()], &mut want_im[r], inverse);
                }
                for x in 0..nx {
                    let column = |v: &[f64]| (0..ny).map(|y| v[y * nx + x]).collect::<Vec<_>>();
                    let (mut cr, mut ci) = (column(&want_re), column(&want_im));
                    fft_of_one_line(&mut cr, &mut ci, inverse);
                    for y in 0..ny {
                        want_re[y * nx + x] = cr[y];
                        want_im[y * nx + x] = ci[y];
                    }
                }
                let (mut all_re, mut all_im) = (re.clone(), im.clone());
                fft2(&mut all_re, &mut all_im, nx, ny, inverse, 0..rows, |_| true);
                assert_eq!(bits(&all_re), bits(&want_re), "{nx} x {ny}");
                assert_eq!(bits(&all_im), bits(&want_im), "{nx} x {ny}");
                let (mut some_re, mut some_im) = (re, im);
                fft2(&mut some_re, &mut some_im, nx, ny, inverse, 0..rows, |x| {
                    x % 3 != 1
                });
                for i in (0..nx * ny).filter(|i| i % nx % 3 != 1) {
                    assert_eq!(
                        some_re[i].to_bits(),
                        want_re[i].to_bits(),
                        "{nx} x {ny} at {i}"
                    );
                    assert_eq!(
                        some_im[i].to_bits(),
                        want_im[i].to_bits(),
                        "{nx} x {ny} at {i}"
                    );
                }
            }
        }
    }

    /// The FFT path against the defining sum, on a non-square plane whose padded size is
    /// not a multiple of its sides, at every lag.
    #[test]
    fn autocorrelation_matches_the_direct_sum() {
        let mut rng = Rng(0x5eed_0a0c);
        let (w, h, l) = (23usize, 17usize, 6usize);
        let v: Vec<f64> = (0..w * h).map(|_| rng.unit() * 10.0).collect();
        let r = autocorrelation(&v, w, h, l).unwrap();
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        let direct = |dx: i64, dy: i64| {
            let mut s = 0.0;
            for y in 0..h as i64 {
                for x in 0..w as i64 {
                    let (x2, y2) = (x + dx, y + dy);
                    if (0..w as i64).contains(&x2) && (0..h as i64).contains(&y2) {
                        s += (v[(y * w as i64 + x) as usize] - mean)
                            * (v[(y2 * w as i64 + x2) as usize] - mean);
                    }
                }
            }
            s / ((w as i64 - dx.abs()) * (h as i64 - dy.abs())) as f64
        };
        let zero = direct(0, 0);
        for dy in -(l as i64)..=l as i64 {
            for dx in -(l as i64)..=l as i64 {
                let got = r.at(dx, dy).unwrap();
                assert!(
                    (got - direct(dx, dy) / zero).abs() < 1e-10,
                    "lag ({dx}, {dy})"
                );
            }
        }
        assert_eq!(r.at(l as i64 + 1, 0), None);
        assert_eq!(
            autocorrelation(&[3.0; 64], 8, 8, 2),
            None,
            "a constant plane"
        );
    }

    #[test]
    fn reduction_and_orientation_pick_the_basis_nearest_the_identity() {
        // A basis of the 8 × 8 lattice rotated by 10° (y down, x right), given in a skewed
        // and reflected form.
        let (c, s) = (10f64.to_radians().cos(), 10f64.to_radians().sin());
        let (e1, e2) = ((8.0 * c, 8.0 * s), (-8.0 * s, 8.0 * c));
        let a = (-e1.0 - 2.0 * e2.0, -e1.1 - 2.0 * e2.1);
        let b = (e2.0 + e1.0, e2.1 + e1.1);
        let (u, v) = reduce(a, b);
        let m = orient(u, v, 8.0);
        let want = [c, -s, s, c];
        assert!(
            m.iter().zip(&want).all(|(x, y)| (x - y).abs() < 1e-12),
            "{m:?}"
        );
        // The sign of the angle is kept: −10° gives the transpose.
        let m = orient((8.0 * c, -8.0 * s), (8.0 * s, 8.0 * c), 8.0);
        assert!(
            m.iter()
                .zip(&[c, s, -s, c])
                .all(|(x, y)| (x - y).abs() < 1e-12),
            "{m:?}"
        );
    }

    /// A `side × side` plane: the pattern of `id` with chip size `chip` at amplitude `a`, as
    /// a continuous function sampled at `c + M⁻¹ (q − c)` for every pixel centre `q` (so the
    /// pattern appears distorted by `m`), plus uniform noise of ±`noise` around 128. Nearest
    /// chip, no interpolation, so it does not share code with [`warp`].
    fn distorted(
        id: u32,
        chip: usize,
        a: f64,
        noise: f64,
        side: usize,
        m: [f64; 4],
        seed: u64,
    ) -> Vec<u8> {
        let s = rakkan_format::internals::signs(&Key::poc(), id);
        let d = det(m);
        let inv = [m[3] / d, -m[1] / d, -m[2] / d, m[0] / d];
        let c = side as f64 / 2.0;
        let mut rng = Rng(seed);
        let mut out = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let (qx, qy) = (x as f64 + 0.5 - c, y as f64 + 0.5 - c);
                // Shifted by a large multiple of the tile so that the coordinates stay positive.
                let px = inv[0] * qx + inv[1] * qy + 4096.0 * chip as f64;
                let py = inv[2] * qx + inv[3] * qy + 4096.0 * chip as f64;
                let k = rakkan_format::internals::position(
                    px.floor() as usize,
                    py.floor() as usize,
                    chip,
                );
                let n = (rng.unit() * 2.0 - 1.0) * noise;
                out.push((128.0 + a * s[k] as f64 + n).round().clamp(0.0, 255.0) as u8);
            }
        }
        out
    }

    /// [`distorted`] under a homography: pixel centre `q` samples the pattern at `H⁻¹ q`,
    /// with `H⁻¹` from the adjugate of the 3 × 3 matrix `[A 0; gᵀ 1]` (not from
    /// [`Homography`]'s own methods).
    fn distorted_h(
        id: u32,
        chip: usize,
        a: f64,
        noise: f64,
        side: usize,
        h: Homography,
        seed: u64,
    ) -> Vec<u8> {
        let s = rakkan_format::internals::signs(&Key::poc(), id);
        let m = [
            h.a[0], h.a[1], 0.0, h.a[2], h.a[3], 0.0, h.g[0], h.g[1], 1.0,
        ];
        let inv = [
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
        let c = side as f64 / 2.0;
        let mut rng = Rng(seed);
        let mut out = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let (qx, qy) = (x as f64 + 0.5 - c, y as f64 + 0.5 - c);
                let z = inv[6] * qx + inv[7] * qy + inv[8];
                let px = (inv[0] * qx + inv[1] * qy + inv[2]) / z + 4096.0 * chip as f64;
                let py = (inv[3] * qx + inv[4] * qy + inv[5]) / z + 4096.0 * chip as f64;
                let k = rakkan_format::internals::position(
                    px.floor() as usize,
                    py.floor() as usize,
                    chip,
                );
                let n = (rng.unit() * 2.0 - 1.0) * noise;
                out.push((128.0 + a * s[k] as f64 + n).round().clamp(0.0, 255.0) as u8);
            }
        }
        out
    }

    /// Noise yields no fit (the local maps disagree) or, if one, no detection.
    #[test]
    fn noise_is_not_detected_with_windows() {
        let key = Key::poc();
        let mut rng = Rng(0x5eed_0116);
        let sync = Sync {
            windows: 3,
            ..Sync::default()
        };
        for case in 0..4 {
            let plane: Vec<u8> = (0..256 * 256)
                .map(|_| (96.0 + rng.unit() * 64.0) as u8)
                .collect();
            let (d, _) = detect_synced(&key, &plane, 256, 256, 2, Prefilter::Wiener, None, &sync);
            assert!(
                !matches!(d.decide(0.0), crate::Decision::Detected(_)),
                "case {case}"
            );
        }
    }

    /// The Jacobian of [`Homography::jacobian_at`] against central differences of
    /// [`Homography::apply`] at the source point.
    #[test]
    fn homography_jacobian_matches_finite_differences() {
        let h = Homography {
            a: [1.02, 0.03, -0.01, 0.97],
            g: [2e-4, -1.5e-4],
        };
        for x in [(0.0, 0.0), (100.0, -80.0), (-200.0, 150.0)] {
            let y = h.apply(x).unwrap();
            let j = h.jacobian_at(y).unwrap();
            let e = 1e-4;
            let dx =
                |u: (f64, f64), v: (f64, f64)| ((u.0 - v.0) / (2.0 * e), (u.1 - v.1) / (2.0 * e));
            let cx = dx(
                h.apply((x.0 + e, x.1)).unwrap(),
                h.apply((x.0 - e, x.1)).unwrap(),
            );
            let cy = dx(
                h.apply((x.0, x.1 + e)).unwrap(),
                h.apply((x.0, x.1 - e)).unwrap(),
            );
            assert!(
                near(j, [cx.0, cy.0, cx.1, cy.1], 1e-7),
                "{x:?}: {j:?} vs {cx:?} {cy:?}"
            );
        }
    }

    /// The windowed fit recovers a perspective distortion that one affine map cannot
    /// describe (its Jacobian changes by about 6 % across the plane), and the detection
    /// reads the mark under it where the affine synchronization alone does not.
    #[test]
    fn windows_recover_a_homography_and_read_under_it() {
        let key = Key::poc();
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 2.5e-4],
        };
        let side = 512;
        let plane = distorted_h(0xC0FFEE, 2, 6.0, 12.0, side, truth, 9);
        let sync = Sync {
            windows: 3,
            ..Sync::default()
        };
        let (local, fit) = estimate_homography(&plane, side, side, 2, &sync);
        // Three by three windows of half the side, from edge to edge: their centres, in order.
        let grid: Vec<(f64, f64)> = [-128.0, 0.0, 128.0]
            .into_iter()
            .flat_map(|y| [-128.0, 0.0, 128.0].map(|x| (x, y)))
            .collect();
        assert_eq!(local.iter().map(|l| l.0).collect::<Vec<_>>(), grid);
        let fit = fit.expect("a fit");
        assert!(
            near(fit.a, truth.a, 5e-3)
                && (fit.g[0] - truth.g[0]).abs() < 2e-5
                && (fit.g[1] - truth.g[1]).abs() < 2e-5,
            "{fit:?}"
        );
        let affine = Sync::default();
        let (d0, _) = detect_synced(
            &key,
            &plane,
            side,
            side,
            2,
            Prefilter::Wiener,
            None,
            &affine,
        );
        let (d1, _) = detect_synced(&key, &plane, side, side, 2, Prefilter::Wiener, None, &sync);
        assert!(
            !matches!(d0.decide(0.0), crate::Decision::Detected(_)),
            "{:?}",
            d0.decide(0.0)
        );
        assert_eq!(d1.decide(0.0), crate::Decision::Detected(0xC0FFEE));
        assert_eq!(d1.best().unwrap().map, fit.a, "the map at the centre");
        assert!(
            d1.decodable > d0.decodable,
            "the homography adds one map of hypotheses"
        );
    }

    fn rotation(degrees: f64) -> [f64; 4] {
        let (s, c) = degrees.to_radians().sin_cos();
        [c, -s, s, c]
    }

    fn near(m: [f64; 4], want: [f64; 4], tol: f64) -> bool {
        m.iter().zip(&want).all(|(x, y)| (x - y).abs() < tol)
    }

    /// The best estimate is the map that was applied: a wrong axis (aspect along y instead
    /// of x), a swapped sign of the angle, a transposed shear or a 90° turn would each be
    /// at least 0.017 away in some entry.
    #[test]
    fn estimate_recovers_the_map_with_its_axis_and_sign() {
        let maps = [
            rotation(1.0),
            rotation(-1.0),
            rotation(7.0),
            rotation(-7.0),
            [1.1, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.1],
            [1.0, 0.06, 0.0, 1.0],
            [0.95, 0.0, 0.03, 1.02],
        ];
        for (i, m) in maps.into_iter().enumerate() {
            let plane = distorted(0xC0FFEE, 2, 6.0, 12.0, 256, m, 40 + i as u64);
            let e = estimate(&plane, 256, 256, 2, &Sync::default());
            assert!(!e.is_empty() && near(e[0].map, m, 1e-3), "map {m:?}: {e:?}");
        }
    }

    #[test]
    fn rotated_mark_is_read_only_with_synchronization() {
        let key = Key::poc();
        let m = rotation(3.0);
        let plane = distorted(0xC0FFEE, 2, 6.0, 12.0, 256, m, 7);
        let plain = crate::detect_with(&key, &plane, 256, 256, 2);
        assert!(
            !matches!(plain.decide(0.0), crate::Decision::Detected(_)),
            "{plain:?}"
        );
        let (d, e) = detect_synced(
            &key,
            &plane,
            256,
            256,
            2,
            Prefilter::Wiener,
            None,
            &Sync::default(),
        );
        assert_eq!(d.decide(0.0), crate::Decision::Detected(0xC0FFEE));
        assert!(near(d.best().unwrap().map, m, 1e-3), "{:?}", d.best());
        assert!(e.len() <= Sync::default().candidates);
    }

    /// Without a distortion the lattice is the identity, which is dropped from the
    /// estimates, so the search is the plain one: the same detection, no extra hypotheses.
    #[test]
    fn undistorted_mark_adds_no_map() {
        let key = Key::poc();
        let plane = distorted(0xC0FFEE, 2, 6.0, 12.0, 256, IDENTITY, 8);
        let (d, e) = detect_synced(
            &key,
            &plane,
            256,
            256,
            2,
            Prefilter::Wiener,
            None,
            &Sync::default(),
        );
        assert!(e.is_empty(), "{e:?}");
        assert_eq!(
            d,
            crate::internals::detect_prefiltered(&key, &plane, 256, 256, 2, Prefilter::Wiener)
        );
    }

    #[test]
    fn noise_is_not_detected_with_synchronization() {
        let key = Key::poc();
        for seed in 0..6 {
            let mut rng = Rng(0x5eed_1000 + seed);
            let plane: Vec<u8> = (0..192 * 192)
                .map(|_| (100.0 + rng.unit() * 40.0) as u8)
                .collect();
            let (d, e) = detect_synced(
                &key,
                &plane,
                192,
                192,
                2,
                Prefilter::Wiener,
                None,
                &Sync::default(),
            );
            assert!(
                !matches!(d.decide(0.0), crate::Decision::Detected(_)),
                "seed {seed}: {d:?}"
            );
            assert!(e.len() <= 2);
            assert_eq!(d.decodable % 256, 0);
        }
    }

    /// `plane` with a strong check pattern of `period` pixels, turned by `degrees`, added
    /// (±`contrast` around the plane, clamped): periodic content of a texture.
    fn with_checks(plane: &[u8], side: usize, period: f64, degrees: f64, contrast: f64) -> Vec<u8> {
        let (s, c) = degrees.to_radians().sin_cos();
        let tau = core::f64::consts::TAU;
        (0..side * side)
            .map(|i| {
                let (x, y) = ((i % side) as f64, (i / side) as f64);
                let (u, v) = (c * x + s * y, -s * x + c * y);
                let t = ((tau * u / period).sin() * (tau * v / period).sin() * 3.0).tanh();
                (plane[i] as f64 + contrast * t).round().clamp(0.0, 255.0) as u8
            })
            .collect()
    }

    /// The failure of `docs/contributing/results/2026-12-01-sync-periodic.md` and its countermeasure: a check
    /// pattern whose period lies in the lattice range (15 pixels against the tile's 16)
    /// outranks the tile's peaks in the plain autocorrelation, so the rotation of the mark is
    /// not estimated; with the whitening of [`Whiten`] it is, and the mark is read.
    #[test]
    fn whitening_finds_the_tile_under_periodic_content() {
        let key = Key::poc();
        let m = rotation(3.0);
        let mark = distorted(0xC0FFEE, 2, 6.0, 2.0, 256, m, 9);
        let plane = with_checks(&mark, 256, 15.0, 12.0, 60.0);
        let plain = Sync::default();
        let found = |sync: &Sync| {
            estimate(&plane, 256, 256, 2, sync)
                .iter()
                .any(|e| near(e.map, m, 2e-3))
        };
        assert!(
            !found(&plain),
            "the plain estimate should miss the tile: {:?}",
            estimate(&plane, 256, 256, 2, &plain)
        );
        let white = Sync {
            whiten: Some(WHITEN),
            ..plain
        };
        assert!(found(&white), "{:?}", estimate(&plane, 256, 256, 2, &white));
        let (d, _) = detect_synced(&key, &plane, 256, 256, 2, Prefilter::Wiener, None, &white);
        assert_eq!(d.decide(0.0), crate::Decision::Detected(0xC0FFEE));
    }

    /// With the whitening, noise yields maps that score near 0.01; the floor
    /// [`MIN_SCORE`] drops them, so a plane without a lattice adds no hypothesis, while the
    /// tile under periodic content still scores above it.
    #[test]
    fn score_floor_drops_the_maps_of_noise() {
        let white = Sync {
            whiten: Some(WHITEN),
            ..Sync::default()
        };
        let floored = Sync {
            min_score: MIN_SCORE,
            ..white
        };
        let mut noisy = 0;
        for seed in 0..6 {
            let mut rng = Rng(0x5eed_2000 + seed);
            let plane: Vec<u8> = (0..256 * 256)
                .map(|_| (100.0 + rng.unit() * 40.0) as u8)
                .collect();
            let e = estimate(&plane, 256, 256, 2, &white);
            noisy += e.len();
            assert!(e.iter().all(|e| e.score < MIN_SCORE), "seed {seed}: {e:?}");
            assert!(
                estimate(&plane, 256, 256, 2, &floored).is_empty(),
                "seed {seed}"
            );
        }
        assert!(noisy > 0, "noise should yield some maps without the floor");
        let m = rotation(3.0);
        let plane = with_checks(
            &distorted(0xC0FFEE, 2, 6.0, 2.0, 256, m, 9),
            256,
            15.0,
            12.0,
            60.0,
        );
        assert!(estimate(&plane, 256, 256, 2, &floored)
            .iter()
            .any(|e| near(e.map, m, 2e-3)));
    }

    /// The weights of [`whiten_power`]: a flat spectrum weighs nothing, an isolated line its
    /// clipped ratio to the ring, and a line in a 3 × 3 block of equal values the same.
    #[test]
    fn whitening_weights_lines_by_their_ratio_to_the_ring() {
        let (nx, ny) = (32, 16);
        let w = Whiten {
            radius: 4,
            floor: 3.0,
            cap: 20.0,
        };
        let mut flat = vec![2.0; nx * ny];
        whiten_power(&mut flat, nx, ny, w);
        assert!(flat.iter().all(|&v| v == 0.0), "{flat:?}");
        let mut lines = vec![1.0; nx * ny];
        lines[3 * nx + 5] = 9.0; // ratio 9: weight 6
        lines[10 * nx + 30] = 1000.0; // clipped to 20; wraps around the right edge
        whiten_power(&mut lines, nx, ny, w);
        assert!(
            (lines[3 * nx + 5] - 6.0).abs() < 1e-12,
            "{}",
            lines[3 * nx + 5]
        );
        assert!((lines[10 * nx + 30] - 20.0).abs() < 1e-12);
        // A neighbour of the strong line has it in its 3 × 3, not in its ring: weight 0.
        assert_eq!(lines[10 * nx + 31], 0.0);
        // A bin two away has it in its ring, so its ratio falls below 1.
        assert_eq!(lines[10 * nx], 0.0);
        let others = lines
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != 3 * nx + 5 && i != 10 * nx + 30);
        assert!(
            others.clone().all(|(_, &v)| v == 0.0),
            "{:?}",
            others.filter(|(_, v)| **v != 0.0).collect::<Vec<_>>()
        );
    }

    #[test]
    fn warp_with_the_identity_is_the_identity_and_follows_the_map() {
        let mut rng = Rng(0x5eed_0b0b);
        let (w, h) = (40, 30);
        let img: Vec<u8> = (0..w * h).map(|_| (rng.next() >> 56) as u8).collect();
        assert_eq!(warp(&img, w, h, IDENTITY), (img.clone(), w, h));
        // A shear by one pixel per row, along x: output (x, y) reads the plane at x + (y − centre).
        let ramp: Vec<u8> = (0..w * h).map(|i| (i % w) as u8 * 4).collect();
        let (out, ow, oh) = warp(&ramp, w, h, [1.0, 1.0, 0.0, 1.0]);
        assert!(ow < w && oh < h, "{ow} × {oh}");
        let (ocx, ocy) = (ow as f64 / 2.0, oh as f64 / 2.0);
        for y in 0..oh {
            for x in 0..ow {
                let src = w as f64 / 2.0 + (x as f64 + 0.5 - ocx) + (y as f64 + 0.5 - ocy) - 0.5;
                assert_eq!(out[y * ow + x], (src * 4.0).round() as u8, "({x}, {y})");
            }
        }
    }

    /// Without its projective terms, [`warp_homography`] gives the bytes of [`warp`]. The exact
    /// size of the output must not be a whole number: the bisection stops just below it, and the
    /// output is then one pixel smaller than that of `warp` (for example under the identity).
    #[test]
    fn a_homography_without_projective_terms_warps_like_its_map() {
        let mut rng = Rng(0x5eed_0b0c);
        let (w, h) = (61, 47);
        let img: Vec<u8> = (0..w * h).map(|_| (rng.next() >> 56) as u8).collect();
        // The last case reads the last row and column of the plane.
        for (degrees, scale) in [(3.0, 0.75), (-7.0, 1.0), (20.0, 1.3), (0.0, 0.45)] {
            let a = rotation(degrees).map(|v| v * scale);
            let homography = Homography { a, g: [0.0; 2] };
            assert_eq!(
                warp_homography(&img, w, h, &homography),
                Some(warp(&img, w, h, a)),
                "{degrees}°, {scale}"
            );
        }
    }

    /// With a scale range below [`CORE_MIN_SCALE`], every map refined with the range of
    /// section 15 is still refined, because the peaks of that range are chosen apart from
    /// those below it. Checks of 20 to 48 pixels (against the tile's 64) put many high peaks
    /// below the range, which take the places of peaks within it if the 8 highest are chosen
    /// from the whole annulus; that loses 3 to 5 of the narrow range's maps in four of these
    /// eight cases, so this fails without the separate choice.
    #[test]
    fn a_wider_range_keeps_every_map_of_the_narrow_one() {
        let narrow = Sync {
            whiten: Some(WHITEN),
            ..Sync::default()
        };
        let wide = Sync {
            min_scale: WIDE_MIN_SCALE,
            ..narrow
        };
        for (i, period) in [20.0, 24.0, 28.0, 32.0, 36.0, 40.0, 44.0, 48.0]
            .into_iter()
            .enumerate()
        {
            let m = rotation(3.0);
            let mark = distorted(0xC0FFEE, 2, 2.0, 2.0, 256, m, 20 + i as u64);
            let plane = with_checks(&mark, 256, period, 7.0 * i as f64, 20.0);
            let maps =
                |sync: &Sync| lattices(&plane, 256, 256, 2, sync).map_or(Vec::new(), |l| l.found);
            let (n, w) = (maps(&narrow), maps(&wide));
            assert!(
                n.iter().any(|e| near(e.map, m, 2e-3)),
                "period {period}: the tile is not refined at all"
            );
            for e in &n {
                assert!(
                    w.iter().any(|f| same_map(f.map, e.map)),
                    "period {period}: {:?} not refined with the wider range",
                    e.map
                );
            }
        }
    }

    /// The homography of a level with the wider range is that of the range of section 15
    /// whenever that range yields a map that is no sublattice of a denser one: under a keystone
    /// with checks whose period lies in the wider range (32 and 36 pixels against the tile's
    /// 64), the best map of the full range is a lattice of the checks, and windows around it do
    /// not fit the keystone (cases found by search). Fails if the reference or the windows take
    /// the full range.
    #[test]
    fn a_wider_range_keeps_the_homography_of_the_narrow_one() {
        let narrow = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            windows: 3,
            ..Sync::default()
        };
        let wide = Sync {
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            ..narrow
        };
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 2.5e-4],
        };
        for (amp, contrast, period, turn, seed) in [
            (2.0, 10.0, 32.0, 21.0, 12),
            (4.0, 20.0, 32.0, 21.0, 12),
            (4.0, 50.0, 36.0, 28.0, 13),
        ] {
            let mark = distorted_h(0xC0FFEE, 2, amp, 12.0, 512, truth, seed);
            let plane = with_checks(&mark, 512, period, turn, contrast);
            let (local, fit) = estimate_homography(&plane, 512, 512, 2, &narrow);
            assert!(
                fit.is_some(),
                "{amp} {contrast} {period}: no fit to begin with"
            );
            assert_eq!(
                estimate_homography(&plane, 512, 512, 2, &wide),
                (local.clone(), fit),
                "{amp} {contrast} {period}"
            );
            // The peak voting stays out of the windows (a real keystone with JPEG was lost
            // with it there, results file 2026-12-03-lattice-scoring).
            let voting = Sync {
                vote: true,
                harmonic: true,
                ..wide
            };
            assert_eq!(
                estimate_homography(&plane, 512, 512, 2, &voting),
                (local, fit),
                "{amp} {contrast} {period}: voting"
            );
        }
    }

    /// A reduced image under a keystone: the best map of the default range is a sublattice of
    /// the tile's lattice, and the homography is fitted to the tile's own, of the full range.
    /// With the default range alone the first three cases have no homography, and the last one
    /// has a wrong one, at twice the scale. Fails if the default range is kept whenever it
    /// yields a map, or whenever it yields a homography.
    #[test]
    fn a_reduced_image_is_fitted_to_the_denser_lattice() {
        let narrow = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            windows: 3,
            ..Sync::default()
        };
        let wide = Sync {
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            ..narrow
        };
        for (scale, seed) in [(0.75, 1), (0.6, 1), (0.5, 1), (0.5, 8)] {
            let truth = Homography {
                a: [scale, 0.0, 0.0, scale],
                g: [0.0, 1e-4],
            };
            let plane = distorted_h(0xC0FFEE, 4, 6.0, 12.0, 512, truth, seed);
            let reference = lattices(&plane, 512, 512, 4, &narrow).unwrap().found[0].map;
            let index = det(reference) / det(truth.a);
            assert!(index > 1.5, "{scale} {seed}: not a sublattice, {index}");
            let (_, fit) = estimate_homography(&plane, 512, 512, 4, &wide);
            let fit = fit.unwrap_or_else(|| panic!("{scale} {seed}: no fit"));
            assert!(
                (det(fit.a).sqrt() - scale).abs() < 0.006,
                "{scale} {seed}: {fit:?}"
            );
        }
    }

    /// An image that is not reduced, whose checks make a weak lattice of which the tile's is a
    /// sublattice: the full range is tried first, and the homography is still that of the
    /// default range, to the last bit. In the first case the windows of the full range do not
    /// agree on a homography; in the second they agree on one at a scale of about 1, under
    /// which the mark is no longer read. Fails if a fit of the full range at such a scale is
    /// accepted, or if there is no second fit (cases found by search).
    #[test]
    fn a_full_range_fit_does_not_replace_that_of_an_image_at_its_size() {
        let narrow = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            windows: 3,
            ..Sync::default()
        };
        let wide = Sync {
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            ..narrow
        };
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 2.5e-4],
        };
        for (seed, contrast, period) in [(0, 40.0, 45.0), (1, 10.0, 29.0)] {
            let mark = distorted_h(0xC0FFEE, 2, 3.0, 12.0, 512, truth, seed);
            let plane = with_checks(&mark, 512, period, 2.0, contrast);
            let whole = correlate(&plane, 512, 512, 2, &wide).unwrap();
            let (core, full) = (whole.maps(&narrow)[0], whole.maps(&wide)[0]);
            assert!(
                dropped_as_sublattice(&core, &full, wide.min_relative_score),
                "{period}: the full range is not tried"
            );
            let expected = estimate_homography(&plane, 512, 512, 2, &narrow);
            assert!(expected.1.is_some(), "{period}: no fit to begin with");
            assert_eq!(
                estimate_homography(&plane, 512, 512, 2, &wide),
                expected,
                "{period}"
            );
        }
    }

    /// An image that is not reduced, under a weave of period 31 (the tile's is 32): the best map
    /// of the full range is a lattice of the weave at a scale of about 0.7, and its windows agree
    /// on a homography there, but the best map of the default range is no sublattice of it, so
    /// the full range is not tried. Fails if it is tried first for every image (case found by
    /// search).
    #[test]
    fn a_lattice_of_the_content_is_not_taken_for_a_reduced_image() {
        let narrow = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            windows: 3,
            ..Sync::default()
        };
        let wide = Sync {
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            ..narrow
        };
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 2.5e-4],
        };
        let mark = distorted_h(0xC0FFEE, 4, 4.0, 4.0, 512, truth, 1);
        // Threads of half the period, shaded across; which one is on top alternates.
        let (s, c) = 5f64.to_radians().sin_cos();
        let shade = |t: f64| (core::f64::consts::PI * t.rem_euclid(1.0)).sin();
        let plane: Vec<u8> = (0..512 * 512)
            .map(|i| {
                let (x, y) = ((i % 512) as f64, (i / 512) as f64);
                let (u, v) = ((c * x + s * y) / 15.5, (-s * x + c * y) / 15.5);
                let over = (u.floor() + v.floor()).rem_euclid(2.0) == 0.0;
                let weave = if over { shade(v) } else { -shade(u) };
                (mark[i] as f64 + 20.0 * weave).round().clamp(0.0, 255.0) as u8
            })
            .collect();
        let whole = correlate(&plane, 512, 512, 4, &wide).unwrap();
        let (core, full) = (whole.maps(&narrow)[0], whole.maps(&wide)[0]);
        assert!(det(full.map).sqrt() < CORE_MIN_SCALE, "{full:?}");
        assert!(!dropped_as_sublattice(
            &core,
            &full,
            wide.min_relative_score
        ));
        let expected = estimate_homography(&plane, 512, 512, 4, &narrow);
        let scale = det(expected.1.expect("a homography").a).sqrt();
        assert!((scale - 1.0).abs() < 0.03, "{scale}");
        assert_eq!(estimate_homography(&plane, 512, 512, 4, &wide), expected);
    }

    /// The densest-lattice rule: a proper sublattice (index 2 or 4) is dropped for a map that
    /// scores at least `min_relative` times as much and kept otherwise; the same lattice in
    /// another basis is dropped for the one before it, so that it cannot take one of the `K`
    /// places (a woven texture at 45° gave two bases of its lattice, which pushed out the
    /// tile's map on a periodic image), but two nearby estimates of one basis are both kept
    /// (the second read a keystone on a real image); an unrelated lattice is kept.
    #[test]
    fn drop_sublattices_keeps_the_densest_lattice_once() {
        let e = |map: [f64; 4], score: f64| Estimate { map, score };
        let tile = [0.5, 0.0, 0.0, 0.5];
        let half = [1.0, 0.0, 0.0, 0.5]; // index 2
        let quarter = [1.0, 0.0, 0.0, 1.0]; // index 4
        let texture = [0.558, -0.558, 0.626, 0.626];
        let texture_other_basis = [0.558, 0.558, -0.626, 0.626]; // the same lattice, its basis turned by 90°
        let other = [0.9, 0.1, -0.1, 0.9];
        let kept = |v: Vec<Estimate>| {
            drop_sublattices(v, 0.75)
                .iter()
                .map(|e| e.map)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kept(vec![
                e(half, 0.2),
                e(tile, 0.19),
                e(quarter, 0.18),
                e(other, 0.1)
            ]),
            vec![tile, other]
        );
        assert_eq!(
            kept(vec![e(half, 0.2), e(tile, 0.1)]),
            vec![half, tile],
            "a weak superlattice drops nothing"
        );
        assert_eq!(
            kept(vec![
                e(texture, 0.116),
                e(texture_other_basis, 0.116),
                e(other, 0.096)
            ]),
            vec![texture, other]
        );
        assert_eq!(
            kept(vec![e(texture_other_basis, 0.116), e(texture, 0.116)]),
            vec![texture_other_basis]
        );
        let nearby = [0.905, 0.005, 0.001, 0.92]; // another estimate of the same basis (a keystone)
        let first = [0.903, -0.016, -0.001, 0.918];
        assert_eq!(
            kept(vec![e(first, 0.067), e(nearby, 0.065)]),
            vec![first, nearby],
            "both estimates are kept"
        );
    }

    /// The reserved place: a woven texture's lattice at scale 0.76, in two estimates more
    /// than [`SAME_MAP`] apart, outscores the tile's map at scale 1 and would take both
    /// places of `K = 2` (the periodic keystone lost in results file 2026-12-02-scale-default);
    /// the tile's map takes the last place instead. Fails without the rule.
    #[test]
    fn a_wider_range_keeps_a_place_for_the_narrow_range() {
        let e = |map: [f64; 4], score: f64| Estimate { map, score };
        let scaled = |k: f64, m: [f64; 4]| m.map(|v| k * v);
        let weave = scaled(0.76, rotation(-31.2));
        let weave_again = [weave[0] + 0.003, weave[1], weave[2], weave[3] - 0.003];
        let tile = [1.002, 0.011, -0.004, 0.981];
        let wide = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            ..Sync::default()
        };
        let maps = |found: &[Estimate], sync: &Sync| {
            select(found, sync)
                .iter()
                .map(|e| e.map)
                .collect::<Vec<_>>()
        };
        let found = [e(weave, 0.065), e(weave_again, 0.065), e(tile, 0.063)];
        assert_eq!(maps(&found, &wide), vec![weave, tile]);
        // Below the full range's floor (0.75 of 0.2) but above `min_score`, as the narrow range
        // would select it: it takes a free place.
        assert_eq!(
            maps(&[e(weave, 0.2), e(tile, 0.03)], &wide),
            vec![weave, tile]
        );
        assert_eq!(
            maps(&[e(weave, 0.2), e(tile, 0.01)], &wide),
            vec![weave],
            "below min_score"
        );
        // A map of the narrow range already among the places, or a narrow range: no change.
        assert_eq!(
            maps(
                &[e(weave, 0.065), e(tile, 0.064), e(weave_again, 0.063)],
                &wide
            ),
            vec![weave, tile]
        );
        let narrow = Sync {
            min_scale: CORE_MIN_SCALE,
            dense: false,
            ..wide
        };
        assert_eq!(
            maps(
                &[
                    e(tile, 0.065),
                    e(IDENTITY, 0.064),
                    e(scaled(1.1, tile), 0.03)
                ],
                &narrow
            ),
            vec![tile]
        );
        // The identity is skipped as a reserved map too, and the narrow range's own relative
        // floor applies: 0.75 of the identity's 0.2.
        assert_eq!(
            maps(
                &[
                    e(weave, 0.3),
                    e(weave_again, 0.3),
                    e(IDENTITY, 0.2),
                    e(tile, 0.16)
                ],
                &wide
            ),
            vec![weave, tile]
        );
        assert_eq!(
            maps(
                &[
                    e(weave, 0.3),
                    e(weave_again, 0.3),
                    e(IDENTITY, 0.2),
                    e(tile, 0.14)
                ],
                &wide
            ),
            vec![weave, weave_again]
        );
    }

    /// [`harmonic_coverage`] on a spectrum built by hand: lines at every harmonic of a tile
    /// under one map, and at a few harmonics of a texture's lattice under another. The tile
    /// covers all of its harmonics, the texture few of its own, and a map 4 % off the tile's
    /// misses most of the tile's lines.
    #[test]
    fn harmonic_coverage_counts_the_harmonics_with_power() {
        let (nx, ny, period) = (512usize, 512usize, 16.0);
        let tile = rotation(4.0);
        let texture = rotation(-10.0).map(|v| 1.1 * v);
        // The frequency f with f · (period · M e_k) = n_k, by Cramer's rule.
        let line = |w: &mut Vec<f64>, m: [f64; 4], n: (i64, i64)| {
            let (a, b, c, d) = (period * m[0], period * m[2], period * m[1], period * m[3]);
            let det = a * d - b * c;
            let (fx, fy) = (
                (n.0 as f64 * d - b * n.1 as f64) / det,
                (a * n.1 as f64 - c * n.0 as f64) / det,
            );
            for sign in [1.0, -1.0] {
                let kx = ((sign * fx * nx as f64).round() as i64).rem_euclid(nx as i64) as usize;
                let ky = ((sign * fy * ny as f64).round() as i64).rem_euclid(ny as i64) as usize;
                w[ky * nx + kx] = 5.0;
            }
        };
        let mut weights = vec![0.0; nx * ny];
        for j in -7..=7 {
            for i in -7..=7 {
                if (i, j) != (0, 0) {
                    line(&mut weights, tile, (i, j));
                }
            }
        }
        let mut texture_only = vec![0.0; nx * ny];
        for n in [(1, 0), (0, 1), (1, 1), (1, -1), (2, 0), (0, 2)] {
            line(&mut texture_only, texture, n);
        }
        let both = Spectrum {
            nx,
            ny,
            weights: weights
                .iter()
                .zip(&texture_only)
                .map(|(a, b)| a.max(*b))
                .collect(),
        };
        assert_eq!(harmonic_coverage(&both, tile, period), 1.0);
        let t = harmonic_coverage(&both, texture, period);
        assert!((6.0 / 112.0..0.15).contains(&t), "{t}");
        let off = harmonic_coverage(&both, tile.map(|v| 1.04 * v), period);
        assert!(off < 0.3, "{off}");
        let empty = Spectrum {
            nx,
            ny,
            weights: vec![0.0; nx * ny],
        };
        assert_eq!(harmonic_coverage(&empty, tile, period), 0.0);
    }

    /// [`vote_bases`]: the peaks of a texture's lattice are the highest, but only a few of its
    /// points are peaks, while every point of the tile's lattice is; the tile's lattice gets
    /// the largest share of votes and comes first. Each lattice is listed once.
    #[test]
    fn vote_bases_prefers_the_lattice_most_peaks_lie_on() {
        let period = 32.0;
        let round = |v: (f64, f64)| (v.0.round() as i64, v.1.round() as i64);
        let m = rotation(3.0);
        let (a, b) = (
            round((period * m[0], period * m[2])),
            round((period * m[1], period * m[3])),
        );
        let t = rotation(20.0).map(|v| 0.9 * v);
        let (ta, tb) = (
            round((period * t[0], period * t[2])),
            round((period * t[1], period * t[3])),
        );
        let half = |p: (i64, i64)| {
            if p.1 > 0 || (p.1 == 0 && p.0 > 0) {
                p
            } else {
                (-p.0, -p.1)
            }
        };
        let vectors: Vec<(f64, i64, i64)> = [(0.9, ta), (0.8, tb), (0.05, a), (0.04, b)]
            .iter()
            .map(|&(v, p)| (v, half(p).0, half(p).1))
            .collect();
        let mut points: Vec<(f64, i64, i64)> =
            vec![(0.9, half(ta).0, half(ta).1), (0.8, half(tb).0, half(tb).1)];
        let (lo, radius) = (0.8 * period - 1.0, 150.0);
        for j in -6i64..=6 {
            for i in -6i64..=6 {
                let p = (i * a.0 + j * b.0, i * a.1 + j * b.1);
                let len = ((p.0 * p.0 + p.1 * p.1) as f64).sqrt();
                if (p.1 > 0 || (p.1 == 0 && p.0 > 0)) && len >= lo && len <= radius {
                    points.push((0.03, p.0, p.1));
                }
            }
        }
        let voted = vote_bases(&vectors, &points, period, lo, radius);
        let (ra, rb) = reduce((a.0 as f64, a.1 as f64), (b.0 as f64, b.1 as f64));
        assert_eq!(voted.first().copied(), Some(orient(ra, rb, period)));
        assert!(near(voted[0], m, 0.02), "{:?}", voted[0]);
        for (i, p) in voted.iter().enumerate() {
            assert!(
                !voted[..i].iter().any(|q| near_coarse(*p, *q)),
                "listed twice: {p:?}"
            );
        }
        // Too few votes: nothing.
        assert!(vote_bases(&vectors, &points[..2], period, lo, radius).is_empty());
    }

    /// `harmonic_coverage` with `m = [x, 0, 0, 1]` (so `det m = x` exactly) and a spectrum
    /// whose every weight is positive: 1 when the determinant passes the check, 0 when it is
    /// rejected. A NaN determinant is rejected, as before the check was written without `!`.
    #[test]
    fn harmonic_coverage_rejects_a_nan_or_tiny_determinant() {
        let spectrum = Spectrum {
            nx: 16,
            ny: 16,
            weights: vec![1.0; 256],
        };
        let coverage = |x: f64| harmonic_coverage(&spectrum, [x, 0.0, 0.0, 1.0], 8.0);
        let rejected = [f64::NAN, 1e-12, -1e-12, 0.0, -0.0, 1e-12f64.next_down()];
        for x in rejected {
            assert_eq!(coverage(x), 0.0, "det {x:e}");
        }
        let passed = [
            f64::INFINITY,
            f64::NEG_INFINITY,
            1e-12f64.next_up(),
            (-1e-12f64).next_down(),
            1.0,
        ];
        for x in passed {
            assert_eq!(coverage(x), 1.0, "det {x:e}");
        }
    }

    /// `refine` from the identity (period 8, one step of radius 12) on an autocorrelation that
    /// is 1 at lag (8, 0), `w` at lag (0, 8) and 0 elsewhere: the normal matrix is
    /// `diag(1, w)`, so `det = w` against the floor `1e-12 (1 + w)²`. At `w = EDGE` the two are
    /// equal and the fit is rejected; one step above it is accepted. A NaN determinant (from
    /// `w = +∞`: `∞ · 0`) is rejected; NaN and −∞ peaks weigh 0, so their determinant is 0.
    /// Here the NaN appears on the first pass. The scale check of the next pass would also reject
    /// it, so this test does not show that the determinant check does;
    /// [`refine_rejects_a_nan_determinant_on_the_last_pass`] does.
    #[test]
    fn refine_rejects_a_nan_or_tiny_determinant() {
        const EDGE: f64 = 1.000000000002e-12;
        let fit = |w: f64| {
            let lag = 12usize;
            let side = 2 * lag + 1;
            let mut values = vec![0.0; side * side];
            values[lag * side + lag + 8] = 1.0;
            values[(lag + 8) * side + lag] = w;
            let r = Autocorrelation {
                max_lag: lag,
                values,
            };
            refine(&r, IDENTITY, 8.0, 12.0, 0.0)
        };
        // At run time, as in `refine` (a constant `powi` may be folded differently).
        let e = std::hint::black_box(EDGE);
        assert_eq!(
            det([1.0, 0.0, 0.0, e]),
            1e-12 * (1.0 + e).powi(2),
            "the edge is exact"
        );
        for w in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            EDGE,
            EDGE.next_down(),
        ] {
            assert_eq!(fit(w), None, "w {w:e}");
        }
        for w in [EDGE.next_up(), 1.0] {
            let m = fit(w).unwrap_or_else(|| panic!("w {w:e}"));
            assert!(near_coarse(m, IDENTITY), "w {w:e}: {m:?}");
        }
    }

    /// A NaN determinant on the second (last) pass of `refine`'s only radius, where nothing
    /// after the check would reject it: a fit that let it through would return the NaN basis.
    /// From the identity (period 8, radius 12), the autocorrelation is 1 at lags (8, 0) and
    /// (0, 7) and `w` at (8, 6), 0 elsewhere. The first pass sees the points (1, 0), (0, 1),
    /// (±1, 1) at (8, 0), (0, 8), (±8, 8), whose 3 × 3 searches miss (8, 6), and fits
    /// `M = diag(1, 7/8)`. The second pass looks for (1, 1) at (8, 7) and finds `w`: for
    /// `w = +∞` every entry of the normal matrix is infinite and its determinant `∞ · ∞ − ∞ ·
    /// ∞` is NaN, which is rejected. For `w = 0` the fit is kept.
    #[test]
    fn refine_rejects_a_nan_determinant_on_the_last_pass() {
        let fit = |w: f64| {
            let lag = 12usize;
            let side = 2 * lag + 1;
            let mut values = vec![0.0; side * side];
            let mut put = |x: usize, y: usize, v: f64| values[(y + lag) * side + x + lag] = v;
            put(8, 0, 1.0);
            put(0, 7, 1.0);
            put(8, 6, w);
            let r = Autocorrelation {
                max_lag: lag,
                values,
            };
            refine(&r, IDENTITY, 8.0, 12.0, 0.0)
        };
        assert_eq!(fit(0.0), Some([1.0, 0.0, 0.0, 0.875]));
        assert_eq!(fit(f64::INFINITY), None);
    }

    /// A checkerboard with noise whose refinement collapses at a chip of one pixel: a fitted
    /// map reaches scale 0, for which `lattice_points` would try about 10²⁰ points
    /// (kamiazya/rakkan#129). It returns, with the maps in range that it did find.
    #[test]
    fn a_collapsing_map_does_not_hang() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(379) | 1;
        let mut uniform = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        // The size, the cell and the noise of the image, as the search that found it drew them.
        let (w, h) = (
            64 + (uniform() * 60.0) as usize,
            64 + (uniform() * 60.0) as usize,
        );
        let (cx, cy) = (
            2 + (uniform() * 12.0) as usize,
            2 + (uniform() * 12.0) as usize,
        );
        let noise = 10.0 + 60.0 * uniform();
        assert_eq!((w, h, cx, cy), (117, 113, 8, 10));
        let plane: Vec<u8> = (0..w * h)
            .map(|i| {
                let cell = (i % w / cx + i / w / cy) % 2;
                (100.0 + 40.0 * cell as f64 + noise * uniform()) as u8
            })
            .collect();
        let sync = Sync {
            whiten: Some(WHITEN),
            min_scale: WIDE_MIN_SCALE,
            dense: true,
            vote: true,
            ..Sync::default()
        };
        let found = lattices(&plane, w, h, 1, &sync)
            .expect("large enough")
            .found;
        assert_eq!(found.len(), 38);
    }

    /// [`orient`] gives back the map whichever of the eight bases `(±a, ±b)` and `(±b, ±a)` of
    /// its lattice it is given, also for maps that scale, stretch and shear.
    #[test]
    fn orientation_does_not_depend_on_the_basis_it_is_given() {
        let period = 8.0;
        for degrees in [-38.0, -20.0, 0.0, 9.0, 38.0] {
            for scale in [0.4, 1.0, 2.5] {
                let r = rotation(degrees).map(|v| v * scale);
                // `r` times [1.1, 0.1; 0, 0.95].
                let m = [
                    1.1 * r[0],
                    0.1 * r[0] + 0.95 * r[1],
                    1.1 * r[2],
                    0.1 * r[2] + 0.95 * r[3],
                ];
                let (a, b) = (
                    (period * m[0], period * m[2]),
                    (period * m[1], period * m[3]),
                );
                for (u, v) in [(a, b), (b, a)] {
                    for (su, sv) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                        let got = orient((su * u.0, su * u.1), (sv * v.0, sv * v.1), period);
                        assert!(
                            near(got, m, 1e-12),
                            "{degrees}°, {scale}, {su} {sv}: {got:?} for {m:?}"
                        );
                    }
                }
            }
        }
    }

    /// For these maps, [`lattice_points`] lists one of each pair `±n` of every lattice point within
    /// the radius, against a search over many more points than it looks at.
    #[test]
    fn no_lattice_point_within_the_radius_is_missed() {
        let period = 16.0;
        for m in [
            IDENTITY,
            rotation(31.0),
            [1.0, 0.5, 0.0, 0.87],
            [0.5, 0.0, 0.0, 1.5],
            [0.5, 0.25, 0.05, 1.5],
        ] {
            for radius in [20.0, 60.0, 170.0] {
                let mut want = Vec::new();
                for j in -80i32..=80 {
                    for i in -80i32..=80 {
                        let (i, j) = (f64::from(i), f64::from(j));
                        let (x, y) = (
                            period * (m[0] * i + m[1] * j),
                            period * (m[2] * i + m[3] * j),
                        );
                        if (j > 0.0 || (j == 0.0 && i > 0.0)) && x * x + y * y <= radius * radius {
                            want.push((i, j));
                        }
                    }
                }
                assert_eq!(lattice_points(m, period, radius), want, "{m:?}, {radius}");
            }
        }
    }

    /// [`solve6`] against systems built from their solution, with rows in an order that needs
    /// the pivoting, and `None` for a matrix with two equal rows, a zero column, or a column
    /// that is below the smallest pivot but not zero.
    #[test]
    fn solve6_solves_and_refuses_singular_systems() {
        let mut rng = Rng(0x5eed_0606);
        for case in 0..50 {
            let x: [f64; 6] = core::array::from_fn(|_| rng.unit() * 4.0 - 2.0);
            let mut m = [[0f64; 7]; 6];
            for (r, row) in m.iter_mut().enumerate() {
                for v in &mut row[..6] {
                    *v = rng.unit() - 0.5;
                }
                // The large entries lie off the diagonal, which is 0.
                row[(r + 1) % 6] += 3.0;
                row[r] = 0.0;
                row[6] = (0..6).map(|c| row[c] * x[c]).sum();
            }
            let got = solve6(m).expect("a regular matrix");
            assert!(
                got.iter().zip(&x).all(|(g, w)| (g - w).abs() < 1e-12),
                "case {case}: {got:?} for {x:?}"
            );
            let mut equal_rows = m;
            equal_rows[4] = equal_rows[1];
            assert_eq!(solve6(equal_rows), None, "case {case}: two equal rows");
        }
        for tiny in [0.0, 1e-13] {
            let mut no_pivot = [[0f64; 7]; 6];
            for (r, row) in no_pivot.iter_mut().enumerate() {
                row[r] = if r == 2 { tiny } else { 1.0 };
            }
            assert_eq!(solve6(no_pivot), None, "a pivot of {tiny}");
        }
    }

    #[test]
    fn frobenius_is_the_length_of_the_difference() {
        let q = [1.0, -2.0, 0.5, 4.0];
        assert_eq!(frobenius(q, q), 0.0);
        // Differences 1, 2, −4 and 2: the root of 25.
        assert_eq!(frobenius([2.0, 0.0, -3.5, 6.0], q), 5.0);
        assert_eq!(frobenius(q, [2.0, 0.0, -3.5, 6.0]), 5.0);
    }

    /// Five sublattices `B N` of a lattice without symmetry, for integer `N` of determinant 2 to
    /// 4 with entries off the diagonal, are dropped for `B`. Kept are the lattice of 1.5 `B`,
    /// whose matrix is not an integer one, and the same basis with both vectors reversed.
    #[test]
    fn drop_sublattices_of_a_lattice_without_symmetry() {
        let b = [0.6, 0.17, -0.08, 0.52];
        let times = |n: [f64; 4]| {
            [
                b[0] * n[0] + b[1] * n[2],
                b[0] * n[1] + b[1] * n[3],
                b[2] * n[0] + b[3] * n[2],
                b[2] * n[1] + b[3] * n[3],
            ]
        };
        let kept = |a: [f64; 4]| {
            drop_sublattices(
                vec![
                    Estimate { map: a, score: 0.2 },
                    Estimate { map: b, score: 0.2 },
                ],
                0.75,
            )
            .iter()
            .map(|e| e.map)
            .collect::<Vec<_>>()
        };
        for n in [
            [1.0, 1.0, -1.0, 1.0],
            [2.0, 1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0, 2.0],
            [2.0, -1.0, 1.0, 1.0],
            [1.0, -3.0, 1.0, 1.0],
        ] {
            assert_eq!(kept(times(n)), vec![b], "{n:?}");
        }
        let scaled = times([1.5, 0.0, 0.0, 1.5]);
        assert_eq!(kept(scaled), vec![scaled, b]);
        let reversed = b.map(|v| -v);
        assert_eq!(kept(reversed), vec![reversed, b]);
    }

    /// Of a plane larger than the window, [`lattices`] reads the window in the middle: the same
    /// result as for that part cut out.
    #[test]
    fn a_larger_plane_is_read_in_its_middle() {
        let (side, window) = (330usize, 256usize);
        let plane = distorted(0xC0FFEE, 2, 6.0, 12.0, side, rotation(3.0), 77);
        // Rows and columns left out so that the plane is not square.
        let (w, h) = (side - 11, side - 40);
        let plane: Vec<u8> = (0..h)
            .flat_map(|y| plane[y * side..][..w].to_vec())
            .collect();
        let sync = Sync {
            window,
            ..Sync::default()
        };
        let (x0, y0) = ((w - window) / 2, (h - window) / 2);
        let middle: Vec<u8> = (y0..y0 + window)
            .flat_map(|y| plane[y * w + x0..][..window].to_vec())
            .collect();
        let found = |p: &[u8], w: usize, h: usize| lattices(p, w, h, 2, &sync).unwrap().found;
        let whole = found(&plane, w, h);
        assert!(!whole.is_empty());
        assert_eq!(whole, found(&middle, window, window));
    }

    /// [`local_maxima`] on a field built by hand: each peak has a lower neighbour on one side
    /// and lies on a background below 0. Left out are the peak's neighbour, a peak nearer than
    /// `lo` or farther than the radius, one that is not above 0, two equal neighbours, and the
    /// mirrored half.
    #[test]
    fn local_maxima_are_the_peaks_above_their_neighbours() {
        let lag = 40i64;
        let side = (2 * lag + 1) as usize;
        let mut values = vec![-0.5; side * side];
        let mut set = |x: i64, y: i64, v: f64| {
            for (x, y) in [(x, y), (-x, -y)] {
                values[((y + lag) * side as i64 + x + lag) as usize] = v;
            }
        };
        let mut want = Vec::new();
        let around = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ];
        for (k, (i, j)) in around.into_iter().enumerate() {
            let (x, y, v) = (-20 + 5 * k as i64, 12, 0.9 - 0.05 * k as f64);
            set(x, y, v);
            set(x + i, y + j, v - 0.01);
            want.push((v, x, y));
        }
        set(15, 0, 0.3);
        want.push((0.3, 15, 0));
        set(3, 4, 0.95); // length 5, below `lo`
        set(6, 8, 0.2); // length 10, exactly `lo`
        want.push((0.2, 6, 8));
        set(18, 24, 0.1); // length 30, exactly the radius
        want.push((0.1, 18, 24));
        set(0, 31, 0.95); // beyond the radius
        set(-10, 20, 0.0); // a maximum that is not above 0
        set(-4, 25, 0.7);
        set(-3, 25, 0.7); // two equal neighbours
        let r = Autocorrelation {
            max_lag: lag as usize,
            values,
        };
        assert_eq!(local_maxima(&r, 10.0, 30.0), want);
    }

    /// [`vote_bases`] with one lattice all of whose points are peaks and one with higher peaks at
    /// two of three of its points: the full one comes first, whether it is the one without
    /// symmetry or the one along the axes.
    #[test]
    fn vote_bases_prefers_the_full_lattice_of_two() {
        type Basis = ((i64, i64), (i64, i64));
        let (period, lo, radius) = (32.0, 20.0, 170.0);
        let points_of = |(a, b): Basis, height: f64| {
            let mut points = Vec::new();
            for j in -12..=12 {
                for i in -12..=12 {
                    let (x, y) = (i * a.0 + j * b.0, i * a.1 + j * b.1);
                    let len = ((x * x + y * y) as f64).sqrt();
                    if (y > 0 || (y == 0 && x > 0)) && len >= lo && len <= radius {
                        points.push((height, x, y));
                    }
                }
            }
            points
        };
        let map = |(a, b): Basis| [a.0, b.0, a.1, b.1].map(|v| v as f64 / period);
        let half = |(x, y): (i64, i64)| if y >= 0 { (x, y) } else { (-x, -y) };
        let slanted: Basis = ((35, -6), (9, 28));
        let straight: Basis = ((30, 0), (0, 27));
        for (full, partial) in [(slanted, straight), (straight, slanted)] {
            let vectors: Vec<(f64, i64, i64)> = [partial.0, partial.1, full.0, full.1]
                .into_iter()
                .map(|p| (0.5, half(p).0, half(p).1))
                .collect();
            let mut points: Vec<_> = points_of(partial, 0.9)
                .into_iter()
                .enumerate()
                .filter(|(k, _)| k % 3 != 0)
                .map(|(_, p)| p)
                .collect();
            points.extend(points_of(full, 0.05));
            let voted = vote_bases(&vectors, &points, period, lo, radius);
            assert!(near(voted[0], map(full), 1e-12), "{full:?}: {voted:?}");
            assert!(
                voted[1..].iter().any(|m| near(*m, map(partial), 1e-12)),
                "{full:?}: {voted:?}"
            );
        }
    }

    /// Of the four orientations of a basis, [`orient`] takes the one whose matrix has the
    /// largest trace: they differ by quarter turns, so `‖M / √det M − I‖` depends on the trace
    /// alone. On random bases, whose angle is often near the limit of 45°.
    #[test]
    fn orientation_has_the_largest_trace() {
        let mut rng = Rng(0x5eed_0717);
        let mut tried = 0;
        while tried < 2000 {
            let mut entry = || rng.unit() * 3.0 - 1.5;
            let m = [entry(), entry(), entry(), entry()];
            if det(m) < 0.1 {
                continue;
            }
            tried += 1;
            let turn = |m: [f64; 4]| [m[1], -m[0], m[3], -m[2]];
            let turns = [m, turn(m), turn(turn(m)), turn(turn(turn(m)))];
            let want = turns
                .into_iter()
                .max_by(|p, q| (p[0] + p[3]).total_cmp(&(q[0] + q[3])))
                .unwrap();
            // Period 1: the vectors are the columns.
            let got = orient((m[0], m[2]), (m[1], m[3]), 1.0);
            assert_eq!(got, want, "{m:?}");
        }
    }

    /// Scales near both ends of the range are found, also on a small plane. At the lower end the
    /// map need not be the first estimate: every second point of the lattice makes a lattice
    /// within the range, √2 times as large, that scores about the same, and the detection tries
    /// both.
    #[test]
    fn estimate_recovers_scales_near_both_ends_of_the_range() {
        let sync = Sync::default();
        for (scale, side, places) in [
            (sync.min_scale * 1.03, 256, 2),
            (sync.max_scale * 0.97, 256, 1),
            (sync.max_scale * 0.97, 112, 1),
        ] {
            let m = rotation(4.0).map(|v| v * scale);
            let plane = distorted(0xC0FFEE, 2, 20.0, 4.0, side, m, 60);
            let e = estimate(&plane, side, side, 2, &sync);
            assert!(
                e.iter().take(places).any(|e| near(e.map, m, 1e-2)),
                "{scale}, {side}: {e:?}"
            );
        }
    }

    /// No homography is given if none fits the windows: the halves of the plane are turned by
    /// different angles, so that every window has a map but the maps do not agree.
    #[test]
    fn windows_that_disagree_give_no_homography() {
        let side = 512;
        let half = |degrees: f64| distorted(0xC0FFEE, 2, 6.0, 12.0, side, rotation(degrees), 5);
        let (left, right) = (half(3.0), half(-3.0));
        let plane: Vec<u8> = (0..side * side)
            .map(|i| {
                if i % side < side / 2 {
                    left[i]
                } else {
                    right[i]
                }
            })
            .collect();
        let sync = Sync {
            windows: 3,
            ..Sync::default()
        };
        let (local, fit) = estimate_homography(&plane, side, side, 2, &sync);
        assert_eq!(local.len(), 9, "{local:?}");
        // The windows that lie in one half find its map.
        for (x, degrees) in [(-128.0, 3.0), (128.0, -3.0)] {
            let mut maps = local.iter().filter(|l| l.0 .0 == x).map(|l| l.1).peekable();
            assert!(maps.peek().is_some(), "{local:?}");
            assert!(maps.all(|m| near(m, rotation(degrees), 5e-3)), "{local:?}");
        }
        assert_eq!(fit, None, "{local:?}");
    }

    /// The output of [`warp_homography`] is as large as it can be: its four corners lie inside
    /// the plane, and those of the same rectangle grown by 2 % do not, whichever corner the
    /// projective terms push out first.
    #[test]
    fn a_homography_reads_the_largest_rectangle_inside_the_plane() {
        let (w, h) = (600usize, 400usize);
        let plane = vec![128u8; w * h];
        for g in [(4e-4, 3e-4), (4e-4, -3e-4), (-4e-4, 3e-4), (-4e-4, -3e-4)] {
            let homography = Homography {
                a: rotation(4.0),
                g: [g.0, g.1],
            };
            let (out, ow, oh) = warp_homography(&plane, w, h, &homography).unwrap();
            assert_eq!(out.len(), ow * oh);
            let inside = |grow: f64| {
                [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(sx, sy)| {
                    let corner = (sx * grow * ow as f64 / 2.0, sy * grow * oh as f64 / 2.0);
                    let (x, y) = homography.apply(corner).unwrap();
                    x.abs() <= w as f64 / 2.0 && y.abs() <= h as f64 / 2.0
                })
            };
            assert_eq!(inside(1.0), [true; 4], "{g:?}: {ow} × {oh}");
            assert_ne!(inside(1.02), [true; 4], "{g:?}: {ow} × {oh}");
        }
    }

    /// An output side of 2 pixels is the smallest that [`warp_homography`] gives.
    #[test]
    fn a_homography_with_less_than_two_pixels_is_refused() {
        // Half the size, rounded down: 41 pixels give 20, 5 give 2 and 3 give 1.
        let halved = Homography {
            a: [2.0, 0.0, 0.0, 2.0],
            g: [0.0; 2],
        };
        let size = |w: usize, h: usize| {
            warp_homography(&vec![0; w * h], w, h, &halved).map(|(_, ow, oh)| (ow, oh))
        };
        assert_eq!(size(41, 5), Some((20, 2)));
        assert_eq!(size(5, 41), Some((2, 20)));
        assert_eq!(size(41, 3), None);
        assert_eq!(size(3, 41), None);
    }

    /// The lags reach one and a half tile periods at the largest scale, `1.5 · 1.25 · 16 + 2 =
    /// 32` pixels for chip size 2, also on a plane of which that is more than a third. A plane
    /// that is not at least three pixels larger is refused, whichever side is short.
    #[test]
    fn a_plane_too_small_for_the_lags_is_refused() {
        let plane = distorted(0xC0FFEE, 2, 6.0, 2.0, 200, rotation(0.0), 3);
        let sync = Sync::default();
        for (short, accepted) in [(34, false), (35, true)] {
            for (w, h) in [(short, 200), (200, short)] {
                let part: Vec<u8> = (0..h)
                    .flat_map(|y| plane[y * 200..][..w].iter().copied())
                    .collect();
                assert_eq!(
                    lattices(&part, w, h, 2, &sync).is_some(),
                    accepted,
                    "{w}x{h}"
                );
            }
        }
    }

    /// The voted lattices come by their share of votes, then by their votes. Both are counted
    /// again here for random lattices, many of them slanted or elongated: the lattice points in
    /// whole numbers and over a range far beyond the radius, and the votes by the distance to
    /// every lattice point.
    #[test]
    fn voted_lattices_are_ordered_by_their_share_of_votes() {
        let (period, lo, radius) = (32.0, 20.0, 168.0);
        let mut rng = Rng(0x5eed_123a);
        let (mut compared, mut ties) = (0, 0);
        for case in 0..100 {
            let vectors: Vec<(f64, i64, i64)> = (0..4)
                .map(|_| {
                    let (length, angle) = (15.0 + 50.0 * rng.unit(), 3.1 * rng.unit());
                    let (s, c) = angle.sin_cos();
                    (
                        0.5,
                        (length * c).round() as i64,
                        (length * s).round() as i64,
                    )
                })
                .collect();
            // A random part of the points of two lattices, up to a pixel off.
            let mut points = Vec::new();
            for (a, b) in [(vectors[0], vectors[1]), (vectors[2], vectors[3])] {
                let part = 0.3 + 0.7 * rng.unit();
                for j in -12..=12 {
                    for i in -12..=12 {
                        let mut off = || (3.0 * rng.unit()).floor() as i64 - 1;
                        let x = i * a.1 + j * b.1 + off();
                        let y = i * a.2 + j * b.2 + off();
                        let len = (x as f64).hypot(y as f64);
                        if y > 0 && (lo..=radius).contains(&len) && rng.unit() < part {
                            points.push((0.1, x, y));
                        }
                    }
                }
            }
            let ranks: Vec<(f64, usize)> = vote_bases(&vectors, &points, period, lo, radius)
                .into_iter()
                .map(|m| {
                    let [ax, bx, ay, by] = m.map(|v| (v * period).round() as i64);
                    let lattice: Vec<(i64, i64, i64)> = (-40i64..=40)
                        .flat_map(|j| (-40i64..=40).map(move |i| (i, j)))
                        .filter(|&n| n != (0, 0))
                        .map(|(i, j)| (i * ax + j * bx, i * ay + j * by, i.abs().max(j.abs())))
                        .collect();
                    let half = lattice
                        .iter()
                        .map(|&(x, y, _)| x * x + y * y)
                        .filter(|&d| (400..=28224).contains(&d))
                        .count()
                        / 2;
                    let votes = points
                        .iter()
                        .filter(|p| {
                            lattice.iter().any(|&(x, y, n)| {
                                let (dx, dy) = ((p.1 - x) as f64, (p.2 - y) as f64);
                                dx.hypot(dy) <= 1.0 + n as f64 / 4.0
                            })
                        })
                        .count();
                    (votes as f64 / half as f64, votes)
                })
                .collect();
            for pair in ranks.windows(2) {
                assert!(pair[0] >= pair[1], "case {case}: {ranks:?}");
                compared += 1;
                ties += usize::from(pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1);
            }
        }
        assert!(compared >= 100, "{compared} pairs compared");
        assert!(ties > 0, "no equal shares of different votes");
    }

    /// The windows of the homography are as large as the image asks for, not limited by
    /// [`Sync::window`], which limits the reference alone.
    #[test]
    fn the_windows_of_a_homography_may_exceed_the_window_of_the_reference() {
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 2.5e-4],
        };
        let side = 512;
        let plane = distorted_h(0xC0FFEE, 2, 6.0, 12.0, side, truth, 9);
        let with_window = |window: usize| {
            let sync = Sync {
                windows: 3,
                window,
                ..Sync::default()
            };
            estimate_homography(&plane, side, side, 2, &sync)
        };
        // The windows have a side of 256 pixels: a limit of 200 is below it, one of 256 is not.
        let (local, fit) = with_window(200);
        assert!(fit.is_some());
        assert_eq!(local, with_window(256).0);
    }

    /// A homography is fitted to three local maps, which give twelve equations for its six
    /// parameters, and not to two. The score floor sets how many windows count.
    #[test]
    fn a_homography_needs_three_windows() {
        let truth = Homography {
            a: [1.0, 0.0, 0.0, 1.0],
            g: [0.0, 1e-4],
        };
        let side = 512;
        let plane = distorted_h(0xC0FFEE, 2, 6.0, 12.0, side, truth, 9);
        let with_floor = |min_score: f64| {
            let sync = Sync {
                windows: 2,
                min_score,
                ..Sync::default()
            };
            estimate_homography(&plane, side, side, 2, &sync)
        };
        let (all, fit) = with_floor(0.0);
        assert_eq!(all.len(), 4, "{all:?}");
        assert!(fit.is_some(), "{all:?}");
        let mut scores: Vec<f64> = all.iter().map(|l| l.2).collect();
        scores.sort_by(|a, b| b.total_cmp(a));
        let (local, fit) = with_floor(scores[2]);
        assert_eq!(local.len(), 3, "{local:?}");
        let fit = fit.expect("three windows are enough");
        assert!(near(fit.a, truth.a, 1e-2), "{fit:?}");
        let (local, fit) = with_floor(scores[1]);
        assert_eq!(local.len(), 2, "{local:?}");
        assert_eq!(fit, None);
    }

    /// Where the range of section 15 yields no map, the reference and the windows of the
    /// homography search the full range. The tile has 0.6 of its size under a keystone, and the
    /// largest scale is set below the range of section 15 to leave that range empty: with the
    /// usual one, it mostly yields a sublattice of the tile, √2 times or twice as large.
    #[test]
    fn a_homography_below_the_narrow_range_is_found() {
        let truth = Homography {
            a: [0.6, 0.0, 0.0, 0.6],
            g: [0.0, 1e-4],
        };
        let side = 512;
        let wide = Sync {
            whiten: Some(WHITEN),
            min_score: MIN_SCORE,
            windows: 3,
            min_scale: WIDE_MIN_SCALE,
            max_scale: 0.79,
            dense: true,
            ..Sync::default()
        };
        let narrow = Sync {
            min_scale: CORE_MIN_SCALE,
            dense: false,
            ..wide
        };
        for seed in [9, 10] {
            let plane = distorted_h(0xC0FFEE, 4, 10.0, 4.0, side, truth, seed);
            assert_eq!(
                estimate_homography(&plane, side, side, 4, &narrow),
                (Vec::new(), None),
                "the narrow range must yield nothing here"
            );
            let (local, fit) = estimate_homography(&plane, side, side, 4, &wide);
            let fit = fit.unwrap_or_else(|| panic!("{seed}: {local:?}"));
            assert!(near(fit.a, truth.a, 5e-3), "{seed}: {fit:?}");
            assert!((fit.g[0] - truth.g[0]).abs() < 3e-5, "{seed}: {fit:?}");
            assert!((fit.g[1] - truth.g[1]).abs() < 3e-5, "{seed}: {fit:?}");
        }
    }

    /// Known reads that are lost (`docs/contributing/results/2026-12-31-downscaled-perspective.md`,
    /// "Reads that are lost"): all seven images of that search that the detector before it read.
    /// None was reduced. Each carries a texture with a lattice of half the tile's size, under the
    /// keystone of the mark, and the fit is taken at half the right scale. The second reading
    /// runs under that wrong fit and reads none of them. This test records the present result,
    /// not a wish: a change that reads one of these images should update it.
    #[test]
    fn known_lost_reads_under_a_texture_of_half_the_tile() {
        let key = Key::poc();
        let detector = crate::LevelDetector::new(rakkan_format::Level::H);
        let sync = detector.sync.expect("level H estimates the lattice");
        let code = rakkan_format::Level::H.code();
        let signs = rakkan_format::internals::signs_coded(&key, 0xC0FFEE, code);
        for (side, texture, noise, seed) in [
            (640, 12.0, 60.0, 10),
            (640, 16.0, 50.0, 14),
            (640, 16.0, 50.0, 18),
            (640, 16.0, 50.0, 28),
            (640, 16.0, 50.0, 31),
            (720, 16.0, 50.0, 10),
            (720, 16.0, 50.0, 17),
        ] {
            let mut rng = Rng(seed);
            let plane: Vec<u8> = (0..side * side)
                .map(|i| {
                    let centred = |v: usize| v as f64 + 0.5 - side as f64 / 2.0;
                    let (x, y) = (centred(i % side), centred(i / side));
                    // The inverse of (x, y) / (1 + 1e-4 y), moved to positive coordinates.
                    let z = 1.0 - 1e-4 * y;
                    let (px, py) = (x / z + 16384.0, y / z + 16384.0);
                    let k = rakkan_format::internals::position(
                        px.floor() as usize,
                        py.floor() as usize,
                        4,
                    );
                    let cell = |v: f64| v.rem_euclid(16.0).floor() as u64;
                    let level = Rng(cell(px) * 977 + cell(py) * 131_071 + 16).unit() * 2.0 - 1.0;
                    let value = 128.0
                        + 4.0 * signs[k] as f64
                        + (rng.unit() * 2.0 - 1.0) * noise
                        + texture * level;
                    value.round().clamp(0.0, 255.0) as u8
                })
                .collect();
            let case = format!("{side} {texture} {noise} {seed}");
            let (_, fit) = estimate_homography(&plane, side, side, 4, &sync);
            let scale = det(fit.expect("a fit").a).sqrt();
            assert!((scale - 0.5).abs() < 0.01, "{case}: {scale}");
            let (found, _) = detect_synced(
                &key,
                &plane,
                side,
                side,
                4,
                Prefilter::Wiener,
                Some(&detector.decoder),
                &sync,
            );
            assert_eq!(found.decide(0.0), crate::Decision::NotDetected, "{case}");
        }
    }
}
