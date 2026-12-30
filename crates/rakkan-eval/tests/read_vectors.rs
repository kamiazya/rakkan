//! From pixels to an ID: the library against `test-vectors/read_from_pixels.txt`, the answers
//! of a second reader (`read_vectors.py`) that was written from the specification and does not use the library.

use rakkan_detect::LevelDetector;
use rakkan_embed::embed_level;
use rakkan_format::{Key, Level};

const VECTORS: &str = include_str!("../../../test-vectors/read_from_pixels.txt");
const WIDTH: usize = 128;
const HEIGHT: usize = 96;

/// The unmarked image: a slope, and noise from xorshift32 of 0 or 1 in the left half and of 0 to 7
/// in the right.
fn plain() -> Vec<u8> {
    let mut x = 1u32;
    let mut pixels = Vec::new();
    for i in 0..WIDTH * HEIGHT {
        let (px, py) = (i % WIDTH, i / WIDTH);
        let shift = if px < WIDTH / 2 { 31 } else { 29 };
        for base in [90, 110, 130] {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            pixels.push((base + (px + py) / 16) as u8 + (x >> shift) as u8);
        }
    }
    pixels
}

fn image(name: &str, key: &Key) -> (Vec<u8>, usize, usize) {
    let mut pixels = plain();
    let level = match name {
        "plain" => return (pixels, WIDTH, HEIGHT),
        "marked-L" => Level::L,
        "marked-M" | "cropped-M" => Level::M,
        _ => panic!("unknown image {name}"),
    };
    embed_level(key, 42, level, &mut pixels, WIDTH, HEIGHT, 3);
    if name != "cropped-M" {
        return (pixels, WIDTH, HEIGHT);
    }
    let rows = pixels.chunks(WIDTH * 3).skip(5);
    (
        rows.flat_map(|row| &row[3 * 3..]).copied().collect(),
        WIDTH - 3,
        HEIGHT - 5,
    )
}

#[test]
fn reading_matches_an_independent_reader() {
    let key = Key::poc();
    let (mut images, mut reads, mut passes) = (0, 0, 0);
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let (request, expected) = line.split_once(" = ").expect("a vector");
        let request: Vec<&str> = request.split(' ').collect();
        let expected: Vec<&str> = expected.split(' ').collect();
        let (pixels, width, height) = image(request[1], &key);
        if request[0] == "image" {
            let sum = |c| pixels.iter().skip(c).step_by(3).map(|&v| v as usize).sum();
            let found: [usize; 5] = [width, height, sum(0), sum(1), sum(2)];
            assert_eq!(expected, found.map(|n| n.to_string()), "{line}");
            images += 1;
            continue;
        }
        let level = Level::from_name(request[2]).expect("a level");
        let found = LevelDetector::new(level).detect(&key, &pixels, width, height, 3);
        assert_eq!(found.decodable.to_string(), expected[0], "{line}");
        let weights = found.syndrome_weights.map(|n| n.to_string()).join(",");
        assert_eq!(weights, expected[1], "{line}");

        let mut passing = found.passing;
        passing.sort_by_key(|p| (p.dy, p.dx));
        let expected: Vec<&str> = expected[2..]
            .iter()
            .copied()
            .filter(|&p| p != "none")
            .collect();
        assert_eq!(passing.len(), expected.len(), "{line}");
        for (p, expected) in passing.iter().zip(expected) {
            let (hypothesis, z_min) = expected.rsplit_once(':').expect("a hypothesis");
            let found = format!("{}:{}:{:08x}:{}", p.dx, p.dy, p.id, p.corrected);
            assert_eq!(found, hypothesis, "{line}");
            let z_min: f64 = z_min.parse().expect("a number");
            assert!(
                (p.z_min / z_min - 1.0).abs() < 1e-9,
                "{line}: {} is not {z_min}",
                p.z_min
            );
            passes += 1;
        }
        reads += 1;
    }
    assert_eq!((images, reads, passes), (4, 8, 10));
}
