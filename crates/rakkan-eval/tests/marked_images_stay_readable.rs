//! An image marked at each level, with the mark written down as constants: the embedding must
//! still write it, and the detectors must still read it. A round trip only shows that the two
//! agree with each other; this can also fail when both change together.
//!
//! It covers one key, five IDs and one almost grey image that is not compressed. At level `H` the
//! image is also turned, stretched and tilted, and the estimated map is compared with the true
//! one. A change can pass here and still lose marks in other images.
//!
//! The constants were not taken from this code. They were computed from the text of
//! `docs/reference/specification.md` (sections 2 to 4 and 14) by a separate Python script. If a
//! test here fails, find out whether the format, the embedding profile (such as the amplitude)
//! or the detector changed (`docs/reference/formats.md`). A changed format becomes a new format.
//! Do not change the constants to make the test pass.

use rakkan_detect::internals::Sync;
use rakkan_detect::{detect_any_level, Decision, LevelDetector};
use rakkan_format::{Key, Level};

/// An ID and the signs of its mark under the key of the namespace `rakkan-poc`: bit `63 − k` is
/// set where tile position `k` lowers the pixel, and clear where it raises it.
const MARKS: [(u32, u64); 5] = [
    (0, 0xa413_e2c9_4164_8c04),
    (1, 0x4bb1_e2c9_4165_9c25),
    (42, 0x103b_e2c9_414e_092c),
    (0x1234_5678, 0xde90_f0fd_171c_3828),
    (0xFFFF_FFFF, 0x314c_1d36_be9b_15cb),
];

/// Level, amplitude, chip size and the bytes of a pixel that carry the mark (specification,
/// sections 5 and 16).
const LEVELS: [(Level, i32, usize, &[usize]); 3] = [
    (Level::L, 1, 1, &[2]),
    (Level::M, 2, 4, &[0, 1, 2]),
    (Level::H, 4, 4, &[0, 1, 2]),
];

const SIDE: usize = 256;

/// A grey RGB image with noise of at most 3 levels, far enough from 0 and 255 not to clamp.
fn unmarked() -> Vec<u8> {
    let mut x = 1u32;
    (0..SIDE * SIDE * 3)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            125 + (x % 7) as u8
        })
        .collect()
}

/// [`unmarked`] with the mark `minus` added by hand, without the code under test.
fn marked(minus: u64, amplitude: i32, chip: usize, bytes: &[usize]) -> Vec<u8> {
    let mut image = unmarked();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let k = (x / chip) % 8 + 8 * ((y / chip) % 8);
            let sign = if (minus >> (63 - k)) & 1 == 1 { -1 } else { 1 };
            for &c in bytes {
                let byte = &mut image[(y * SIDE + x) * 3 + c];
                *byte = (*byte as i32 + sign * amplitude) as u8;
            }
        }
    }
    image
}

fn key() -> Key {
    Key::from_namespace("rakkan-poc").expect("the namespace gives a nonzero seed")
}

#[test]
fn the_embedding_still_writes_the_marks() {
    for (level, amplitude, chip, bytes) in LEVELS {
        for (id, minus) in MARKS {
            let mut image = unmarked();
            rakkan_embed::embed_level(&key(), id, level, &mut image, SIDE, SIDE, 3);
            assert!(
                image == marked(minus, amplitude, chip, bytes),
                "level {level:?}, ID {id:#x}: the mark has changed"
            );
        }
    }
}

#[test]
fn the_detectors_still_read_the_marks() {
    for (level, amplitude, chip, bytes) in LEVELS {
        for (id, minus) in MARKS {
            let image = marked(minus, amplitude, chip, bytes);
            let found = LevelDetector::new(level).detect(&key(), &image, SIDE, SIDE, 3);
            assert_eq!(
                found.decide(0.0),
                Decision::Detected(id),
                "level {level:?}, ID {id:#x}"
            );
        }
        let (id, minus) = MARKS[2];
        let image = marked(minus, amplitude, chip, bytes);
        let found = detect_any_level(&key(), &image, SIDE, SIDE, 3);
        assert_eq!(found.decide(0.0), Decision::Detected(id), "{level:?}");
    }
}

