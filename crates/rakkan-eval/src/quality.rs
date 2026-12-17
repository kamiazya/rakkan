//! Image quality measures of the harness: PSNR and SSIM over R, G and B.

use image::RgbImage;

/// PSNR over R, G and B of all pixels.
pub fn psnr(a: &RgbImage, b: &RgbImage) -> f64 {
    let se: f64 = a
        .as_raw()
        .iter()
        .zip(b.as_raw())
        .map(|(&x, &y)| (x as f64 - y as f64).powi(2))
        .sum();
    let mse = se / a.as_raw().len() as f64;
    10.0 * (255.0f64 * 255.0 / mse).log10()
}

/// The normalized 11-tap Gaussian of SSIM, σ = 1.5.
pub fn gaussian11() -> [f64; 11] {
    let mut g = [0.0; 11];
    for (i, w) in g.iter_mut().enumerate() {
        let d = i as f64 - 5.0;
        *w = (-d * d / (2.0 * 1.5 * 1.5)).exp();
    }
    let sum: f64 = g.iter().sum();
    g.map(|w| w / sum)
}

/// SSIM (Wang, Bovik, Sheikh and Simoncelli, 2004) of one 8-bit channel: an 11 × 11
/// Gaussian window with σ = 1.5, `K1 = 0.01`, `K2 = 0.03`, `L = 255`, averaged over every
/// position where the window lies inside the image (`valid`, as in the authors' reference
/// code, without its downsampling). Images smaller than 11 × 11 have no position; the
/// function then returns 1 if they are equal and NaN otherwise.
pub fn ssim_channel(a: &[u8], b: &[u8], w: usize, h: usize, stride: usize, offset: usize) -> f64 {
    let g = gaussian11();
    let (c1, c2) = ((0.01f64 * 255.0).powi(2), (0.03f64 * 255.0).powi(2));
    if w < 11 || h < 11 {
        let same = (0..w * h).all(|i| a[i * stride + offset] == b[i * stride + offset]);
        return if same { 1.0 } else { f64::NAN };
    }
    let (ow, oh) = (w - 10, h - 10);
    // Horizontal pass: five products, each filtered along x, for every row.
    let mut rows = vec![[0f64; 5]; ow * h];
    for y in 0..h {
        for x in 0..ow {
            let mut acc = [0f64; 5];
            for (k, gk) in g.iter().enumerate() {
                let i = (y * w + x + k) * stride + offset;
                let (p, q) = (a[i] as f64, b[i] as f64);
                acc[0] += gk * p;
                acc[1] += gk * q;
                acc[2] += gk * p * p;
                acc[3] += gk * q * q;
                acc[4] += gk * p * q;
            }
            rows[y * ow + x] = acc;
        }
    }
    let mut total = 0.0;
    for y in 0..oh {
        for x in 0..ow {
            let mut m = [0f64; 5];
            for (k, gk) in g.iter().enumerate() {
                let r = rows[(y + k) * ow + x];
                for j in 0..5 {
                    m[j] += gk * r[j];
                }
            }
            let (mx, my) = (m[0], m[1]);
            let (vx, vy, cxy) = (m[2] - mx * mx, m[3] - my * my, m[4] - mx * my);
            total += ((2.0 * mx * my + c1) * (2.0 * cxy + c2))
                / ((mx * mx + my * my + c1) * (vx + vy + c2));
        }
    }
    total / (ow * oh) as f64
}

/// SSIM over R, G and B: the mean of the three channels' [`ssim_channel`].
pub fn ssim(a: &RgbImage, b: &RgbImage) -> f64 {
    let (w, h) = a.dimensions();
    (0..3)
        .map(|c| ssim_channel(a.as_raw(), b.as_raw(), w as usize, h as usize, 3, c))
        .sum::<f64>()
        / 3.0
}
