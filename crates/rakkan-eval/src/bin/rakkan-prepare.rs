//! Prepares a downloaded photograph or illustration for `rakkan-eval --images`.
//!
//! usage: rakkan-prepare IN OUT.png [SIZE]
//!
//! Decodes IN (JPEG or PNG) to 8-bit RGB, takes the central square of side min(W, H) at
//! offset (floor((W − s) / 2), floor((H − s) / 2)), resizes it to SIZE × SIZE (default 512,
//! the size of the synthetic images) with `image` 0.25 `imageops::resize` and
//! `FilterType::Lanczos3`, and writes a PNG. Alpha is dropped and EXIF orientation is
//! ignored. The steps depend only on the crate versions in `Cargo.lock`, so the output bytes
//! are reproducible; `datasets/*/manifest.tsv` records their SHA-256.

use image::imageops::{self, FilterType};
use image::ImageFormat;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("usage: rakkan-prepare IN OUT.png [SIZE]");
        std::process::exit(2);
    }
    let size: u32 = args
        .get(2)
        .map_or(512, |s| s.parse().expect("SIZE must be a positive integer"));
    let img = image::open(&args[0])
        .unwrap_or_else(|e| panic!("{}: {e}", args[0]))
        .to_rgb8();
    let (w, h) = img.dimensions();
    let s = w.min(h);
    let square = imageops::crop_imm(&img, (w - s) / 2, (h - s) / 2, s, s).to_image();
    let out = imageops::resize(&square, size, size, FilterType::Lanczos3);
    out.save_with_format(&args[1], ImageFormat::Png)
        .unwrap_or_else(|e| panic!("{}: {e}", args[1]));
}