/// The square of `side` pixels that the 3 × 3 matrix `[a b 0; c d 0; g h 1]`, given by its first
/// two columns, makes of `image`: it takes a point relative to the centre of `image` to a point
/// relative to the centre of the result. The library is not used. Every sample has to lie inside
/// `image`, so no border is made up.
fn distorted(image: &[u8], side: usize, [a, b, c, d, g, h]: [f64; 6]) -> Vec<u8> {
    let mut out = Vec::with_capacity(side * side * 3);
    for y in 0..side {
        for x in 0..side {
            let (qx, qy) = (
                x as f64 + 0.5 - side as f64 / 2.0,
                y as f64 + 0.5 - side as f64 / 2.0,
            );
            // q = (a x + b y, c x + d y) / (g x + h y + 1), solved for (x, y).
            let (a, b) = (a - g * qx, b - h * qx);
            let (c, d) = (c - g * qy, d - h * qy);
            let det = a * d - b * c;
            let (sx, sy) = ((d * qx - b * qy) / det, (a * qy - c * qx) / det);
            let centre = SIDE as f64 / 2.0 - 0.5;
            let (px, py) = (sx + centre, sy + centre);
            assert!(px >= 0.0 && py >= 0.0, "({x}, {y}) is outside the image");
            let (x0, y0) = (px as usize, py as usize);
            assert!(x0 + 1 < SIDE && y0 + 1 < SIDE, "({x}, {y}) is outside");
            let (fx, fy) = (px - x0 as f64, py - y0 as f64);
            for channel in 0..3 {
                let at = |x: usize, y: usize| image[(y * SIDE + x) * 3 + channel] as f64;
                let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1, y0) * fx;
                let bottom = at(x0, y0 + 1) * (1.0 - fx) + at(x0 + 1, y0 + 1) * fx;
                out.push((top * (1.0 - fy) + bottom * fy).round() as u8);
            }
        }
    }
    out
}

/// Level `H` reads a turn by up to 10° either way, a stretch by a tenth and a perspective, and
/// no entry of the map it reports is wrong by half a chip over half the side. That map has no
/// perspective terms: for the tilted images only its value at the centre is compared. Without the
/// synchronization `H` reads none of the turned and stretched images, and without the homography
/// from windows none of the tilted ones, which are tilted strongly for so small an image.
#[test]
fn level_h_still_reads_turned_stretched_and_tilted_marks() {
    let turn = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [cos, -sin, sin, cos, 0.0, 0.0]
    };
    let cases = [
        ("turned by 10°", 216, turn(10.0)),
        ("turned by -10°", 216, turn(-10.0)),
        ("turned by 5°", 232, turn(5.0)),
        ("1.1 × the width", 252, [1.1, 0.0, 0.0, 1.0, 0.0, 0.0]),
        ("1.1 × the height", 252, [1.0, 0.0, 0.0, 1.1, 0.0, 0.0]),
        ("tilted in x", 216, [1.0, 0.0, 0.0, 1.0, 8e-4, 0.0]),
        ("tilted in y", 216, [1.0, 0.0, 0.0, 1.0, 0.0, 8e-4]),
    ];
    for (name, side, map) in cases {
        for (id, minus) in MARKS {
            let (level, amplitude, chip, bytes) = LEVELS[2];
            let image = distorted(&marked(minus, amplitude, chip, bytes), side, map);
            let read = |detector: &LevelDetector| detector.detect(&key(), &image, side, side, 3);
            let mut detector = LevelDetector::new(level);
            let found = read(&detector);
            assert_eq!(found.decide(0.0), Decision::Detected(id), "{name}, {id:#x}");
            let best = found.best().expect("a passing hypothesis").map;
            for (entry, truth) in best.iter().zip(map) {
                let moved = (entry - truth).abs() * side as f64 / 2.0;
                assert!(moved < 2.0, "{name}, {id:#x}: {best:?}");
            }
            // The distortion has to be large enough to need what is tested.
            detector.sync = if name.starts_with("tilted") {
                detector.sync.map(|sync| Sync { windows: 0, ..sync })
            } else {
                None
            };
            assert_eq!(
                read(&detector).decide(0.0),
                Decision::NotDetected,
                "{name}, {id:#x}: read without it"
            );
        }
    }
}
