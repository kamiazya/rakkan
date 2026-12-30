//! An image marked at each level, with the mark written down as constants: the embedding must
//! still write it, and the detectors must still read it. A round trip only shows that the two
//! agree with each other; this can also fail when both change together.
//!
//! It covers one key, five IDs and one almost grey image that is not resized, compressed or
//! turned. A change can pass here and still lose marks in other images.
//!
//! The constants were not taken from this code. They were computed from the text of
//! `docs/reference/specification.md` (sections 2 to 4 and 14) by a separate Python script. If a
//! test here fails, find out whether the format, the embedding profile (such as the amplitude)
//! or the detector changed (`docs/reference/formats.md`). A changed format becomes a new format.
//! Do not change the constants to make the test pass.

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
